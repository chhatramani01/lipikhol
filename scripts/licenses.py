"""Snapshot source locations and notices for dependencies compiled for the browser."""
from collections import defaultdict
from pathlib import Path
import subprocess
import json

metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--format-version=1", "--locked",
    "--filter-platform", "wasm32-unknown-unknown",
]))
notices = defaultdict(list)
lines = ["Rust dependency notices", "", "Exact source archives for the unmodified packages", ""]
for pkg in metadata["packages"]:
    if pkg["name"] == "lipikhol":
        continue
    key = pkg['name'] + " " + pkg["version"]
    lines.append(f'{key} | {pkg["license"]} | https://crates.io/api/v1/crates/{pkg["name"]}/{pkg["version"]}/download')
    path = Path(pkg["manifest_path"]).parent
    for item in sorted(path.iterdir()):
        if item.is_file() and item.name.upper().startswith(("LICENSE", "COPYING", "NOTICE")):
            notice = item.read_text(errors="replace").strip()
            notices[notice].append(key)
lines += ["", "The packages above remain available under their respective licenses.",
          "The MPL 2.0 terms also apply to selectors. The Apache 2.0 terms",
          "are included for packages that offer Apache 2.0 as an option.", ""]
for body, names in notices.items():
    lines.extend([", ".join(names), "", body, ""])
Path("licenses/Rust-dependencies.txt").write_text("\n".join(s.rstrip() for line in lines for s in line.split("\n")), encoding="utf8")
