# Contributing

Send a short failing string, its source font and expected Unicode, or a synthetic minimal PDF. Avoid posting private documents, unlicensed fonts or identifying information. Check each correction with a reader who knows the language. Record any ambiguous numbers separately.

Run the [build and test steps](README.md#build-and-test). The optional OCR browser test uses `SCAN=/path/to/file.pdf npx playwright test` with an image-only Nepali first page. To refresh desktop and mobile screenshots, use `PREVIEW=1 npx playwright test` and encode the resulting PNG files as WebP. Set `CHROMIUM_PATH` to a compatible browser executable if needed.

Regenerate the synthetic PDF with `python scripts/sample.py` using ReportLab and pypdf. No proprietary fonts are required.

Before releasing, update versions and the wheel URLs, rerun `npm run build` to refresh the bundled Wasm, and build the new wheel using `python -m pip wheel --no-deps . -w wheels`. Verify it in a clean virtual environment. Never replace an existing version with different bytes. A release must retain the upstream mapping notices.

Run **python scripts/licenses.py** with the locked Rust dependencies available when updating the dependency graph. Refresh the license bundle before building the site and wheel. Validate font changes against more than a single keyboard row. For the extended browser suite set **IMAGE_TEST** to a readable Nepali PNG or JPEG.
