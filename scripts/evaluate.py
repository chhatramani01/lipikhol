"""Compare all page text fields across installed Python and native Rust."""
from pathlib import Path
import argparse
import json
from statistics import median
import subprocess
import time
import lipikhol as lk
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("pdf", type=Path, nargs="+")
parser.add_argument("--runs", type=int, default=3)
args = parser.parse_args()
for pdf in args.pdf:
    samples = []
    for _ in range(args.runs):
        start = time.perf_counter()
        report = subprocess.check_output(["target/release/lipikhol", "--json", pdf])
        samples.append(time.perf_counter() - start)
    native = json.loads(report)
    pages = native["pages"]
    other = lk.extract(pdf)
    assert native["sha256"] == other["sha256"]
    assert [p["text"] for p in pages] == [p["text"] for p in other["pages"]]
    print(pdf.name, native["sha256"], len(pages), "pages,",
          sum(bool(p["text"]) for p in pages), "with text,",
          sum(bool(p["warnings"]) for p in pages), "flagged,",
          round(median(samples)*1000), "ms median")
