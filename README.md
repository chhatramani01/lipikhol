<div align="center">
  <img src="web/logo.webp" width="94" alt="LipiKhol folded paper logo">
  <h1>LipiKhol V3 · लिपिखोल</h1>
  <p><strong>Recover searchable Nepali Unicode from PDFs, Word files, websites and scans.</strong></p>
  <p><a href="https://chhatramani01.github.io/lipikhol/">Open the converter</a> · <a href="models/README.md">Lekha OCR</a> · <a href="#python">Python</a> · <a href="#rust">Rust</a> · <a href="docs/validation.md">Validation report</a> · <a href="docs/design.md">Design notes</a></p>
</div>

![LipiKhol web converter with the Himalayas and Singha Durbar](docs/preview.webp)

One of the first obstacles in collecting government documents for **NyayaLM**, a small Nepali legal language model, was a deceptively simple one. A reader could see **नेपाल सरकार** on the page. Copy the same line into a text file and it became `g]kfn ;/sf/`. The typeface supplied the shapes. The PDF stored the keys.

LipiKhol decodes those keys by font, assembles syllables and keeps the original page, font runs and document fingerprint alongside the result. Reviewers can follow a training example back to the page where it appeared.

**नेपालीमा** — पुराना नेपाली फन्टमा लेखिएका सरकारी कागजात, समाचार, फोटो र पीडीएफबाट खोज्न र प्रतिलिपि बनाउन मिल्ने युनिकोड पाठ निकाल्नुहोस्। कानुनी प्रयोगअघि नाम, दफा, मिति र रकम सक्कल कागजातसँग मिलाउनुहोस्।

## V3 · Review the page behind every correction

![Editing a line in Romanized Nepali with linked PDF highlights](docs/editing.webp)

- **Line editing** links each recovered line to the original page. Select a word to replace it, preview a different font mapping or type in Romanized Nepali. Green marks show corrections. Use the previous and next edit buttons to revisit them.
- **Local library** filters by collection and verification state. A Nepali or Romanized query shows matched lines with a direct link to the page. Saving keeps the source and corrections in this browser.
- **Scratchpad** shows Devanagari characters, scalar values and UTF-8 bytes. Convert text, repair damaged encoding and compare dates in both calendars.
- **OCR studio** reads a whole page or a box drawn around one passage. Compare local engines, inspect word locations, correct a reading, then apply it. Save image and text pairs for later annotation.
- **Layout exports** offer a searchable original image, a Unicode repaint and an optional legacy repaint using a locally supplied Preeti font. Print translations in two columns. See the limits below before using a layout export.

[Library preview](docs/library.webp) · [Scratchpad preview](docs/scratchpad.webp) · [Mobile view](docs/mobile.webp) · [Review guide and shortcuts](docs/review.md)

### Lekha, a small OCR model trained in Rust

![Comparing a synthetic notice with recognized word boxes](docs/lekha.webp)

Choose **Try OCR** on the home screen to open a fictional notice. Hover over or tap a word to locate it. Switch to **General · Nepali + English**, choose **Read scan** and compare the results. General OCR remains the default for uploads.

Lekha learned recurring printed words from **42,894 crops** on 190 pages of Nepal’s Civil Code. The trainer created three additional synthetic views per crop. The 1.30 MB model covers **2,096 words** and marks rejected regions with □. Its best use is a second reading of familiar legal print.

The **full-page word error rate** was **33.26%** on 41 held-out pages of the same statute, **70.53%** on film regulations and **52.99%** on a code of conduct. These tests used rendered pages and automatically extracted labels. Read the [method, crop results and reproduction instructions](models/README.md) before using the model in a corpus.

## Use the converter

Open **[LipiKhol](https://chhatramani01.github.io/lipikhol/)** and try the two-page sample. Choose an input based on the original you have.

| Source | Start here | Check before export |
| --- | --- | --- |
| Government PDF or court decision | **Files** → select or drop PDFs | Compare the original, inspect font runs, correct mismatched fonts and search by Nepali or Romanized text |
| Photo, screenshot or scanned PDF | Drop an image or use **OCR** | Rotate first if needed. **OCR blank pages** processes empty pages across the batch. Check numerals even at high confidence |
| News, notice or public website | **Website** → paste a public URL | When browser access is blocked, paste the formatted article, save HTML, use the bookmark or use Python |
| Word, slides or sheets | Drop DOC, DOCX, RTF, PPTX, XLSX, ODT, ODS or ODP | Review fonts, reading order, tables and numeric values |
| Text or subtitles | TXT, CSV, TSV, MD, SRT or VTT | Preserve the original alongside the converted text |
| Copied codes or broken UTF-8 | **Scratchpad** → choose a font or repair mode | Inspect code points, convert dates, type Romanized Nepali or generate Preeti codes |
| Past review | **Library** → search or import audit JSON | Audit JSON restores text and runs. Saved browser copies also retain the source file |

### Review, verify and export

- Click a line to locate it on the page. Choose **Raw text** to inspect the original codes. Choose **Fonts** to override a resource or keep it unchanged. Changing a mapping reruns extraction and discards edits after confirmation.
- Highlight a phrase and use **Type Nepali** for a live Romanized replacement. **Review tools** can normalize spaces and digits, fix encoding, convert BS or AD dates, and safely preview a literal replacement.
- **Page details** shows candidate dates, a suggested document category and the source fingerprint. These are review aids. Press **?** outside the editor for shortcuts.
- Export editable Word, TXT, Markdown, page JSONL, full audit JSON, Preeti codes or a ZIP of multiple documents. Mark reviewed edits verified to export correction pairs. Translation can be exported alongside the original text.
- **Searchable PDF** keeps a picture of each source page and adds an invisible text layer. Highlight positions are approximate. **Print** produces a reflowed copy of the edited text. Neither method preserves a digital signature. **Do not use the searchable PDF or audit file as a redaction tool.**

**Unicode PDF** repaints horizontal Nepali lines on a raster copy. **Legacy PDF** can repaint compatible edits using a Preeti font you choose locally. These options require matching line counts and simple white backgrounds. They can obscure a nearby stamp or rule. Use reflowed print for scanned pages, rotations, tables or major edits. Verify the exported copy visually and retain the source.

### Privacy

Conversion and OCR run on-device. **Save to library** stores a copy in this browser, including the original file and edits. Clearing site data can remove the library. Keep separate backups. URL imports contact the selected site, which may restrict browser access. A page loaded through JavaScript may require the capture bookmark.

**Optional AI** can request proofreading, image transcription or translation from your chosen OpenAI-compatible or Anthropic endpoint. The browser asks before sending text, an image or a model-list request. The endpoint needs browser access and HTTPS or localhost. Keys stay in the dialog until it closes. Only use providers approved for the material. Verify every suggestion. There is no hosted model or default document upload.

![Original key codes beside the reviewed Unicode page](docs/review.webp)

[Mobile preview](docs/mobile.webp) · [Two-page synthetic fixture](web/example.pdf)

## Python

Install the bundled wheel with Python 3.10+ on a platform supported by Wasmtime. This command installs the Rust engine and its runtime without a Rust compiler. The wheel is distributed through this repository.

```bash
python -m pip install https://raw.githubusercontent.com/chhatramani01/lipikhol/main/wheels/lipikhol-0.3.0-py3-none-any.whl
```

```python
import lipikhol as lk

print(lk.convert("g]kfn ;/sf/", font="Preeti"))  # नेपाल सरकार
print(lk.text("notice.pdf"))                     # Page breaks use form feeds
report = lk.extract("notice.pdf")                # Accepts paths or PDF bytes
for page in report["pages"]:
    print(page["number"], page["warnings"])
    print(page["text"])

# Only when the PDF font name is known to be incorrect
corrected = lk.extract("notice.pdf", overrides={"F1": "Preeti", "Arial": "keep"})
```

### Build a reviewable corpus

```python
from pathlib import Path
import json
import lipikhol as lk

paths = sorted(Path("notices").glob("*.pdf"))
with open("pages.jsonl", "w", encoding="utf-8") as out:
    for row in lk.corpus(paths, workers=2):
        out.write(json.dumps(row, ensure_ascii=False) + "\n")
```

Records preserve input order and page numbers. Review flags are heuristics. Keep documents and revisions together when splitting a dataset. A PDF hash identifies the exact bytes, so rescans and re-exports can have different hashes. The corpus iterator preserves duplicate pages. Anonymization and source permissions remain the responsibility of the collector.

For optional local scan recognition in Python, install `pypdfium2` and `Pillow` plus a system Tesseract installation with the `nep` and `eng` language packs. Run `lk.extract("scan.pdf", ocr=True)` or `lipikhol --ocr --jsonl scan.pdf`. This fallback only reads pages with empty text. Use one worker with OCR. The browser includes its own OCR assets and needs no system installation.

### Try the Rust word reader in Python

Install the image and PDF adapters with `python -m pip install Pillow pypdfium2`. Lekha needs no separate OCR executable.

```python
import lipikhol as lk

page = lk.extract("scan.png", ocr=True, engine="lekha")["pages"][0]
print(page["text"])
for word in page.get("recognition", {}).get("words", []):
    print(word["text"], word["bbox"])

# Force a second reading even on PDF pages with an existing text layer.
report = lk.extract("notice.pdf", ocr="all", engine="lekha")
```

Use `lipikhol --engine lekha --ocr --jsonl scan.pdf` from the Python installation. For raw grayscale input, `lk.recognize(pixels, width, height)` needs only the base wheel.

### More inputs and local search

```python
import lipikhol as lk

print(lk.text("notice.docx"))
print(lk.text("article.html"))
print(lk.text(b"g]kfn ;/sf/", filename="notes.txt"))
print(lk.transform("२०८१/०४/१५", "BS"))     # 2024-07-30
print(lk.transform("nepal sarkar", "Roman"))  # नेपाल सरकार
print(lk.transform("नेपाल", "PreetiOut"))     # g]kfn

report = lk.extract_url("https://daodang.moha.gov.np/post/sa-va-ga-ra-ha-l-sa-va-pa-ra-pa-ta-gara-tha-a-sha-yaka-para-na-na-va-thana-tatha-1")
with lk.Archive("notices.db") as local:
    local.add("DAO Dang forms", report)
    for hit in local.search("निवेदन"):
        print(hit["page"], hit["text"][:120])
    local.export("verified-pairs.jsonl")
```

Index local files or trusted public HTTP(S) links with the Python CLI. Start an optional local review desk on [127.0.0.1](http://127.0.0.1:8721/) and press Ctrl+C to stop it. It reads an SQLite file with FTS5. Keep this personal review service on your own computer. The archive contains full original text. Re-indexing identical file bytes leaves your reviews intact.

```bash
lipikhol --archive notices.db notice.docx law.pdf
lipikhol --serve notices.db
lipikhol --jsonl --workers 2 notice.docx article.html > pages.jsonl
```

Use `lk.text("photo.jpg", ocr=True)` for images, including multi-frame TIFF in Python. To re-read every PDF page, even pages with a damaged text layer, use `ocr="all"` or `--ocr-all`. Install the same optional OCR dependencies described above. The Python and browser pipelines use the same Rust text engine. General OCR runs separately in the respective Tesseract runtime. Lekha runs inside the Rust engine.

## Rust

Use a recent stable toolchain with Edition 2024 support. Clone the project or use this Git dependency.

```toml
[dependencies]
lipikhol = { git = "https://github.com/chhatramani01/lipikhol" }
```

```rust
use lipikhol::{convert, read, Font};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(convert("sfof{no", Font::Preeti), "कार्यालय");
    let pdf = std::fs::read("notice.pdf")?;
    for page in read(&pdf, "notice.pdf", &Default::default())?.pages {
        println!("{}\n{}", page.number, page.text);
    }
    Ok(())
}
```

The native CLI and Python command both use the name `lipikhol`. From a checkout, select the native binary explicitly.

```bash
cargo build --release --locked
target/release/lipikhol web/example.pdf article.html notice.docx
target/release/lipikhol --json notice.pdf > audit.json
target/release/lipikhol --jsonl notices/*.pdf > corpus.jsonl
target/release/lipikhol --map F1=Preeti notice.pdf
target/release/lipikhol --scan 160 41 < tests/public.gray
echo 'g]kfn ;/sf/' | target/release/lipikhol --text Preeti
```

## Coverage and limits

| Layout | Handling |
| --- | --- |
| Preeti | Includes Priti, Himalb and Himalli names, private-use byte shifts and common extended characters |
| Kantipur and Sagarmatha | Independent tables. Embedded family metadata can distinguish a Sagarmatha face named Himalli |
| Himali | Fontasy Himali TT convention plus an experimental `Himali1993` layout for the older alphabetic encoding |
| Kanchan | Dedicated table with selected distinct glyphs. Rare symbols need visual review |
| PCS Nepali and Siddhi | Distinct numeric conventions. Siddhi is experimental |
| Himalaya, Everest / MtEverest | Alternate digit row |
| Ganess, Rukmini, Kamana, Sapana, HimChuli, Ritu, Aalekh and Ananda Sansar | Keyboard variants with partial rare-character coverage |
| Existing Unicode and other fonts | Preserve decoded text by default. Strong legacy clues can trigger a flagged Preeti inference on an unknown face |
| Scans, outlines and broken character maps | Try local OCR. A blank or unreadable page can still produce no usable text |

These 18 selections include related keyboard variants. Inference is intentionally conservative. Unlabelled or mixed content may need manual font selection. Romanization is a rule-based typing aid and reverse conversion is lossy. The article reader cannot bypass logins or run remote scripts. Office support extracts text and cached values, excluding macros, formulas without stored results and embedded image OCR. Convert scanned Office pages to images or PDF first. Older XLS and PPT need saving as XLSX and PPTX.

The Rust reader supports horizontal text, inherited resources, simple and mapped CID fonts, common text-positioning operators and nested form XObjects. Dense tables, rotated pages, overlapping layers, multi-column layouts, same-font language switching and unusual font revisions can break reading order or character recovery. Password-protected files may need to be unlocked first. Use a trusted original to verify section numbers, spellings and dates.

Plain text, HTML, RTF and legacy DOC files are limited to 16 MiB. Office XML parts are capped at 16 MiB each and 48 MiB in total. The input ceiling is 64 MiB and 1,500 pages per PDF. Browser batches are capped at 50 documents and 128 MiB in total. Large documents can still exceed available memory. See the [validation report](docs/validation.md) for results across 318 government PDF pages.

## Build and test

```bash
rustup target add wasm32-unknown-unknown
cargo test --locked
npm ci --ignore-scripts
npm run build
npm test
python -m pip wheel --no-deps . -w dist
python -m pip install dist/*.whl
python tests/test_python.py
npx playwright install chromium
npx playwright test
python -m http.server 8080 --directory site
```

Use Node 24, Python 3.10+ and a Bash shell. The build copies the same Rust WebAssembly module into the site and Python package. Visit [localhost](http://localhost:8080) over HTTP. For Pages, set the publishing source to **GitHub Actions**. The workflow verifies the project before deployment. See [contributing](CONTRIBUTING.md) for fixture and release instructions.

## Credits

**Chhatramani Yadav** · [chhatramani.com.np](https://chhatramani.com.np) · NyayaLM

See the [attribution and specimen notes](NOTICE.md) and [MIT license](LICENSE).
