#!/usr/bin/env python3
"""Actualiza los manifiestos de distribución de una release.

Uso: scripts/dist-manifests.py --version X.Y.Z --dist dist [--date AAAA-MM-DD]

Lee los artefactos de `dist/` (los que sube `release.yml`) y reescribe:
  - bucket/downlink.json                  (Scoop)
  - packaging/winget/.../<versión>/       (winget: versión, instalador, locale)
  - packaging/aur/PKGBUILD y .SRCINFO     (AUR)
  - packaging/flathub/*.yaml              (Flathub: tag de la fuente y release)
  - packaging/flathub/*.metainfo.xml      (entrada de la versión en AppStream)

El hash del tarball de fuentes para AUR se descarga de la URL del tag; para
pruebas se puede pasar --source-sha256. Con --root se opera sobre otro árbol.
"""
from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import re
import shutil
import sys
import tempfile
import urllib.request
from pathlib import Path

REPO = "SyberFoxx/downlink"
REPO_URL = f"https://github.com/{REPO}"
FLATHUB_ID = "io.github.syberfoxx.Downlink"
WINGET_ID = "SyberFoxx.Downlink"


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def source_sha256(version: str, explicit: str | None, tar: Path | None) -> str:
    if explicit:
        return explicit.lower()
    if tar:
        return sha256(tar)
    url = f"{REPO_URL}/archive/refs/tags/v{version}.tar.gz"
    print(f"Descargando {url} para su SHA-256…", file=sys.stderr)
    with urllib.request.urlopen(url, timeout=120) as response:
        h = hashlib.sha256()
        for chunk in iter(lambda: response.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def update_scoop(root: Path, version: str, zip_hash: str) -> None:
    path = root / "bucket/downlink.json"
    manifest = json.loads(path.read_text())
    manifest["version"] = version
    arch = manifest["architecture"]["64bit"]
    arch["url"] = (
        f"{REPO_URL}/releases/download/v{version}/"
        f"Downlink_{version}_x64-portable.zip"
    )
    arch["hash"] = zip_hash
    path.write_text(json.dumps(manifest, indent=4, ensure_ascii=False) + "\n")


def update_winget(root: Path, version: str, setup_hash: str) -> None:
    folder = root / "packaging/winget/SyberFoxx/Downlink" / version
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{WINGET_ID}.yaml").write_text(f"""\
# yaml-language-server: $schema=https://aka.ms/winget-manifest.version.1.10.0.schema.json
PackageIdentifier: {WINGET_ID}
PackageVersion: {version}
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.10.0
""")
    (folder / f"{WINGET_ID}.installer.yaml").write_text(f"""\
# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer.1.10.0.schema.json
PackageIdentifier: {WINGET_ID}
PackageVersion: {version}
InstallerType: nullsoft
Installers:
  - Architecture: x64
    InstallerUrl: {REPO_URL}/releases/download/v{version}/Downlink_{version}_x64-setup.exe
    InstallerSha256: {setup_hash.upper()}
ManifestType: installer
ManifestVersion: 1.10.0
""")
    (folder / f"{WINGET_ID}.locale.en-US.yaml").write_text(f"""\
# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale.1.10.0.schema.json
PackageIdentifier: {WINGET_ID}
PackageVersion: {version}
PackageLocale: en-US
Publisher: Ramses Sotomayor
PublisherUrl: {REPO_URL}
PackageName: Downlink
PackageUrl: {REPO_URL}
License: MIT
LicenseUrl: {REPO_URL}/blob/main/LICENSE
ShortDescription: Download video and audio from more than 1800 sites
Description: Downlink downloads video and audio from YouTube, TikTok, Instagram and more than 1800 sites with a modern interface, quality selection, clip trimming, subtitles, volume normalization and re-download from history.
Moniker: downlink
Tags:
  - downloader
  - video
  - audio
  - yt-dlp
  - ffmpeg
ManifestType: defaultLocale
ManifestVersion: 1.10.0
""")


def update_aur(root: Path, version: str, tar_hash: str) -> None:
    folder = root / "packaging/aur"
    pkgbuild = folder / "PKGBUILD"
    text = pkgbuild.read_text()
    text = re.sub(r"(?m)^pkgver=.*$", f"pkgver={version}", text, count=1)
    desktop_hash = sha256(folder / "com.ramses.downlink.desktop")
    tar_url = f"$url/archive/refs/tags/v$pkgver.tar.gz"
    text, replaced = re.subn(
        r"(?ms)^source=\(.*?\)\nsha256sums=\(.*?\)",
        "source=(\"$pkgname-$pkgver.tar.gz::" + tar_url + "\"\n"
        "        'com.ramses.downlink.desktop')\n"
        f"sha256sums=('{tar_hash}'\n            '{desktop_hash}')",
        text,
        count=1,
    )
    if not replaced:
        raise SystemExit("PKGBUILD no tiene source/sha256sums como se esperaba")
    pkgbuild.write_text(text)

    # .SRCINFO con el mismo formato que `makepkg --printsrcinfo`.
    def info(name: str, value: str) -> str:
        return f"\t{name} = {value}"

    lines = [
        "pkgbase = downlink",
        info("pkgdesc", "Download video and audio from more than 1800 sites"),
        info("pkgver", version),
        info("pkgrel", "1"),
        info("url", REPO_URL),
        info("arch", "x86_64"),
        info("license", "MIT"),
        info("makedepends", "cargo"),
        info("makedepends", "npm"),
        info("makedepends", "pkgconf"),
        info("makedepends", "rust"),
        info("depends", "gtk3"),
        info("depends", "webkit2gtk-4.1"),
        info("depends", "libayatana-appindicator"),
        info("depends", "librsvg"),
        info("depends", "openssl"),
        info("depends", "hicolor-icon-theme"),
        info("source", f"downlink-{version}.tar.gz::{REPO_URL}/archive/refs/tags/v{version}.tar.gz"),
        info("source", "com.ramses.downlink.desktop"),
        info("sha256sums", tar_hash),
        info("sha256sums", desktop_hash),
        "",
        "pkgname = downlink",
        "",
    ]
    (folder / ".SRCINFO").write_text("\n".join(lines))


def update_flathub(root: Path, version: str, date: str) -> None:
    folder = root / "packaging/flathub"
    manifest = folder / f"{FLATHUB_ID}.yaml"
    text = manifest.read_text()
    text = re.sub(r"(?m)^(\s*tag:\s*)v\S+$", rf"\g<1>v{version}", text, count=1)
    manifest.write_text(text)

    metainfo = folder / f"{FLATHUB_ID}.metainfo.xml"
    xml = metainfo.read_text()
    if f'version="{version}"' not in xml:
        entry = (
            f'    <release version="{version}" date="{date}">\n'
            f'      <description><p>See CHANGELOG.md for details.</p></description>\n'
            f"    </release>\n"
        )
        xml, count = re.subn(r"(\s*<releases>\n)", rf"\g<1>{entry}", xml, count=1)
        if not count:
            raise SystemExit("metainfo.xml no tiene <releases>")
        metainfo.write_text(xml)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--version", required=True, help="versión semver sin la v")
    parser.add_argument("--dist", help="carpeta con los artefactos de la release")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    parser.add_argument("--source-sha256", help="hash del tarball de fuentes (AUR)")
    parser.add_argument("--source-tar", help="tarball local de fuentes (AUR)")
    parser.add_argument("--setup-sha256", help="hash del instalador NSIS (winget)")
    parser.add_argument("--zip-sha256", help="hash del ZIP portable (Scoop)")
    args = parser.parse_args()

    version = args.version
    if not re.fullmatch(r"\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?", version):
        print(f"«{version}» no es una versión semver (x.y.z).", file=sys.stderr)
        return 2

    root = Path(args.root).resolve()
    setup_hash = args.setup_sha256
    zip_hash = args.zip_sha256
    if not setup_hash or not zip_hash:
        if not args.dist:
            print("Falta --dist (o los hashes --setup-sha256/--zip-sha256).", file=sys.stderr)
            return 2
        dist = Path(args.dist)
        setup = dist / f"Downlink_{version}_x64-setup.exe"
        portable = dist / f"Downlink_{version}_x64-portable.zip"
        if not setup_hash:
            if not setup.is_file():
                print(f"Falta {setup}.", file=sys.stderr)
                return 1
            setup_hash = sha256(setup)
        if not zip_hash:
            if not portable.is_file():
                print(f"Falta {portable}.", file=sys.stderr)
                return 1
            zip_hash = sha256(portable)

    tar_hash = source_sha256(
        version, args.source_sha256, Path(args.source_tar) if args.source_tar else None
    )

    update_scoop(root, version, zip_hash)
    update_winget(root, version, setup_hash)
    update_aur(root, version, tar_hash)
    update_flathub(root, version, args.date)
    print(f"Manifiestos actualizados para {version}: Scoop, winget, AUR y Flathub.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
