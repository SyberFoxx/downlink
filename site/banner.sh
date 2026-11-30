#!/usr/bin/env bash
# Renderiza la portada del README a docs/banner.png (1600×500).
#
# Necesita el arte de Recraft en `site/banner-art.webp` —sin texto, solo la
# textura— y Playwright con Chromium:
#   python3 -m pip install --user playwright && python3 -m playwright install chromium
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [ ! -f "$root/site/banner-art.webp" ]; then
  echo "falta site/banner-art.webp (el arte de fondo, sin texto)" >&2
  exit 1
fi

cp "$root/site/banner.html" "$work/index.html"
cp "$root/site/banner-art.webp" "$work/art.webp"
cp "$root/static/brand/icon.svg" "$work/icon.svg"

python3 - "$work" "$root/docs/banner.png" <<'PY'
import sys
from playwright.sync_api import sync_playwright

work, out = sys.argv[1], sys.argv[2]

with sync_playwright() as p:
    browser = p.chromium.launch()
    page = browser.new_page(viewport={"width": 1600, "height": 500}, device_scale_factor=1)
    page.goto(f"file://{work}/index.html", wait_until="load")
    page.wait_for_timeout(400)
    page.screenshot(path=out)
    browser.close()
print("banner.png listo")
PY

# Se renderiza a 1600×500 directamente. El README lo muestra a ~880 px, así que
# un original a 1x se reduce y queda nítido; a 2x el arte de Recraft se estiraría
# al doble y las líneas —que son todo el motivo— saldrían borrosas.

identify "$root/docs/banner.png" 2>/dev/null || true
