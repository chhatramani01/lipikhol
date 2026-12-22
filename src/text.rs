//! A visual-order decoder. Limit reordering to a single syllable. In
//! particular, a pre-base i is owned by the entire following conjunct.
use serde::Serialize;
use std::{collections::HashMap, sync::LazyLock};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum Font {
    Preeti,
    Kantipur,
    Himali,
    Sagarmatha,
    Kanchan,
    PCS,
    Siddhi,
    Himali1993,
    Himalaya,
    Everest,
    Ganess,
    Rukmini,
    Kamana,
    Sapana,
    Himchuli,
    Ritu,
    Aalekh,
    AnandaSansar,
}

impl Font {
    pub fn identify(name: &str) -> Option<Self> {
        let s: String = name
            .rsplit('+')
            .next()?
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if s.starts_with("himalaya") {
            return Some(Self::Himalaya);
        }
        if s.starts_with("everest") || s.starts_with("mteverest") {
            return Some(Self::Everest);
        }
        if s.starts_with("ganess") {
            return Some(Self::Ganess);
        }
        if s.starts_with("rukmini") {
            return Some(Self::Rukmini);
        }
        if s.starts_with("kamana") {
            return Some(Self::Kamana);
        }
        if s.starts_with("sapana") {
            return Some(Self::Sapana);
        }
        if s.starts_with("himchuli") {
            return Some(Self::Himchuli);
        }
        if s.starts_with("ritu") {
            return Some(Self::Ritu);
        }
        if s.starts_with("aalekh") {
            return Some(Self::Aalekh);
        }
        if s.starts_with("anandasansar") {
            return Some(Self::AnandaSansar);
        }
        Some(
            if ["preeti", "priti", "himalli", "himalb"]
                .iter()
                .any(|p| s.starts_with(p))
            {
                Self::Preeti
            } else if s.starts_with("siddhi") {
                Self::Siddhi
            } else if s.starts_with("kantipur") {
                Self::Kantipur
            } else if s.starts_with("kanchan") {
                Self::Kanchan
            } else if s.starts_with("sagarmatha") {
                Self::Sagarmatha
            } else if s.starts_with("pcs") {
                Self::PCS
            } else if s == "himali1993" {
                Self::Himali1993
            } else if s.starts_with("fontasyhimali")
                || s.starts_with("himali")
                || s.starts_with("arap11")
            {
                Self::Himali
            } else {
                return None;
            },
        )
    }
}
struct Map {
    ascii: [Option<&'static str>; 128],
    other: HashMap<char, &'static str>,
}
static MAPS: LazyLock<Vec<Map>> = LazyLock::new(|| {
    use Font::*;
    [
        Preeti,
        Kantipur,
        Himali,
        Sagarmatha,
        Kanchan,
        PCS,
        Siddhi,
        Himali1993,
        Himalaya,
        Everest,
        Ganess,
        Rukmini,
        Kamana,
        Sapana,
        Himchuli,
        Ritu,
        Aalekh,
        AnandaSansar,
    ]
    .into_iter()
    .map(|font| {
        let mut other = crate::layouts::layout(font);
        let ascii = std::array::from_fn(|i| other.remove(&(i as u8 as char)));
        Map { ascii, other }
    })
    .collect()
});
pub fn devanagari(c: char) -> bool {
    matches!(c, '\u{0900}'..='\u{097f}')
}
fn consonant(c: char) -> bool {
    matches!(c,'क'..='ह'|'क़'..='य़')
}
fn dependent(c: char) -> bool {
    matches!(c, 'ा'..='ौ' | 'ं' | 'ँ' | 'ः')
}
pub fn suspicious(s: &str) -> bool {
    s.contains(['�', '\0'])
        || s.chars().any(|c| matches!(c, '\u{e000}'..='\u{f8ff}'))
        || s.split_whitespace()
            .any(|w| w.starts_with(['ि', 'ी', 'ा', '्', 'ु', 'े', 'ै', 'ू', 'ो', 'ौ']) || w.contains("््"))
}
pub(crate) fn unshift(c: char) -> char {
    if ('\u{f020}'..='\u{f0ff}').contains(&c) {
        let b = c as u8;
        if b.is_ascii() {
            b as char
        } else {
            encoding_rs::WINDOWS_1252
                .decode(&[b])
                .0
                .chars()
                .next()
                .unwrap_or(c)
        }
    } else {
        c
    }
}
/// Require positive evidence for unnamed PDF fonts. A numeric or Latin-only
/// string is insufficient even when every character has a legacy assignment.
pub fn legacy_hint(s: &str) -> bool {
    [
        "g]kfn", ";/sf/", "sfg\"g", "dGqfno", "lgodfjnL", ";+lxtf", "k|b]z", "Gofon", ";DalGw",
        "sfof{no", "/fikhq", "k|df0f", "Joj:yf",
    ]
    .iter()
    .any(|p| s.contains(p))
}

fn reshape(input: &[char], out: &mut String) {
    let mut i = 0;
    while i < input.len() {
        let short = input[i] == 'ि';
        if short {
            i += 1;
        }
        if i == input.len() || !consonant(input[i]) {
            if short {
                out.push('ि');
            }
            if i < input.len() {
                out.push(if input[i] == '{' { 'र' } else { input[i] });
                i += 1;
            }
            continue;
        }
        let start = i;
        i += 1;
        while i + 1 < input.len() && input[i] == '्' && consonant(input[i + 1]) {
            i += 2;
        }
        let end = i;
        let mut reph = false;
        while i < input.len() && (dependent(input[i]) && input[i] != 'ि' || input[i] == '{') {
            reph |= input[i] == '{';
            i += 1;
        }
        if reph {
            out.push_str("र्");
        }
        out.extend(&input[start..end]);
        if short {
            out.push('ि');
        }
        for nose in [false, true] {
            let mut prev = ' ';
            for &c in &input[end..i] {
                if !(c == 'ं' && prev == 'ँ')
                    && c != '{'
                    && matches!(c, 'ं' | 'ँ' | 'ः') == nose
                    && c != prev
                {
                    out.push(c);
                    prev = c;
                }
            }
        }
    }
}
fn compose(v: &mut Vec<char>, c: char) {
    // Redundant aa strokes make a full letter out of a half consonant.
    let Some(&prev) = v.last() else {
        v.push(c);
        return;
    };
    // The detached right stroke m often follows an intervening vowel or
    // halant (e.g. cfk"m). Bind to the nearest eligible base, bounded so
    // malformed lines cannot trigger quadratic backtracking.
    if c == 'm' {
        for at in (v.len().saturating_sub(6)..v.len()).rev() {
            let repl = match v[at] {
                'प' => 'फ',
                'भ' => 'झ',
                'उ' => 'ऊ',
                'र' | 'त' if at >= 2 && v[at - 2..at] == ['त', '्'] => {
                    v[at - 2] = 'क';
                    return;
                }
                x if dependent(x) || x == '्' || x == '{' || x == 'र' => continue,
                _ => break,
            };
            v[at] = repl;
            return;
        }
    }
    let combined = match (prev, c) {
        ('्', 'ा') => {
            v.pop();
            return;
        }
        ('्', '्') => return,
        ('इ', '{') => 'ई',
        ('अ', 'ा') => 'आ',
        ('आ', 'े') => 'ओ',
        ('आ', 'ै') => 'औ',
        ('ए', 'े') => 'ऐ',
        ('ा', 'े') | ('े', 'ा') => 'ो',
        ('ा', 'ै') | ('ै', 'ा') => 'ौ',
        ('ट', 'ृ') => {
            v.extend(['्', 'ट']);
            return;
        }
        _ => {
            v.push(c);
            return;
        }
    };
    *v.last_mut().unwrap() = combined;
}
/// Convert an explicitly labelled legacy run. Whitespace and Unicode syllables
/// are retained. Keep unrelated English in a different span when possible.
pub fn convert(text: &str, font: Font) -> String {
    let map = &MAPS[font as usize];
    let mut out = String::with_capacity(text.len() * 3);
    let mut buf = Vec::with_capacity(64);
    for part in text.split_inclusive(char::is_whitespace) {
        let token = part.trim_end();
        if ["https://", "http://", "www."]
            .iter()
            .any(|p| token.starts_with(p))
            || (token.contains('@')
                && token.contains('.')
                && token
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic())
                && token
                    .rsplit('.')
                    .next()
                    .is_some_and(|s| s.len() >= 2 && s.chars().all(|c| c.is_ascii_alphabetic())))
        {
            out.push_str(part);
            continue;
        }
        buf.clear();
        for raw in token.chars() {
            if devanagari(raw) {
                reshape(&buf, &mut out);
                buf.clear();
                out.push(raw);
                continue;
            }
            let c = unshift(raw);
            if font == Font::Himali1993 && matches!(c, '{' | '}' | 'm') {
                reshape(&buf, &mut out);
                buf.clear();
                out.push(c);
                continue;
            }
            let glyph = if c.is_ascii() {
                map.ascii[c as usize]
            } else {
                map.other.get(&c).copied()
            };
            if let Some(g) = glyph {
                for x in g.chars() {
                    compose(&mut buf, x)
                }
            } else {
                compose(&mut buf, c)
            }
        }
        if buf.first() == Some(&'ः') {
            buf[0] = ':';
        }
        reshape(&buf, &mut out);
        out.push_str(&part[token.len()..]);
    }
    if unicode_normalization::is_nfc_quick(out.chars()) == unicode_normalization::IsNormalized::Yes
    {
        out
    } else {
        out.nfc().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words() {
        for (s, want) in [
            ("g]kfn ;/sf/", "नेपाल सरकार"),
            (
                "d'n'sL b]jfgL -;+lxtf_ P]g, @)&$",
                "मुलुकी देवानी (संहिता) ऐन, २०७४",
            ),
            ("lgdf{0f", "निर्माण"),
            ("k|df0fLs/0f ldlt", "प्रमाणीकरण मिति"),
            ("sfof{no", "कार्यालय"),
            ("JolQm", "व्यक्ति"),
            ("k|:tfjgf", "प्रस्तावना"),
            ("lzi6frf/", "शिष्टाचार"),
            ("cfly{s", "आर्थिक"),
            ("kmfObf", "फाइदा"),
            ("g]kfn\n\t;/sf/", "नेपाल\n\tसरकार"),
            ("ljBfno", "विद्यालय"),
            ("g]kfnsf] ;+ljwfg", "नेपालको संविधान"),
        ] {
            assert_eq!(convert(s, Font::Preeti), want, "{s}");
        }
    }
    #[test]
    fn detached() {
        for (s, t) in [
            (r"cfk\mgf]", "आफ्नो"),
            (r#"cfk"mn]"#, "आफूले"),
            ("tkm{", "तर्फ"),
            ("km}F+", "फैँ"),
            ("k}m;nf", "फैसला"),
        ] {
            assert_eq!(convert(s, Font::Preeti), t);
        }
    }
    #[test]
    fn old_himali() {
        assert_eq!(
            convert("ô³ö¢u vQa¢Q 2074", Font::Himali1993),
            "नेपाल सरकार २०७४"
        );
    }
    #[test]
    fn layouts() {
        for font in [
            Font::Preeti,
            Font::Himali,
            Font::Kantipur,
            Font::Sagarmatha,
            Font::Kanchan,
            Font::PCS,
        ] {
            assert_eq!(convert("g]kfn", font), "नेपाल");
            assert_eq!(convert("नेपाल सरकार", font), "नेपाल सरकार");
            assert_eq!(
                convert(
                    if matches!(font, Font::Himali | Font::PCS) {
                        "2074"
                    } else {
                        "@)&$"
                    },
                    font
                ),
                "२०७४"
            );
        }
        assert_eq!(convert("A", Font::Kanchan), "द्व");
        assert_eq!(convert("A", Font::Preeti), "ब्");
        assert_eq!(convert("Å", Font::Sagarmatha), "फ");
        assert_eq!(convert("‹", Font::Kantipur), "ङ्ग");
        assert_eq!(
            convert("\u{f067}\u{f05d}\u{f06b}\u{f066}\u{f06e}", Font::Preeti),
            "नेपाल"
        );
    }
}
