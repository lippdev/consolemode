"""Collect the actual Linux dependency graph and bundled license texts."""
import json
from pathlib import Path
import shutil
import sys

metadata = json.load(sys.stdin)
directory = Path(sys.argv[1])
packages = {p["id"]: p for p in metadata["packages"]}
nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
root = next(p for p in packages.values() if p["name"] == "cm-app")
seen = set()
queue = [root["id"]]
while queue:
    key = queue.pop()
    if key in seen:
        continue
    seen.add(key)
    for dep in nodes[key]["deps"]:
        if any(k["kind"] != "dev" for k in dep["dep_kinds"]):
            queue.append(dep["pkg"])

rows = []
for dep in sorted((packages[k] for k in seen if packages[k]["source"]), key=lambda p: (p["name"], p["version"])):
    name, version = dep["name"], dep["version"]
    repo = dep["repository"] or dep["homepage"] or f"https://crates.io/crates/{name}"
    rows.append(f"| {name} | {version} | {dep['license'] or 'See source'} | {repo} |")
    base = Path(dep["manifest_path"]).parent
    notices = set(base.glob("LICEN[CS]E*")) | set(base.glob("COPYING*")) | set(base.glob("NOTICE*"))
    if dep["license_file"]:
        notices.add(base / dep["license_file"])
    for source in sorted(notices):
        if source.is_file() and not source.is_symlink():
            dest = directory / "dependencies" / f"{name}-{version}"
            dest.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, dest / source.name)

(directory / "THIRD_PARTY_NOTICES.md").write_text(
    "# Console Mode for Linux\n\n"
    "GPUI and Material Symbols Rounded are covered by Apache-2.0. "
    "Console Mode Text and Console Mode Display are static instances derived from "
    "Source Sans 3 and Plus Jakarta Sans respectively, distributed under OFL-1.1. "
    "The statically linked SDL3 library uses the zlib license.\n\n"
    "| Rust dependency | Version | License | Source |\n"
    "| --- | --- | --- | --- |\n" + "\n".join(rows) + "\n",
    encoding="utf-8",
)
print(root["version"])
