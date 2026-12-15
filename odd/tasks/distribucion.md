# Distribución — que la app se encuentre

Trabajo paralelo a las tres fases (auditoría del 2026-12-07). Hoy hay `.deb`,
`.rpm`, AppImage, `.msi`, NSIS y APK. Falta todo lo que hace que alguien la
descubra e instale sin pelearse con el sistema.

## Specs

- **S1** Windows: manifiestos de winget y Scoop, actualizados en cada release.
- **S2** Linux: paquete en AUR y en Flathub, construidos desde el código.
- **S3** ZIP portable de Windows para quien no puede instalar.
- **S4** `SHA256SUMS` firmado con GPG y la clave pública en el repo.
- **S5** `scripts/bump.sh` actualiza los cinco sitios de versión
  (`package.json`, `package-lock.json` ×2, `tauri.conf.json`, `Cargo.toml`) y
  falla si queda uno atrás.
- **S6** Notas de release generadas desde `CHANGELOG.md`, sin escribir dos veces.

## Tasks

- T1 — S1 — Publicar winget y Scoop y automatizar su actualización — HECHO
- T2 — S2 — AUR y Flathub desde el código con sus manifiestos — HECHO
- T3 — S3 — ZIP portable de Windows en cada release — HECHO
- T4 — S4 — Firmar `SHA256SUMS` con GPG y publicar la clave — HECHO
- T5 — S5 — `scripts/bump.sh` para los cinco sitios de versión — HECHO
- T6 — S6 — Notas de release desde `CHANGELOG.md` — HECHO

## Log

- **L1** «mira lo que haremos, anota todo eso en tareas, para que entiendas como
  se toman mis tareas en cada aplicacion, busca Mihari, es mi app para ver mis
  tareas pendientes por favor, asi sabes como anotarlas y tenerlas, anotalas por
  ahora»
- **L2** `release.yml` construye deb/rpm/AppImage en Ubuntu 22.04 y msi/nsis en
  Windows, más el APK; sube `SHA256SUMS.txt` sin firmar.
- **L3** La versión vive en cinco archivos y ya está documentada como trampa en
  `AGENTS.md`; S5 la vuelve imposible de olvidar.
- **L4** Flathub exige construir desde el código con un manifiesto propio; es el
  trabajo más largo de este documento y el de mayor alcance en Linux.

- **L5** T5 implementada con `scripts/bump.sh`: valida semver, escribe
  `package.json`, `package-lock.json` (raíz y `packages[""]`),
  `tauri.conf.json` y el `version` de `[package]` en `Cargo.toml`, y después
  relee los cinco valores: si alguno no coincide, sale con error y los nombra.
  Probada en un árbol aparte: `1.0.1 → 9.9.9` solo tocó las cinco líneas (el
  lock no se reformateó), y falla con un JSON roto o un `[package]` sin
  `version`. `AGENTS.md` ya documenta el script.

- **L6** T6 implementada con `scripts/release-notes.sh <versión>`: imprime la
  sección del `CHANGELOG.md` hasta la siguiente cabecera y falla si no existe o
  está vacía. El job `release` la usa como `--notes-file` y cae en
  `--generate-notes` si la versión no tiene sección. Probado con `1.0.1` (sale
  solo su bloque, sin la siguiente versión), con `9.9.9` (error 1) y sin
  argumento (error 2).

- **L7** T3 implementada: el job de Windows copia el binario y `LICENSE` a
  `bundle/portable` antes de firmar (así `signtool` los firma), crea
  `Downlink_<versión>_x64-portable.zip` y lo sube con los instaladores. Se
  verificó descargando el artefacto del workflow: el ZIP existe y contiene
  `Downlink.exe` y `LICENSE.txt`.

- **L8** T1 implementada: `bucket/downlink.json` convierte este repo en bucket de
  Scoop (`scoop bucket add downlink https://github.com/SyberFoxx/downlink`). La
  v1.0.1 se instala extrayendo el NSIS con `#/dl.7z` (el ZIP portable no existía
  aún en esa release); `autoupdate` pasa a usar el ZIP portable y el hash de
  `SHA256SUMS.txt` desde la próxima. `packaging/winget/SyberFoxx/Downlink/1.0.1/`
  tiene los tres YAML con el NSIS y su SHA-256 real. Los cuatro JSON/YAML se
  validaron contra sus esquemas oficiales (Scoop `schema.json` y winget 1.10.0).
  `scripts/dist-manifests.py` regenera todos los manifiestos desde `dist/`; se
  probó en un árbol temporal con 9.9.9. El job `release` lo ejecuta y pushea a
  `main`; el job `winget` abre el PR con `WINGET_TOKEN` (la primera publicación
  es manual: `wingetcreate submit packaging/winget/...`, documentado en
  `docs/publicar.md`). No hay `scoop`/`winget` en Linux para instalar de verdad.

- **L9** T2 implementada: `packaging/aur/PKGBUILD` (+ `.SRCINFO` y `.desktop`)
  compila desde el tarball del tag con `npm ci` + `cargo build --release`.
  Probado con `makepkg` en CachyOS: salió `downlink-1.0.1-1-x86_64.pkg.tar.zst`
  (3,6 MB) con binario, `.desktop`, icono y licencia. Falló primero por el
  `-flto=auto` de `CFLAGS` de makepkg (ring quedaba en bitcode y no enlazaba):
  el PKGBUILD lo limpia. Dependencias comprobadas con `ldd` (se añadió
  `openssl`).

- **L10** Flathub: `packaging/flathub/` tiene el manifiesto
  `io.github.syberfoxx.Downlink.yaml` (GNOME 51; extensiones node22 y
  rust-stable de 26.08), `cargo-sources.json`/`node-sources.json` generados con
  los locks de v1.0.1 (1041 y 292 fuentes), `.desktop` y metainfo AppStream.
  Construido de verdad con `org.flatpak.Builder`: salió el binario en
  `/app/bin/downlink` (9,7 MB), `.desktop`, iconos 32/128 y metainfo, y el ref
  `app/io.github.syberfoxx.Downlink/x86_64/master` en el repo. Se añadieron
  `--share=network` y `--filesystem=xdg-download` a `finish-args`. El job
  `release` regenera los sources con los locks de cada versión y actualiza el
  tag del manifiesto; el envío a Flathub es un PR manual a `flathub/flathub`.

- **L11** T4 implementada: el job `release` importa `GPG_PRIVATE_KEY` en un
  `GNUPGHOME` temporal, firma `SHA256SUMS.txt` con la clave
  `12B7185EDAE26EAB2E8836B85D3CEB3BBDC0DAB2` y sube `SHA256SUMS.txt.asc` junto
  a las sumas. La clave pública quedó en `docs/downlink-gpg-key.asc` y el
  secreto se cargó en el repo. Probado en un `GNUPGHOME` temporal con la clave
  real (importar, firmar y `gpg --verify`).
