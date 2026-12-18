# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Baut die lokal signierte macOS-App mit SDL3, Modellen und Quelltext."""

import plistlib
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target"
NAME = "Öffi Arcade"
IDENTIFIER = "xyz.gehri.oeffi-arcade"


def run(*args):
    subprocess.run(args, cwd=ROOT, check=True)


def bundle_sdl(exe, resources):
    libraries = subprocess.check_output(["otool", "-L", exe], text=True)
    paths = [line.strip().split(" (compatibility")[0] for line in libraries.splitlines()[1:]]
    external = [p for p in paths if not p.startswith(("/System/", "/usr/lib/"))]
    if len(external) != 1 or not Path(external[0]).name.startswith("libSDL3."):
        raise RuntimeError(f"Nur SDL3 als externe Bibliothek erwartet, gefunden {external}")
    sdl = Path(external[0])
    frameworks = resources.parent / "Frameworks"
    frameworks.mkdir()
    shutil.copy2(sdl, frameworks / sdl.name)
    shutil.copy2(sdl.resolve().parents[1] / "LICENSE.txt", resources / "SDL3-LICENSE.txt")
    run("install_name_tool", "-change", sdl, f"@loader_path/../Frameworks/{sdl.name}", exe)


def icon(work, resources):
    icons = work / "Oeffi.iconset"
    icons.mkdir()
    for size in (16, 32, 128, 256, 512):
        for scale, suffix in ((1, ""), (2, "@2x")):
            pixels = str(size * scale)
            path = icons / f"icon_{size}x{size}{suffix}.png"
            run("sips", "-s", "format", "png", "-z", pixels, pixels,
                "assets/bus/oeffi-arcade.svg", "--out", path)
    run("iconutil", "-c", "icns", "-o", resources / "Oeffi.icns", icons)


def build(work, package):
    app = work / f"{NAME}.app"
    contents = app / "Contents"
    exe = contents / "MacOS" / package["name"]
    exe.parent.mkdir(parents=True)
    shutil.copy2(TARGET / "release" / exe.name, exe)
    resources = contents / "Resources"
    resources.mkdir()
    for directory in ("assets", "src", "tests", "crates"):
        shutil.copytree(ROOT / directory, resources / directory,
                        ignore=shutil.ignore_patterns(".DS_Store", "target"))
    for file in ("LICENSE", "Cargo.toml", "Cargo.lock", "README.md", "VERGLEICH.md",
                 "vergleich.html", ".cargo/config.toml", *(ROOT / "tools").glob("*.py")):
        original = ROOT / file
        dest = resources / original.relative_to(ROOT)
        dest.parent.mkdir(exist_ok=True)
        shutil.copy2(original, dest)
    bundle_sdl(exe, resources)
    icon(work, resources)
    (contents / "Info.plist").write_bytes(plistlib.dumps({
        "CFBundleIdentifier": IDENTIFIER,
        "CFBundleExecutable": exe.name,
        "CFBundleName": NAME,
        "CFBundlePackageType": "APPL",
        "CFBundleIconFile": "Oeffi.icns",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleShortVersionString": package["version"],
        "CFBundleVersion": "1",
        "NSHighResolutionCapable": True,
        "LSApplicationCategoryType": "public.app-category.games",
        "LSSupportsGameMode": True,
    }))
    run("codesign", "--force", "--sign", "-", app)
    run("codesign", "--verify", "--deep", "--strict", app)
    return app


def main():
    package = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]
    out = TARGET / "macos"
    dest = out / f"{NAME}.app"
    if dest.exists():
        info = plistlib.loads((dest / "Contents/Info.plist").read_bytes())
        if dest.is_symlink() or info.get("CFBundleIdentifier") != IDENTIFIER:
            raise RuntimeError(f"Unbekannte App unter {dest}")
    run("cargo", "build", "--release", "--locked", "--target-dir", TARGET)
    out.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out) as folder:
        work = Path(folder)
        app = build(work, package)
        previous = work / "Bisher.app"
        if dest.exists():
            dest.rename(previous)
        try:
            app.rename(dest)
        except OSError:
            if previous.exists():
                previous.rename(dest)
            raise
    print(dest)


if __name__ == "__main__":
    main()
