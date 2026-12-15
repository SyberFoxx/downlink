# Producto 1.3 — lo que falta para ser completo

Fase 3 de la auditoría de Downlink (2026-12-07). La app ya hace lo difícil
(cola, subtítulos, recorte, SponsorBlock, historial, temas). Lo que falta es
alcance: idioma, flujo de escritorio, argumentos de yt-dlp y Android de verdad.

## Specs

- **S1** i18n ES/EN: detección del idioma del sistema y selector manual; los
  textos salen de Rust a códigos con mapas en el frontend.
- **S2** Escritorio: al copiar un enlace aparece una burbuja «Descargar»; nada
  se descarga sin confirmación.
- **S3** `--split-chapters`: partir por capítulos en audio y vídeo, con nombres
  por capítulo.
- **S4** `--download-archive`: bajar solo lo nuevo de un canal o playlist, con el
  archivo de historial por destino.
- **S5** Plantilla de nombre de archivo configurable, con vista previa del
  resultado.
- **S6** `--limit-rate` y `--proxy` en Ajustes, con validación del valor.
- **S7** Menú nativo y atajos: Ctrl+V pegar, Ctrl+F buscar, Ctrl+, ajustes.
- **S8** Importar un lote desde un `.txt` (una URL por línea) y pegarlo entero.
- **S9** Cola: multi-selección, «reintentar todos los fallidos» y prioridad por
  fila.
- **S10** Android: elegir carpeta destino con SAF (`ACTION_OPEN_DOCUMENT_TREE`) y
  permiso persistente, además de las colecciones de MediaStore.
- **S11** Android TV: navegación por D-pad y foco real, o se quita `leanback` del
  manifest para no prometer lo que no hay.
- **S12** APK más liviano: comprimir el stdlib de Python y excluir tests, con
  medición antes/después del tamaño instalado.
- **S13** Deshacer al vaciar el historial y al limpiar la cola terminada.

## Tasks

- T1 — S1 — Extraer los textos de Rust a códigos y montar el mapa ES/EN con selector — PENDIENTE
- T2 — S2 — Vigilancia del portapapeles en escritorio con burbuja de confirmación — HECHO
- T3 — S3 — `--split-chapters` con nombres por capítulo y prueba con un álbum — HECHO
- T4 — S4 — `--download-archive` por destino y su archivo de estado — HECHO
- T5 — S5 — Plantilla de nombre configurable con vista previa — HECHO
- T6 — S6 — `--limit-rate` y `--proxy` en Ajustes con validación — HECHO
- T7 — S7 — Menú nativo y los tres atajos — HECHO
- T8 — S8 — Importar lote desde `.txt` y pegar varias URLs — HECHO
- T9 — S9 — Multi-selección, reintentar los fallidos y prioridad en la cola — HECHO
- T10 — S10 — Carpeta destino con SAF y permiso persistente en Android — HECHO
- T11 — S11 — D-pad y foco para Android TV, o quitar `leanback` — HECHO
- T12 — S12 — Adelgazar el APK y medir el tamaño antes/después — HECHO
- T13 — S13 — Deshacer en vaciar historial y limpiar cola — HECHO

## Log

- **L1** «mira lo que haremos, anota todo eso en tareas, para que entiendas como
  se toman mis tareas en cada aplicacion, busca Mihari, es mi app para ver mis
  tareas pendientes por favor, asi sabes como anotarlas y tenerlas, anotalas por
  ahora»
- **L2** La auditoría confirmó que ya existen formatos, calidad, volumen,
  normalización, metadatos, miniatura, recorte, subtítulos (idiomas, automáticos,
  incrustados) y SponsorBlock con categorías. No se reabren.
- **L3** La app está 100% en español dentro de Rust y Svelte, mientras README y
  sitio están en inglés. S1 se hace antes de añadir más texto nuevo.
- **L4** `--split-chapters`, `--download-archive`, `--limit-rate`, `--proxy` y
  `--concurrent-fragments` no aparecen hoy en `ytdlp.rs`.
- **L5** Android declara `leanback` pero la UI no tiene foco ni D-pad: o se
  adapta, o se retira la promesa.

- **L6** T6 implementada: `Settings.limit_rate` y `Settings.proxy` con dos
  campos en Ajustes. `save_settings` recorta espacios, convierte el vacío en
  `null` y rechaza un límite que no sea un número con K/M/G o un proxy que no
  sea `http`, `https`, `socks4` o `socks5` (mensaje en el toast). El límite se
  pasa en `build_download_args` y el proxy en `common_args`, así que también
  aplica al sondeo. Tests de validadores y de argumentos.

- **L7** T5 implementada: `Settings.filename_template` (o la de siempre) llega
  como `--output`; `save_settings` exige `%(ext)s`, rechaza separadores y limita
  a 120 caracteres con un mensaje claro. La vista previa de Ajustes sustituye
  los campos conocidos (título, id, extensión, fecha…), entiende el truncado
  `%(title).80s` y deja intactos los desconocidos. Tests de backend y frontend.
- **L8** T13 implementada en las dos vistas, sin tocar el backend: «Vaciar
  historial» y «Limpiar completadas» ocultan al instante y muestran «Deshacer»
  durante 6 s; solo entonces se llama a `clear_history` o `clear_finished`. En
  la cola las terminadas se filtran por id hasta que el backend las quita; si el
  borrado del historial falla, se recuperan las entradas y se avisa.

- **L9** T4 implementada: «Bajar solo lo nuevo» añade
  `--download-archive <destino>/.downlink-archive` antes del `--` y la URL, así
  que cada destino lleva su historial. El flag se probó con yt-dlp real sobre un
  HLS: la segunda ejecución respondió «has already been recorded in the
  archive». Test unitario de la posición del argumento.
- **L10** T7 implementada: `Ctrl/Cmd+,` abre Ajustes, `Ctrl/Cmd+F` va al
  historial y deja el cursor en el buscador (señal de un solo uso en
  `ui.svelte.ts`), y el menú de la bandeja suma «Buscar en el historial» y
  «Ajustes». `Ctrl+V` ya funcionaba con el pegado global. No se añade barra de
  menú a la ventana a propósito: la app no tiene bordes y el diseño no la
  contempla; el menú nativo es el de la bandeja. Verificado en pantalla con
  `wtype`: Ctrl+F lleva a Historial y Ctrl+, vuelve a Ajustes.
- **L11** T8 implementada: el pegado múltiple ya existía (`handleIncoming` →
  `enqueueUrls`); se añadió «Importar .txt» con el diálogo del sistema y el
  comando `read_text_file` (tope 1 MB, solo UTF-8). Verificado de punta a punta:
  un archivo con dos URLs, una repetida y una línea de texto encoló exactamente
  dos trabajos con el título del sondeo.

- **L12** T10 implementada y probada en el A53 con Android 16: «Elegir carpeta
  del sistema…» abre el SAF, se eligió `Download/Downlink`, el permiso quedó
  persistente y la descarga siguiente apareció en
  `/sdcard/Download/Downlink/sample-5s [sample-5s].mp4`. La copia privada se
  borra. También se corrigió el texto de la fila: con carpeta SAF dice «Guardado
  en la carpeta elegida», no «galería».
- **L13** T9 implementada y probada en el dispositivo: «Seleccionar» muestra
  casillas, «Quitar» sacó un trabajo de la cola y «Reintentar fallidos» reencoló
  un trabajo cancelado. La prioridad por fila quedó como `prioritizeOrder` en
  `queue-order.ts` con tests (mover al principio conservando el resto); el botón
  solo se muestra cuando hay otro pendiente delante. No se logró un estado
  estable con dos en cola desde el envío externo para pulsarlo en pantalla.
- **L14** T11 resuelta quitando `android.software.leanback` y
  `LEANBACK_LAUNCHER` del manifest: la app no tenía D-pad y prometer TV solo
  confundía. El APK de la prueba se compiló y se instaló con el manifest nuevo.

- **L15** T3 implementada con la casilla «Partir por capítulos». La verificación
  real reveló que poner `%(section_*)` en la plantilla de la descarga principal
  genera un archivo «NA - NA» que yt-dlp no usa: los capítulos los nombra él
  (`Prueba capitulos - 001 Uno [test123].mp4`). Probado con un vídeo local de
  30 s con tres capítulos servido por HTTP: salieron los tres cortes.
- **L16** T2 implementada: `ClipboardBubble` sondea el portapapeles cada 1,3 s
  (solo escritorio, permiso de lectura) y propone el enlace nuevo con
  «Descargar»/«Ahora no»; la decisión está en `clipboard.ts` con tests. Probado
  en Linux/Wayland: `wl-copy` con una URL hizo aparecer la burbuja (lee el
  portapapeles en segundo plano). El botón usa el análisis de siempre.

- **L17** T12 implementada: el job de Android compila con `--target aarch64`
  (antes Tauri compilaba las cuatro ABI y el APK universal cargaba
  `libdownlink_lib.so` de x86, x86_64 y armv7: 22,4 MB sin usar); el stdlib de
  Python pierde `test`, `unittest`, `pydoc`/`pydoc_data`, `doctest`, `pdb`,
  `turtle`, `code` y `_pyrepl`, y se comprime con `zip -9 -X`. Medido con los
  artefactos de `workflow_dispatch` (antes: run 49052780318; después:
  49582395119): APK 61.116.822 → 50.283.763 bytes (-17,7 %), contenido
  descomprimido 113.093.113 → 90.020.019 (-20,4 %), `libpython-stdlib.so`
  14.867.403 → 13.789.541 y stdlib descomprimido 38.855.175 → 35.910.925
  (-7,6 %). No hay teléfono conectado ahora, así que la medición es sobre el
  artefacto (tamaño de descarga y suma descomprimida), no con `adb install`.
