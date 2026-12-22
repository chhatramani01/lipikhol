//! Review aids. These operations are explicit: extraction never rewrites dates,
//! guesses a romanization, or round-trips a Unicode document through a font.
use crate::{Font, convert, repair};
use nepdate::NepaliDate;
use std::{collections::HashMap, sync::LazyLock};
static KEYS: LazyLock<HashMap<&str, String>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (k, v) in crate::layouts::layout(Font::Preeti) {
        if k.is_ascii() {
            m.insert(v, k.to_string());
        }
    }
    for (g, k) in [
        ("फ", "km"),
        ("झ", "em"),
        ("ऊ", "pm"),
        ("आ", "cf"),
        ("ऐ", "P]"),
        ("ई", "O{"),
        ("ओ", "cf]"),
        ("औ", "cf}"),
        ("ो", "f]"),
        ("ौ", "f}"),
        ("क्त", "Qm"),
        ("क्ष", "If"),
        ("द्व", "å"),
        ("ङ", "ª"),
        ("ड", "8"),
        ("रु", "?"),
        ("्", "\\"),
        ("ँ", "F"),
        ("द्र", "›"),
        ("्र", "|"),
        ("ॐ", "ç"),
        ("ष", "if"),
        ("ण", "0f"),
        ("ङ्ग", "‹"),
    ] {
        m.insert(g, k.into());
    }
    m
});
pub fn preeti(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while !rest.is_empty() {
        let first = rest.chars().next().unwrap();
        if !matches!(first, 'क'..='ह') {
            let (c, tail) = rest.split_at(first.len_utf8());
            out.push_str(KEYS.get(c).map(String::as_str).unwrap_or(c));
            rest = tail;
            continue;
        }
        let mut end = 3;
        while rest[end..].starts_with('्')
            && matches!(rest[end + 3..].chars().next(), Some('क'..='ह'))
        {
            end += 6
        }
        let reph = end > 3 && first == 'र';
        let mut letters = &rest[if reph { 6 } else { 0 }..end];
        rest = &rest[end..];
        if let Some(s) = rest.strip_prefix('ि') {
            out.push('l');
            rest = s
        }
        while !letters.is_empty() {
            let mut length = letters.len().min(9);
            while length > 3 && !KEYS.contains_key(&letters[..length]) {
                length -= 3
            }
            let (g, t) = letters.split_at(length);
            out.push_str(KEYS.get(g).map(String::as_str).unwrap_or(g));
            letters = t;
        }
        if reph {
            out.push('{')
        }
    }
    out
}
fn roman_word(word: &str) -> String {
    let low = word.to_ascii_lowercase();
    let special = match low.as_str() {
        "nepal" | "nepaal" => "नेपाल",
        "swiikrti" | "swikriti" => "स्वीकृति",
        "dartaa" | "darta" => "दर्ता",
        "shartaharuu" => "शर्तहरू",
        "sarkarko" => "सरकारको",
        "suchanaa" => "सूचना",
        "nepali" => "नेपाली",
        "nepalko" => "नेपालको",
        "sarkar" | "sarakaar" | "sarkaar" => "सरकार",
        "kanoon" | "kanun" => "कानून",
        "sambidhan" | "sambidhaan" | "samvidhan" => "संविधान",
        "nyaya" | "nyay" => "न्याय",
        "nyayapalika" => "न्यायपालिका",
        "ain" => "ऐन",
        "adalat" => "अदालत",
        "samjhauta" | "samjhaotaa" => "सम्झौता",
        "rajpatra" | "rajapatra" => "राजपत्र",
        "sambandha" => "सम्बन्ध",
        "nyaayaalaya" | "nyayalaya" => "न्यायालय",
        "prashaasan" | "prashasan" => "प्रशासन",
        "gyaan" | "gyan" => "ज्ञान",
        "ullanghan" => "उल्लङ्घन",
        "sammaan" => "सम्मान",
        "jilla" => "जिल्ला",
        "sarboccha" | "sarvochcha" => "सर्वोच्च",
        "sarkari" => "सरकारी",
        "sanghiya" => "सङ्घीय",
        "nagarpalika" => "नगरपालिका",
        "muluki" => "मुलुकी",
        "dewani" | "devani" => "देवानी",
        "faujdari" => "फौजदारी",
        "nirman" => "निर्माण",
        "mantri" => "मन्त्री",
        "bikas" | "vikas" => "विकास",
        "kendriya" => "केन्द्रीय",
        "kaaryaalaya" | "karyalaya" => "कार्यालय",
        "suchana" => "सूचना",
        "pradesh" => "प्रदेश",
        "sanstha" => "संस्था",
        "mantralaya" => "मन्त्रालय",
        "dafa" => "दफा",
        "kathmandu" => "काठमाडौं",
        "sangh" => "संघ",
        "sambandhi" => "सम्बन्धी",
        "samhita" => "संहिता",
        "shree" | "sri" => "श्री",
        "rastra" => "राष्ट्र",
        "namaste" => "नमस्ते",
        "chha" | "cha" => "छ",
        "ho" => "हो",
        "ra" => "र",
        "ma" => "म",
        "ko" => "को",
        "lagi" => "लागि",
        "aaja" => "आज",
        "samachar" => "समाचार",
        "chhatramani" => "छत्रमणि",
        "yadav" => "यादव",
        _ => "",
    };
    if !special.is_empty() {
        return special.into();
    }
    let mut s = low.as_str();
    let mut out = String::new();
    let mut cons = false;
    while !s.is_empty() {
        if let Some((k, full, mark)) = [
            ("aa", "आ", "ा"),
            ("ai", "ऐ", "ै"),
            ("au", "औ", "ौ"),
            ("ee", "ई", "ी"),
            ("ii", "ई", "ी"),
            ("oo", "ऊ", "ू"),
            ("uu", "ऊ", "ू"),
            ("a", "अ", ""),
            ("e", "ए", "े"),
            ("i", "इ", "ि"),
            ("o", "ओ", "ो"),
            ("u", "उ", "ु"),
        ]
        .into_iter()
        .find(|(k, _, _)| s.starts_with(k))
        {
            out.push_str(if cons { mark } else { full });
            s = &s[k.len()..];
            cons = false;
        } else if let Some((k, g)) = [
            ("chh", "छ"),
            ("ksh", "क्ष"),
            ("gya", "ज्ञ"),
            ("kh", "ख"),
            ("gh", "घ"),
            ("ng", "ङ"),
            ("ch", "च"),
            ("jh", "झ"),
            ("th", "थ"),
            ("dh", "ध"),
            ("ph", "फ"),
            ("bh", "भ"),
            ("sh", "श"),
            ("tt", "ट"),
            ("dd", "ड"),
            ("k", "क"),
            ("g", "ग"),
            ("c", "क"),
            ("j", "ज"),
            ("t", "त"),
            ("d", "द"),
            ("n", "न"),
            ("p", "प"),
            ("f", "फ"),
            ("b", "ब"),
            ("m", "म"),
            ("y", "य"),
            ("r", "र"),
            ("l", "ल"),
            ("v", "व"),
            ("w", "व"),
            ("s", "स"),
            ("h", "ह"),
        ]
        .into_iter()
        .find(|(k, _)| s.starts_with(k))
        {
            if cons {
                out.push('्')
            }
            out.push_str(g);
            s = &s[k.len()..];
            cons = true;
        } else {
            out.push(s.as_bytes()[0] as char);
            s = &s[1..];
            cons = false
        }
    }
    out
}
pub fn roman(s: &str) -> String {
    let mut result = String::new();
    let mut parts = s.split(char::from(96));
    if let Some(first) = parts.next() {
        result.push_str(&roman_run(first))
    }
    while let Some(literal) = parts.next() {
        if let Some(more) = parts.next() {
            result.push_str(literal);
            result.push_str(&roman_run(more))
        } else {
            result.push(char::from(96));
            result.push_str(literal)
        }
    }
    result
}
fn roman_run(s: &str) -> String {
    let mut word = String::new();
    let mut result = String::new();
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            word.push(c);
            continue;
        }
        result.push_str(&roman_word(&word));
        word.clear();
        result.push(if c.is_ascii_digit() {
            char::from_u32('०' as u32 + c as u32 - 48).unwrap()
        } else {
            c
        });
    }
    result.push_str(&roman_word(&word));
    result
}
pub fn transform(text: &str, mode: &str) -> Result<String, String> {
    Ok(match mode {
        "Roman" => roman(text),
        "PreetiOut" => preeti(text),
        "Repair" => repair(text),
        "BS" | "AD" => {
            let s: String = text
                .trim()
                .chars()
                .map(|c| {
                    if matches!(c, '०'..='९') {
                        (b'0' + (c as u32 - '०' as u32) as u8) as char
                    } else {
                        c
                    }
                })
                .collect();
            let mut parts = s.split(['-', '/', '.']);
            let err = "Use YYYY-MM-DD within the supported calendar range.";
            let (y, m, d) = (
                parts.next().and_then(|v| v.parse().ok()).ok_or(err)?,
                parts.next().and_then(|v| v.parse().ok()).ok_or(err)?,
                parts.next().and_then(|v| v.parse().ok()).ok_or(err)?,
            );
            if parts.next().is_some() {
                return Err(err.into());
            }
            if mode == "BS" {
                let dt = NepaliDate::new(y, m, d).map_err(|_| err)?.to_gregorian();
                format!("{:04}-{:02}-{:02}", dt.year(), dt.month(), dt.day())
            } else {
                let dt = NepaliDate::from_gregorian(y.into(), m, d).map_err(|_| err)?;
                format!("{:04}-{:02}-{:02}", dt.year(), dt.month_number(), dt.day())
            }
        }
        _ => convert(text, Font::identify(mode).ok_or("Unknown font")?),
    })
}
