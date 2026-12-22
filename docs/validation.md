# LipiKhol validation

## V3 · 0.3.0

The [Lekha model report](../models/README.md) separates full-page recognition on 108 held-out pages from classification of isolated word crops. A repeat run with the same prepared word data produced identical model bytes. The Rust, WebAssembly and installed Python tests include the same small synthetic grayscale crop of सार्वजनिक and a malformed input check.

The V3 installed wheel and native binary also returned identical text on all 318 selectable and scanned source pages with OCR off. Of those pages, 315 contained some extracted text. Agreement checks consistency between targets. It cannot measure linguistic accuracy.

The browser review test edits a line, jumps to the edit from a second page, saves, filters and restores the local copy. A separate check rendered the exported Unicode PDF and recovered नेपाल सरकारको सूचना from the search layer. This small horizontal sample cannot establish layout fidelity on court files. The OCR tests cover a synthetic scan, region selection, review, word export, comparisons and verified corrections. See [the browser tests](../tests/web.spec.mjs) for the fixtures and optional inputs.

## Earlier conversion benchmark · 0.2.0

**22 December 2026** · Rust 1.100.1, Linux x86-64, Python 3.12, Wasmtime 51.0.0. Measurements on one shared development machine. Download and OCR time are excluded.

## Government documents

| Document | Pages | Nonempty before OCR | Pages flagged | Native median |
| --- | ---: | ---: | ---: | ---: |
| [Civil Code, Supreme Court copy](https://supremecourt.gov.np/scjed/public/assets/downloads/legalmaterials/ऐन/मुलुकी%20देवानी%20%28संहिता%29%20ऐन%2C२०७४.pdf) | 251 | 251 | 1 | 333 ms |
| [Motion picture regulations, Film Development Board](https://film.gov.np/pdf/13/) | 41 | 41 | 33 | 120 ms |
| [Code of Conduct, Home Ministry / DAO Parsa](https://daoparsa.moha.gov.np/upload/7f22b3f541b3ed156d97d5c401c1720a/files/Sadachar_Sanhita_Pocket%281%29.pdf) | 26 | 23 | 5 | 30 ms |
| **Total** | **318** | **315** | **39** | |

The native Rust CLI and installed Rust-in-Wasm Python API produced the same text on all 318 pages, including the three empty ones. This compares two executions of the same engine. **No character accuracy percentage is established.** The number of pages containing text can include a page with only a title or footer. A warning can reflect a symbol, an inferred font or missing text.

We checked the civil code heading, the opening lines of the film regulations, and several legacy sequences by hand. The civil code contains an ambiguous `Joltm` on page 48. A reviewer should compare it with the original. Symbols in Wingdings and related fonts account for many flags in the regulations. In the booklet, Python OCR returned text for two of three pages without embedded text. Its reading of the cover year disagreed with the inner title page. Verify the source image before trusting numerical data.

The benchmark command runs the native release binary three times per PDF. It includes process startup, parsing, mapping and full JSON output to a pipe. The Python comparison happens outside the timer. Hardware, filesystem caching and load affect these results.

```bash
cargo build --locked --release
python scripts/evaluate.py court.pdf film.pdf parsa.pdf
```

### Source fingerprints

```text
76922747920bf8ad675dc0c3dff727a7edea894473f2fde04b76bdca3097598a  court.pdf
699085734a25eb07c638fcc6694ef115e1fcf35700ef1b13df8dde2a36c640a7  film.pdf
fb5cb21270b3e6d6fac7d7048224af3f4b502ca89cba9ce4cf07c353199949b4  parsa.pdf
```

Source sites can replace files. For the film document use the PDF inside the site's viewer. The downloaded documents and legacy font binaries are excluded from this repository.

## Word forms and websites

We fetched six [DAO Dang public forms](https://daodang.moha.gov.np/post/sa-va-ga-ra-ha-l-sa-va-pa-ra-pa-ta-gara-tha-a-sha-yaka-para-na-na-va-thana-tatha-1) consisting of three Word 97 files and three DOCX files. We tested the listing and a [Nepali news article](https://www.onlinekhabar.com/2026/12/2078718/education-representatives-from-82-local-levels-across-the-country-gathered-in-kathmandu-to-make-basic-mathematics-teaching-more-effective) as saved HTML. All eight returned nonempty text with exact agreement between the native Rust and Python results. The article body selector excluded leading share and comment controls on this example. Some form fields were already joined without spaces in the source.

Python URL mode also retrieved the article and one of the Word forms by URL. Browser tests use intercepted requests for URL import and opt-in model responses. No private document was sent to a model. Successful extraction on one domain does not establish access to other websites.

## Additional checks

- Rendered a 17-row PDF with embedded fonts. Preeti, Kantipur, Fontasy Himali TT, its 1993 variant, Kanchan, Sagarmatha, PCS Nepali, Himalaya, MtEverest, Ganess, Rukmini, Kamana, Sapana, HimChuli, Ritu, Aalekh and Ananda Sansar each extracted **नेपाल सरकार २०७४** using the digit row appropriate to the specimen. This checks a single phrase. It cannot measure rare glyph accuracy. Siddhi was not available for this specimen test. The [font collection](https://github.com/mhnpd/nepali-font/tree/4782018311f3cecc7e2ce3e4b0143dfbc8ad9fef) supplied inspection specimens.
- The public two-page fixture uses synthetic font names and raw codes. Tests cover numeric profiles, conjuncts, Unicode preservation, overrides, private-use characters, invalid input, provenance, mixed English and Nepali and document order.
- The clean-install Python tests check the wheel without compiling Rust. The browser suite checks desktop operation, 390-pixel mobile overflow, page search, edit persistence, multiple files, exports, font overrides, invalid input, and optional real scan OCR. Mobile coverage uses a Chromium viewport.
- The web engine test checks that the Wasm module imports no host functions. During the main converter flow the browser test fails on requests to a different host.

- An independent DOCX reader and a PDF text extractor recovered **नेपाल सरकार** from the browser exports. Visual preservation in the searchable PDF comes from a raster image. The hidden layer uses approximate line positions.
- Python recognized the booklet cover as a standalone PNG. Both PDF-page and standalone-image OCR returned Devanagari in the local Chromium test. Model confidence is a recognition-system score, not a measured accuracy percentage.
