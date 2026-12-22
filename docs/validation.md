# Validation report · 0.1.0

**22 December 2026** · Rust 1.100.1, Linux x86-64, Python 3.12, Wasmtime 51.0.0. Measurements on one shared development machine. Download and OCR time are excluded.

## Government documents

| Document | Pages | Nonempty before OCR | Pages flagged | Native median |
| --- | ---: | ---: | ---: | ---: |
| [Civil Code, Supreme Court copy](https://supremecourt.gov.np/scjed/public/assets/downloads/legalmaterials/ऐन/मुलुकी%20देवानी%20%28संहिता%29%20ऐन%2C२०७४.pdf) | 251 | 251 | 1 | 454 ms |
| [Motion picture regulations, Film Development Board](https://film.gov.np/pdf/13/) | 41 | 41 | 33 | 145 ms |
| [Code of Conduct, Home Ministry / DAO Parsa](https://daoparsa.moha.gov.np/upload/7f22b3f541b3ed156d97d5c401c1720a/files/Sadachar_Sanhita_Pocket%281%29.pdf) | 26 | 23 | 5 | 56 ms |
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

## Additional checks

- Rendered a local six-row PDF with embedded Preeti, Kantipur, Fontasy Himali (1993), Kanchan, Sagarmatha and PCS Nepali. All six rows displayed and extracted as **नेपाल सरकार २०७४**. This is a narrow check of names and numbers, not complete layout coverage. The [font collection](https://github.com/mhnpd/nepali-font/tree/4782018311f3cecc7e2ce3e4b0143dfbc8ad9fef) supplied inspection specimens.
- The public two-page fixture uses synthetic font names and raw codes. Tests cover numeric profiles, conjuncts, Unicode preservation, overrides, private-use characters, invalid input, provenance, mixed English and Nepali and document order.
- The clean-install Python tests check the wheel without compiling Rust. The browser suite checks desktop operation, 390-pixel mobile overflow, page search, edit persistence, multiple files, exports, font overrides, invalid input, and optional real scan OCR. Mobile coverage uses a Chromium viewport.
- The web engine test checks that the Wasm module imports no host functions. During the main converter flow the browser test fails on requests to a different host.
