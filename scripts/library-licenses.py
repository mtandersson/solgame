"""Print notices for the chosen target from Cargo metadata on stdin.

Include normal dependencies conservatively, including procedural macros.
Keep supplemental notices even when a crate offers alternative licences.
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


# Upstream files missing from published archives. See licenses/README.md.
NOTICES = {
    ("accesskit", "0.25.2"): "accesskit-unic.txt",
    ("accesskit_atspi_common", "0.21.2"): "accesskit-unic.txt",
    ("accesskit_consumer", "0.39.3"): "accesskit-unic.txt",
    ("accesskit_unix", "0.24.2"): "accesskit-unic.txt",
    ("quantette", "0.6.0"): "quantette.txt",
    ("unic-bidi", "0.9.0"): "accesskit-unic.txt",
    ("unic-char-property", "0.9.0"): "accesskit-unic.txt",
    ("unic-char-range", "0.9.0"): "accesskit-unic.txt",
    ("unic-common", "0.9.0"): "accesskit-unic.txt",
    ("unic-ucd-bidi", "0.9.0"): "accesskit-unic.txt",
    ("unic-ucd-version", "0.9.0"): "accesskit-unic.txt",
    ("associative-cache", "2.0.0"): "associative-cache.txt",
    ("base64-simd", "0.8.0"): "simd.txt",
    ("dwrote", "0.11.5"): "mpl-2.0.txt",
    ("icy_sixel", "0.5.1"): "icy-sixel.txt",
    ("malloc_buf", "0.0.6"): "malloc-buf.txt",
    ("piet", "0.8.0"): "piet.txt",
    ("vsimd", "0.8.0"): "simd.txt",
    ("xi-unicode", "0.3.0"): "xi-editor.txt",
}

# These have no licence file upstream either, only the name of the licence.
NO_FILE = {
    ("dispatch2", "0.3.1"),
    ("objc2", "0.6.5"),
    ("objc2-app-kit", "0.3.2"),
    ("objc2-core-foundation", "0.3.2"),
    ("objc2-encode", "4.1.0"),
    ("objc2-foundation", "0.3.2"),
    ("quad-rand", "0.2.3"),
}


def text(package):
    folder = Path(package["manifest_path"]).parent
    files = sorted(
        p for p in folder.iterdir()
        if p.is_file() and p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING"))
    )
    key = package["name"], package["version"]
    if not files and key in NOTICES:
        files.append(Path(__file__).parent / "licenses" / NOTICES[key])
    parts = [p.read_text(encoding="utf-8").strip() for p in files]
    if not parts and key in NO_FILE and "MIT" in package["license"]:
        authors = ", ".join(package["authors"]) or f"the authors of {package['repository']}"
        parts.append(f"MIT License\n\nCopyright (c) {authors}\n\n{MIT}")
    if not parts or not all(parts):
        sys.exit(f"No licence text for {package['name']} {package['version']}")
    notices = [p for p in folder.iterdir() if p.name.upper().startswith("NOTICE")]
    notices.extend(folder.glob("licenses/**/*"))
    parts.extend(p.read_text(encoding="utf-8").strip() for p in sorted(notices) if p.is_file())
    return "\n\n".join(parts)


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
    print("Solgame dependency notices for this target (including procedural macros).")
    for package in sorted((packages[i] for i in used), key=lambda p: (p["name"], p["version"])):
        # Solgame's own crates come without a source registry; the experimental vendored Miniquad is third-party.
        if package["source"] or package["name"] == "miniquad":
            title = f"{package['name']} {package['version']} ({package['repository']})"
            print(f"\n{'=' * 78}\n{title}\n{'=' * 78}\n\n{text(package).strip()}")


if __name__ == "__main__":
    main()
