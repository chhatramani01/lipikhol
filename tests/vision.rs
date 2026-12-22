use lipikhol::ocr::recognize;

#[test]
fn synthetic_print_crop() {
    // Grayscale crop from web/practice.png. No PDF text layer or hints.
    let result = recognize(include_bytes!("public.gray"), 160, 41).unwrap();
    assert_eq!(result.text, "सार्वजनिक");
    assert_eq!(result.accepted, 1);
    assert_eq!(result.words[0].bbox, [2, 2, 156, 37]);
}
#[test]
fn scan_limits_and_blank_page() {
    assert!(recognize(&[], usize::MAX, 4096).is_err());
    assert!(recognize(&[255; 31], 8, 4).is_err());
    let empty = recognize(&[255; 256], 16, 16).unwrap();
    assert!(empty.words.is_empty());
    assert_eq!(empty.text, "");
}
