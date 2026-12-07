#!/usr/bin/env python3
"""Apply the LD Launcher patch bundle to a PRISTINE starling-0.9.0 source tree.

    python3 apply_ld_patch.py [ZIP] [DEST]

ZIP: path to starling-0.9.0.zip   (default: /home/user/starling/starling-0.9.0.zip)
DEST: where to extract+patch     (default: /home/user/starling/src)

If DEST/starling-0.9.0 already exists it is used as-is (re-applying is safe).
"""
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

BUNDLE = Path(__file__).resolve().parent / "files"
ZIP = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("/home/user/starling/starling-0.9.0.zip")
DEST = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("/home/user/starling/src")
TREE = DEST / "starling-0.9.0"

if not TREE.exists():
    print(f"Extracting {ZIP} -> {DEST}")
    DEST.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(ZIP) as z:
        z.extractall(DEST)
assert TREE.exists(), f"source tree not found at {TREE}"

n = 0
for src in sorted(BUNDLE.rglob("*")):
    if src.is_file():
        rel = src.relative_to(BUNDLE)
        dst = TREE / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, dst)
        n += 1
print(f"Applied {n} patched/new files into {TREE}")
print("Next: build with  python3 packaging/android/build_apk.py --abi arm64-v8a")
print("or push the tree to GitHub and run the 'ld-apk' workflow (see HUONG_DAN_BUILD_LD_LAUNCHER.md).")
