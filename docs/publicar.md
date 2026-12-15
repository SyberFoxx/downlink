# Publicar una versión de Downlink

Checklist corta para que publicar no dependa de recordar el orden.

## Una sola vez: la firma del APK

El job `APK — Android arm64` firma solo si existen estos secretos en el
repositorio (Settings → Secrets and variables → Actions):

| Secreto | Qué es |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | `base64 -w0 downlink-release.keystore` |
| `ANDROID_KEYSTORE_PASSWORD` | contraseña del almacén |
| `ANDROID_KEY_ALIAS` | alias de la clave |
| `ANDROID_KEY_PASSWORD` | contraseña de la clave |

Sin ellos Gradle genera un APK **sin firmar**, que Android no instala: el
workflow lo detecta y **no lo publica** (mejor una release sin APK que una con
un archivo que no abre). Android tampoco acepta una actualización firmada con
otra clave, así que el keystore se genera una vez y se guarda.

## Una sola vez: la firma de Windows

El job de Windows firma los `.msi` y el `.exe` de NSIS solo si existen estos
secretos en el repositorio:

| Secreto | Qué es |
|---|---|
| `WINDOWS_CERTIFICATE_BASE64` | el `.pfx` del certificado en base64 |
| `WINDOWS_CERTIFICATE_PASSWORD` | contraseña del `.pfx` |

## Una sola vez: las firmas de actualización y de las sumas

| Secreto | Qué es |
|---|---|
| `MINISIGN_KEY` | contenido de la clave privada de minisign (la que coincide con `plugins.updater.pubkey` de `tauri.conf.json`) |
| `GPG_PRIVATE_KEY` | clave privada GPG exportada en ASCII (`gpg --export-secret-keys --armor <huella>`) |

El job `release` usa `MINISIGN_KEY` para firmar el AppImage y el NSIS y publicar
`latest.json` (el que lee la actualización automática), y `GPG_PRIVATE_KEY` para
crear `SHA256SUMS.txt.asc`. La clave pública GPG que hay que importar para
verificar está en `docs/downlink-gpg-key.asc`:

```bash
gpg --import docs/downlink-gpg-key.asc
gpg --verify SHA256SUMS.txt.asc SHA256SUMS.txt
```

En Linux: `base64 -w0 certificado.pfx`. En Windows:
`[Convert]::ToBase64String([IO.File]::ReadAllBytes("certificado.pfx"))`.

Sin ellos el release sigue igual que el APK sin firmar, pero SmartScreen muestra
«Editor desconocido» en cada instalación. Hace falta un certificado de una CA
(OV o EV); uno autofirmado no cambia nada, Windows lo sigue marcando como
desconocido. Con OV la reputación se gana con el tiempo; con EV es inmediata.

## Distribución (Scoop, winget, AUR y Flathub)

Los manifiestos viven en el repo y el job `release` los actualiza solo en cada
tag con `scripts/dist-manifests.py`:

| Canal | Dónde | Publicación |
|---|---|---|
| **Scoop** | `bucket/downlink.json` | Este repo es el bucket: `scoop bucket add downlink https://github.com/SyberFoxx/downlink` y `scoop install downlink`. El manifiesto tiene `checkver`/`autoupdate` contra las releases |
| **winget** | `packaging/winget/SyberFoxx/Downlink/<versión>/` | La primera vez hay que abrir el PR a microsoft/winget-pkgs (`wingetcreate submit packaging/winget/SyberFoxx/Downlink/<versión>`). Después, el job `winget` lo hace con `WINGET_TOKEN` (PAT con permiso sobre el fork de winget-pkgs) |
| **AUR** | `packaging/aur/` (`PKGBUILD`, `.SRCINFO`, `.desktop`) | Con el secreto `AUR_SSH_KEY` (clave privada SSH de la cuenta AUR) el job `release` hace push a `ssh://aur@aur.archlinux.org/downlink.git`. Sin la clave, copiá los tres archivos al repo de AUR a mano |
| **Flathub** | `packaging/flathub/` | Abrí un PR a `flathub/flathub` (rama `new-pr`) con el manifiesto, `cargo-sources.json`, `node-sources.json`, el `.desktop` y el `.metainfo.xml`. La actualización de cada release en Flathub también es un PR a su repo de la app |

Secretos opcionales: `AUR_SSH_KEY` y `WINGET_TOKEN`. Si faltan, el release sigue
y solo avisa.

Los sources de Flathub dependen de los locks; el job `release` los regenera
automáticamente con `flatpak-cargo-generator.py` y `flatpak-node-generator`
antes de actualizar el manifiesto. Para hacerlo a mano:

```bash
python3 flatpak-cargo-generator.py src-tauri/Cargo.lock -o packaging/flathub/cargo-sources.json
flatpak-node-generator npm package-lock.json -o packaging/flathub/node-sources.json
```

## Cada versión

0. **Mirar la auditoría de dependencias**: el job ignora una lista concreta de
   avisos transitivos (Tauri/GTK y reqwest) que este repo no puede arreglar por
   su cuenta. Si aparece uno **nuevo**, el CI falla: tratalo antes de publicar.
1. **Mergear los PRs** en `main`.
2. **Subir la versión** con `scripts/bump.sh X.Y.Z` y añadir la entrada del
   CHANGELOG:
   - `CHANGELOG.md` → mover `[Sin publicar]` a `[X.Y.Z] - AAAA-MM-DD`

   La versión de la interfaz **no** se escribe a mano: el pie de la barra
   lateral la pide al backend (`app_version`), así que basta con `Cargo.toml`.
3. **Chequeos** (los mismos del CI):
   ```bash
   npm ci && npm run check && npm test && npm run build
   cd src-tauri && cargo fmt --all -- --check && cargo clippy --all-targets -- -D warnings && cargo test
   ```
4. **Probar el workflow sin publicar**: Actions → *Release* → *Run workflow*.
   Es la verificación real del job de Android: en esta máquina no hay JDK, SDK ni
   NDK. Mirá que `APK — Android arm64` termine verde y que el artefacto
   `instaladores-Android` tenga un `.apk`.
5. **Taguear**:
   ```bash
   git tag -a v1.0.0 -m "Downlink 1.0.0"
   git push origin v1.0.0
   ```
6. **Verificar la release**: `.deb`, `.rpm`, AppImage, `.msi`, NSIS, **APK** y
   `SHA256SUMS.txt`. El APK tiene que estar entre los assets, no solo como
   artefacto del run.

## Qué pasa después

- La **actualización automática** de escritorio lee `latest.json` de la última
  release y verifica la firma con `plugins.updater.pubkey` de `tauri.conf.json`.
  Mientras no exista `latest.json` o el `pubkey` esté vacío, la app solo muestra
  el enlace a GitHub (es lo que cierra la tarea T2 de `actualizacion-1.2.md`).
- El **aviso de versión nueva** de la app compara su versión con el tag de la
  última release. Si tagueaste `v1.0.0` con el binario en `0.10.4`, la app va a
  avisar «hay una versión nueva» para siempre: **la versión del binario y el tag
  tienen que coincidir**.
- **AppImage**: el usuario descarga y reemplaza el archivo. Configuración, cola e
  historial viven en `~/.config/<bundle-id>/` y no se tocan.
- **APK**: con la misma clave se instala encima y conserva los datos. Con otra
  clave, Android exige desinstalar (se pierden cola, historial y ajustes).

## Si algo falla

- El job `release` tiene `needs: [bundle, android]`: **un APK roto bloquea la
  publicación de los instaladores de escritorio**. Si el problema es solo de
  Android y querés publicar igual, quitá `android` de `needs` en un commit
  aparte y volvé a taguear.
- La caché de los motores (`motores-android-<hash>-r28`) se invalida sola cuando
  cambia `scripts/android-engine.sh`. Si el job tarda una hora, es la primera
  ejecución tras ese cambio.
- Si el APK falla en «Run android-actions/setup-android» con «Failed to find
  package 'tools'», es que volvió el `packages` por defecto de la acción: tiene
  que decir `packages: platform-tools`.
- Para rehacer una release: borrar el tag (`git tag -d v1.0.0 && git push
  origin :refs/tags/v1.0.0`), corregir y volver a taguear. Si la release existe,
  el workflow la actualiza con `gh release upload --clobber`, pero los assets
  viejos que ya no se generen quedan.
