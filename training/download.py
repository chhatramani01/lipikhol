"""Fetch only the public source revisions used for evaluation."""
from hashlib import sha256
import json
from pathlib import Path
import sys
import urllib.request


def download(root):
    root.mkdir(exist_ok=True, parents=True)
    index = json.loads(Path(__file__).with_name("sources.json").read_text())
    for name, source in index.items():
        path = root / name
        if path.exists():
            data = path.read_bytes()
        else:
            with urllib.request.urlopen(source["url"], timeout=90) as remote:
                data = remote.read(64 * 1024 * 1024 + 1)
        if sha256(data).hexdigest() != source["sha256"]:
            raise ValueError(f"{name} has changed. Check its source and split before use.")
        if not path.exists():
            path.write_bytes(data)
        print(name, len(data), "bytes verified", flush=True)


if __name__ == "__main__":
    download(Path(sys.argv[1] if len(sys.argv) > 1 else "work"))
