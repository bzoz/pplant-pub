# Zbiera licencje bibliotek, ktore trafiaja do programu. python tools/licencje.py cel plik
import json
import pathlib
import subprocess
import sys

target, out = sys.argv[1:]
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target]))
parts = []
for p in sorted(meta["packages"], key=lambda p: (p["name"], p["version"])):
    if p["source"] is None:
        continue
    home = pathlib.Path(p["manifest_path"]).parent
    files = sorted(f for f in home.iterdir() if f.is_file() and f.name.upper().startswith(("LICEN", "COPYING", "NOTICE", "UNLICENSE")))
    text = "\n\n".join(f.read_text("utf-8", "replace").strip() for f in files)
    parts.append(f"{'=' * 70}\n{p['name']} {p['version']}: {p['license']}\n{p['repository'] or ''}\n\n{text}\n")
assert len(parts) > 50, len(parts)
pathlib.Path(out).write_text("\n".join(parts), "utf-8")
print(len(parts), "bibliotek")
