//! Extract positioned text runs. Join PDF fragments before decoding visual
//! matras. Leave unknown fonts intact, with explicit user-remapping support.
use super::text::{Font, convert, devanagari, legacy_hint, suspicious};
use lopdf::{Dictionary, Document, Encoding, Object, content::Content};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use unicode_normalization::UnicodeNormalization;
type Result<T> = std::result::Result<T, String>;

#[derive(Debug, Serialize)]
pub struct Report {
    pub sha256: String,
    pub pages: Vec<Page>,
}
#[derive(Debug, Serialize)]
pub struct Page {
    pub number: u32,
    pub text: String,
    pub warnings: BTreeSet<String>,
    pub spans: Vec<Span>,
}
#[derive(Debug, Serialize)]
pub struct Span {
    pub line: usize,
    pub font: String,
    pub decoder: Option<Font>,
    pub raw: String,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub width: f32,
}

fn num(a: &[Object], i: usize) -> f32 {
    a.get(i).and_then(|x| x.as_float().ok()).unwrap_or(0.)
}
fn name(d: &Dictionary, k: &[u8]) -> String {
    d.get(k)
        .and_then(Object::as_name)
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .unwrap_or_default()
}
// Family and PostScript names can disagree, especially for old
// Sagarmatha releases. Retain the PDF's actual resource name for review.
fn embedded_layout(font: &Dictionary, doc: &Document) -> Option<Font> {
    let base = font
        .get_deref(b"DescendantFonts", doc)
        .ok()
        .and_then(|a| a.as_array().ok()?.first())
        .and_then(|d| doc.dereference(d).ok()?.1.as_dict().ok())
        .unwrap_or(font);
    let descriptor = base
        .get_deref(b"FontDescriptor", doc)
        .ok()?
        .as_dict()
        .ok()?;
    let bytes = descriptor
        .get_deref(b"FontFile2", doc)
        .ok()?
        .as_stream()
        .ok()?
        .get_plain_content()
        .ok()?;
    let t = ttf_parser::Face::parse(&bytes, 0).ok()?;
    let mut family = None;
    let mut old = false;
    for record in t.names() {
        if !matches!(record.name_id, 1 | 5) {
            continue;
        }
        let value = record
            .to_string()
            .unwrap_or_else(|| String::from_utf8_lossy(record.name).into_owned());
        if record.name_id == 1
            && let Some(layout) = Font::identify(&value)
        {
            family = Some(layout)
        }
        if record.name_id == 5 && value.contains("1993") {
            old = true
        }
    }
    if old && family == Some(Font::Himali) {
        Some(Font::Himali1993)
    } else {
        family
    }
}
struct Face<'a> {
    layout: Option<Font>,
    name: String,
    cid: bool,
    first: usize,
    widths: Vec<f32>,
    encoding: Option<Encoding<'a>>,
    single: Option<Vec<String>>,
}
impl<'a> Face<'a> {
    fn read(
        dict: &'a Dictionary,
        doc: &'a Document,
        cache: &mut HashMap<usize, Option<Font>>,
    ) -> Self {
        // PDF objects remain fixed for the duration of one extraction.
        let key = std::ptr::from_ref(dict).addr();
        let layout = *cache
            .entry(key)
            .or_insert_with(|| embedded_layout(dict, doc));
        let first = dict.get(b"FirstChar").and_then(Object::as_i64).unwrap_or(0) as usize;
        let widths = dict
            .get_deref(b"Widths", doc)
            .and_then(Object::as_array)
            .map(|arr| {
                arr.iter()
                    .take(256)
                    .map(|n| n.as_float().unwrap_or(500.) / 1000.)
                    .collect()
            })
            .unwrap_or_default();
        let cid = name(dict, b"Subtype") == "Type0";
        let mut single = None;
        if !cid && dict.has(b"ToUnicode") {
            // /ToUnicode is authoritative over a simple WinAnsi /Encoding.
            let mut d = dict.clone();
            d.remove(b"Encoding");
            if let Ok(e @ Encoding::UnicodeMapEncoding(_)) = d.get_font_encoding(doc) {
                single = Some(
                    (0..=255)
                        .map(|b| e.bytes_to_string(&[b]).unwrap_or_default())
                        .collect(),
                );
            }
        }
        let encoding = if cid
            || name(dict, b"Encoding") == "MacRomanEncoding"
            || dict
                .get(b"Encoding")
                .is_ok_and(|o| !matches!(o, Object::Name(_)))
        {
            dict.get_font_encoding(doc).ok()
        } else {
            None
        };
        Self {
            layout,
            name: name(dict, b"BaseFont"),
            cid,
            first,
            widths,
            encoding,
            single,
        }
    }
    fn decode(&self, b: &[u8]) -> String {
        if let Some(t) = &self.single {
            return b
                .iter()
                .map(|i| {
                    let v = &t[*i as usize];
                    if v.is_empty() || v == "�" || v == "\0" {
                        encoding_rs::WINDOWS_1252
                            .decode(std::slice::from_ref(i))
                            .0
                            .into_owned()
                    } else {
                        v.clone()
                    }
                })
                .collect();
        }
        if let Some(e) = &self.encoding
            && (!self.cid || matches!(e, Encoding::UnicodeMapEncoding(_)))
            && let Ok(s) = e.bytes_to_string(b)
        {
            return s;
        }
        if self.cid {
            return "�".repeat(b.len().div_ceil(2));
        }
        encoding_rs::WINDOWS_1252.decode(b).0.into_owned()
    }
    fn width(&self, b: u8) -> f32 {
        self.widths
            .get((b as usize).wrapping_sub(self.first))
            .copied()
            .unwrap_or(if b == 32 { 0.25 } else { 0.5 })
    }
}
#[derive(Clone, Copy)]
struct Matrix(f32, f32, f32, f32, f32, f32);
const ID: Matrix = Matrix(1., 0., 0., 1., 0., 0.);
impl Matrix {
    fn read(a: &[Object]) -> Self {
        Self(
            num(a, 0),
            num(a, 1),
            num(a, 2),
            num(a, 3),
            num(a, 4),
            num(a, 5),
        )
    }
    fn at(self, x: f32, y: f32) -> (f32, f32) {
        (
            self.0 * x + self.2 * y + self.4,
            self.1 * x + self.3 * y + self.5,
        )
    }
    fn translate(&mut self, x: f32, y: f32) {
        (self.4, self.5) = self.at(x, y);
    }
    fn apply(self, m: Self) -> Self {
        let (x, y) = self.at(m.4, m.5);
        Self(
            self.0 * m.0 + self.2 * m.1,
            self.1 * m.0 + self.3 * m.1,
            self.0 * m.2 + self.2 * m.3,
            self.1 * m.2 + self.3 * m.3,
            x,
            y,
        )
    }
}
#[derive(Clone)]
struct State {
    ctm: Matrix,
    tm: Matrix,
    lm: Matrix,
    font: Vec<u8>,
    size: f32,
    leading: f32,
    cs: f32,
    ws: f32,
    scale: f32,
    rise: f32,
}
impl State {
    fn shift(&mut self, x: f32, y: f32) {
        self.lm.translate(x, y);
        self.tm = self.lm;
    }
    fn show(&mut self, items: &[Object], faces: &HashMap<Vec<u8>, Face>, runs: &mut Vec<Run>) {
        let face = faces.get(&self.font);
        let mut raw = String::new();
        let m = self.ctm.apply(self.tm);
        let (x, y) = m.at(0., self.rise);
        let size = (self.size * m.2.hypot(m.3)).abs().clamp(0.5, 500.);
        for item in items {
            if let Ok(bytes) = item.as_str() {
                if let Some(f) = face {
                    raw.push_str(&f.decode(bytes))
                } else {
                    raw.push_str(&encoding_rs::WINDOWS_1252.decode(bytes).0)
                }
                let w = if face.is_some_and(|f| f.cid) {
                    (bytes.len() / 2) as f32 * (self.size * 0.5 + self.cs)
                } else {
                    bytes
                        .iter()
                        .map(|b| {
                            self.size * face.map_or(0.5, |f| f.width(*b))
                                + self.cs
                                + if *b == 32 { self.ws } else { 0. }
                        })
                        .sum()
                };
                self.tm.translate(w * self.scale, 0.);
            } else if let Ok(k) = item.as_float() {
                if k < -190. && !raw.ends_with(' ') {
                    raw.push(' ');
                }
                self.tm.translate(-k * self.size * self.scale / 1000., 0.);
            }
        }
        if !raw.is_empty() && x.is_finite() && y.is_finite() && size.is_finite() {
            let font = face
                .map(|f| f.name.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| String::from_utf8_lossy(&self.font).into_owned());
            runs.push(Run {
                layout: face.and_then(|f| f.layout),
                raw,
                font,
                x,
                y,
                size,
                end: self.ctm.apply(self.tm).4,
            });
        }
    }
}
struct Run {
    layout: Option<Font>,
    raw: String,
    font: String,
    x: f32,
    y: f32,
    size: f32,
    end: f32,
}
struct Collector<'a, 'c> {
    cache: &'c mut HashMap<usize, Option<Font>>,
    doc: &'a Document,
    runs: Vec<Run>,
    budget: usize,
    images: bool,
    issues: BTreeSet<String>,
}
impl<'a> Collector<'a, '_> {
    fn walk(
        &mut self,
        stream: &[u8],
        mut s: State,
        res: Option<&'a Dictionary>,
        parent: &HashMap<Vec<u8>, Face<'a>>,
        level: usize,
    ) -> Result<()> {
        if level > 12 || stream.len() > self.budget {
            return Err("Page content limit reached".into());
        }
        self.budget -= stream.len();
        let fonts = res
            .filter(|_| level > 0)
            .and_then(|d| d.get_deref(b"Font", self.doc).ok()?.as_dict().ok());
        let nested = fonts.map(|dict| {
            dict.iter()
                .filter_map(|(k, o)| {
                    Some((
                        k.clone(),
                        Face::read(
                            self.doc.dereference(o).ok()?.1.as_dict().ok()?,
                            self.doc,
                            self.cache,
                        ),
                    ))
                })
                .collect::<HashMap<_, _>>()
        });
        let faces = nested.as_ref().unwrap_or(parent);
        let ops = Content::decode(stream)
            .map_err(|_| "Unreadable page content")?
            .operations;
        let mut stack = Vec::new();
        for op in ops {
            let a = op.operands.as_slice();
            if self.runs.len() > 200_000 {
                return Err("Too many text fragments".into());
            }
            match op.operator.as_str() {
                "q" if stack.len() < 256 => stack.push(s.clone()),
                "Q" => {
                    if let Some(st) = stack.pop() {
                        s = st
                    }
                }
                "cm" => s.ctm = s.ctm.apply(Matrix::read(a)),
                "BT" => {
                    s.lm = ID;
                    s.tm = ID
                }
                "Tf" => {
                    if let Some(Object::Name(f)) = a.first() {
                        s.font = f.clone();
                        s.size = num(a, 1)
                    }
                }
                "Tm" => {
                    s.tm = Matrix::read(a);
                    s.lm = s.tm
                }
                "Td" | "TD" => {
                    if op.operator == "TD" {
                        s.leading = -num(a, 1)
                    }
                    s.shift(num(a, 0), num(a, 1))
                }
                "T*" => s.shift(0., -s.leading),
                "TL" => s.leading = num(a, 0),
                "Tc" => s.cs = num(a, 0),
                "Tw" => s.ws = num(a, 0),
                "Tz" => s.scale = num(a, 0) / 100.,
                "Ts" => s.rise = num(a, 0),
                "TJ" => {
                    if let Some(Object::Array(items)) = a.first() {
                        s.show(items, faces, &mut self.runs)
                    }
                }
                "Tj" | "'" | "\"" => {
                    if op.operator != "Tj" {
                        if op.operator == "\"" {
                            s.ws = num(a, 0);
                            s.cs = num(a, 1)
                        }
                        s.shift(0., -s.leading);
                    }
                    if let Some(item) = a.last() {
                        s.show(std::slice::from_ref(item), faces, &mut self.runs)
                    }
                }
                "Do" => {
                    if let (Some(Object::Name(key)), Some(r)) = (a.first(), res)
                        && let Ok(x) = r
                            .get_deref(b"XObject", self.doc)
                            .and_then(Object::as_dict)
                            .and_then(|dict| dict.get_deref(key, self.doc))
                            .and_then(Object::as_stream)
                    {
                        if x.dict.has_type(b"Image") || name(&x.dict, b"Subtype") == "Image" {
                            self.images = true;
                        } else if name(&x.dict, b"Subtype") == "Form" {
                            let mut st = s.clone();
                            if let Ok(arr) = x.dict.get(b"Matrix").and_then(Object::as_array) {
                                st.ctm = st.ctm.apply(Matrix::read(arr))
                            }
                            let sub = x
                                .dict
                                .get_deref(b"Resources", self.doc)
                                .and_then(Object::as_dict)
                                .ok()
                                .or(res);
                            let content = x.get_plain_content().map_err(|_| "Unreadable form")?;
                            self.walk(&content, st, sub, faces, level + 1)?;
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
}
fn known_latin(s: &str) -> bool {
    let n = s.to_ascii_lowercase();
    [
        "arial",
        "times",
        "courier",
        "helvetica",
        "calibri",
        "cambria",
        "georgia",
        "verdana",
        "liberation",
        "dejavu",
        "aptos",
        "notosans",
    ]
    .iter()
    .any(|p| n.contains(p))
}
fn assemble(p: &mut Page, mut runs: Vec<Run>, overrides: &BTreeMap<String, String>) {
    let hinted: BTreeSet<String> = runs
        .iter()
        .filter(|r| legacy_hint(&r.raw))
        .map(|r| r.font.clone())
        .collect();
    let mut line_id = 1;
    runs.sort_by(|a, b| b.y.total_cmp(&a.y));
    let mut start = 0;
    while start < runs.len() {
        let base = &runs[start];
        let end = start + runs[start..].partition_point(|r| base.y - r.y <= base.size * 0.24);
        let row = &mut runs[start..end];
        row.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut line = String::new();
        let mut i = 0;
        let mut last_end = f32::NEG_INFINITY;
        while i < row.len() {
            let r = &row[i];
            let mut j = i + 1;
            let mut raw = r.raw.clone();
            let mut right = r.end;
            while j < row.len() && row[j].font == r.font {
                let next = &row[j];
                j += 1;
                if (next.x - r.x).abs() < 0.5 && next.raw == raw {
                    continue;
                }
                if next.x - right > r.size * 0.17
                    && !raw.ends_with(' ')
                    && !next.raw.starts_with(' ')
                {
                    raw.push(' ')
                }
                raw.push_str(&next.raw);
                right = next.end;
            }
            i = j;
            if raw.trim().is_empty() {
                continue;
            }
            let bare = r.font.rsplit('+').next().unwrap_or_default();
            let user = overrides.get(&r.font).or_else(|| overrides.get(bare));
            let mut font = user.map_or_else(
                || r.layout.or_else(|| Font::identify(bare)),
                |n| Font::identify(n),
            );
            if user.is_none() && font.is_none() && !known_latin(bare) {
                if legacy_hint(&raw) || hinted.contains(&r.font) {
                    font = Some(Font::Preeti);
                    p.warnings
                        .insert(format!("Inferred Preeti for {bare}. Verify the font."));
                } else if !raw.chars().any(devanagari)
                    && raw
                        .chars()
                        .any(|c| c.is_ascii_alphabetic() || "@#$%".contains(c))
                {
                    p.warnings
                        .insert(format!("Unrecognized font {bare}. Text kept as extracted."));
                }
            }
            if raw.chars().any(devanagari) && user.is_none() {
                font = None;
            }
            let text = match font {
                Some(f) => convert(&raw, f),
                None => raw.nfc().collect(),
            };
            if suspicious(&text)
                || font.is_some()
                    && text.split_whitespace().any(|w| {
                        w.chars().any(|c| c.is_ascii_alphabetic())
                            && !w.contains('.')
                            && !w.contains('@')
                    })
            {
                p.warnings
                    .insert(format!("Check unresolved glyphs in {bare}."));
            }
            if !line.is_empty()
                && r.x - last_end > r.size * 0.15
                && !line.ends_with(' ')
                && !text.starts_with(' ')
            {
                line.push(' ')
            }
            last_end = right;
            line.push_str(&text);
            p.spans.push(Span {
                line: line_id,
                font: r.font.clone(),
                decoder: font,
                raw,
                text,
                x: r.x,
                y: r.y,
                size: r.size,
                width: (right - r.x).max(r.size * 0.25),
            });
        }
        if !line.trim().is_empty() {
            if !p.text.is_empty() {
                p.text.push('\n');
            }
            p.text.push_str(line.trim());
            line_id += 1;
        }
        start = end;
    }
}
pub fn extract(bytes: &[u8]) -> Result<Report> {
    extract_with(bytes, &BTreeMap::new())
}
pub fn extract_with(bytes: &[u8], overrides: &BTreeMap<String, String>) -> Result<Report> {
    if bytes.len() > 64 * 1024 * 1024 {
        return Err("PDF exceeds 64 MiB".into());
    }
    if !bytes[..bytes.len().min(1024)]
        .windows(5)
        .any(|v| v == b"%PDF-")
    {
        return Err("Expected a PDF file".into());
    }
    if overrides
        .values()
        .any(|s| s != "keep" && Font::identify(s).is_none())
    {
        return Err("Unknown font override".into());
    }
    let doc = Document::load_mem(bytes).map_err(|e| format!("Cannot open PDF. {e}"))?;
    if doc.is_encrypted() {
        return Err("Please unlock the PDF first".into());
    }
    let mut cache = HashMap::new();
    let mut pages = Vec::new();
    for (number, id) in doc.get_pages() {
        if pages.len() >= 1500 {
            return Err("Split documents longer than 1,500 pages".into());
        }
        let mut p = Page {
            number,
            text: String::new(),
            spans: Vec::new(),
            warnings: BTreeSet::new(),
        };
        let mut c = Collector {
            cache: &mut cache,
            doc: &doc,
            runs: vec![],
            budget: 32 * 1024 * 1024,
            images: false,
            issues: BTreeSet::new(),
        };
        let res = doc
            .get_page_resources(id)
            .ok()
            .and_then(|(direct, ids)| direct.or_else(|| doc.get_dictionary(*ids.first()?).ok()));
        let faces = doc
            .get_page_fonts(id)
            .unwrap_or_default()
            .into_iter()
            .map(|(k, v)| (k, Face::read(v, &doc, c.cache)))
            .collect();
        let s = State {
            ctm: ID,
            tm: ID,
            lm: ID,
            font: vec![],
            size: 12.,
            leading: 0.,
            cs: 0.,
            ws: 0.,
            scale: 1.,
            rise: 0.,
        };
        match doc.get_page_content(id) {
            Ok(stream) => {
                if let Err(e) = c.walk(&stream, s, res, &faces, 0) {
                    c.issues.insert(e);
                }
            }
            Err(_) => {
                c.issues.insert("Could not read page content".into());
            }
        }
        p.warnings = c.issues;
        assemble(&mut p, c.runs, overrides);
        if p.text.is_empty() {
            p.warnings
                .insert("No embedded text. Try OCR or check for a blank page.".into());
        } else if c.images && p.text.chars().count() < 24 {
            p.warnings
                .insert("Little text found with images. Check for a scan.".into());
        }
        pages.push(p);
    }
    if pages.is_empty() {
        return Err("PDF has no readable pages".into());
    }
    Ok(Report {
        sha256: format!("{:x}", Sha256::digest(bytes)),
        pages,
    })
}
