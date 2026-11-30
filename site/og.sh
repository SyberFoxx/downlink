#!/usr/bin/env bash
# Renderiza la tarjeta social a site/og.png (1200×630).
#
# Necesita Playwright con Chromium:
#   python3 -m pip install --user playwright && python3 -m playwright install chromium
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# La tarjeta usa la marca real, así que se sirve igual que el sitio: un
# directorio con og.html y assets/icon.svg al lado.
cp "$root/site/og.html" "$work/index.html"
mkdir -p "$work/assets"
cp "$root/static/brand/icon.svg" "$work/assets/icon.svg"

python3 - "$work" "$root/site/og.png" <<'PY'
import sys
from playwright.sync_api import sync_playwright

work, out = sys.argv[1], sys.argv[2]

with sync_playwright() as p:
    browser = p.chromium.launch()
    page = browser.new_page(viewport={"width": 1200, "height": 630}, device_scale_factor=2)
    page.goto(f"file://{work}/index.html", wait_until="load")
    page.wait_for_timeout(300)
    page.screenshot(path=out)
    browser.close()
print("og.png listo")
PY

# Se guarda a 2x para que se vea nítida en pantallas densas; el tamaño que se
# declara en las meta etiquetas sigue siendo 1200×630.
if command -v magick >/dev/null 2>&1; then
  magick "$root/site/og.png" -resize 1200x630 "$root/site/og.png"
elif command -v convert >/dev/null 2>&1; then
  convert "$root/site/og.png" -resize 1200x630 "$root/site/og.png"
fi

identify "$root/site/og.png" 2>/dev/null || true
