"""A local, page-aware Python API for LipiKhol's Rust engine."""
from __future__ import annotations
import argparse
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache
from importlib.resources import files
import json
from pathlib import Path
from . import sources
from .archive import Archive
from typing import Iterable, Iterator, Any
import wasmtime

__version__ = "0.3.0"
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
        raise ValueError("The Rust engine stopped. Check document integrity and size.") from error
    finally:
        store.close()
    if "error" in result:
        raise ValueError(result["error"])
    return result


def convert(text: str, font: str = "Preeti") -> str:
    """Convert a legacy string from a known font layout."""
    return _call(text.encode(), {"font": font})["text"]


def transform(text: str, mode: str) -> str:
    """Use Roman, Repair, PreetiOut, BS (to AD) or AD (to BS)."""
    return _call(text.encode(), {"font": mode})["text"]


def recognize(pixels: bytes, width: int, height: int) -> Report:
    """Lekha OCR on a tightly packed 8-bit grayscale scan. □ means unknown."""
    return _call(pixels, {"scan": [width, height]})


def extract_url(url: str, *, timeout: int = 25, **options) -> Report:
    """Fetch a public static article or file explicitly. Supply trusted URLs only."""
    data, name = sources.download(url, timeout)
    return extract(data, filename=name, **options)


def extract(source: Source, *, overrides: dict[str, str] | None = None,
            ocr: bool | str = False, lang: str = "nep+eng", engine: str = "tesseract", filename: str = "") -> Report:
    """Read a local document. Use filename= for raw text or HTML bytes.

    Font overrides map source family names to a decoder or 'keep'. ocr=True
    transcribes images and blank PDF pages. ocr='all' rescans all PDF pages.
    """
    if engine not in {"tesseract", "lekha"}:
        raise ValueError("Choose lekha or tesseract")
    if ocr not in (True, False, "all"):
        raise ValueError("ocr must be True, False or 'all'")
    if isinstance(source, bytes):
        data = source
    else:
        data = Path(source).read_bytes()
        filename = filename or Path(source).name
    if len(data) > 64 * 1024**2:
        raise ValueError("Input exceeds 64 MiB")
    image = (data.startswith((b"\x89PNG", b"\xff\xd8\xff", b"II*\x00", b"MM\x00*",
                              b"BM", b"GIF87a", b"GIF89a")) or data[8:12] == b"WEBP")
    if image:
        if not ocr:
            raise ValueError("Use ocr=True for image files")
        return sources.scan(data, lang, engine)
    result = _call(data, {"filename": filename, "overrides": overrides or {}})
    if ocr and (data.startswith(b"%PDF") or filename.lower().endswith(".pdf")):
        sources.scan_pdf(data, result, lang, ocr == "all", engine)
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
        if str(path).startswith(("https://", "http://")):
            return str(path).split("?")[0], extract_url(str(path), **options)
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
    parser.add_argument("files", nargs="*")
    parser.add_argument("--jsonl", action="store_true")
    parser.add_argument("--workers", type=int, default=1)
    parser.add_argument("--ocr", action="store_true")
    parser.add_argument("--map", action="append", default=[], metavar="F1=Preeti")
    parser.add_argument("--engine", choices=("lekha", "tesseract"), default="tesseract")
    parser.add_argument("--lang", default="nep+eng")
    parser.add_argument("--ocr-all", action="store_true")
    parser.add_argument("--archive", help="Save indexed results to a local SQLite file")
    parser.add_argument("--serve", metavar="DB", help="Open an archive on 127.0.0.1")
    parser.add_argument("--port", type=int, default=8721)
    args = parser.parse_args()
    if args.serve:
        from .server import serve
        serve(args.serve, args.port)
        return
    if not args.files:
        parser.error("Supply documents or --serve DB")
    if args.archive:
        with Archive(args.archive) as index:
            for source in args.files:
                parse = extract_url if source.startswith(("http://", "https://")) else extract
                doc = parse(source, ocr="all" if args.ocr_all else args.ocr, lang=args.lang, engine=args.engine,
                            overrides=dict(v.split("=", 1) for v in args.map))
                index.add(source.split("?")[0], doc)
        return
    import sys
    for row in corpus(args.files, workers=args.workers, ocr="all" if args.ocr_all else args.ocr, lang=args.lang, engine=args.engine,
                      overrides=dict(v.split("=", 1) for v in args.map)):
        if args.jsonl:
            print(json.dumps(row, ensure_ascii=False))
        else:
            print(row["text"], end="\n\f\n")
            for warning in row["warnings"]:
                print(f"{row['source']} p{row['page']} — {warning}", file=sys.stderr)
