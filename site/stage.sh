#!/usr/bin/env bash
# Prepara el sitio de Pages a partir de `site/` y de la marca de la app, sin
# tocar el build de Svelte ni el de Tauri. Uso: ./site/stage.sh [destino]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:-$root/.site-build}"

rm -rf "$out"
mkdir -p "$out/assets"

cp "$root/site/index.html" "$out/"
cp "$root/site/styles.css" "$out/"
cp "$root/site/main.js" "$out/"
cp "$root/site/404.html" "$out/"

# La marca es la de la app: una sola fuente de verdad, la misma que usan el
# favicon y los iconos del sistema.
cp "$root/static/brand/icon.svg" "$out/assets/icon.svg"

if [ -f "$root/site/og.png" ]; then
  cp "$root/site/og.png" "$out/assets/og.png"
else
  echo "aviso: falta site/og.png (la tarjeta social saldrá rota)" >&2
fi

touch "$out/.nojekyll"
echo "sitio listo en $out"
