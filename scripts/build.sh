#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --profile wasm --lib --target wasm32-unknown-unknown
mkdir -p site/vendor/{fonts,ocr} site/licenses
cp -R web/. site/
touch site/.nojekyll
cp target/wasm32-unknown-unknown/wasm/lipikhol.wasm site/
cp site/lipikhol.wasm python/lipikhol/
cp LICENSE licenses/*.txt site/licenses/
N=node_modules
cp "$N"/pdfjs-dist/build/{pdf,pdf.worker}.min.mjs site/vendor/
cp -R "$N"/pdfjs-dist/{standard_fonts,wasm} site/vendor/
cp "$N"/fflate/esm/browser.js site/vendor/zip.mjs
cp "$N"/tesseract.js/dist/{worker.min.js,tesseract.esm.min.js,*.LICENSE.txt} site/vendor/ocr/
cp "$N"/tesseract.js-core/tesseract-core-lstm.wasm.js site/vendor/ocr/
for lang in nep eng;do
 cp "$N"/@tesseract.js-data/$lang/4.0.0_best_int/$lang.traineddata.gz site/vendor/ocr/
done
for pkg in tesseract.js tesseract.js-core pdfjs-dist fflate @fontsource-variable/{inter,noto-sans-devanagari,source-serif-4};do
 cp "$N/$pkg"/LICENSE* "site/licenses/${pkg##*/}.txt"
done
cp "$N"/@fontsource-variable/inter/files/inter-latin-wght-normal.woff2 site/vendor/fonts/inter.woff2
cp "$N"/@fontsource-variable/noto-sans-devanagari/files/noto-sans-devanagari-devanagari-wght-normal.woff2 site/vendor/fonts/noto.woff2
for style in normal italic; do
 cp "$N"/@fontsource-variable/source-serif-4/files/source-serif-4-latin-standard-$style.woff2 site/vendor/fonts/serif-$style.woff2
done
