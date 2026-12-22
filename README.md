<div align="center">
  <img src="web/logo.webp" width="94" alt="LipiKhol folded paper logo">
  <h1>LipiKhol · लिपिखोल</h1>
  <p><strong>Recover searchable Nepali Unicode from legacy PDFs.</strong></p>
  <p><a href="https://chhatramani01.github.io/lipikhol/">Open the converter</a> · <a href="#python">Python</a> · <a href="#rust">Rust</a> · <a href="docs/validation.md">Validation report</a> · <a href="docs/design.md">Design notes</a></p>
</div>

![LipiKhol web converter with the Himalayas and Singha Durbar](docs/preview.webp)

One of the first obstacles in collecting government documents for **NyayaLM**, a small Nepali legal language model, was a deceptively simple one. A reader could see **नेपाल सरकार** on the page. Copy the same line into a text file and it became `g]kfn ;/sf/`. The typeface supplied the shapes. The PDF stored the keys.

LipiKhol decodes those keys by font, assembles syllables and keeps the original page, font runs and document fingerprint alongside the result. Reviewers can follow a training example back to the page where it appeared.

**नेपालीमा** — पुराना नेपाली फन्टमा तयार गरिएका पीडीएफबाट युनिकोड पाठ निकाल्नुहोस्। फाइल तपाईंको उपकरणमै रहन्छ। कानुनी प्रयोगअघि नाम, दफा, मिति र रकम सक्कल कागजातसँग मिलाउनुहोस्।

## Use the converter

1. Choose PDFs or **Try a sample**. For copied text, choose **Paste text** and select the source font.
2. Compare the original and Unicode side by side. Find a phrase, jump to a flagged page or inspect the raw character codes. Under **Fonts**, map a mislabeled resource to its real layout or choose **Keep**.
3. Use **OCR** for an image-only page. Check the transcription and edit the right pane. Remapping a file discards its page edits.
4. Export TXT, Markdown, page-level JSONL or an audit JSON with raw spans. Print creates a **reflowed** copy. Multiple documents can be downloaded together as a ZIP of JSONL files with a manifest.

The app fetches static assets, including optional OCR models, from its own host. Files and corrections stay in the current tab. Export before refreshing. The audit JSON retains the original text, including any content removed from the edited version.

![Original key codes beside the reviewed Unicode page](docs/review.webp)

[Mobile preview](docs/mobile.webp) · [Two-page synthetic fixture](web/example.pdf)

## Python

Install the bundled wheel with Python 3.10+ on a platform supported by Wasmtime. This command installs the Rust engine and its runtime without a Rust compiler. The wheel is distributed through this repository.

```bash
python -m pip install https://raw.githubusercontent.com/chhatramani01/lipikhol/main/wheels/lipikhol-0.1.0-py3-none-any.whl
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

Records preserve input order and page numbers. Review flags are heuristics. Keep documents and revisions together when splitting a dataset. A PDF hash identifies the exact bytes, so rescans and re-exports can have different hashes. This tool does no deduplication, anonymization or licensing checks.

For optional local scan recognition in Python, install `pypdfium2` and `Pillow` plus a system Tesseract installation with the `nep` and `eng` language packs. Run `lk.extract("scan.pdf", ocr=True)` or `lipikhol --ocr --jsonl scan.pdf`. This fallback only reads pages with empty text. Use one worker with OCR. The browser includes its own OCR assets and needs no system installation.

## Rust

Use a recent stable toolchain with Edition 2024 support. Clone the project or use this Git dependency.

```toml
[dependencies]
lipikhol = { git = "https://github.com/chhatramani01/lipikhol" }
```

```rust
use lipikhol::{convert, extract, Font};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(convert("sfof{no", Font::Preeti), "कार्यालय");
    let pdf = std::fs::read("notice.pdf")?;
    for page in extract(&pdf)?.pages {
        println!("{}\n{}", page.number, page.text);
    }
    Ok(())
}
```

The native CLI and Python command both use the name `lipikhol`. From a checkout, select the native binary explicitly.

```bash
cargo build --release --locked
target/release/lipikhol web/example.pdf
target/release/lipikhol --json notice.pdf > audit.json
target/release/lipikhol --jsonl notices/*.pdf > corpus.jsonl
target/release/lipikhol --map F1=Preeti notice.pdf
echo 'g]kfn ;/sf/' | target/release/lipikhol --text Preeti
```

## Coverage and limits

| Layout | Handling |
| --- | --- |
| Preeti | Includes Priti, Himalb and Himalli names, private-use byte shifts and common extended characters |
| Kantipur and Sagarmatha | Independent tables. Embedded family metadata can distinguish a Sagarmatha face named Himalli |
| Himali | Fontasy Himali TT convention plus an experimental `Himali1993` layout for the older alphabetic encoding |
| Kanchan | Dedicated table with selected distinct glyphs. Rare symbols need visual review |
| PCS Nepali and Siddhi | Separate numeric and character mappings |
| Existing Unicode and other fonts | Preserve decoded text by default. Strong legacy clues can trigger a flagged Preeti inference on an unknown face |
| Scans, outlines and broken character maps | Try local OCR. A blank or unreadable page can still produce no usable text |

The Rust reader supports horizontal text, inherited resources, simple and mapped CID fonts, common text-positioning operators and nested form XObjects. Dense tables, rotated pages, overlapping layers, multi-column layouts, same-font language switching and unusual font revisions can break reading order or character recovery. Password-protected files may need to be unlocked first. Use a trusted original to verify section numbers, spellings and dates.

The input ceiling is 64 MiB and 1,500 pages per PDF. Browser batches are capped at 50 documents and 128 MiB in total. Large documents can still exceed available memory. See the [validation report](docs/validation.md) for results across 318 government PDF pages.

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

Inspired by [prasincs/akshar](https://github.com/prasincs/akshar). The starting character tables come from its MIT-licensed mapping data, credited there to npttf2utf and Global Policy. LipiKhol implements its own visual-order decoder, PDF extraction pipeline, browser interface and Python integration. See [attribution](NOTICE.md) and [MIT license](LICENSE).
