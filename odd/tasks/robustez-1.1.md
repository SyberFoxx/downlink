# Robustez 1.1 — cerrar las heridas

Fase 1 de la auditoría de Downlink (2026-12-07). Nada de esto es cosmético: son
los fallos que hacen que la app parezca rota en Android 13+, Windows y Linux.
Cada tarea se cierra con su prueba en la plataforma que nombra, no con lectura
de código.

## Specs

- **S1** Android 13+: `POST_NOTIFICATIONS` declarado en el manifest y pedido en
  runtime; la notificación de «Descarga completada» y la de fallo se ven en la
  bandeja. La del servicio en primer plano sigue funcionando como hoy.
- **S2** Windows: los instaladores `.msi` y `.exe` van firmados; SmartScreen no
  muestra «Editor desconocido» al ejecutarlos.
- **S3** Instancia única: abrir la app dos veces enfoca la ventana existente en
  vez de crear una cola paralela que escriba el mismo `queue.json`.
- **S4** CSP real en `tauri.conf.json`: `default-src 'self'` y solo lo mínimo que
  la app necesita (miniaturas remotas, IPC). No queda `"csp": null`.
- **S5** La URL se pasa después de `--` y como último argumento; ninguna cadena
  del usuario puede interpretarse como opción de yt-dlp.
- **S6** Windows: `--windows-filenames` y `--trim-filenames` acotado; un título
  largo no rompe el límite de 260 caracteres ni la descarga.
- **S7** Reintento automático con espera creciente (2 intentos: 2 s y 8 s) en
  errores transitorios de red o 403; mientras tanto el estado dice que reintenta.
- **S8** Android: se pide una vez la exclusión de optimización de batería, con una
  explicación de por qué, para que Doze no corte descargas largas.
- **S9** Android: el share intent acepta `SEND_MULTIPLE` y `VIEW` de `http` y
  `https`, así un enlace del navegador se puede abrir «con Downlink».
- **S10** El historial conserva la descarga anterior al repetir la misma URL; no
  se reemplaza la entrada vieja.
- **S11** Tests de integración de la cola contra un `yt-dlp` falso: arrancar,
  pausar, cancelar, reintentar y restaurar la cola al abrir.
- **S12** Tests de frontend para `options.ts` (mapeo puro de opciones) y para los
  formateadores; no dependen del DOM.
- **S13** `SettingsView.svelte` partida por secciones y los tests de `ytdlp.rs`
  movidos a `tests/`; ningún archivo de producción pasa de ~800 líneas.
- **S14** Los overrides `DOWNLINK_YTDLP` y `DOWNLINK_FFMPEG` mandan también al
  lanzar el motor, no solo al informar del origen en Ajustes: descargas y
  sondeos usan el binario que el usuario indicó.

## Tasks

- T1 — S1 — Declarar `POST_NOTIFICATIONS` y pedir el permiso en runtime al arrancar — HECHO
- T2 — S2 — Firmar `.msi` y `.exe` con `signtool`: el paso y los secretos ya están, falta comprar y cargar el certificado — PENDIENTE
- T3 — S3 — Añadir `tauri-plugin-single-instance` y enfocar la ventana existente — HECHO
- T4 — S4 — Escribir la CSP mínima que la app cumple y verificarla con la app abierta — HECHO
- T5 — S5 — Poner `--` antes de la URL en descarga y sondeo; test que lo fija — HECHO
- T6 — S6 — Añadir `--windows-filenames` y `--trim-filenames`; probar un título largo en Windows — HECHO
- T7 — S7 — Reintento con espera creciente para errores transitorios y estado «reintentando» en la fila — HECHO
- T8 — S8 — Pedir la exclusión de batería en Android, una sola vez y con explicación — HECHO
- T9 — S9 — `SEND_MULTIPLE` y filtro `VIEW` http/https en el manifest y en `MainActivity` — HECHO
- T10 — S10 — Cambiar la deduplicación del historial para no perder la entrada anterior — HECHO
- T11 — S11 — Arnés de integración con `yt-dlp` falso para los cinco comandos de cola — HECHO
- T12 — S12 — Tests de `options.ts` y de los formateadores — HECHO
- T13 — S13 — Partir `SettingsView` por secciones y mover tests de `ytdlp.rs` a `tests/` — HECHO
- T14 — S1 — Probar la notificación de fin en un Android 13+ real — HECHO
- T15 — S14 — Hacer que `ytdlp_command()` respete `DOWNLINK_YTDLP`; test del orden override → gestionado → incluido — HECHO

## Log

- **L1** «mira lo que haremos, anota todo eso en tareas, para que entiendas como
  se toman mis tareas en cada aplicacion, busca Mihari, es mi app para ver mis
  tareas pendientes por favor, asi sabes como anotarlas y tenerlas, anotalas por
  ahora»
- **L2** La auditoría del 2026-12-07 encontró 11 hallazgos con evidencia
  (`archivo:línea`): notificaciones Android 13+, firma Windows, instancia única,
  CSP nula, URL sin `--`, límite de ruta en Windows, falta de
  `--concurrent-fragments`, sin reintento automático, batería en Android, share
  intent limitado y deduplicación del historial por URL.
- **L3** Convención de Mihari (`internal/tasks/tasks.go`): cuenta lo que está bajo
  `## Tasks` y termina en `HECHO`/`DONE`/`SHIPPED` o `PENDIENTE`/`TODO`, más los
  checkboxes sueltos. Por eso cada tarea cierra con `— PENDIENTE` y no se usan
  checkboxes en Specs ni en Log.
- **L4** Orden de ejecución: esta fase va antes que `actualizacion-1.2.md` y
  `producto-1.3.md`. `distribucion.md` puede correr en paralelo.

- **L5** T1 implementada: `POST_NOTIFICATIONS` en el manifest y
  `MainActivity.requestNotificationPermission()` en `onCreate`. Compila en el
  target de Android; **no hay dispositivo ni emulador conectado**, así que verla
  en la bandeja queda como T14.
- **L6** T3 implementada con `tauri-plugin-single-instance` 2.5.5, registrado
  como primer plugin y solo en escritorio. Medido en Linux: la segunda instancia
  sale con código 0 y `hyprctl` sigue contando una sola ventana.
- **L7** T4 implementada con `script-src 'self'`: Tauri añade los nonces/hashes
  de los scripts inline al compilar. Verificado en pantalla con el AppImage
  recién compilado: la vista renderiza, el IPC responde y la cola se restauró.
- **L8** T2 queda a medias a propósito: el paso de `signtool` y la tabla de
  secretos están en `release.yml` y `docs/publicar.md`, pero sin un certificado
  de una CA no hay forma de comprobar SmartScreen. No se marca hecha.

- **L9** T5 implementada: `--` justo antes de la URL en `build_download_args` y
  en `probe_args`, con dos tests nuevos (uno fija la posición del separador y
  otro comprueba que un enlace que empieza por guiones no se vuelve una opción).
- **L10** T7 implementada con un estado `retrying`: fallo de red o 403/429/5xx →
  2 s → 8 s (`MAX_RETRIES = 2`), reanudando el `.part`; `is_transient_failure` y
  `retry_delay` son puras y tienen tests, y la fila muestra «Reintentando en
  2 s (intento 1 de 2)…» con un icono que gira. Un 404 o un vídeo privado no se
  reintentan; cancelar durante la espera no lo revive y `retry_download` a mano
  reinicia la cuenta.
- **L11** T10 implementada: cada entrada del historial tiene `id` (milisegundos
  de finalización, con `upsert` resolviendo choques), repetir un enlace ya no
  borra la anterior, y `normalize_ids` asigna id a los historiales guardados
  antes de este cambio. `remove_history` pasa a borrar por `id`; la UI usa ese id
  como clave y para el botón de re-descarga.

- **L12** T15 implementada: `ytdlp_command()` elige el binario con
  `executable_with_override`, que prueba `DOWNLINK_YTDLP` antes que la copia
  gestionada o la incluida en el APK, igual que `resolve()` informa. La función
  es pura y tiene cuatro tests (override, gestionada, valor vacío, nombre del
  PATH). Antes la variable solo cambiaba lo que decía Ajustes: la ejecución real
  seguía con el motor de siempre.
- **L13** T12 implementada: `options.test.ts` (39 casos con `utils.test.ts`)
  cubre timecodes, contenedor efectivo, resolución más cercana, calidad sin
  recompresión, resumen de la fila, presets y los formateadores de bytes,
  velocidad, ETA, fechas y rutas de galería. `npm test` pasa de 11 a 50.

- **L14** T8 implementada y probada en un Galaxy A53 con **Android 16**: al primer
  arranque aparece el diálogo «Descargas largas» con la explicación; al aceptar,
  el sistema muestra «Stop optimizing battery usage?» y la app queda en la
  whitelist (`dumpsys deviceidle whitelist` → `user,com.ramses.downlink`). Se
  guarda en `SharedPreferences`, así que no vuelve a preguntar.
- **L15** T9 implementada: el manifest acepta `SEND_MULTIPLE` (text/plain) y
  `VIEW` de http/https con `BROWSABLE`, y `deliverSharedText` lee `EXTRA_TEXT`
  como `ArrayList<String>`, como `String[]` o desde `ClipData`, más
  `dataString` para `VIEW`. Probado en el dispositivo con `am start`: `VIEW`
  encoló el enlace y `SEND_MULTIPLE` encoló los dos (con lista y con `String[]`).
- **L16** T14 cerrada en Android 16: el permiso `POST_NOTIFICATIONS` se concedió
  en runtime y `dumpsys notification` mostró `Descarga completada` (stream de
  165 s) y `La descarga falló` (MP4 de prueba). De paso se arreglaron dos fallos
  reales que salieron en la prueba: los MP4 directos sin resolución declarada ya
  no fallan con «format is not available» (reserva `/b` en el selector) y
  `SEND_MULTIPLE` acepta `String[]`.

- **L17** T13 implementada: los tests de `ytdlp.rs` viven en `ytdlp_tests.rs`
  (módulo con `#[path]`, así siguen viendo lo privado); el sondeo y el parser
  pasaron a `ytdlp_parse.rs`, y `ytdlp.rs` quedó en **731 líneas**. `SettingsView`
  (961) se partió en `settings/CookiesSection.svelte` y
  `settings/EngineSection.svelte` y quedó en **748**. No se movieron a `tests/`
  (integración) porque los tests usan funciones privadas; el `#[path]` cumple el
  objetivo sin perder esa cobertura.

- **L18** T6 implementada: `filename_safety_args` añade `--windows-filenames` y
  `--trim-filenames 120` solo en Windows; test unitario en `ytdlp_tests.rs`.
  Con yt-dlp real y un título de 201 caracteres el nombre quedó en 120 más la
  extensión (124). En Windows CI corre `scripts/verify-windows-filenames.ps1`
  con yt-dlp real y un archivo local: en el run 49617142446 salió nombre de 124
  caracteres y ruta de 144.

- **L19** T11 implementada: la cola usa el trait `QueueBackend` (ajustes,
  carpeta, evento, persistencia, historial y notificaciones); en producción lo
  implementa `AppBackend` con el `AppHandle`. `queue_integration_tests.rs`
  lanza un `yt-dlp` falso (`DOWNLINK_YTDLP`) con procesos reales y prueba
  arrancar y guardar historial, pausar/reanudar, cancelar, reintentar un fallo
  404 y restaurar la cola al abrir con el contador de ids.
