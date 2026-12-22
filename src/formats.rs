//! Adapters for untrusted text, web and office files. No rendering, macro
//! execution, external entity resolution, stylesheet loads or linked assets.
use crate::{
    Font, Page, Report, Span, convert,
    text::{devanagari, legacy_hint, suspicious},
};
use encoding_rs::{UTF_16BE, UTF_16LE, WINDOWS_1252};
use regex::Regex;
use roxmltree::{Document, Node};
use scraper::{ElementRef, Html, Selector};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    io::{Cursor, Read},
    sync::LazyLock,
};
use unicode_normalization::UnicodeNormalization;
type Overrides = BTreeMap<String, String>;
type Result<T> = std::result::Result<T, String>;
const MB: usize = 1024 * 1024;

pub fn repair(input: &str) -> String {
    // Reverse a Western mis-decoding only if the replacement is valid UTF-8
    // and contains Devanagari. Never drop undecodable bytes.
    let mut out = String::new();
    for word in input.split_inclusive(|c: char| c.is_ascii_whitespace()) {
        if word.contains("à¤") || word.contains("à¥") {
            let (bytes, _, bad) = WINDOWS_1252.encode(word);
            let latin: Vec<_> = if bad {
                word.chars().filter_map(|c| u8::try_from(c).ok()).collect()
            } else {
                vec![]
            };
            if (!bad || latin.len() == word.chars().count())
                && let Ok(s) = std::str::from_utf8(if bad { &latin } else { &bytes })
                && s.chars().any(devanagari)
            {
                out.push_str(s);
                continue;
            }
        }
        out.push_str(word);
    }
    out.trim_start_matches('\u{feff}').nfc().collect()
}
fn decode(data: &[u8]) -> String {
    if data.starts_with(&[255, 254]) {
        return UTF_16LE.decode(data).0.into_owned();
    }
    if data.starts_with(&[254, 255]) {
        return UTF_16BE.decode(data).0.into_owned();
    }
    match std::str::from_utf8(data) {
        Ok(s) => s.into(),
        Err(_) => WINDOWS_1252.decode(data).0.into_owned(),
    }
}
#[derive(Default)]
struct Flow {
    parts: Vec<(usize, String, String)>,
    line: usize,
    bytes: usize,
    limit: bool,
}
impl Flow {
    fn push(&mut self, font: &str, s: &str) {
        if s.is_empty() {
            return;
        }
        if self.parts.len() >= 150000 || self.bytes + s.len() > 12 * MB {
            self.limit = true;
            return;
        }
        self.bytes += s.len();
        if let Some((l, f, last)) = self.parts.last_mut()
            && *l == self.line
            && f == font
        {
            last.push_str(s);
            return;
        }
        self.parts
            .push((self.line, font.chars().take(120).collect(), s.into()))
    }
    fn br(&mut self) {
        if self.parts.last().is_some_and(|p| p.0 == self.line) {
            self.line += 1
        }
    }
    fn page(self, map: &Overrides, num: u32) -> Result<Page> {
        if self.limit {
            return Err("Text exceeds the safe import limit. Split this document.".into());
        }
        let mut p = Page {
            number: num,
            spans: vec![],
            text: String::new(),
            warnings: Default::default(),
        };
        let mut previous = None;
        for (line, font, raw) in self.parts {
            let mut source = repair(&raw);
            if source != raw {
                p.warnings
                    .insert("Normalized or repaired text encoding. Check the original.".into());
            }
            let choice = map.get(&font).or_else(|| map.get("*"));
            let mut decoder = choice.map_or_else(|| Font::identify(&font), |v| Font::identify(v));
            if choice.is_none() && decoder.is_none() && legacy_hint(&source) {
                decoder = Some(Font::Preeti);
                p.warnings.insert(format!(
                    "Inferred Preeti for {font}. Verify mixed-language lines."
                ));
            }
            if let Some(f) = decoder {
                source = if choice.is_none() && Font::identify(&font).is_none() {
                    // An unlabelled line may be a news byline, a table, or a mix of
                    // scripts. Limit inference to legacy-looking words. Explicit
                    // font overrides decode the entire run.
                    source
                        .split_inclusive(char::is_whitespace)
                        .map(|piece| {
                            let token = piece.trim_end();
                            let code = legacy_hint(token)
                                || token.contains([']', '[', '{', '}', '|', ';', '\\', '@'])
                                || token.contains("/s")
                                || token.starts_with("cf")
                                || matches!(
                                    token,
                                    "g]kfnL"
                                        | "df"
                                        | "sf]"
                                        | "P]g"
                                        | "tyf"
                                        | "/"
                                        | "ljsf;"
                                        | "g]kfn"
                                );
                            if code && !token.chars().any(devanagari) {
                                convert(piece, f)
                            } else {
                                piece.to_owned()
                            }
                        })
                        .collect()
                } else {
                    convert(&source, f)
                }
            }
            if suspicious(&source) {
                p.warnings
                    .insert("Check unresolved characters against the source.".into());
            }
            if previous != Some(line) {
                if previous.is_some() {
                    p.text.push('\n')
                }
                previous = Some(line);
            }
            p.text.push_str(&source);
            p.spans.push(Span {
                line,
                font,
                decoder,
                raw,
                text: source,
                x: 0.,
                y: 0.,
                size: 0.,
                width: 0.,
            });
        }
        p.text = p.text.trim().to_string();
        Ok(p)
    }
}
fn family(s: &str) -> Option<&str> {
    let face = s.split(',').next()?.trim().trim_matches(['\'', '"']);
    (!face.is_empty()).then_some(face)
}
fn css(s: &str) -> Option<&str> {
    s.split(';').rev().find_map(|d| {
        let (prop, val) = d.split_once(':')?;
        if prop.trim().eq_ignore_ascii_case("font-family") {
            family(val.trim().trim_end_matches("!important"))
        } else {
            None
        }
    })
}
fn html(s: &str) -> Result<Flow> {
    static STYLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([^{}]+)\{([^{}]+)\}").unwrap());
    let doc = Html::parse_document(s);
    let mut rules = HashMap::new();
    for style in doc.select(&Selector::parse("style").unwrap()) {
        for cap in STYLE.captures_iter(&style.inner_html()) {
            if let Some(f) = css(&cap[2]) {
                for k in cap[1].split(',').take(64) {
                    if rules.len() < 2048 {
                        rules.insert(k.trim().to_owned(), f.chars().take(120).collect::<String>());
                    }
                }
            }
        }
    }
    let root = [
        r#"[itemprop="articleBody"]"#,
        ".entry-content",
        ".article-content",
        ".post-content",
        "article",
        "main",
        "body",
    ]
    .into_iter()
    .find_map(|sel| doc.select(&Selector::parse(sel).unwrap()).next())
    .ok_or("No article or body")?;
    let mut out = Flow::default();
    if !matches!(root.value().name(), "body" | "main" | "article")
        && let Some(title) = doc.select(&Selector::parse("h1").unwrap()).next()
    {
        for t in title.text() {
            out.push("Web", t)
        }
        out.br();
    }
    for edge in root.traverse() {
        use scraper::node::Node as HtmlNode;
        let (n, open) = match edge {
            ego_tree::iter::Edge::Open(n) => (n, true),
            ego_tree::iter::Edge::Close(n) => (n, false),
        };
        if let Some(el) = ElementRef::wrap(n) {
            match el.value().name() {
                "p" | "div" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "br" | "tr"
                | "section" | "blockquote" => out.br(),
                "td" | "th" if !open => out.push("Table", "\t"),
                _ => {}
            }
        }
        if !open {
            continue;
        }
        let HtmlNode::Text(t) = n.value() else {
            continue;
        };
        let mut font = None;
        let mut skip = false;
        for (depth, el) in n.ancestors().filter_map(ElementRef::wrap).enumerate() {
            if depth > 128 {
                return Err("HTML nested too deeply".into());
            }
            let tag = el.value().name();
            let style = el.attr("style").unwrap_or("");
            if matches!(
                tag,
                "head"
                    | "style"
                    | "script"
                    | "noscript"
                    | "template"
                    | "svg"
                    | "nav"
                    | "aside"
                    | "footer"
                    | "form"
                    | "button"
                    | "iframe"
            ) || el.attr("hidden").is_some()
                || el.attr("aria-hidden") == Some("true")
                || style.contains("display:none")
                || style.contains("display: none")
            {
                skip = true;
                break;
            }
            if font.is_some() {
                continue;
            }
            font = css(style)
                .or_else(|| el.attr("face").and_then(family))
                .map(String::from)
                .or_else(|| {
                    el.attr("id")
                        .and_then(|v| rules.get(&format!("#{v}")).cloned())
                })
                .or_else(|| {
                    el.value().classes().find_map(|k| {
                        rules
                            .get(&format!(".{k}"))
                            .cloned()
                            .or_else(|| Font::identify(k).map(|_| k.into()))
                    })
                })
                .or_else(|| rules.get(tag).cloned());
        }
        if skip {
            continue;
        }
        let t = t.replace(['\n', '\r', '\t'], " ");
        if t.trim().is_empty() && out.parts.last().is_none_or(|p| p.0 != out.line) {
            continue;
        }
        out.push(font.as_deref().unwrap_or("Web"), &t);
    }
    for (_, _, text) in &mut out.parts {
        static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(" {2,}").unwrap());
        *text = SPACES.replace_all(text, " ").into_owned();
    }
    Ok(out)
}
fn attr<'a>(n: Node<'a, 'a>, key: &str) -> Option<&'a str> {
    n.attributes().find(|a| a.name() == key).map(|a| a.value())
}
fn tag<'a>(n: Node<'a, 'a>) -> &'a str {
    n.tag_name().name()
}
fn face(n: Node<'_, '_>) -> Option<String> {
    n.children()
        .take(16)
        .filter(|c| matches!(tag(*c), "rPr" | "text-properties" | "defRPr"))
        .flat_map(|p| p.children().chain(std::iter::once(p)))
        .find_map(|v| {
            ["ascii", "hAnsi", "typeface", "font-name", "font-family"]
                .into_iter()
                .find_map(|k| attr(v, k))
                .map(String::from)
        })
}
type Styles = HashMap<String, String>;
fn styles(doc: &Document, fonts: &mut Styles) {
    for st in doc.descendants().filter(|n| tag(*n) == "style") {
        if let Some(k) = attr(st, "styleId").or_else(|| attr(st, "name"))
            && let Some(f) = face(st)
        {
            fonts.insert(k.into(), f);
        }
    }
}
fn xmlfont(n: Node, fonts: &Styles) -> String {
    for a in n.ancestors().take(80) {
        if !matches!(tag(a), "r" | "p" | "span" | "h" | "a") {
            continue;
        }
        if let Some(f) = face(a) {
            return f;
        }
        if let Some(k) = attr(a, "style-name").or_else(|| {
            a.children()
                .take(16)
                .find(|v| matches!(tag(*v), "pPr" | "rPr"))
                .and_then(|v| v.children().find_map(|s| attr(s, "val")))
        }) && let Some(f) = fonts.get(k)
        {
            return f.clone();
        }
    }
    "Document".into()
}
struct Package<'a> {
    zip: zip::ZipArchive<Cursor<&'a [u8]>>,
    remaining: usize,
}
impl Package<'_> {
    fn part(&mut self, name: &str) -> Result<String> {
        let item = self.zip.by_name(name).map_err(|e| e.to_string())?;
        let max = self.remaining.min(16 * MB);
        if item.size() > max as u64 {
            return Err("Office XML part too large".into());
        }
        let mut s = String::new();
        item.take(max as u64 + 1)
            .read_to_string(&mut s)
            .map_err(|e| e.to_string())?;
        if s.len() > max {
            return Err("Invalid Office part size".into());
        }
        self.remaining -= s.len();
        Ok(s)
    }
}
fn xml(s: &str) -> Result<Document<'_>> {
    Document::parse_with_options(
        s,
        roxmltree::ParsingOptions {
            nodes_limit: 500_000,
            ..Default::default()
        },
    )
    .map_err(|e| e.to_string())
}
fn office(data: &[u8], map: &Overrides) -> Result<Vec<Page>> {
    let zip = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| e.to_string())?;
    if zip.len() > 10000 {
        return Err("Too many ZIP entries".into());
    }
    let mut pkg = Package {
        zip,
        remaining: 48 * MB,
    };
    let mut names: Vec<_> = pkg.zip.file_names().map(String::from).collect();
    let mut fonts = Styles::new();
    let mut strings = vec![];
    let mut cells = vec![];
    for name in [
        "word/styles.xml",
        "styles.xml",
        "xl/styles.xml",
        "xl/sharedStrings.xml",
    ] {
        if !names.iter().any(|s| s == name) {
            continue;
        }
        let s = pkg.part(name)?;
        let doc = xml(&s)?;
        styles(&doc, &mut fonts);
        if name == "xl/styles.xml" {
            let list: Vec<_> = doc
                .descendants()
                .filter(|n| tag(*n) == "font")
                .map(|f| {
                    f.children()
                        .find_map(|n| {
                            if tag(n) == "name" {
                                attr(n, "val")
                            } else {
                                None
                            }
                        })
                        .unwrap_or("Cell")
                })
                .collect();
            for xf in doc
                .descendants()
                .filter(|n| tag(*n) == "cellXfs")
                .flat_map(|n| n.children().filter(|n| tag(*n) == "xf"))
            {
                cells.push(
                    attr(xf, "fontId")
                        .and_then(|i| i.parse::<usize>().ok())
                        .and_then(|i| list.get(i))
                        .copied()
                        .unwrap_or("Cell")
                        .to_string(),
                );
            }
        }
        if name == "xl/sharedStrings.xml" {
            for item in doc.descendants().filter(|n| tag(*n) == "si") {
                strings.push(
                    item.descendants()
                        .filter(|n| tag(*n) == "t")
                        .filter_map(|n| n.text())
                        .collect::<String>(),
                )
            }
        }
    }
    names.retain(|s| {
        matches!(
            s.as_str(),
            "word/document.xml" | "word/footnotes.xml" | "word/endnotes.xml" | "content.xml"
        ) || (s.ends_with(".xml")
            && [
                "ppt/slides/slide",
                "xl/worksheets/sheet",
                "word/header",
                "word/footer",
            ]
            .iter()
            .any(|p| s.starts_with(p)))
    });
    names.sort_by_key(|s| (s != "word/document.xml", s.len(), s.clone()));
    if names.is_empty() || names.len() > 2048 {
        return Err("No supported Office document or too many pages".into());
    }
    let mut pages = vec![];
    let mut budget = 12 * MB;
    for name in names {
        let s = pkg.part(&name)?;
        let doc = xml(&s)?;
        styles(&doc, &mut fonts);
        let odf = name == "content.xml";
        let sheet = name.starts_with("xl/");
        let mut flow = Flow::default();
        let mut next = Some((doc.root(), true));
        while let Some((node, open)) = next {
            next = if open {
                Some(node.first_child().map_or((node, false), |n| (n, true)))
            } else {
                node.next_sibling()
                    .map(|n| (n, true))
                    .or_else(|| node.parent().map(|n| (n, false)))
            };
            let edge = (node, open);
            let n = match edge {
                (n, true) => n,
                (n, false) => {
                    match tag(n) {
                        "p" | "h" | "row" | "tr" | "table-row" => flow.br(),
                        "table-cell" => {
                            if let Some((l, _, _)) = flow.parts.last() {
                                flow.line = *l;
                            }
                            flow.push("Table", "\t")
                        }
                        _ => {}
                    }
                    continue;
                }
            };
            if odf && n.is_text() && n.ancestors().take(80).any(|a| matches!(tag(a), "p" | "h")) {
                flow.push(&xmlfont(n, &fonts), n.text().unwrap_or(""));
                continue;
            }
            match tag(n) {
                "t" if !sheet && !odf && !n.ancestors().take(80).any(|a| tag(a) == "del") => {
                    flow.push(&xmlfont(n, &fonts), n.text().unwrap_or(""))
                }
                "tab" => flow.push("Table", "\t"),
                "s" if odf => flow.push("Document", " "),
                "br" | "line-break" | "cr" => flow.br(),
                "c" if sheet => {
                    let font = attr(n, "s")
                        .and_then(|v| v.parse::<usize>().ok())
                        .and_then(|i| cells.get(i))
                        .map(String::as_str)
                        .unwrap_or("Cell");
                    let v = n
                        .descendants()
                        .find(|c| matches!(tag(*c), "v" | "t"))
                        .and_then(|v| v.text())
                        .unwrap_or("");
                    match attr(n, "t") {
                        Some("s") => {
                            if let Some(t) = v.parse::<usize>().ok().and_then(|i| strings.get(i)) {
                                flow.push(font, t)
                            }
                        }
                        Some("inlineStr" | "str") => flow.push(font, v),
                        _ => flow.push("Number", v),
                    }
                    flow.push("Table", "\t");
                }
                _ => {}
            }
        }
        budget = budget
            .checked_sub(flow.bytes)
            .ok_or("Too much text in workbook")?;
        let mut p = flow.page(map, pages.len() as u32 + 1)?;
        if p.text.is_empty() {
            p.warnings.insert(format!(
                "No readable text in {name}. Export scans as images for OCR."
            ));
        }
        pages.push(p);
    }
    Ok(pages)
}
// Word 97–2003 stores the main story in a sequence of 8- or 16-bit
// pieces. Limit reads to ccpText and never run embedded objects or fields.
fn word97(data: &[u8]) -> Result<String> {
    let mut file = cfb::CompoundFile::open(Cursor::new(data)).map_err(|e| e.to_string())?;
    let mut stream = |key: &str| -> Result<Vec<u8>> {
        let f = file.open_stream(key).map_err(|e| e.to_string())?;
        let mut b = Vec::new();
        f.take(32 * MB as u64)
            .read_to_end(&mut b)
            .map_err(|e| e.to_string())?;
        Ok(b)
    };
    fn u32le(b: &[u8], pos: usize) -> Result<usize> {
        Ok(u32::from_le_bytes(
            b.get(pos..pos + 4)
                .ok_or("Truncated DOC")?
                .try_into()
                .unwrap(),
        ) as usize)
    }
    let word = stream("WordDocument")?;
    if word.len() < 426 || word[..2] != [0xec, 0xa5] || word[11] & 1 != 0 {
        return Err("Unsupported or encrypted DOC. Save as DOCX.".into());
    }
    let table = stream(if word[11] & 2 != 0 {
        "1Table"
    } else {
        "0Table"
    })?;
    let mut clx = table
        .get(u32le(&word, 418)?..)
        .and_then(|s| s.get(..u32le(&word, 422).ok()?))
        .ok_or("Missing Word piece table")?;
    while clx.first() == Some(&1) && clx.len() >= 3 {
        clx = clx
            .get(3 + u16::from_le_bytes([clx[1], clx[2]]) as usize..)
            .ok_or("Invalid DOC property")?
    }
    if clx.first() != Some(&2) {
        return Err("Unsupported DOC layout".into());
    }
    let pc = clx
        .get(5..)
        .and_then(|b| b.get(..u32le(clx, 1).ok()?))
        .ok_or("Bad DOC table")?;
    let count = pc.len().saturating_sub(4) / 12;
    let max = u32le(&word, 76)?.min(8 * MB);
    let mut text = String::new();
    for i in 0..count {
        let a = u32le(pc, i * 4)?;
        if a >= max {
            break;
        }
        let len = u32le(pc, i * 4 + 4)?
            .min(max)
            .checked_sub(a)
            .ok_or("Invalid DOC piece order")?;
        let off = u32le(pc, (count + 1) * 4 + i * 8 + 2)?;
        let (start, size, enc) = if off & 0x40000000 != 0 {
            ((off & 0x3fffffff) / 2, len, WINDOWS_1252)
        } else {
            (off, len * 2, UTF_16LE)
        };
        let bytes = word
            .get(start..)
            .and_then(|s| s.get(..size))
            .ok_or("DOC text out of range")?;
        if text.len() + size > 16 * MB {
            return Err("Oversized DOC".into());
        }
        text.push_str(&enc.decode_without_bom_handling(bytes).0)
    }
    let mut field = false;
    Ok(text
        .chars()
        .filter_map(|c| match c {
            '\x13' => {
                field = true;
                None
            }
            '\x14' | '\x15' => {
                field = false;
                None
            }
            _ if field => None,
            '\x07' | '\t' => Some('\t'),
            '\r' | '\x0b' | '\x0c' => Some('\n'),
            _ if c.is_control() => None,
            _ => Some(c),
        })
        .collect())
}
fn rtf(data: &[u8]) -> Result<Flow> {
    let mut flow = Flow::default();
    let mut stack = Vec::new();
    let mut state = (false, 0usize, 1usize, false);
    let mut fonts = HashMap::new();
    let mut fontname = String::new();
    let mut i = 0;
    let mut fallback = 0;
    while i < data.len() {
        let b = data[i];
        i += 1;
        let c = match b {
            b'{' => {
                if stack.len() > 128 {
                    return Err("RTF nested too deeply".into());
                }
                stack.push(state);
                continue;
            }
            b'}' => {
                state = stack.pop().ok_or("Unbalanced RTF")?;
                continue;
            }
            b'\r' | b'\n' => continue,
            b'\\' => {
                let start = i;
                while data.get(i).is_some_and(u8::is_ascii_alphabetic) {
                    i += 1
                }
                if i == start {
                    let token = *data.get(i).ok_or("RTF escape")?;
                    i += 1;
                    match token {
                        b'*' => {
                            state.0 = true;
                            continue;
                        }
                        b'\'' => {
                            let byte = u8::from_str_radix(
                                &String::from_utf8_lossy(data.get(i..i + 2).ok_or("RTF hex")?),
                                16,
                            )
                            .map_err(|_| "Invalid RTF hex")?;
                            i += 2;
                            WINDOWS_1252.decode(&[byte]).0.chars().next().unwrap_or('�')
                        }
                        b'~' => ' ',
                        _ => token as char,
                    }
                } else {
                    let key = &data[start..i];
                    let start = i;
                    if data.get(i) == Some(&b'-') {
                        i += 1
                    }
                    while data.get(i).is_some_and(u8::is_ascii_digit) {
                        i += 1
                    }
                    let val = String::from_utf8_lossy(&data[start..i])
                        .parse::<i32>()
                        .unwrap_or_default();
                    if data.get(i) == Some(&b' ') {
                        i += 1
                    }
                    match key {
                        b"fonttbl" => state.3 = true,
                        b"stylesheet" | b"colortbl" | b"info" | b"pict" | b"object"
                        | b"fldinst" | b"header" | b"footer" | b"datastore" => state.0 = true,
                        b"uc" => state.2 = val.clamp(0, 16) as usize,
                        b"f" => {
                            state.1 = val as usize;
                            fontname.clear()
                        }
                        b"par" | b"line" | b"row" if !state.0 => flow.br(),
                        b"tab" | b"cell" if !state.0 => flow.push("Table", "\t"),
                        b"bin" => i = i.saturating_add(val.max(0) as usize),
                        b"u" if !state.0 => {
                            flow.push(
                                "Unicode",
                                &char::from_u32(val as u16 as u32).unwrap_or('�').to_string(),
                            );
                            fallback = state.2
                        }
                        _ => {}
                    }
                    continue;
                }
            }
            _ => WINDOWS_1252.decode(&[b]).0.chars().next().unwrap_or('�'),
        };
        if state.0 {
            continue;
        }
        if fallback > 0 {
            fallback -= 1;
            continue;
        }
        if state.3 {
            if c == ';' {
                fonts.insert(state.1, fontname.trim().to_string());
                fontname.clear()
            } else if fontname.len() < 100 {
                fontname.push(c)
            }
        } else {
            flow.push(
                fonts
                    .get(&state.1)
                    .map(String::as_str)
                    .unwrap_or("Document"),
                &c.to_string(),
            )
        }
    }
    Ok(flow)
}
pub fn read(data: &[u8], name: &str, map: &Overrides) -> Result<Report> {
    if data.len() > 64 * MB {
        return Err("Input exceeds 64 MiB".into());
    }
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if data.starts_with(b"%PDF-") || ext == "pdf" {
        return crate::extract_with(data, map);
    }
    if map
        .values()
        .any(|v| v != "keep" && Font::identify(v).is_none())
    {
        return Err("Unknown font override".into());
    }
    let pages = if data.starts_with(b"PK\x03\x04") {
        office(data, map)?
    } else {
        if data.len() > 16 * MB {
            return Err("Text file exceeds 16 MiB".into());
        }
        let doc = data.starts_with(b"\xd0\xcf\x11\xe0");
        let flow = if data.starts_with(b"{\\rtf") {
            rtf(data)?
        } else if matches!(ext.as_str(), "html" | "htm" | "xhtml")
            || data.starts_with(b"<html")
            || data.starts_with(b"<!DOCTYPE html")
        {
            html(&decode(data))?
        } else if doc
            || matches!(
                ext.as_str(),
                "txt" | "csv" | "tsv" | "md" | "srt" | "vtt" | "log"
            )
        {
            let s = if doc { word97(data)? } else { decode(data) };
            if s.contains('\0') {
                return Err("Unsupported binary file".into());
            }
            let mut flow = Flow::default();
            for line in s.lines() {
                let separator = if ext == "csv" { ',' } else { '\t' };
                for (i, cell) in line.split(separator).enumerate() {
                    if i > 0 {
                        flow.push("Tab", if ext == "csv" { "," } else { "\t" })
                    }
                    flow.push("Text", cell)
                }
                flow.line += 1
            }
            flow
        } else {
            return Err("Expected a PDF, Office file, HTML or named text file.".into());
        };
        let mut p = flow.page(map, 1)?;
        if doc {
            p.warnings
                .insert("Word 97 main text only. Check font selections and fields.".into());
        }
        if p.text.trim().is_empty() {
            return Err(
                "No readable text. For image-only content, import a screenshot for OCR.".into(),
            );
        }
        vec![p]
    };
    Ok(Report {
        pages,
        sha256: format!("{:x}", Sha256::digest(data)),
    })
}
