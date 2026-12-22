# Lekha · लेखा

**Experimental printed Nepali word recognition** by Chhatramani Yadav for LipiKhol V3 and NyayaLM.

Lekha reads recurring words in clean, horizontal, Preeti-style legal printing. It fits in **1,300,490 bytes** and runs on a CPU. It has a closed vocabulary of **2,096 word classes**. An unfamiliar word can be rejected as □ or misread as a familiar word. Use general Nepali + English OCR for unfamiliar documents. Compare both against the image, especially names, dates, money and case numbers.

![OCR studio with word locations](../docs/lekha.webp)

## What was measured

All three selectable PDFs were rendered at 180 dpi. Each page was paired with the Unicode text recovered by the Rust PDF reader. These are automatic reference labels. They can contain extraction errors and should not be treated as independent human transcriptions. The scores below describe these particular rendered documents. Phone photographs, degraded scans and other typefaces may behave very differently.

### Page recognition from pixels alone

The reader locates lines and words from whitespace projections and receives only grayscale pixels and dimensions. It has no access to the original PDF, font names, word locations or label file. We split each reference and prediction on whitespace, count word substitutions, insertions and deletions with Levenshtein distance, sum over pages and divide by the total reference word count. Rejected regions remain in the prediction as □. There is no punctuation stripping, removal of hard pages or dictionary correction.

| Test publication | Pages | Reference words | Edit distance | Word error rate ↓ |
| --- | ---: | ---: | ---: | ---: |
| Civil Code, pp. 211–251 | 41 | 11,089 | 3,688 | **33.26%** |
| Motion picture regulations, entire publication | 41 | 7,646 | 5,393 | **70.53%** |
| DAO Parsa code of conduct, entire booklet | 26 | 2,540 | 1,346 | **52.99%** |

These **108 pages** were held out of training and calibration. Repeated language within the same statute makes the first test easier. Some pages lack embedded text, so correct-looking readings there can count as insertions. The two other publications demonstrate the cost of a small vocabulary and unfamiliar layout.

### Recognition with known word boxes

This easier test gives the model pre-cropped words selected by the label alignment filter. Coverage is the fraction of crops accepted. Precision measures agreement only among accepted crops. It does not measure full-page accuracy.

| Split | Crops | Label in vocabulary | Accepted | Correct accepted | Coverage | Precision |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Validation, pp. 191–210 | 5,014 | 4,498 | 4,525 | 4,460 | 90.25% | 98.56% |
| Test, pp. 211–251 | 9,622 | 8,353 | 8,490 | 8,234 | 88.24% | 96.98% |
| Same test with synthetic blur and noise | 9,622 | 8,353 | 8,588 | 8,239 | 89.25% | 95.94% |
| Motion picture regulations | 5,761 | 3,527 | 2,854 | 2,663 | 49.54% | 93.31% |
| DAO Parsa | 2,090 | 1,299 | 1,364 | 1,273 | 65.26% | 93.33% |

## How training works

1. [Download and verify](../training/download.py) the exact three public [PDF revisions](../training/sources.json). See the [source pages](../docs/validation.md#government-documents). Only the Civil Code contributes training examples.
2. [Pair pages and text](../training/pages.py) before augmentation. The script maps raw Preeti tokens from each page to decoded Devanagari and aligns them to PyMuPDF word boxes. It rejects ambiguous token matches, broken runs, empty crops and implausible dimensions. Each local directory contains page PNGs, a UTF-8 JSONL manifest with full page text, source SHA-256, warnings, split and labeled boxes, and a packed word file.
3. [Train in Rust](../training/train.rs) on the first 190 Civil Code pages. The **42,894** qualifying original crops produce **171,576** views with the original and three deterministic perturbations per word. The variants simulate blur, heavier ink and lighter ink with pixel noise. The vocabulary excludes labels with fewer than eight views.
4. [Compute features](../src/vision.rs) from the ink bounds. Area pooling gives 24 × 12 contrast-normalized grayscale values plus log aspect ratio. For each class the trainer seeds up to one, three or five centroids by farthest-point sampling, then performs six assignment and update passes. It retains **4,200 prototypes**. This is a supervised visual classifier. It cannot spell novel words from individual characters.
5. Pick a distance cutoff on the 20 validation pages. The search maximizes the count of correct acceptances at approximately 98.5% minimum precision, with a fixed minimum margin of 17 over the next distinct label. The selected cost cutoff is **2,100**. Neither cost nor margin is a probability.
6. [Segment and recognize](../src/ocr.rs) the test pages and [score the full output](../training/evaluate.py). The Rust engine embeds the weights, so the browser, Python and native command use the same parameters. The general OCR model is separate.

## Reproduce the release

Use Rust 1.100.1, Python 3.12 and a Bash shell from the repository root. The script downloads the three listed PDFs to the ignored work directory, checks their hashes, prepares the data, trains, evaluates and compares the resulting model byte for byte. It leaves the shipped model unchanged. If a source has moved, place the matching original file in work and retry. Keep training files private and check permission before redistributing any source material.

```bash
python -m pip install -r training/requirements.txt
bash training/reproduce.sh
```

The local retraining check reproduced this SHA-256 for [lekha.bin](lekha.bin).

```text
2943a03ec91737e4fe3aae2a7b5fe76315ec5d34d46bb07dfab1e65bf113ef35
```

### Supply your own document

```bash
cargo build --locked --release
python training/pages.py book.pdf work/book --images --train-end 80 --val-end 90
rustc --edition=2024 -O training/train.rs -o work/train
work/train work/book/words.bin work/book.bin
```

This example expects more than 90 pages of selectable Preeti with recurring words, including enough eligible examples in each split. Change both page boundaries for your book. Use the external flag on separate evaluation books. Inspect the JSONL alignments manually, and keep duplicate editions and related records in a single split. Model deployment requires replacing the embedded model and rebuilding all targets. Keep the published benchmark tied to the original model.

### Inspect a reading

```python
from PIL import Image
import lipikhol as lk

im = Image.open("web/practice.png").convert("L")
result = lk.recognize(im.tobytes(), im.width, im.height)
for word in result["words"]:
    print(word["line"], word["bbox"], word["text"], word["margin"])
```

Each box contains left, top, width and height in input pixels. Lines start at zero. The reader accepts tightly packed 8-bit grayscale, 4 to 8,192 pixels per side, up to 16,777,216 pixels and 3,000 word candidates. The browser can export the active image or crop and text as a ZIP. Its JSONL label starts unverified. A manually corrected page still needs word alignment before this trainer can use it.

The practice sheet is fictional. [Its generator](../training/practice.py) requires ReportLab and a local Preeti font. No source PDF or legacy font binary is bundled with the model.
