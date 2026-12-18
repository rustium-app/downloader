#!/usr/bin/env python3
"""Writes THIRD-PARTY-NOTICES.txt: every crate built into Rustium Downloader for one target,
with its licence and the licence and notice files it ships.

    python scripts/third_party_notices.py --target x86_64-pc-windows-msvc --out target/release/THIRD-PARTY-NOTICES.txt

Reads `cargo metadata` (the crates must be downloaded: `cargo fetch` or a build does that).
Dev-only dependencies are left out. Identical licence texts are printed once, with the list of
crates that ship them.
"""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys

APP = "rustium-downloader"
LICENSE_NAME = re.compile(r"^(licen[cs]e|copying|notice|copyright|unlicense)([-_.].*)?$", re.I)
SKIP_DIRS = {"tests", "test", "benches", "examples", "target", ".git", "fuzz"}


def metadata(target):
    cmd = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target]
    out = subprocess.run(cmd, check=True, capture_output=True).stdout
    return json.loads(out.decode("utf-8"))


def shipped(meta):
    """Package ids reachable from the app over normal and build dependencies."""
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    root = next(p["id"] for p in meta["packages"] if p["name"] == APP)
    seen, todo = set(), [root]
    while todo:
        pid = todo.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for dep in nodes[pid]["deps"]:
            if any(k["kind"] != "dev" for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    return seen


def licence_files(pkg):
    root = os.path.dirname(pkg["manifest_path"])
    found = []
    if pkg.get("license_file"):
        path = os.path.join(root, pkg["license_file"])
        if os.path.isfile(path):
            found.append(path)
    for dirpath, dirnames, filenames in os.walk(root):
        rel = os.path.relpath(dirpath, root)
        depth = 0 if rel == "." else rel.count(os.sep) + 1
        # The package root and two levels below it (vendored C code keeps its licences there).
        dirnames[:] = [d for d in dirnames if d.lower() not in SKIP_DIRS and depth < 2]
        for name in sorted(filenames):
            path = os.path.join(dirpath, name)
            if LICENSE_NAME.match(name) and path not in found and os.path.getsize(path) < 512 * 1024:
                found.append(path)
    return root, found


MIT_TEXT = """Copyright (c) {who}

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the "Software"), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES
OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""

ZLIB_TEXT = """Copyright (c) {who}

This software is provided 'as-is', without any express or implied warranty. In no event will the
authors be held liable for any damages arising from the use of this software.

Permission is granted to anyone to use this software for any purpose, including commercial
applications, and to alter it and redistribute it freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the
   original software. If you use this software in a product, an acknowledgment in the product
   documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as
   being the original software.
3. This notice may not be removed or altered from any source distribution."""


def apache_text():
    """The Apache-2.0 text from this repository's LICENSE, with its appendix left blank."""
    here = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(here, "..", "LICENSE"), encoding="utf-8") as f:
        text = f.read()
    return re.sub(r"^Copyright 20\d\d The Rustium Downloader authors$",
                  "Copyright [yyyy] [name of copyright owner]", text, flags=re.M).strip()


def standard_text(pkg):
    """A standard licence text for a crate that ships none, under its first known licence."""
    expr = pkg.get("license") or ""
    who = ", ".join(a.split(" <")[0] for a in pkg.get("authors") or []) or f'the {pkg["name"]} authors'
    for spdx in re.findall(r"[A-Za-z0-9.\-]+", expr):
        if spdx == "MIT":
            return "MIT", MIT_TEXT.format(who=who)
        if spdx == "Apache-2.0":
            return "Apache-2.0", apache_text()
        if spdx == "Zlib":
            return "Zlib", ZLIB_TEXT.format(who=who)
    return None, None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--target", required=True, help="for example x86_64-pc-windows-msvc")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    meta = metadata(args.target)
    members = set(meta["workspace_members"])
    ids = shipped(meta) - members
    pkgs = sorted((p for p in meta["packages"] if p["id"] in ids), key=lambda p: (p["name"], p["version"]))

    texts = {}  # sha256 -> (text, [(crate, file)])
    rows = []
    for pkg in pkgs:
        label = f'{pkg["name"]} {pkg["version"]}'
        root, files = licence_files(pkg)
        rows.append((label, pkg.get("license") or "see licence file", pkg.get("repository") or "", len(files)))
        if not files:
            spdx, text = standard_text(pkg)
            if text:
                key = hashlib.sha256(text.encode()).hexdigest()
                texts.setdefault(key, (text, []))[1].append((label, f"standard {spdx} text; the package ships none"))
        for path in files:
            with open(path, encoding="utf-8", errors="replace") as f:
                text = f.read().replace("\r\n", "\n").strip()
            key = hashlib.sha256(text.encode()).hexdigest()
            texts.setdefault(key, (text, []))[1].append((label, os.path.relpath(path, root).replace(os.sep, "/")))

    with open(args.out, "w", encoding="utf-8", newline="\n") as out:
        out.write("Rustium Downloader: third-party notices\n")
        out.write("=" * 39 + "\n\n")
        out.write(f"Built for {args.target}. Rustium Downloader itself is under the Apache License 2.0\n")
        out.write("(LICENSE, NOTICE). It includes these open-source crates, each under its own licence.\n\n")
        for label, lic, repo, n in rows:
            note = "" if n else "  (the package ships no licence file: standard text below)"
            out.write(f"- {label}: {lic}{(' ' + repo) if repo else ''}{note}\n")
        out.write("\n\nLicence and notice texts\n" + "=" * 24 + "\n")
        for text, users in sorted(texts.values(), key=lambda t: t[1][0]):
            out.write("\n" + "-" * 78 + "\n")
            for label, name in users:
                out.write(f"{label} ({name})\n")
            out.write("-" * 78 + "\n\n" + text + "\n")
    print(f"{args.out}: {len(rows)} crates, {len(texts)} distinct texts", file=sys.stderr)


if __name__ == "__main__":
    main()
