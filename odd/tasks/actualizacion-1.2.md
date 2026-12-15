# Actualización y diagnóstico 1.2

Fase 2 de la auditoría de Downlink (2026-12-07). Hoy la app solo avisa que hay
una versión nueva y enlaza a GitHub; en Android hay que reinstalar a mano. Y
cuando algo falla, el usuario no tiene nada que mandar. Esto lo cierra.

## Specs

- **S1** Actualización automática en escritorio: `tauri-plugin-updater` contra
  las releases de GitHub, con descarga, verificación de firma, instalación y
  reinicio. Linux y Windows.
- **S2** El release publica `latest.json` firmado (minisign) junto a los
  instaladores; sin ese archivo la actualización automática no puede verificar.
- **S3** Android: el APK se actualiza desde la app con `PackageInstaller` y
  `REQUEST_INSTALL_PACKAGES`, comprobando versión y firma antes de instalar.
- **S4** Diagnóstico exportable: un botón «Copiar informe» con versiones de
  motores, sistema y las últimas 200 líneas de stderr de yt-dlp.
- **S5** Log estructurado a archivo con rotación (`tauri-plugin-log`); es la
  fuente del informe de S4 y sobrevive al cierre de la app.
- **S6** `--concurrent-fragments` configurable (por defecto 4) y visible en
  Ajustes; se mide el antes/después en una descarga de YouTube.

## Tasks

- T1 — S1 — Integrar `tauri-plugin-updater` con el canal de GitHub Releases — HECHO
- T2 — S2 — Generar `latest.json` firmado en `release.yml` con la clave de minisign — HECHO
- T3 — S5 — Log a archivo rotado y su ruta en Ajustes — HECHO
- T4 — S4 — Comando y botón «Copiar informe» con versiones y últimas 200 líneas — HECHO
- T5 — S6 — `--concurrent-fragments` en Ajustes con medición antes/después — HECHO
- T6 — S3 — Actualización del APK con `PackageInstaller`, verificando versión y firma — PENDIENTE

## Log

- **L1** «mira lo que haremos, anota todo eso en tareas, para que entiendas como
  se toman mis tareas en cada aplicacion, busca Mihari, es mi app para ver mis
  tareas pendientes por favor, asi sabes como anotarlas y tenerlas, anotalas por
  ahora»
- **L2** Hoy `app_update.rs` solo compara versiones y abre la release; no hay
  `tauri-plugin-updater` ni `latest.json` en `release.yml`.
- **L3** En Android no hay `REQUEST_INSTALL_PACKAGES` ni uso de
  `PackageInstaller`; la release solo enlaza al APK.
- **L4** `--concurrent-fragments` no aparece en `ytdlp.rs`; es la mejora de
  velocidad más grande que queda y no cambia el resultado del archivo.
- **L5** Depende de la fase 1 solo para publicar en el mismo release; el trabajo
  de código es independiente.

- **L6** T5 implementada: `Settings.concurrent_fragments` (1–16, por defecto 4)
  se pasa como `--concurrent-fragments`, se acota al guardar y se elige en
  Ajustes. Medido con un HLS de prueba de 30 s (YouTube exige cookies en esta
  máquina): 3.67 s con 1 fragmento y 4.34 s con 4 — el enlace ya iba a ~48 Mbps,
  así que el cuello era la red, no el servidor; la opción importa cuando el
  sitio limita por conexión.

- **L7** T3 implementada con `tauri-plugin-log`: `stdout` y
  `<log_dir>/downlink.log` con rotación `KeepOne` a 5 MB. Se registran el
  arranque y el fin/fallo de cada trabajo; el comando `log_file_path` expone la
  ruta y Ajustes la muestra (no en Android, donde no es accesible). Verificado
  en una ejecución aislada: el archivo se crea con la línea de arranque. Queda
  de base para el informe de T4.

- **L8** T4 implementada: `diagnostic_report` junta versión, sistema y
  arquitectura, versiones y origen de yt-dlp/ffmpeg, runtime JS, los ajustes
  activos (sin el proxy, que puede llevar credenciales, y sin cookies) y las
  últimas 200 líneas de `stderr` de yt-dlp desde un buffer en memoria
  (`informe.rs`). Ajustes lo copia con `tauri-plugin-clipboard-manager`. En una
  ejecución real, el portapapeles quedó con el informe completo.

- **L9** T1 implementada: `tauri-plugin-updater` registrado solo en escritorio,
  comando `install_app_update` (descarga, verifica la firma, instala y reinicia
  con `app.restart()`) con progreso por el evento `app-update`, y botón
  «Actualizar ahora» en «Acerca de» solo si `plugins.updater.pubkey` tiene clave
  pública (`app_update_auto`). Verificado de punta a punta con una clave de
  prueba y un `latest.json` local servido por HTTP: la app descargó el paquete,
  pasó la verificación minisign, sustituyó el AppImage indicado por `APPIMAGE`
  y lanzó el reinicio. Con la publicación real (`latest.json` del release y el
  `pubkey` de la clave del usuario) queda pendiente T2.

- **L10** T2 implementada: `scripts/latest-json.py` firma con minisign el
  AppImage y el instalador NSIS (`-t version:<v>`) y escribe `latest.json` con
  las plataformas `linux-x86_64` y `windows-x86_64`; el job `release` lo ejecuta
  antes de calcular `SHA256SUMS.txt` para que también entre en las sumas. La
  clave pública de `~/minisign.pub` quedó en `plugins.updater.pubkey` de
  `tauri.conf.json` y la privada se cargó en el secreto `MINISIGN_KEY`. Probado
  con los instaladores reales de v1.0.1: `minisign -Vm` verificó las dos firmas
  y el trusted comment lleva `version:1.0.1`. La release real que publique el
  `latest.json` será el próximo tag.
