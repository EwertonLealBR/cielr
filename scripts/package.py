#!/usr/bin/env python3
"""Packs the archives of a release: the binary, the license and the licenses of what it contains.

Usage: scripts/package.py <cielr> <cielr.exe> <folder for the archives>
"""

import io
import json
import subprocess
import sys
import tarfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LICENSE_NAMES = ("licen", "unlicense", "copying", "copyright", "notice")


def output(*command):
    return subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout


def packages(target):
    """The packages in the binary for `target`, with those that only build it."""
    metadata = json.loads(output("cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target))
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    root = metadata["resolve"]["root"]
    found, waiting = set(), [root]
    while waiting:
        package = waiting.pop()
        if package not in found:
            found.add(package)
            waiting += [d["pkg"] for d in nodes[package]["deps"] if any(k["kind"] != "dev" for k in d["dep_kinds"])]
    return [p for p in metadata["packages"] if p["id"] in found - {root}]


def notices(target):
    parts = [(ROOT / "THIRD_PARTY_NOTICES").read_text()]
    for package in packages(target):
        folder = Path(package["manifest_path"]).parent
        texts = [f.read_text() for f in sorted(folder.iterdir()) if f.name.lower().startswith(LICENSE_NAMES)]
        if not texts:
            sys.exit(f"package: {package['name']} has no license file")
        title = f"{package['name']} {package['version']} ({package['license']})"
        parts.append("\n\n".join([f"{title}\n{'=' * len(title)}", *texts]))
    return "\n\n".join(parts).encode()


def contents(binary, target):
    rust = Path(output("rustc", "--print", "sysroot").strip()) / "share/doc/rust/COPYRIGHT-library.html"
    return {
        binary.name: binary.read_bytes(),
        "LICENSE": (ROOT / "LICENSE").read_bytes(),
        "THIRD_PARTY_NOTICES": notices(target),
        "RUST_LIBRARY_COPYRIGHT.html": rust.read_bytes(),
    }


linux, windows, folder = map(Path, sys.argv[1:])
folder.mkdir(parents=True, exist_ok=True)

with tarfile.open(folder / "cielr-linux-x86_64.tar.gz", "w:gz") as archive:
    for name, data in contents(linux, "x86_64-unknown-linux-musl").items():
        entry = tarfile.TarInfo(name)
        entry.size = len(data)
        entry.mode = 0o755 if name == linux.name else 0o644
        archive.addfile(entry, io.BytesIO(data))

with zipfile.ZipFile(folder / "cielr-windows-x86_64.zip", "w", zipfile.ZIP_DEFLATED) as archive:
    for name, data in contents(windows, "x86_64-pc-windows-gnu").items():
        archive.writestr(name, data)
