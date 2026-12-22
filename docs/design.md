# How LipiKhol reads a document

LipiKhol began with a problem in preparing the NyayaLM legal corpus. A court document might mix Latin references, Nepali in several font encodings and pages with no text layer. Losing a digit can change a date, a section number or a filing reference.

## Why keep the original?

A PDF stores runs of character codes and drawing instructions. Those codes may look like Latin text to a general reader. The embedded font can identify a known keyboard, but the same name can refer to different layouts. LipiKhol stores the raw run, its font name and the selected decoder for inspection. Keep a copy of the original file with the audit. The fingerprint alone cannot reconstruct it.

## Input adapters

- **PDF** retains page order and approximate coordinates. OCR can recover text from scans and broken encoding maps.
- **Word and slides** use the font family on a run and basic style references. Adjacent pieces with the same font are assembled before conversion. Word 97 uses the piece table for the main story. Its original typeface may need to be set manually.
- **Spreadsheets** read text cells and stored numeric values. Calculations are never executed. Merged cells and visual spacing do not reliably survive.
- **Web** reads an article body or falls back to main content. The parser handles simple web fonts declared inline or through class names and local style rules. No scripts are executed. A capture bookmark can preserve computed font names from an already rendered article.
- **Plain text** uses UTF-8, a UTF-16 byte-order mark or a Western byte fallback. Repairs are accepted only when a damaged sequence recovers valid UTF-8 containing Devanagari. Unlabelled input needs positive clues before automatic conversion.
- **Office archives** have bounded entry counts and XML expansion. The importer rejects DTDs and ignores external resources. Treat results as plain text. An Office part is a logical unit and may not match a printed page.

## Data flow

1. Rust opens the PDF with lopdf. The page interpreter tracks matrices, text positions, fonts, word spacing, glyph widths and kerning adjustments. Form recursion is bounded. Page text is ordered top-to-bottom on horizontal baselines, then left-to-right.
2. The reader considers PDF encoding, available ToUnicode data and the embedded font name table. It joins adjacent fragments before converting a syllable. Otherwise a detached vowel and its following consonant can be decoded separately. Known Latin resources and runs already containing Devanagari generally pass through.
3. A static table per layout gives constant-time ASCII lookups. The syllable pass moves pre-base i over a consonant cluster, binds reph, joins vowel signs and resolves detached strokes such as the m in `cfk"m`. NFC normalization follows. There is no language model rewriting the output.
4. Page records carry extracted text, raw decoded runs, source names, selected layouts, line numbers, approximate PDF-space baseline positions and warnings. The SHA-256 identifies the original PDF bytes. Raw runs have already passed through PDF decoding and spacing reconstruction. For byte-exact preservation keep the PDF.
5. A Web Worker executes the Rust module in the browser. PDF.js renders the original on demand. Tesseract.js loads only when requested. Python caches a compiled Wasmtime module and creates a separate store per call. A bounded queue keeps batch page records in input order.

## Review policy for a legal corpus

Retain provenance in a restricted archive, record source URLs and acquisition terms, review personal information and keep separate versions of amendments. Check a sample of unflagged pages as well as every ambiguous date, amount, section and name. For training, avoid placing duplicate documents or their revisions in multiple splits. The extraction table is a transcription aid. It cannot certify the text.

## Storage and correction history

The browser keeps open documents in memory. Saving a document writes a snapshot to IndexedDB on this origin. A later save of the same file replaces that snapshot. The Python archive indexes source hashes and pages with SQLite FTS5. Re-import preserves existing corrections. Both tools export explicitly verified changes as training pairs. They do not transmit corrections to a shared service.

The optional model panel sends only the selected input or a rendered image after confirmation. The model can change facts, omit passages or invent language. Numeric differences trigger a visible warning. An accepted suggestion is a human edit and needs fresh verification.

## What still needs work

1. Collect authorized, independently transcribed pages for each font and measure character and digit error rates.
2. Preserve column boundaries, footnotes, spreadsheet addresses and nested table structure.
3. Expand rare glyph coverage with specimen-backed tests. Investigate damaged CID fonts with no usable character map.
4. Align searchable PDF text to individual word boxes. The present raster export preserves page appearance and a searchable text layer with approximate positions. It cannot retain live signatures, forms, annotations or fine vector detail.
