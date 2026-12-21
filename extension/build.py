"""Builds the Rustium Downloader extension.

    python extension/build.py [--out DIR]

Makes, in DIR (default: dist/extension at the repository root):
  chromium/   unpacked, for Chrome, Edge, Brave, Opera and Vivaldi (keeps the
              manifest "key", so the unpacked id matches CHROMIUM_IDS[0])
  firefox/    unpacked, for Firefox (about:debugging, Load Temporary Add-on)
  rustium-downloader-<version>-chromium.zip   store upload (Chrome Web Store,
              Edge Add-ons, Opera add-ons): no "key"; each store gives its own id
  rustium-downloader-<version>-firefox.zip    Firefox add-ons (AMO) upload
  release/    for the GitHub release, with names that stay the same, so
              .../releases/latest/download/<name> always works:
      rustium-downloader-extension.zip         the Chromium extension to add
              by hand (Load unpacked), WITH the manifest "key", so it gets the
              id the app's helper allows; the app saves the same files itself
      rustium-downloader-extension.zip.sha256  its SHA-256, as sha256sum prints it

The zips are reproducible: fixed file order and dates.
"""

import argparse
import hashlib
import json
import shutil
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SRC = HERE / "src"
FIXED_DATE = (2026, 1, 1, 0, 0, 0)


def manifest(kind: str, store: bool) -> dict:
    data = json.loads((HERE / f"manifest.{kind}.json").read_text(encoding="utf-8"))
    if store:
        data.pop("key", None)
    return data


def files() -> list[Path]:
    return sorted(p for p in SRC.rglob("*") if p.is_file())


def unpacked(kind: str, out: Path) -> Path:
    target = out / kind
    if target.exists():
        shutil.rmtree(target)
    for path in files():
        dest = target / path.relative_to(SRC)
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, dest)
    (target / "manifest.json").write_text(json.dumps(manifest(kind, store=False), indent=2) + "\n", encoding="utf-8")
    return target


def zipped(kind: str, out: Path, version: str, store: bool = True, name: str | None = None) -> Path:
    target = out / (name or f"rustium-downloader-{version}-{kind}.zip")
    entries = [("manifest.json", (json.dumps(manifest(kind, store=store), indent=2) + "\n").encode())]
    entries += [(p.relative_to(SRC).as_posix(), p.read_bytes()) for p in files()]
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, data in sorted(entries):
            info = zipfile.ZipInfo(name, FIXED_DATE)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            archive.writestr(info, data)
    return target


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", type=Path, default=HERE.parent / "dist" / "extension")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    versions = {manifest(k, False)["version"] for k in ("chromium", "firefox")}
    if len(versions) != 1:
        raise SystemExit(f"manifest versions differ: {sorted(versions)}")
    version = versions.pop()
    for kind in ("chromium", "firefox"):
        print("unpacked", unpacked(kind, args.out))
        print("zip     ", zipped(kind, args.out, version))
    release = args.out / "release"
    release.mkdir(exist_ok=True)
    by_hand = zipped("chromium", release, version, store=False, name="rustium-downloader-extension.zip")
    digest = hashlib.sha256(by_hand.read_bytes()).hexdigest()
    by_hand.with_name(by_hand.name + ".sha256").write_text(f"{digest}  {by_hand.name}\n", encoding="utf-8")
    print("release ", by_hand, digest)


if __name__ == "__main__":
    main()
