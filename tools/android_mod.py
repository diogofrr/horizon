#!/usr/bin/env python3
"""Makes a Rust mod run on the Android game (docs/android-mods.md).

A phone has no Rust compiler, so a native `.hmod` (Rust source, built by the PC launcher) can't
run there. The same source also builds to WebAssembly when it only uses the mod API, and the
Android game runs that. This tool gets a mod, says which kind it is, and builds the WebAssembly
one against this checkout:

    python3 tools/android_mod.py carryon                 # a mod of the Horizon registry, by id
    python3 tools/android_mod.py path/to/mod.hmod        # a package
    python3 tools/android_mod.py path/to/mod-folder      # a mod's source
    python3 tools/android_mod.py --check carryon         # only say whether it can run

The result is `target/android-mods/<id>.hmod`. A build runs the mod's own Rust (build scripts
and macros): convert only mods you trust.
"""
import argparse
import hashlib
import io
import re
import shutil
import stat
import subprocess
import sys
import tomllib
import urllib.error
import urllib.request
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "target" / "android-mods"
REGISTRY = "https://raw.githubusercontent.com/horizon-rust/horizon-mods/main/mods/{id}.toml"
RELEASE = "https://github.com/horizon-rust/horizon-mods/releases/download/{id}-{version}/{file}"
MANIFEST = "horizon-mod.toml"
API = "crates/horizon-mod-api"
MAX_PACKAGE = 64 << 20
MAX_UNPACKED = 512 << 20
MAX_FILES = 20_000

# `[native]` tables that edit the game's own source: there is no such thing in WebAssembly.
GAME_EDITS = ("mixin", "bridge", "state", "module", "loop")
# `[native]` permissions with no `[wasm]` counterpart: the mod builds, that feature refuses.
NATIVE_ONLY = ("world_control", "level_reset", "level_unload", "http", "websocket", "microphone")


class Refused(Exception):
    """The mod can't run on Android; the message says why."""


def kind(manifest: dict) -> str:
    """`content`, `wasm` (both run on a phone as they are) or `native` (needs this tool)."""
    if "wasm" in manifest:
        return "wasm"
    return "native" if "native" in manifest else "content"


def check(manifest: dict) -> list[str]:
    """Refuses a native mod WebAssembly can't express; returns warnings for the others."""
    native = manifest.get("native", {})
    edits = [name for name in GAME_EDITS if native.get(name)]
    if edits:
        tables = ", ".join(f"[[native.{name}]]" for name in edits)
        raise Refused(f"it edits the game's own source ({tables}), which only a PC build can do")
    return [
        f"it asks for `{name}`, which only native mods have: that part won't work"
        for name in NATIVE_ONLY
        if native.get(name)
    ]


def without_native(text: str) -> str:
    """The manifest's text without `[native]` and its subtables; the rest stays as written."""
    kept, dropping = [], False
    for line in text.splitlines(keepends=True):
        header = re.match(r"\s*\[\[?\s*([^\[\]]+?)\s*\]\]?\s*(?:#.*)?$", line)
        if header:
            dropping = re.split(r"\s*\.\s*", header.group(1))[0].strip("\"'") == "native"
        if not dropping:
            kept.append(line)
    result = "".join(kept)
    if "native" in tomllib.loads(result):
        raise Refused("its [native] table is written in a form this tool doesn't read")
    return result


def for_checkout(text: str, root: Path) -> str:
    """The mod's Cargo.toml with the SDK's crates taken from the checkout at `root`, as a
    workspace of its own (the mod is built in a folder inside the checkout)."""
    crates = (root / "crates").as_posix()
    text = re.sub(
        r"""(["'])(?:[^"'\n]*/)?\.horizon/sdk/api/crates/([\w-]+)/?\1""",
        lambda found: f'"{crates}/{found.group(2)}"',
        text,
    )
    # cargo-horizon-mod knows a mod that builds against the checkout by this dependency's name.
    text = re.sub(
        r"""(?m)^mod_api(\s*=\s*\{[^}\n]*)package\s*=\s*["']horizon-mod-api["']\s*,?\s*""",
        r"horizon-mod-api\1",
        text,
    )
    cargo = tomllib.loads(text)
    dependency = cargo.get("dependencies", {}).get("horizon-mod-api")
    path = dependency.get("path") if isinstance(dependency, dict) else None
    if path != f"{crates}/horizon-mod-api":
        raise Refused("its Cargo.toml doesn't take horizon-mod-api from .horizon/sdk, as the template does")
    if "workspace" not in cargo:
        text = text.rstrip("\n") + "\n\n[workspace]\n"
    return text


def fetch(url: str, limit: int) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "horizon-android-mod"})
    with urllib.request.urlopen(request, timeout=60) as response:
        data = response.read(limit + 1)
    if len(data) > limit:
        raise Refused(f"{url} is over {limit >> 20} MiB")
    return data


def from_registry(mod_id: str) -> bytes:
    """The registry's newest package of `mod_id`, checked against the entry's SHA-256."""
    try:
        entry = tomllib.loads(fetch(REGISTRY.format(id=mod_id), 1 << 20).decode())
    except urllib.error.HTTPError as error:
        if error.code == 404:
            raise Refused(f"the registry has no mod `{mod_id}`") from error
        raise
    if entry["kind"] not in ("mod", "native-mod"):
        raise Refused(f"`{mod_id}` is a {entry['kind']}, not a mod")
    # Newest first by date; records of one day keep the entry's own order.
    version = max(entry["versions"], key=lambda record: str(record["published"]))
    data = fetch(RELEASE.format(id=mod_id, version=version["version"], file=version["file"]), MAX_PACKAGE)
    digest = hashlib.sha256(data).hexdigest()
    if digest != version["sha256"]:
        raise Refused(f"the download's SHA-256 is {digest}, the registry says {version['sha256']}")
    return data


def unpack(data: bytes, into: Path) -> None:
    """Unpacks a package; a name that leaves the folder, a link or an oversized file refuses it."""
    with zipfile.ZipFile(io.BytesIO(data)) as package:
        entries = package.infolist()
        if len(entries) > MAX_FILES or sum(entry.file_size for entry in entries) > MAX_UNPACKED:
            raise Refused("the package is too big")
        for entry in entries:
            name = PurePosixPath(entry.filename)
            if name.is_absolute() or ".." in name.parts or re.search(r"[\\:]", entry.filename):
                raise Refused(f"the package holds an unsafe name: {entry.filename!r}")
            if stat.S_ISLNK(entry.external_attr >> 16):
                raise Refused(f"the package holds a link: {entry.filename!r}")
        for entry in entries:
            package.extract(entry, into)


def cargo_tool(root: Path) -> Path:
    """This checkout's cargo-horizon-mod: another version's std names wouldn't match the game's."""
    subprocess.run(["cargo", "build", "--locked", "-p", "cargo-horizon-mod"], cwd=root, check=True)
    suffix = ".exe" if sys.platform == "win32" else ""
    return root / "target" / "debug" / f"cargo-horizon-mod{suffix}"


def convert(source: Path, root: Path, out: Path) -> Path:
    """Builds the native mod in `source` (a scratch copy, edited in place) to `out`."""
    manifest = source / MANIFEST
    text = manifest.read_text(encoding="utf-8")
    mod_id = tomllib.loads(text)["id"]
    cargo = source / "Cargo.toml"
    if not cargo.is_file():
        raise Refused("it carries no Cargo.toml, so there is no source to build")
    manifest.write_text(without_native(text), encoding="utf-8", newline="\n")
    cargo.write_text(for_checkout(cargo.read_text(encoding="utf-8"), root), encoding="utf-8", newline="\n")
    subprocess.run([str(cargo_tool(root)), "horizon-mod", "build", "--wasm"], cwd=source, check=True)
    built = source / "target" / "horizon-mod" / f"{mod_id}.hmod"
    return Path(shutil.copyfile(built, out / f"{mod_id}.hmod"))


def main(arguments: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("mod", help="a registry mod's id, a .hmod file or a mod's folder")
    parser.add_argument("--check", action="store_true", help="only say whether it can run on Android")
    options = parser.parse_args(arguments)

    given = Path(options.mod)
    scratch = OUT / "source"
    if scratch.exists():
        shutil.rmtree(scratch)
    scratch.mkdir(parents=True)
    data = None
    try:
        if given.is_dir():
            skip = shutil.ignore_patterns("target", ".git", ".horizon")
            shutil.copytree(given, scratch, dirs_exist_ok=True, ignore=skip)
        else:
            if given.is_file():
                data = given.read_bytes()
            elif re.fullmatch(r"[a-z0-9_-]+", options.mod):
                data = from_registry(options.mod)
            else:
                raise Refused("no such file, folder or registry id")
            unpack(data, scratch)
        if not (scratch / MANIFEST).is_file():
            raise Refused(f"it has no {MANIFEST} (an old .hnmod? those need an Android library)")
        manifest = tomllib.loads((scratch / MANIFEST).read_text(encoding="utf-8"))
        sort = kind(manifest)
        warnings = check(manifest)
        needed = [
            name for name, value in manifest.get("dependencies", {}).items()
            if not (isinstance(value, dict) and value.get("optional"))
        ]
        if needed:
            warnings.append(f"it also needs these mods installed: {', '.join(needed)}")
        name = f"{manifest['name']} {manifest['version']}"
        for warning in warnings:
            print(f"warning: {name}: {warning}", file=sys.stderr)
        if options.check:
            print(f"{name}: " + ("can be converted" if sort == "native" else f"runs as it is ({sort})"))
            return 0
        if sort == "native":
            result = convert(scratch, ROOT, OUT)
        elif data is None:
            raise Refused(f"a {sort} mod's folder needs no conversion: pack it with `cargo horizon-mod build`")
        else:
            result = OUT / f"{manifest['id']}.hmod"
            result.write_bytes(data)
        print(f"{name}: {result}")
        return 0
    except Refused as why:
        print(f"error: {options.mod} can't run on Android: {why}", file=sys.stderr)
        return 1
    except subprocess.CalledProcessError as error:
        print(
            f"error: {options.mod} didn't build ({error.returncode}). If the errors above are about "
            "mod_api, the mod was made for another version of the game.",
            file=sys.stderr,
        )
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
