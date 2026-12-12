#!/usr/bin/env bash
# Imprime la sección de `CHANGELOG.md` de una versión, para usarla tal cual como
# notas de la release. Uso: scripts/release-notes.sh 1.0.1
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="${1:-}"

if [[ -z "$VERSION" ]]; then
  echo "Uso: $0 <version>   (por ejemplo: 1.0.1)" >&2
  exit 2
fi

python3 - "$ROOT" "$VERSION" <<'PY'
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
version = sys.argv[2]

changelog = root / "CHANGELOG.md"
if not changelog.is_file():
    print("Falta CHANGELOG.md.", file=sys.stderr)
    sys.exit(1)

texto = changelog.read_text(encoding="utf-8")
# Desde la cabecera «## [x.y.z]» hasta la siguiente cabecera «## [».
patron = re.compile(
    r"(?ms)^## \[{}\]\s*[^\n]*\n(.*?)(?=^## \[|\Z)".format(re.escape(version))
)
bloque = patron.search(texto)
if not bloque:
    print(f"CHANGELOG.md no tiene una sección para {version}.", file=sys.stderr)
    sys.exit(1)

cuerpo = bloque.group(1).strip()
if not cuerpo:
    print(f"La sección de {version} está vacía.", file=sys.stderr)
    sys.exit(1)

print(cuerpo)
PY
