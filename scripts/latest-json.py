#!/usr/bin/env python3
"""Genera `dist/latest.json` firmado para `tauri-plugin-updater`.

Firma con minisign el AppImage y el instalador NSIS de la versión y escribe el
manifiesto que lee la app en `releases/latest/download/latest.json`.

Uso: scripts/latest-json.py --version X.Y.Z --dist dist --key minisign.key [--notes-file notas.md]
"""
from __future__ import annotations

import argparse
import base64
import datetime
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO_URL = "https://github.com/SyberFoxx/downlink"
LINUX_PLATFORM = "linux-x86_64"
WINDOWS_PLATFORM = "windows-x86_64"


def sign_minisign(file: Path, key: Path, version: str) -> str:
    """Firma `file` y devuelve la firma minisign codificada en base64 (formato de Tauri)."""
    with tempfile.TemporaryDirectory() as tmp:
        sig = Path(tmp) / "sig.minisig"
        subprocess.run(
            [
                "minisign",
                "-S",
                "-m",
                str(file),
                "-s",
                str(key),
                "-x",
                str(sig),
                "-t",
                f"version:{version}",
                "-q",
            ],
            check=True,
        )
        return base64.b64encode(sig.read_bytes()).decode()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--version", required=True, help="versión semver sin la v")
    parser.add_argument("--dist", required=True, help="carpeta con los instaladores")
    parser.add_argument("--key", required=True, help="clave privada de minisign")
    parser.add_argument("--notes-file", help="notas de la release (texto plano)")
    parser.add_argument(
        "--output",
        help="ruta de salida (por defecto, <dist>/latest.json)",
    )
    args = parser.parse_args()

    version = args.version
    if not re.fullmatch(r"\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?", version):
        print(f"«{version}» no es una versión semver.", file=sys.stderr)
        return 2
    key = Path(args.key)
    if not key.is_file():
        print(f"No existe la clave de minisign: {key}", file=sys.stderr)
        return 1
    dist = Path(args.dist)
    appimage = dist / f"Downlink_{version}_amd64.AppImage"
    nsis = dist / f"Downlink_{version}_x64-setup.exe"
    for file in (appimage, nsis):
        if not file.is_file():
            print(f"Falta el instalador {file}", file=sys.stderr)
            return 1

    notes = ""
    if args.notes_file:
        notes = Path(args.notes_file).read_text(encoding="utf-8").strip()
    base = f"{REPO_URL}/releases/download/v{version}"
    manifest = {
        "version": version,
        "notes": notes,
        "pub_date": datetime.datetime.now(datetime.timezone.utc).strftime(
            "%Y-%m-%dT%H:%M:%SZ"
        ),
        "platforms": {
            LINUX_PLATFORM: {
                "signature": sign_minisign(appimage, key, version),
                "url": f"{base}/{appimage.name}",
            },
            WINDOWS_PLATFORM: {
                "signature": sign_minisign(nsis, key, version),
                "url": f"{base}/{nsis.name}",
            },
        },
    }
    output = Path(args.output) if args.output else dist / "latest.json"
    output.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")
    print(f"latest.json escrito en {output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
