"""A local, page-aware Python API for LipiKhol's Rust engine."""
from __future__ import annotations
import argparse
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache
from importlib.resources import files
import json
from pathlib import Path
import subprocess
from typing import Iterable, Iterator, Any
import wasmtime

__version__ = "0.1.0"
Source = str | Path | bytes
Report = dict[str, Any]


@lru_cache(maxsize=1)
def _engine():
    config = wasmtime.Config()
    config.cranelift_opt_level = "none"
    engine = wasmtime.Engine(config)
    module = wasmtime.Module(engine, files(__package__).joinpath("lipikhol.wasm").read_bytes())
    return engine, module


def _call(data: bytes, options: dict) -> Report:
    header = json.dumps(options).encode()
    length = len(data) + len(header)
    if len(data) > 64 * 1024**2 or len(header) > 1024**2:
        raise ValueError("Input larger than 64 MiB or options larger than 1 MiB")
    engine, module = _engine()
    # Independent stores make sharing the compiled module across threads safe.
    store = wasmtime.Store(engine)
    store.set_limits(memory_size=768 * 1024**2)
    try:
        exports = wasmtime.Instance(store, module, []).exports(store)
        memory = exports["memory"]
        ptr = exports["reserve"](store, length)
        memory.write(store, header, ptr)
        if data:
            memory.write(store, data, ptr + len(header))
        size = exports["run"](store, len(header))
        start = exports["result"](store)
        result = json.loads(memory.read(store, start, start + size))
    except wasmtime.Trap as error:
        raise ValueError("The Rust engine stopped. Check PDF integrity and size.") from error
    finally:
        store.close()
    if "error" in result:
        raise ValueError(result["error"])
    return result


def convert(text: str, font: str = "Preeti") -> str:
    """Convert a legacy string from a known font layout."""
    return _call(text.encode(), {"font": font})["text"]


def extract(source: Source, *, overrides: dict[str, str] | None = None,
            ocr: bool = False, lang: str = "nep+eng") -> Report:
    """Extract text, original runs, coordinates, warnings and input SHA-256.

    Pass overrides={'F1':'Preeti'} for a known mislabelled font or 'keep'
    to disable a match. With ocr=True, try Tesseract on empty pages only.
    """
    data = source if isinstance(source, bytes) else Path(source).read_bytes()
    result = _call(data, {"overrides": overrides or {}})
    if ocr and any(not p["text"] for p in result["pages"]):
        import pypdfium2 as pdfium
        from io import BytesIO
        with pdfium.PdfDocument(data) as doc:
            for page in result["pages"]:
                if page["text"]:
                    continue
                handle = doc[page["number"] - 1]
                width, height = handle.get_size()
                bitmap = handle.render(scale=min(3.0, 3500 / max(width, height)))
                buf = BytesIO()
                bitmap.to_pil().save(buf, format="PNG")
                bitmap.close()
                handle.close()
                process = subprocess.run(["tesseract", "stdin", "stdout", "-l", lang],
                                         input=buf.getvalue(), capture_output=True, timeout=120,
                                         check=True)
                text = process.stdout.decode().strip()
                if text:
                    page["text"] = text
                    page["ocr"] = lang
                    page["warnings"] = ["OCR transcription. Verify names, dates and numbers."]
    return result


def text(source: Source, **options) -> str:
    """Return plain text with a form-feed between original pages."""
    return "\n\f\n".join(p["text"] for p in extract(source, **options)["pages"])


def corpus(paths: Iterable[str | Path], *, workers: int = 1, **options) -> Iterator[Report]:
    """Yield page records in input order, keeping repeated source pages.

    Processor errors are raised rather than dropping a document silently.
    """
    if workers < 1 or workers > 16:
        raise ValueError("workers must be 1–16")
    if options.get("ocr") and workers > 1:
        raise ValueError("For PDFium OCR, use workers=1")
    _engine()
    def parse(path):
        return Path(path).name, extract(path, **options)
    # Keep at most 'workers' reports in memory even on pre-3.14 Python.
    from itertools import islice
    items = iter(paths)
    with ThreadPoolExecutor(max_workers=workers) as pool:
        while group := list(islice(items, workers)):
            for name, report in pool.map(parse, group):
                for p in report["pages"]:
                    yield {"source": name, "sha256": report["sha256"], "page": p["number"],
                           "text": p["text"], "warnings": p["warnings"], "ocr": p.get("ocr")}


def main() -> None:
    """Command-line interface installed with the wheel."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="+", type=Path)
    parser.add_argument("--jsonl", action="store_true")
    parser.add_argument("--workers", type=int, default=1)
    parser.add_argument("--ocr", action="store_true")
    parser.add_argument("--map", action="append", default=[], metavar="F1=Preeti")
    args = parser.parse_args()
    import sys
    for row in corpus(args.files, workers=args.workers, ocr=args.ocr,
                      overrides=dict(v.split("=", 1) for v in args.map)):
        if args.jsonl:
            print(json.dumps(row, ensure_ascii=False))
        else:
            print(row["text"], end="\n\f\n")
            for warning in row["warnings"]:
                print(f"{row['source']} p{row['page']} — {warning}", file=sys.stderr)
