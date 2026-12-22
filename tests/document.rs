use lipikhol::{Font, convert, extract, extract_with};
use std::collections::BTreeMap;
const PDF: &[u8] = include_bytes!("../web/example.pdf");

#[test]
fn archive_provenance() {
    let doc = extract(PDF).unwrap();
    assert_eq!(doc.pages.len(), 2);
    assert!(doc.pages[0].text.contains("मुलुकी देवानी (संहिता) ऐन, २०७४"));
    assert!(doc.pages[0].text.contains("079-WO-1024"));
    assert_eq!(doc.sha256.len(), 64);
    let span = doc.pages[0]
        .spans
        .iter()
        .find(|s| s.raw.starts_with("g]kfn"))
        .unwrap();
    assert_eq!(span.text, "नेपाल सरकार");
    assert_eq!(span.font, "Preeti");
    assert_eq!(span.decoder, Some(Font::Preeti));
    assert!(span.y > 0.0);
    assert!(doc.pages[1].text.contains("प्रमाणीकरण मिति २०७४"));
}

#[test]
fn override_is_scoped() {
    let out = extract_with(PDF, &BTreeMap::from([("Preeti".into(), "keep".into())])).unwrap();
    assert!(out.pages[0].text.contains("g]kfn ;/sf/"));
    assert!(out.pages[0].text.contains("मुलुकी देवानी"));
    assert!(extract_with(PDF, &BTreeMap::from([("Preeti".into(), "typo".into())])).is_err());
}

#[test]
fn invalid_files_are_errors() {
    for data in [&b""[..], b"ordinary text", b"%PDF-1.4\nno objects"] {
        assert!(extract(data).is_err());
    }
}

#[test]
fn recognition_and_preservation() {
    assert_eq!(
        Font::identify("KLGDFT+Fontasy_Himali_TT"),
        Some(Font::Himali)
    );
    assert_eq!(Font::identify("Himalaya"), Some(Font::Himalaya));
    assert_eq!(Font::identify("Sans"), None);
    assert_eq!(Font::identify("Kantipur-Bold"), Some(Font::Kantipur));
    assert_eq!(
        convert("g]kfn www.example.com\tcontact@example.org", Font::Preeti),
        "नेपाल www.example.com\tcontact@example.org"
    );
}

#[test]
fn long_unicode_runs_are_stable() {
    let s = "नेपालीमा लेखिएको छ। २०७४\n".repeat(5000);
    assert_eq!(convert(&s, Font::Kanchan), s);
}
