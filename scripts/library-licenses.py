"""Print the licence texts of the libraries built into the browser version.

Reads `cargo metadata` on standard input. Of a choice of licences it prints the
MIT one where offered. Fails when a library brings no text, so none is missed.
"""
import json
import sys
from pathlib import Path

# Published without a licence file: the notice its Cargo.toml states, as MIT.
MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
"""


def text(package):
    folder = Path(package["manifest_path"]).parent
    files = sorted(
        path
        for path in folder.iterdir()
        if path.is_file() and path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING"))
    )
    if files:
        # False sorts first: MIT, then anything but Apache's text without names.
        best = min(files, key=lambda p: ("MIT" not in p.name, "APACHE" in p.name))
        # Some crates also pass on the terms of code they include.
        included = sorted(p for p in folder.glob("licenses/**/*") if p.is_file())
        return "\n\n".join(p.read_text(encoding="utf-8").strip() for p in [best, *included])
    if package["license"] == "MIT" and package["authors"]:
        return f"MIT License\n\nCopyright (c) {', '.join(package['authors'])}\n\n{MIT}"
    sys.exit(f"No licence text for {package['name']} {package['version']}")


def main():
    metadata = json.load(sys.stdin)
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    todo = [i for i, package in packages.items() if package["name"] == "solgame-app"]
    used = set()
    while todo:
        package = todo.pop()
        if package in used:
            continue
        used.add(package)
        todo += [
            dependency["pkg"]
            for dependency in nodes[package]["deps"]
            if any(kind["kind"] is None for kind in dependency["dep_kinds"])
        ]
    print("Libraries built into the browser version of Solgame, with their licences.")
    for package in sorted((packages[i] for i in used), key=lambda p: (p["name"], p["version"])):
        # Solgame's own crates come without a source registry.
        if package["source"]:
            title = f"{package['name']} {package['version']} ({package['repository']})"
            print(f"\n{'=' * 78}\n{title}\n{'=' * 78}\n\n{text(package).strip()}")


main()
