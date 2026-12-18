# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Baut und prüft das lokal signierte ARM64-Testpaket für Android."""

import argparse
import os
import platform
import subprocess
import tempfile
import tomllib
import zipfile
from pathlib import Path
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target"
OUT = TARGET / "android"
SDK = Path(os.environ.get("ANDROID_HOME", TARGET / "android-sdk")).resolve()
NDK = Path(os.environ.get("ANDROID_NDK_HOME", SDK / "ndk/30.0.16248370")).resolve()
TOOLS = SDK / "build-tools/37.0.0"
PLATFORM = SDK / "platforms/android-37.2/android.jar"
MANIFEST = ROOT / "crates/android/AndroidManifest.xml"
TRIPLE = "aarch64-linux-android"
LIB = "liboeffi_android.so"


def run(*args, **kwargs):
    subprocess.run(args, cwd=ROOT, check=True, **kwargs)


def build(api, drive):
    host = {"Darwin": "darwin-x86_64", "Linux": "linux-x86_64"}[platform.system()]
    tools = NDK / "toolchains/llvm/prebuilt" / host / "bin"
    linker = tools / f"{TRIPLE}{api}-clang"
    for path in (linker, PLATFORM, TOOLS / "aapt2"):
        if not path.is_file():
            raise SystemExit(f"Android-Werkzeug fehlt: {path} (siehe README.md)")
    env = dict(os.environ, CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=str(linker))
    run("cargo", "build", "--release", "--locked", "-p", "oeffi-android",
        *(["--features", "android-messfahrt"] if drive else []),
        "--target", TRIPLE, "--target-dir", TARGET, env=env)
    library = TARGET / TRIPLE / "release" / LIB
    symbols = subprocess.check_output(
        [tools / "llvm-nm", "-D", "--defined-only", library], text=True)
    for symbol in ("android_main", "ANativeActivity_onCreate"):
        if symbol not in symbols.split():
            raise RuntimeError(f"Android-Einstieg fehlt: {symbol}")
    headers = subprocess.check_output([tools / "llvm-readelf", "-lW", library], text=True)
    segments = [line.split() for line in headers.splitlines() if line.lstrip().startswith("LOAD ")]
    if not segments or any(int(segment[-1], 0) < 16 * 1024 for segment in segments):
        raise RuntimeError("Die Bibliothek unterstützt keine 16-KiB-Speicherseiten")
    return library


def icon(work):
    svg = ROOT / "assets/bus/oeffi-arcade.svg"
    png = work / "mipmap-xxxhdpi/oeffi.png"
    png.parent.mkdir()
    if platform.system() == "Darwin":
        run("sips", "-s", "format", "png", "-z", "192", "192", svg, "--out", png)
    else:
        run("rsvg-convert", "-w", "192", "-h", "192", "-o", png, svg)
    run(TOOLS / "aapt2", "compile", png, "-o", work / "icon.zip")
    return work / "icon.zip"


def files(directory):
    for path in sorted((ROOT / directory).rglob("*")):
        relative = path.relative_to(ROOT)
        if "target" in relative.parts or any(p.startswith(".") for p in relative.parts):
            continue
        if path.is_file():
            yield relative


def package(work, library, api, drive):
    run("javac", "--release", "17", "-classpath", PLATFORM, "-d", work,
        MANIFEST.with_name("ArcadeActivity.java"))
    run(TOOLS / "d8", "--release", "--lib", PLATFORM, "--min-api", api,
        "--output", work, work / "xyz/gehri/oeffi_arcade/ArcadeActivity.class")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    apk = work / "paket.apk"
    manifest = MANIFEST
    if drive:
        # Eigene App-ID, damit die Messfahrt die spielbare App und ihre Daten unberührt lässt.
        manifest = work / "AndroidManifest.xml"
        tree = ElementTree.parse(MANIFEST)
        root = tree.getroot()
        namespace = "http://schemas.android.com/apk/res/android"
        ElementTree.register_namespace("android", namespace)
        android = "{" + namespace + "}"
        app = root.find("application")
        activity = app.find("activity")
        package_id = root.attrib["package"]
        root.set("package", package_id + ".messfahrt")
        app.set(android + "label", "Öffi Messfahrt")
        name = activity.attrib[android + "name"]
        if name.startswith("."):
            activity.set(android + "name", package_id + name)
        tree.write(manifest, encoding="utf-8", xml_declaration=True)
    run(TOOLS / "aapt2", "link", "-I", PLATFORM, "--manifest", manifest,
        "--version-name", version, "-o", apk, icon(work))
    with zipfile.ZipFile(apk, "a", compression=zipfile.ZIP_DEFLATED) as archive:
        archive.write(work / "classes.dex", "classes.dex")
        archive.write(library, f"lib/arm64-v8a/{LIB}", compress_type=zipfile.ZIP_STORED)
        for path in files("assets"):
            archive.write(ROOT / path, str(path))
        sources = ["Cargo.toml", "Cargo.lock", ".cargo/config.toml", "LICENSE",
                   "README.md", "VERGLEICH.md", "vergleich.html"]
        for directory in ("src", "tests", "crates"):
            sources.extend(files(directory))
        sources.extend(path.relative_to(ROOT) for path in (ROOT / "tools").glob("*.py"))
        for path in sources:
            archive.write(ROOT / path, f"quelltext/{path}")
    aligned = work / "ausgerichtet.apk"
    run(TOOLS / "zipalign", "-P", "16", "4", apk, aligned)
    return aligned


def sign(work, package, drive):
    # Der lokale Testschlüssel mit Android-Standardpasswort bleibt unter target/.
    key = OUT / "debug.keystore"
    if not key.exists():
        run("keytool", "-genkeypair", "-keystore", key, "-storepass", "android",
            "-keypass", "android", "-alias", "androiddebugkey", "-keyalg", "RSA",
            "-keysize", "3072", "-validity", "10000", "-dname", "CN=Android Debug")
        key.chmod(0o600)
    signed = work / ("oeffi-messfahrt-arm64.apk" if drive else "oeffi-arcade-arm64.apk")
    run(TOOLS / "apksigner", "sign", "--ks", key, "--ks-pass", "pass:android",
        "--v4-signing-enabled", "false", "--out", signed, package)
    run(TOOLS / "apksigner", "verify", "--verbose", signed)
    run(TOOLS / "zipalign", "-c", "-P", "16", "4", signed)
    with zipfile.ZipFile(signed) as archive:
        for path in files("assets"):
            if archive.read(str(path)) != (ROOT / path).read_bytes():
                raise RuntimeError(f"Abweichende Datei im APK: {path}")
    return signed.replace(OUT / signed.name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--messfahrt", action="store_true", help="Separate App für eine automatische 13A-Messfahrt bauen")
    drive = parser.parse_args().messfahrt
    api = ElementTree.parse(MANIFEST).find("uses-sdk").attrib[
        "{http://schemas.android.com/apk/res/android}minSdkVersion"]
    library = build(api, drive)
    OUT.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUT) as directory:
        work = Path(directory)
        print(sign(work, package(work, library, api, drive), drive))


if __name__ == "__main__":
    main()
