use lipikhol::{Font, convert, read, repair, transform};
use std::{
    collections::BTreeMap,
    io::{Cursor, Write},
};
fn office(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut archive = zip::ZipWriter::new(Cursor::new(vec![]));
    for (name, s) in parts {
        archive
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        archive.write_all(s.as_bytes()).unwrap();
    }
    archive.finish().unwrap().into_inner()
}
#[test]
fn mixed_web() {
    let s = r#"<style>.np {font-family:'Preeti', serif}</style><nav>Ad</nav><article><h1>News</h1><script>ignore()</script><p class=np>g]kf<b>n</b> ;/sf/</p><p style="font-family:PCS">2074</p><aside>Skip</aside><p>Case 234</p></article>"#;
    let p = &read(s.as_bytes(), "a.html", &BTreeMap::new())
        .unwrap()
        .pages[0];
    assert_eq!(p.text, "News\nनेपाल सरकार\n२०७४\nCase 234");
    assert_eq!(p.spans[1].raw, "g]kfn ;/sf/");
}
#[test]
fn document_styles() {
    let bytes = office(&[
        (
            "word/styles.xml",
            r#"<styles><style styleId="ne"><rPr><rFonts ascii="Preeti"/></rPr></style></styles>"#,
        ),
        (
            "word/document.xml",
            r#"<document><p><pPr><pStyle val="ne"/></pPr><r><t>g]k</t></r><r><t>fn</t></r><r><rPr><rFonts ascii="Arial"/></rPr><t> A-21</t></r></p><p><r><t>२०७४</t></r></p></document>"#,
        ),
    ]);
    assert_eq!(
        read(&bytes, "a.docx", &BTreeMap::new()).unwrap().pages[0].text,
        "नेपाल A-21\n२०७४"
    );
}
#[test]
fn office_types() {
    for (name, s, expected) in [
        (
            "content.xml",
            r#"<root><style name="Nep"><text-properties font-name="Kanchan"/></style><p><span style-name="Nep">A</span></p></root>"#,
            "द्व",
        ),
        (
            "ppt/slides/slide1.xml",
            r#"<p><r><rPr><latin typeface="Kantipur"/></rPr><t>g]kfn</t></r></p>"#,
            "नेपाल",
        ),
        (
            "xl/worksheets/sheet1.xml",
            r#"<row><c t="inlineStr"><is><t>g]kfn</t></is></c><c><v>2074</v></c></row>"#,
            "नेपाल\t2074",
        ),
    ] {
        assert_eq!(
            read(&office(&[(name, s)]), "file", &BTreeMap::new())
                .unwrap()
                .pages[0]
                .text,
            expected
        );
    }
    assert!(
        read(
            &office(&[(
                "content.xml",
                "<!DOCTYPE foo [<!ENTITY a 'x'>]><foo>&a;</foo>"
            )]),
            "a.odt",
            &BTreeMap::new()
        )
        .is_err()
    );
}
#[test]
fn text_inputs() {
    let raw = br"{\rtf1{\fonttbl{\f0 Preeti;}{\f1 Arial;}}\f0 g]kfn\par\f1 Hello \u2325?}";
    assert_eq!(
        read(raw, "f.rtf", &BTreeMap::new()).unwrap().pages[0].text,
        "नेपाल\nHello क"
    );
    let t = "नेपाल"
        .as_bytes()
        .iter()
        .map(|&v| v as char)
        .collect::<String>();
    assert_eq!(repair(&t), "नेपाल");
    assert_eq!(
        read(b"g]kfn\t123\nHello", "s.tsv", &Default::default())
            .unwrap()
            .pages[0]
            .text,
        "नेपाल\t123\nHello"
    );
    assert!(read(&[0xd0, 0xcf, 0x11, 0xe0], "x.doc", &Default::default()).is_err());
}
#[test]
fn explicit_tools() {
    for s in [
        "नेपाल सरकार २०७४",
        "कार्यालय",
        "निर्माण",
        "मुलुकी देवानी",
        "राष्ट्रिय",
        "नेपालको संविधान",
        "व्यक्ति",
    ] {
        let legacy = transform(s, "PreetiOut").unwrap();
        assert_eq!(convert(&legacy, Font::Preeti), s, "{legacy}");
    }
    assert_eq!(transform("nepal sarkar", "Roman").unwrap(), "नेपाल सरकार");
    assert_eq!(transform("२०८१/०४/१५", "BS").unwrap(), "2024-07-30");
    assert_eq!(transform("2024-07-30", "AD").unwrap(), "2081-04-15");
    for (s, t) in [
        ("cfˆgf]", "आफ्नो"),
        ("5'§}", "छुट्टै"),
        ("/fli6«o", "राष्ट्रिय"),
        ("x¿", "हरू"),
        ("5fof“°g", "छायाँङ्कन"),
    ] {
        assert_eq!(convert(s, Font::Preeti), t)
    }
}
#[test]
fn variants_and_mixed_sources() {
    for name in [
        "MtEverest",
        "Himalaya TT",
        "Ganess",
        "Rukmini",
        "Kamana",
        "Sapana",
        "HimChuli",
        "Ritu",
        "Aalekh",
        "Ananda Sansar",
    ] {
        let f = Font::identify(name).unwrap();
        let n = if matches!(f, Font::Himalaya | Font::Everest) {
            "2074"
        } else {
            "@)&$"
        };
        assert_eq!(
            convert(&format!("g]kfn ;/sf/ {n}"), f),
            "नेपाल सरकार २०७४",
            "{name}"
        );
    }
    assert_eq!(
        read(
            b"News g]kfn ;/sf/,079-WO-123,2024",
            "x.csv",
            &Default::default()
        )
        .unwrap()
        .pages[0]
            .text,
        "News नेपाल सरकार,079-WO-123,2024"
    );
}
