# Design notes

## What the reference taught us

We reviewed [Akshar at f6e1bb0](https://github.com/prasincs/akshar/tree/f6e1bb057475e44855855d38a3ad6ebbdc136920), including its README, source, benchmark descriptions and corpus manifest. Its browser editing, romanized search, rendering and layout-preserving PDF export are substantial. LipiKhol focuses on reproducible extraction for the NyayaLM collection workflow. The two projects have different feature sets.

| Observation in the reviewed snapshot | LipiKhol decision |
| --- | --- |
| The transcoder aliases Kanchan to Preeti when the table is absent | Keep a separate Kanchan table. A glyph proof exposed differences including the A key. Verify extended symbols visually |
| The checked-in fingerprint file only contains an unknown placeholder | Inspect embedded TrueType family and version fields. Keep original names in the audit output. Let users remap any resource |
| The corpus manifest includes landing pages and entries with null checksums | Document actual file hashes, results per document and an executable cross-runtime comparison |
| The documented vision OCR route needs a configured AI provider | Serve Nepali and English Tesseract models locally with the app. Python can use a local installation |
| The reference workspace has a CLI and browser tools. We found no installable Python extraction package in that snapshot | Distribute a universal Python wheel with the same Rust Wasm module as the browser |

These comparisons concern that commit only. We did not run an accuracy or speed contest against Akshar. Its reported throughput covers different operations.

## Data flow

1. Rust opens the PDF with lopdf. The page interpreter tracks matrices, text positions, fonts, word spacing, glyph widths and kerning adjustments. Form recursion is bounded. Page text is ordered top-to-bottom on horizontal baselines, then left-to-right.
2. The reader considers PDF encoding, available ToUnicode data and the embedded font name table. It joins adjacent fragments before converting a syllable. Otherwise a detached vowel and its following consonant can be decoded separately. Known Latin resources and runs already containing Devanagari generally pass through.
3. A static table per layout gives constant-time ASCII lookups. The syllable pass moves pre-base i over a consonant cluster, binds reph, joins vowel signs and resolves detached strokes such as the m in `cfk"m`. NFC normalization follows. There is no language model rewriting the output.
4. Page records carry extracted text, raw decoded runs, source names, selected layouts, line numbers, approximate PDF-space baseline positions and warnings. The SHA-256 identifies the original PDF bytes. Raw runs have already passed through PDF decoding and spacing reconstruction. For byte-exact preservation keep the PDF.
5. A Web Worker executes the Rust module in the browser. PDF.js renders the original on demand. Tesseract.js loads only when requested. Python caches a compiled Wasmtime module and creates a separate store per call. A bounded queue keeps batch page records in input order.

## Review policy for a legal corpus

Retain provenance in a restricted archive, record source URLs and acquisition terms, review personal information and keep separate versions of amendments. Check a sample of unflagged pages as well as every ambiguous date, amount, section and name. For training, avoid placing duplicate documents or their revisions in multiple splits. The extraction table is a transcription aid. It cannot certify the text.

## Future work

- Collect consented, human-transcribed pages for each face and release character error rates with digit-specific checks.
- Learn reliable column boundaries and preserve table cell coordinates. Keep both reading orders available when ambiguous.
- Extend damaged CID recovery and add approved, versioned custom mappings with reproducible fixture tests.
- Add a searchable overlay that preserves scans and signatures visually. The current PDF export reflows text through the browser.
