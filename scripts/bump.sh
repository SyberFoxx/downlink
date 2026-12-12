#!/usr/bin/env bash
# Sube la versión en los cinco sitios donde vive y falla si alguno se queda
# atrás. Uso: scripts/bump.sh 1.1.0
#
# Sitios: package.json, package-lock.json (raíz y packages[""]),
# src-tauri/tauri.conf.json y src-tauri/Cargo.toml. `Cargo.lock` lo refresca
# `cargo check`; el pie de la interfaz pide la versión al backend.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NUEVA="${1:-}"

if [[ -z "$NUEVA" ]]; then
  echo "Uso: $0 <version>   (por ejemplo: 1.1.0)" >&2
  exit 2
fi

python3 - "$ROOT" "$NUEVA" <<'PY'
import json
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
nueva = sys.argv[2]

if not re.fullmatch(r"\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?", nueva):
    print(f"«{nueva}» no es una versión semver (x.y.z).", file=sys.stderr)
    sys.exit(2)


def leer_json(relativa: str) -> tuple[Path, dict]:
    ruta = root / relativa
    if not ruta.is_file():
        print(f"Falta {relativa}.", file=sys.stderr)
        sys.exit(1)
    try:
        return ruta, json.loads(ruta.read_text())
    except json.JSONDecodeError as error:
        print(f"{relativa} no es un JSON válido: {error}", file=sys.stderr)
        sys.exit(1)


def escribir_json(ruta: Path, datos: dict) -> None:
    ruta.write_text(json.dumps(datos, ensure_ascii=False, indent=2) + "\n")


cambios: list[str] = []

# 1) package.json
ruta, datos = leer_json("package.json")
anterior = datos.get("version")
datos["version"] = nueva
escribir_json(ruta, datos)
cambios.append(f"package.json                {anterior} → {nueva}")

# 2) package-lock.json: la raíz y la entrada del propio paquete.
ruta, datos = leer_json("package-lock.json")
anterior = datos.get("version")
datos["version"] = nueva
paquete = datos.setdefault("packages", {}).setdefault("", {})
paquete["version"] = nueva
escribir_json(ruta, datos)
cambios.append(f"package-lock.json (×2)      {anterior} → {nueva}")

# 3) src-tauri/tauri.conf.json
ruta, datos = leer_json("src-tauri/tauri.conf.json")
anterior = datos.get("version")
datos["version"] = nueva
escribir_json(ruta, datos)
cambios.append(f"src-tauri/tauri.conf.json   {anterior} → {nueva}")

# 4) src-tauri/Cargo.toml: solo el `version` del bloque [package].
ruta = root / "src-tauri/Cargo.toml"
if not ruta.is_file():
    print("Falta src-tauri/Cargo.toml.", file=sys.stderr)
    sys.exit(1)
texto = ruta.read_text()
inicio = texto.find("[package]")
if inicio == -1:
    print("src-tauri/Cargo.toml no tiene bloque [package].", file=sys.stderr)
    sys.exit(1)
patron = re.compile(r'(?m)^version = "([^"]+)"', re.MULTILINE)
bloque = patron.search(texto, inicio)
if not bloque:
    print("No se encontró version en [package] de Cargo.toml.", file=sys.stderr)
    sys.exit(1)
anterior = bloque.group(1)
texto = texto[: bloque.start()] + f'version = "{nueva}"' + texto[bloque.end() :]
ruta.write_text(texto)
cambios.append(f"src-tauri/Cargo.toml        {anterior} → {nueva}")

# Verificación independiente: releer los cinco valores y exigir que coincidan.
encontrados: dict[str, str] = {}
_, datos = leer_json("package.json")
encontrados["package.json"] = str(datos.get("version"))
_, datos = leer_json("package-lock.json")
encontrados["package-lock.json"] = str(datos.get("version"))
encontrados["package-lock.json#packages"] = str(
    datos.get("packages", {}).get("", {}).get("version")
)
_, datos = leer_json("src-tauri/tauri.conf.json")
encontrados["src-tauri/tauri.conf.json"] = str(datos.get("version"))
texto = (root / "src-tauri/Cargo.toml").read_text()
inicio = texto.find("[package]")
bloque = patron.search(texto, inicio)
encontrados["src-tauri/Cargo.toml"] = bloque.group(1) if bloque else "(sin version)"

print("\n".join(cambios))
desajustes = {sitio: valor for sitio, valor in encontrados.items() if valor != nueva}
if desajustes:
    print("\nQuedó un sitio atrás:", file=sys.stderr)
    for sitio, valor in desajustes.items():
        print(f"  {sitio}: {valor} (debería ser {nueva})", file=sys.stderr)
    sys.exit(1)

print(f"\nOK: los 5 sitios dicen {nueva}.")
print("Añade la entrada en CHANGELOG.md y ejecuta `cargo check` para el lock.")
PY
