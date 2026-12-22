#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python training/download.py work
cargo build --release --locked
python training/pages.py work/court.pdf work/court --images
for doc in film parsa; do
    python training/pages.py "work/$doc.pdf" "work/$doc" --images --external
done
rustc --edition=2024 -O training/train.rs -o work/train
work/train work/court/words.bin work/lekha.bin work/film/words.bin work/parsa/words.bin
python training/evaluate.py work/court work/film work/parsa
cmp work/lekha.bin models/lekha.bin
echo "Trained model matches the shipped bytes."
