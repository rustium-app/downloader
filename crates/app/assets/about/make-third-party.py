"""Writes third-party.txt: every crate built into Rustium Downloader on
Windows or a Mac, with its licence, one per line ("name version<TAB>licence").
Run from the repository after Cargo.lock changes:

    python crates/app/assets/about/make-third-party.py

Needs only cargo: it reads Cargo.lock and fetches the sources of crates not
yet on this computer (Mac-only ones on Windows), building nothing.
"""
import json
import pathlib
import subprocess

HERE = pathlib.Path(__file__).resolve().parent
TARGETS = ["x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-apple-darwin"]


def used(target):
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target],
        cwd=HERE, capture_output=True, text=True, encoding="utf-8", check=True,
    ).stdout
    meta = json.loads(out)
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    packages = {p["id"]: p for p in meta["packages"]}
    root = next(p["id"] for p in meta["packages"] if p["name"] == "rustium-downloader")
    seen, todo = set(), [root]
    while todo:
        pid = todo.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for dep in nodes[pid]["deps"]:
            # Build scripts and tests do not ship; normal dependencies do.
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    workspace = set(meta["workspace_members"])
    return {pid: packages[pid] for pid in seen if pid not in workspace}


def main():
    found = {}
    for target in TARGETS:
        found.update(used(target))
    lines = sorted(
        f"{p['name']} {p['version']}\t{p.get('license') or 'see its source'}"
        for p in found.values()
    )
    (HERE / "third-party.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines)} crates")


if __name__ == "__main__":
    main()
