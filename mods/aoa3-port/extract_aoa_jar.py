#!/usr/bin/env python3
"""Extract assets from an Advent of Ascension (AoA) jar into the Horizon mod directory.

Usage:
    python3 extract_aoa_jar.py path/to/aoa3.jar [output_dir]

The output_dir defaults to the current directory and should point at the
mod root (the folder that contains assets/ and data/).  Files are written
under assets/aoa3/ inside that directory.
"""

import os
import sys
import zipfile

ASSET_PREFIX = "assets/aoa3/"

CATEGORIES = [
    ("textures",    (".png", ".mcmeta")),
    ("models",      (".json",)),
    ("blockstates", (".json",)),
    ("geo",         (".json",)),
    ("animations",  (".json",)),
    ("sounds",      (".ogg", ".fsb")),
]

SKIP_PREFIXES = ("META-INF/",)
SKIP_EXTENSIONS = (".class", ".java", ".kt", ".MF", ".SF", ".RSA")


def should_extract(name: str) -> bool:
    if any(name.startswith(p) for p in SKIP_PREFIXES):
        return False
    if any(name.endswith(ext) for ext in SKIP_EXTENSIONS):
        return False
    if not name.startswith(ASSET_PREFIX):
        return False
    rel = name[len(ASSET_PREFIX):]
    if not rel or rel.endswith("/"):
        return False
    return True


def categorize(name: str) -> str:
    rel = name[len(ASSET_PREFIX):]
    for cat, _exts in CATEGORIES:
        if rel.startswith(cat + "/"):
            return cat
    return "other"


def main() -> None:
    if len(sys.argv) < 2:
        print("Usage: python3 extract_aoa_jar.py <jar_path> [output_dir]")
        sys.exit(1)

    jar_path = sys.argv[1]
    output_dir = sys.argv[2] if len(sys.argv) > 2 else "."

    if not os.path.isfile(jar_path):
        print(f"Error: '{jar_path}' not found.")
        sys.exit(1)

    counts: dict[str, int] = {}
    errors: list[str] = []

    with zipfile.ZipFile(jar_path, "r") as zf:
        entries = [e for e in zf.namelist() if should_extract(e)]
        print(f"Found {len(entries)} asset files in jar.")

        for entry in entries:
            cat = categorize(entry)
            dest = os.path.join(output_dir, entry)
            dest_dir = os.path.dirname(dest)

            try:
                os.makedirs(dest_dir, exist_ok=True)
                data = zf.read(entry)
                with open(dest, "wb") as f:
                    f.write(data)
                counts[cat] = counts.get(cat, 0) + 1
            except Exception as exc:
                errors.append(f"  {entry}: {exc}")

    print("\n=== Extraction Summary ===")
    total = 0
    for cat in [c for c, _ in CATEGORIES] + ["other"]:
        n = counts.get(cat, 0)
        if n:
            print(f"  {cat:15s} {n:>5d} files")
            total += n
    print(f"  {'TOTAL':15s} {total:>5d} files")

    if errors:
        print(f"\n{len(errors)} errors:")
        for e in errors:
            print(e)

    print(f"\nAssets written to: {os.path.abspath(os.path.join(output_dir, ASSET_PREFIX))}")


if __name__ == "__main__":
    main()
