# Changelog

Todo lo notable de Downlink se documenta aquí.

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/),
y el proyecto adhiere a [Semantic Versioning](https://semver.org/lang/es/).

## [Sin publicar]

### Added
- **Actualización automática verificada de verdad**: cada release firma el AppImage y el instalador NSIS con minisign y publica `latest.json`, y la app lo usa para descargar, verificar e instalar la versión nueva
- **`SHA256SUMS.txt.asc` firmado con GPG**: el release firma las sumas y la clave pública está en `docs/downlink-gpg-key.asc`
- **Nombres seguros en Windows**: `--windows-filenames` y `--trim-filenames 120` evitan que un título largo pase el límite de ruta de 260 caracteres; probado en CI con yt-dlp real y un título largo
- **Pruebas de integración de la cola**: un `yt-dlp` falso ejercita arrancar, pausar, cancelar, reintentar y restaurar la cola sin red ni motor instalado
- **Scoop**: `scoop bucket add downlink https://github.com/SyberFoxx/downlink` y `scoop install downlink`; el manifiesto se actualiza en cada release y lee el hash de `SHA256SUMS.txt`
- **winget**: manifiestos en `packaging/winget/` con el instalador NSIS y su SHA-256; el release abre el PR de actualización si está `WINGET_TOKEN`
- **AUR y Flathub desde el código**: `packaging/aur/PKGBUILD` (compila con `cargo build --release`) y manifiesto Flatpak con `cargo-sources.json`/`node-sources.json` generados; el release actualiza la versión en ambos y publica en AUR si está `AUR_SSH_KEY`
- **Actualización automática en escritorio**: cuando hay una versión nueva, «Acerca de» ofrece «Actualizar ahora»: descarga el paquete, verifica su firma, lo instala y reinicia la app. Se apoya en `tauri-plugin-updater` y en el `latest.json` de cada release; hasta que la release lo publique, sigue estando el enlace a GitHub
- **Partir por capítulos**: casilla en las opciones (`--split-chapters`); yt-dlp deja un archivo por capítulo con su número y título, en audio y vídeo
- **Burbuja al copiar un enlace** (escritorio): al copiar una URL aparece una burbuja con «Descargar» o «Ahora no». Nada se descarga sin confirmar y no molesta con el mismo enlace dos veces
- **ZIP portable de Windows**: cada release incluye `Downlink_<versión>_x64-portable.zip` con el binario suelto y la licencia, para quien no puede (o no quiere) ejecutar un instalador
- **Android: elegir la carpeta de destino con SAF**: «Elegir carpeta del sistema…» en Ajustes guarda el permiso persistente y copia ahí lo descargado (por ejemplo `Download/Downlink`), en vez de la galería. La fila lo dice: «Guardado en la carpeta elegida»
- **Cola: multiselección y «Reintentar fallidos»**: «Seleccionar» muestra casillas para reintentar o quitar varios de una vez; el botón del encabezado reencola todos los fallidos; cada pendiente tiene «Subir al principio» además del arrastre
- **Android: exclusión de la optimización de batería**: al primer arranque, con una explicación, la app ofrece excluirse de Doze para que una descarga larga no se corte con la pantalla apagada. Se pregunta una sola vez
- **Android: compartir varios enlaces y «Abrir con Downlink»**: el menú de compartir acepta una lista de enlaces y un enlace del navegador se puede abrir directamente con la app
- **Informe de diagnóstico**: «Copiar informe» en Ajustes copia al portapapeles las versiones de los motores, el sistema, los ajustes activos y las últimas 200 líneas de yt-dlp, sin el proxy ni las cookies. Es lo que hay que pegar al pedir ayuda
- **Bajar solo lo nuevo**: un `.downlink-archive` por carpeta de destino guarda los ids ya bajados y los salta, pensado para canales y playlists
- **Importar un lote desde un `.txt`**: el botón «Importar .txt» lee las URLs del archivo y las encola igual que un pegado múltiple
- **Atajos y menú de bandeja**: `Ctrl+,` abre Ajustes, `Ctrl+F` lleva al buscador del historial, y el menú de la bandeja suma «Buscar en el historial» y «Ajustes»
- **Plantilla de nombre de archivo** configurable en Ajustes, con vista previa en vivo y validación (tiene que incluir `%(ext)s` y no puede crear carpetas). Por defecto se usa la de siempre, `%(title)s [%(id)s].%(ext)s`
- **Registro a archivo con rotación**: todo lo que loguea la app (arranque, fin y fallo de cada descarga) queda en `downlink.log` (5 MB, se conserva el más reciente) y su ruta se muestra en Ajustes
- **Deshacer** al vaciar el historial y al limpiar las completadas de la cola: la vista se vacía al instante y hay 6 s para recuperarla antes de borrar de verdad
- **Fragmentos simultáneos**: Ajustes permite bajar cada archivo en 1, 2, 4, 8 o 16 fragmentos a la vez (`--concurrent-fragments`, 4 por defecto). Acelera HLS/DASH cuando el servidor limita por conexión y no cambia el archivo final
- **Límite de velocidad y proxy** en Ajustes: se validan al guardar (número con K/M/G; `http`, `https`, `socks4` o `socks5`) y se aplican a descargas y sondeos
- **Las notas de cada release salen del `CHANGELOG.md`** (`scripts/release-notes.sh`), sin escribirlas dos veces; si la versión no tiene sección, se usan las notas automáticas de GitHub
- **`scripts/bump.sh`**: sube la versión en los cinco sitios donde vive y falla si alguno se queda atrás. Antes había que tocar `package.json`, `package-lock.json` (dos veces), `tauri.conf.json` y `Cargo.toml` a mano
- **La cola reintenta sola los fallos pasajeros**: cuando un fallo es de red (cortes, tiempos agotados) o una respuesta 403/429/5xx, el trabajo vuelve a intentarse a los 2 s y a los 8 s reanudando el `.part`, y la fila dice cuánto falta para el siguiente intento. Un 404 o un vídeo privado siguen fallando de inmediato, sin esperas inútiles
- **Sitio del proyecto** en <https://syberfoxx.github.io/downlink/>: página estática en `site/` con la ventana de la app maquetada en HTML, la cola de descargas en movimiento, los diez temas aplicándose en vivo los comandos de instalación de cada sistema y un fondo animado a pantalla completa (un campo de corriente en canvas) que sigue a los diez temas y se retira al entrar en el documento. Se publica con `.github/workflows/pages.yml`, sin tocar el build de Tauri

### Changed
- **Android: APK más liviano**: el job compila solo `arm64` (antes metía librerías de otras tres ABI que no se usan) y el stdlib de Python viaja sin `test`, `unittest`, `pydoc`, `doctest`, `pdb`, `turtle` ni `_pyrepl`, con `zip -9`. El APK bajó de 61,1 MB a 50,3 MB (-17,7 %) y lo descomprimido de 113,1 MB a 90,0 MB
- **Android ya no se anuncia para Android TV**: se quitaron `leanback` y el lanzador de TV del manifest. La app no tenía navegación con D-pad; prometerla solo servía para que la instalaran y no pudieran usarla

### Fixed
- **Los enlaces directos (un MP4 suelto) ya se descargan**: el selector pedía una resolución que el archivo no declara y fallaba con «Requested format is not available». Ahora cae en el mejor formato disponible
- **`DOWNLINK_YTDLP` ya manda de verdad**: el override por entorno se usaba solo para informar del motor en Ajustes; descargas y sondeos seguían lanzando la copia gestionada o la del `PATH`. Ahora el binario que se ejecuta es el que se informa
- **Un enlace con guiones ya no se lee como opción de yt-dlp**: la URL de descarga y la del sondeo van después de `--`, así que una cadena con pinta de bandera se trata como enlace y no puede tocar la configuración del motor
- **Repetir una descarga ya no borra la anterior del historial**: cada entrada tiene su propio id y su fecha, así que volver a bajar el mismo enlace deja las dos versiones en vez de reemplazar la vieja
- **Las notificaciones de Android 13+ ya llegan**: se declara `POST_NOTIFICATIONS` y se pide en runtime al arrancar. Antes el sistema descartaba el aviso de «Descarga completada» y el de fallo, aunque el servicio en primer plano siguiera vivo
- **Abrir la app dos veces ya no crea dos colas**: el plugin de instancia única enfoca la ventana que ya existe. Antes dos ventanas escribían el mismo `queue.json` y la última en guardar pisaba el trabajo de la otra
- **La ventana tiene Content Security Policy**: `default-src 'self'`, imágenes solo por `https:` y el IPC acotado a `ipc:`/`http://ipc.localhost`. Antes `csp` era `null`, así que cualquier inyección alcanzaba los comandos que lanzan binarios
- **Los instaladores de Windows se firman** si el repositorio tiene `WINDOWS_CERTIFICATE_BASE64` y `WINDOWS_CERTIFICATE_PASSWORD`; sin ellos el release sigue y avisa. SmartScreen deja de mostrar «Editor desconocido» cuando el certificado está cargado

## [1.0.1] - 2026-11-28

### Changed
- **Los títulos de vista tienen jerarquía**: pasan de `text-lg` a `text-2xl`, con el subtítulo separado. Antes medían lo mismo que un ítem de lista
- La barra lateral respira: 240 px, marca más grande, ítems con más aire y el activo marcado con una barra de acento; el pie se separa con una línea

### Fixed
- **La app va fluida en Wayland**: se dejó de forzar el renderer de software de WebKitGTK, que se desactivaba siempre por un error viejo con NVIDIA. Con el renderer por GPU, el desplazamiento y los arrastres dejan de ir a pocos fps
- **Reordenar la cola ya no mide el layout en cada movimiento**: los centros de las filas se calculan al empezar el arrastre y el trabajo corre como mucho una vez por frame
- **«Buscar actualizaciones» ya responde**: si estás en la última versión muestra «Estás al día» en vez de volver a su estado sin decir nada

## [1.0.0] - 2026-11-28

### Added
- **Android (arm64)**: la app ya funciona en el teléfono. Los motores (**yt-dlp, ffmpeg, ffprobe, Python y QuickJS**) van empaquetados dentro del APK, así que no hay que instalar nada aparte; los archivos terminados se publican en la **galería del dispositivo** (MediaStore) y se abren con el visor del sistema
- **Descargas en segundo plano en Android**: un **servicio en primer plano** con notificación permanente mantiene la descarga viva aunque salgas de la app o **apagues la pantalla**, mostrando el progreso de la cola en la propia notificación
- **Elección de fondo de pantalla y cookies en Android**: se eligen desde la galería/el gestor de archivos (SAF) y se copian al almacenamiento privado de la app, porque el permiso de origen es temporal
- Sección **«Acerca de»** en Ajustes, con guía rápida, versión y enlaces al repositorio y a la documentación
- **APK de publicación firmado** con su propio almacén de claves
- **El APK se publica en cada release**: el CI compila los motores arm64 (yt-dlp, ffmpeg, CPython, quickjs) con caché por hash del script, arma el APK y lo sube junto a los instaladores de escritorio. Si están los secretos del almacén de claves sale **firmado**; si no, sale sin firmar y el aviso lo dice
- **El código de Android se compila en cada push**: job nuevo que corre `cargo check --target aarch64-linux-android` con el NDK. Hasta ahora ese código solo se compilaba en la máquina que fabricaba el APK, y ahí es donde nació el último fallo de JNI
- **Auditoría de dependencias de Rust** en el CI (RustSec)
- **Aviso de versión nueva**: al arrancar, la app consulta la última release de GitHub y, si hay una más reciente, avisa con un aviso emergente y una fila en **Ajustes → Acerca de** con «Ver novedades y descargar». No descarga ni instala nada por su cuenta: enlaza a la release, que sirve igual en escritorio (instalador) y en Android (APK). También hay un botón «Buscar actualizaciones» manual, que sí muestra el error si no hay conexión

### Changed
- **Reordenar la cola funciona en el teléfono**: el arrastre HTML5 no existe en una pantalla táctil, así que ahí la cola no se podía reordenar. Ahora usa Pointer Events sobre el asa, con captura del puntero y desplazamiento bloqueado mientras arrastras; con teclado, las flechas arriba/abajo mueven el trabajo
- **Un solo README con banner**: el banner del proyecto abre el README en inglés y en español, y el logotipo pasa a leerse de `static/brand/icon.svg` (fuente única, también en la interfaz)
- El logotipo de la interfaz carga el SVG de marca en vez de duplicarlo dentro del componente
- Los presets de paleta de Apariencia van en **una sola rejilla**, sin el hueco vacío que se veía en pantalla estrecha
- El APK incluye **solo arm64-v8a**: las otras ABI no tienen motores con los que funcionar y solo engordaban el archivo
- El audio de un vídeo con **volumen o normalización** se guarda a **192 kbps** (o **160 kbps Opus** en WEBM) en vez del AAC por defecto de ffmpeg, que rondaba los 128 kbps

### Fixed
- **El desenfoque del fondo ya funciona en Android**: se había desactivado por completo en móvil con un `filter: none`; ahora el control de desenfoque hace su trabajo también en el teléfono
- El desplegable de **calidad** ya no envía la cadena `"null"`: usa un valor centinela para «la mejor calidad», así que la opción elegida es la que realmente se aplica
- Un **`NoSuchMethodError` al terminar una descarga en Android** cerraba la app: la firma JNI del servicio no coincidía con la del método Kotlin. Las firmas ahora se comprueban y se separan las llamadas con argumentos de las que no los llevan
- **Todos los temas cumplen contraste WCAG AA en el texto que se lee**: se midió cada par texto/fondo de los 10 temas y se ajustaron solo los tokens de texto (atenuados, acento suave, éxito, aviso y error), moviendo la luminosidad y conservando tono y saturación. Los fondos, bordes y el acento de marca no cambian. En Solarized Light y Gruvbox el texto sobre el botón de acento pasa a ser oscuro: el acento es claro y el blanco no llegaba a 4.5:1
- **Ajustar el volumen ya no castiga la imagen**: la app re-codificaba el vídeo entero —con los valores por defecto de ffmpeg— solo para tocar el audio. Ahora el ajuste se aplica al unir vídeo y audio **copiando el stream de vídeo**: la imagen sale bit a bit igual a la descargada y solo se re-codifica el sonido. En una prueba con el mismo archivo, la imagen copiada da PSNR infinito (idéntica) contra 44 dB del re-codificado anterior
- **Subir los decibelios ya no satura el audio**: la ganancia se aplicaba sin margen, así que cualquier subida sobre un audio normalizado (picos cerca de 0 dBFS) recortaba la onda y sonaba saturado. Ahora va seguida de un **limitador** (`alimiter`) que deja el pico en −0,45 dBFS: se oye más fuerte y limpio, sin recorte
- **La cola, el historial y los ajustes ya no se pueden quedar a medias**: se guardan en un archivo temporal y se renombran de golpe sobre el original, que es la única operación atómica en Android. Si el sistema mata la app a mitad del guardado (o se corta la corriente) queda la versión anterior entera; antes el archivo quedaba truncado y se descartaba en silencio al abrir, con la cola, el historial o los ajustes perdidos

## [0.10.4] - 2026-10-18

### Changed
- **El AppImage arranca en muchas más distribuciones**: se construye sobre Ubuntu 22.04 en vez de la última, así que exige glibc 2.35 y no 2.39. En Zorin, Debian estable, Linux Mint, Pop!_OS y demás sistemas con glibc más antigua, el binario ya no falla al iniciarse
- **Instalación por distribución en los dos README**: una tabla con el comando exacto para cada familia —`apt` en Debian/Ubuntu/Zorin/Pop!_OS/Mint/Kali/KDE neon, `dnf` en Fedora/RHEL/CentOS Stream/Rocky/Alma/Nobara, `zypper` en openSUSE, `pacman` en Arch/Manjaro/EndeavourOS/CachyOS/Garuda y AppImage en el resto— y una sección del AppImage con los requisitos y los problemas más frecuentes (`libfuse.so.2`, `GLIBC_… not found`, ventana en blanco, falta de entrada en el menú)
- **MP4 solo hasta 1080p**: si eliges MP4 con resolución mayor, la descarga pasa a **MKV** para no perder calidad y se conserva el códec original. La opción lo explica y se marca sola en el panel de opciones, así que las 4K se bajan en MKV sin que tengas que pensarlo

### Fixed
- **La descarga ya no se queda «colgada» durante el postprocesado**: la app usa `--print` para conocer la ruta final y eso activa el modo silencioso de yt-dlp, así que los avisos de la mezcla, los metadatos y la miniatura no llegaban nunca y el trabajo seguía en «Descargando» con la barra al 100 % —como si no terminara de validar—. Ahora se ve «Mezclando vídeo y audio…», «Escribiendo los metadatos…», «Incrustando la carátula…» y, al acabar, «Completado»
- **La barra de progreso ya no vuelve a cero**: una descarga con mezcla baja primero el vídeo y luego el audio, y yt-dlp reiniciaba el contador en cada uno. Ahora la barra mide el trabajo completo (de 0 a 100 % sin retrocesos) y los bytes, la velocidad y el tiempo restante se refieren al conjunto, no al archivo de turno
- La fila indica **qué está bajando** («Vídeo» o «Audio») y, cuando aún no hay porcentaje, la barra se mueve sola en vez de quedarse quieta
- **Se comprueba que el archivo exista antes de dar la descarga por buena**: si yt-dlp termina sin error pero el archivo no está donde dijo, la descarga se marca como fallida con el motivo y se puede reintentar, en lugar de aparecer como completada sin más

## [0.10.3] - 2026-10-17

### Added
- **Barra de progreso de los motores**: la descarga y actualización de yt-dlp, ffmpeg y el runtime JS se ven ahora en una barra fija arriba del contenido —fase, porcentaje, punto de actividad y línea de progreso de 2 px—, visible desde cualquier vista. Antes solo aparecía dentro de Ajustes, así que las descargas que la app hace sola al arrancar pasaban desapercibidas; el backend recuerda el último progreso y la interfaz lo recupera aunque se monte unas milésimas de segundo más tarde

### Changed
- **README bilingüe**: el principal pasa a inglés (es lo que se ve en GitHub) con un selector de idioma arriba, y el español completo vive en `README.es.md` con el selector inverso. Los dos incluyen ahora una **guía de cookies** con los tres modos, el detalle por navegador (Firefox directo; Chromium bloqueado en Windows) y el paso a paso para exportar un `cookies.txt`

### Fixed
- **Aviso de cookies bloqueadas mucho más claro**: en Windows, cuando el navegador tiene su base de cookies bloqueada, el mensaje explica que hay que cerrarlo por completo —bandeja y procesos en segundo plano incluidos— y ofrece el plan B con un `cookies.txt`. Las cookies cifradas se distinguen de las bloqueadas, y el aviso ya no se confunde con un fallo de la app
- Los **errores largos de yt-dlp respetan los saltos de línea** en «Probar conexión» y en la cola: antes se amontonaban en una sola línea
- La **versión de la barra lateral se lee de la aplicación** en vez de estar escrita a mano: deja de haber que acordarse de actualizarla en cada versión y desaparece el sufijo `-dev` de las versiones publicadas

## [0.10.2] - 2026-10-17

### Added
- **Runtime JS propio (quickjs)**: si el equipo no tiene node, deno ni bun, Downlink descarga solo un runtime diminuto (~2,5 MB) para que yt-dlp resuelva los desafíos de YouTube. Ya no hay que instalar Node.js a mano; en Ajustes hay una fila para descargarlo o actualizarlo, con su casilla para hacerlo al arrancar si falta

### Fixed
- **Windows: no se detectaban los navegadores** (Brave, Chrome, Edge…). La detección solo miraba rutas de Linux, así que la lista salía vacía aunque el navegador estuviera instalado. Ahora usa las rutas de cada sistema (`%LOCALAPPDATA%`, `%APPDATA%`, `~/Library`…) y también cubre macOS
- **Windows: se abrían ventanas de CMD** al usar la app. Cada vez que Downlink lanzaba yt-dlp o ffmpeg, Windows creaba una consola nueva; ahora todos los procesos externos arrancan sin ventana (`CREATE_NO_WINDOW`)
- El runtime JS **quickjs se anunciaba con el nombre equivocado** (`qjs`), así que yt-dlp lo ignoraba aunque estuviera instalado; ahora se pasa como `quickjs` con la ruta del binario

## [0.10.1] - 2026-10-17

### Fixed
- **AppImage: ffmpeg y node no arrancaban** dentro de la app (y por tanto fallaba el postprocesado con «Postprocessing: ffmpeg not found», YouTube se quejaba de las cookies y Ajustes decía que no había ffmpeg). La AppImage exporta `LD_LIBRARY_PATH` hacia sus propias bibliotecas y empaqueta un `libcrypto.so.3`/`libssh.so.4` más antiguos que los del sistema; como los procesos hijo heredaban esa variable, el `ffmpeg` y el `node` **del sistema** cargaban esos `.so` y no arrancaban (`version 'OPENSSL_3.4.0' not found`). Ahora los binarios externos que lanza Downlink reciben un entorno saneado
- Ajustes ya ofrece **descargar ffmpeg** cuando el ffmpeg del sistema existe pero **no se puede ejecutar**: antes lo daba por bueno y el botón «Descargar» ni aparecía, dejando la app sin conversión ni postprocesado

## [0.10.0] - 2026-10-17

### Added
- **Instaladores oficiales**: la app se empaqueta y se publica sola en GitHub Releases al etiquetar una versión — `.deb` y `.rpm` (Debian/Ubuntu/Fedora), **AppImage** (cualquier distro), instalador `.msi` de Windows y `.exe` de NSIS
- Nuevo workflow **Release** (`.github/workflows/release.yml`): compila los instaladores en Linux y Windows en paralelo, los sube como artefactos y crea la release con binarios adjuntos; se puede lanzar a mano (`workflow_dispatch`) para probar sin publicar
- Sección **Instalar** en el README con enlaces e instrucciones de uso

## [0.9.0] - 2026-10-17

### Added
- **Carpeta de descarga configurable**: en Ajustes se elige dónde guardar los archivos (se crea si no existe); por defecto sigue siendo la carpeta de Descargas del sistema
- **SponsorBlock**: se pueden **quitar** o **marcar** los segmentos promocionales de YouTube eligiendo las categorías a tratar (patrocinio, autopromoción, interacción, intro, outro, avance, relleno y música fuera de tema)
- **Cola que persiste entre sesiones**: la cola de pendientes se guarda en `queue.json` y se recupera al abrir la app (las que estaban en vuelo vuelven como pendientes, para que yt-dlp reanude el `.part`; las pausadas se quedan pausadas); se puede desactivar en Ajustes
- **Notificaciones al terminar**: la app avisa con una notificación del sistema cuando una descarga termina o falla, solo si la ventana no está delante; se puede desactivar en Ajustes
- **Bandeja del sistema**: icono con menú «Mostrar Downlink» / «Salir», clic izquierdo para mostrar la ventana y un tooltip con el estado de la cola; el ajuste opcional «Mantener en la bandeja al cerrar la ventana» (desactivado por defecto) deja la app en marcha en segundo plano
- **Reintentar**: los trabajos fallidos o cancelados tienen botón «Reintentar», que los reencola con las mismas opciones (nuevo comando `retry_download`)
- **Avisos emergentes (toasts)** en la esquina inferior derecha: los fallos que antes pasaban en silencio (sobre todo al guardar ajustes) ahora se ven
- **Pegar o arrastrar enlaces desde cualquier vista**: estando en Historial o Ajustes, un enlace pegado o soltado salta a Descargas y se analiza al momento
- Anillo de foco visible al navegar con teclado, `aria-current` en la barra lateral y etiquetas accesibles en los campos de búsqueda y enlace
- **Marca propia**: logotipo de Downlink (flecha descendente sobre una bandeja, con degradado violeta→índigo) en la barra lateral, favicon e **iconos de la aplicación** para Linux, Windows y macOS — ya no son los de ejemplo de Tauri
- **Iconos en la navegación**: cada vista de la barra lateral tiene el suyo
- **Transiciones entre vistas** (un desvanecido breve) y **esqueletos de carga** en la cola y en el historial, que sustituyen al parpadeo del estado vacío mientras se le pregunta al backend
- Metadatos del paquete y nombre visible de la aplicación: «Downlink» en instaladores, menús y la entrada `.desktop`, con descripción, categoría, editor, licencia y web

### Changed
- Las animaciones, transiciones y giros se desactivan si el sistema pide **reducir el movimiento**
- Al cambiar de vista, el contenido vuelve arriba en lugar de heredar la posición de scroll de la vista anterior
- El README ya no dice que yt-dlp y ffmpeg van «como sidecars»: se invocan como procesos externos (del sistema o copias que gestiona la app)

### Fixed
- El estado de Descargas (enlace analizado, selección de la playlist y opciones) ya no se pierde al cambiar de vista y volver
- Ajustes ya no se queda con «Guardar» y «Probar conexión» deshabilitados si falla la lectura del equipo al abrir la vista
- Guardar ajustes o apariencia sin backend ya no genera errores sin gestionar: se avisa con un toast
- Las cajas de error se pueden cerrar y los botones de solo icono de la cola tienen nombre accesible
- La ✕ de un trabajo ya terminado (error o cancelado) ahora lo quita de la lista en vez de no hacer nada
- El resaltado de «suelta para añadir» ya no aparece al reordenar la cola arrastrando

## [0.8.0] - 2026-10-15

### Added
- **Sistema de temas**: la interfaz pasa a usar *tokens* de diseño (variables CSS) en vez de colores fijos, así que cambiar de tema repinta toda la app sin recompilar
- **Nueva vista Apariencia** en la barra lateral, con tema, color de acento e imagen de fondo
- **10 temas incluidos**: Oscuro (el de siempre), Claro, Catppuccin Mocha, Catppuccin Latte, Nord, Dracula, Gruvbox, Tokyo Night, Rosé Pine y Solarized Light
- **Modo automático**: sigue el claro/oscuro del sistema y, si encuentra una paleta de **pywal o wallust**, imita los colores de tu escritorio (pensado para Hyprland y demás escritorios con *ricing*)
- **Color de acento personalizable**: doce colores sugeridos más un selector libre, aplicable sobre cualquier tema
- **Imagen de fondo** propia (wallpaper) con control de intensidad y desenfoque, por detrás de los paneles translúcidos
- Nuevos comandos `read_wallpaper` (devuelve la imagen como `data:` URL, sin abrir el protocolo de assets) y `read_system_palette` (lee `~/.cache/wallust` o `~/.cache/wal`)
- Nuevo módulo `theme.rs` con la codificación base64, la detección de la paleta del escritorio y 7 tests
- Nuevos archivos frontend: `themes.ts` (catálogo), `theme.svelte.ts` y `settings.svelte.ts` (estado compartido)

### Changed
- Los ajustes de Ajustes y Apariencia comparten una única fuente de verdad, así que guardar en una vista ya no pisa la otra
- Todos los componentes usan ahora utilidades semánticas (`bg-surface`, `text-ink-muted`, `border-line`, `text-accent`…) en lugar de colores de Tailwind concretos

### Notes
- El tema por defecto sigue siendo el oscuro de siempre; nada cambia si no entras en Apariencia
- El modo automático depende de que el webview exponga `prefers-color-scheme`; en Linux lo habitual es que siga el tema GTK
- La imagen de fondo se lee y se sirve como `data:` URL (máximo 16 MB) para que funcione igual en desarrollo y en producción

## [0.7.1] - 2026-10-15

### Added
- **Descarga y actualización de ffmpeg**: Downlink puede bajar su propia copia de `ffmpeg` y `ffprobe` (builds estáticos de [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds)) a `<app_data>/bin`, con las mismas garantías que yt-dlp: verificación **SHA-256** contra `checksums.sha256`, ejecución de prueba (`-version`) y sustitución atómica
- **Instalación automática si falta** (activable en Ajustes, activada por defecto): al arrancar, si no se encuentra ningún ffmpeg, se descarga en segundo plano. Si ya tienes ffmpeg del sistema, se respeta y no se toca
- **Actualización manual desde Ajustes**: la sección Motor muestra el estado de ffmpeg, permite buscar/descargar/actualizar a mano con barra de progreso, y refresca versión y origen al terminar
- Nuevos comandos `check_ffmpeg_update` y `update_ffmpeg`, y nueva opción `autoDownloadFfmpeg` en los ajustes persistidos
- Nuevo componente `EngineUpdateRow.svelte` reutilizado por los dos motores (yt-dlp y ffmpeg)
- 8 tests nuevos del actualizador (16 en `updater.rs`, 67 en total) más un test de integración opcional que valida la extracción contra un archivo real de BtbN

### Changed
- El evento `engine-update` incluye ahora el motor (`yt-dlp` o `ffmpeg`) para que cada fila de Ajustes muestre solo su progreso

### Notes
- Los builds de ffmpeg son grandes (~150 MB comprimidos, ~340 MB `ffmpeg` + `ffprobe` en disco) y se regeneran a diario, así que **no se refresca solo**: la descarga automática es solo para cuando falta ffmpeg y la actualización de una copia existente es manual
- Solo se ofrecen builds de ffmpeg para **Linux y Windows** (x86_64 y arm64); en macOS u otras plataformas se usa el ffmpeg del sistema
- El archivo descargado se desempaqueta en Rust (`tar`+`lzma-rs` para `.tar.xz`, `zip` para `.zip`), sin depender de `tar`, `xz` ni `unzip` del sistema

## [0.7.0] - 2026-10-15

### Added
- **Auto-update de yt-dlp**: Downlink descarga su propia copia de yt-dlp desde los *releases* oficiales de GitHub y la mantiene al día, sin depender del `PATH` del sistema
- **Verificación en dos pasos**: el binario descargado se comprueba contra el `SHA2-256SUMS` del release y se ejecuta (`--version`) antes de sustituir nada; la instalación es atómica
- **Actualización desde Ajustes**: la sección Motor muestra si hay versión nueva, permite actualizar a mano (con barra de progreso) y refresca la versión/origen al terminar
- **Comprobación automática al arrancar** (activable en Ajustes, activada por defecto): si hay versión nueva, se descarga en segundo plano sin bloquear la interfaz
- Nueva opción `autoUpdateYtdlp` en los ajustes persistidos y nuevo comando `update_ytdlp`; el progreso se emite por el evento `engine-update`
- 8 tests nuevos del actualizador (59 en total)
- El CI ahora ejecuta `cargo test`

### Changed
- El motor prefiere la copia gestionada por la app (`<app_data>/bin`) por delante del sidecar y del `PATH`, así que la actualización automática sustituye al `yt-dlp` del sistema sin tocarlo

### Notes
- Si defines `DOWNLINK_YTDLP`, esa ruta tiene prioridad y la actualización automática se desactiva (útil en desarrollo)
- Solo se ofrecen los binarios sueltos publicados por yt-dlp; plataformas que solo se publican en `.zip` (p. ej. Linux armv7l) no se actualizan desde aquí

## [0.6.1] - 2026-10-15

### Added
- **Detección del origen del motor**: Ajustes ahora indica de dónde sale cada binario (sistema, gestionado por Downlink, incluido con la app o variable de entorno), con su ruta
- **Soporte de sidecars**: el motor busca yt-dlp/ffmpeg también en la carpeta gestionada de la app (`app_data/bin`) y junto al ejecutable, antes de caer al `PATH`
- Si ffmpeg no está en el `PATH` (copia gestionada o sidecar), se pasa `--ffmpeg-location` a yt-dlp automáticamente
- Nuevo módulo `engine.rs` con la resolución de binarios y su origen (4 tests nuevos, 51 en total)

## [0.6.0] - 2026-10-15

### Added
- **Recorte de clips**: define un inicio y un fin para descargar solo el fragmento que quieres (p. ej. `1:30` → `2:15`) con `--download-sections`
- **Subtítulos**: descarga los subtítulos del vídeo en los idiomas que indiques (`es,en`…), incluye los automáticos y permite **incrustarlos** en el archivo (MP4 → `mov_text`, MKV → `webvtt`) o dejarlos como `.srt`
- Los tiempos del recorte aceptan `mm:ss`, `h:mm:ss` o segundos sueltos, con validación en la UI
- 9 tests nuevos de argumentos (47 en total)

### Changed
- Las opciones de descarga (recorte y subtítulos) se guardan con el historial y se reutilizan al re-descargar

## [0.5.0] - 2026-10-15

### Added
- **Historial con galería**: cada descarga completada se guarda (miniatura, título, fecha, tamaño y resumen de opciones) y se ve en la nueva vista Historial
- **Búsqueda y re-descarga**: filtra por título o enlace, vuelve a descargar con un click (reutiliza las opciones originales) o abre el archivo en su carpeta
- **Persistencia local**: el historial se guarda en `history.json` (hasta 500 entradas, sin duplicados por enlace) y sobrevive al reinicio
- Comando `start_download` acepta la miniatura para mostrarla en la galería
- 3 tests nuevos del historial (38 en total)

### Changed
- El sidebar activa la sección **Historial** (antes «próximamente»)

## [0.4.1] - 2026-10-15

### Fixed
- **Las radios/mixes de YouTube (`list=RD…`, `start_radio=1`) colgaban la vista al analizarlas**: devuelven cientos de elementos con vídeos repetidos, y las claves duplicadas rompían el listado de la playlist. Ahora las entradas se **deduplican por id** y el listado usa el índice como clave
- Las radios se **limitan a 50 elementos** (`--playlist-end`): son listas autogeneradas, repiten canciones y pueden ser casi infinitas. Se avisa en la UI de que la lista está recortada

## [0.4.0] - 2026-10-15

### Added
- **Playlists y canales**: al pegar el enlace de una playlist se listan todos sus vídeos con título y duración, se pueden seleccionar (todos/ninguno/uno a uno) y van a la cola de golpe
- **Arrastrar o pegar playlists enteras**: una playlist en el portapapeles (o arrastrada) encola todos sus vídeos
- Resoluciones estándar de reserva cuando el enlace no las reporta (p. ej. dentro de playlists)

### Fixed
- **Barra de progreso sin porcentaje**: `progress.percent` de yt-dlp devuelve `NA` en muchas versiones, así que el porcentaje y el ETA se calculan ahora en Rust a partir de los bytes y la velocidad
- El cálculo usa `total_bytes_estimate` cuando el total real aún no se conoce

## [0.3.0] - 2026-10-15

### Added
- **Cola de descargas real**: varios trabajos en marcha con estados (en cola, descargando, procesando, en pausado, completado, error, cancelado)
- **Concurrencia configurable** (1–8 descargas simultáneas) desde Ajustes, aplicada al instante
- **Pausar y reanudar** una descarga en curso sin empezar de cero (yt-dlp continúa el archivo parcial)
- **Reordenar la cola arrastrando** los pendientes (el orden arrastrado es el orden de descarga)
- **Pegar varios enlaces a la vez** (Ctrl+V con varias URLs) o arrastrarlos a la ventana
- **Estado «Procesando»** al mezclar/convertir con ffmpeg, y botón **«Mostrar en la carpeta»** al terminar
- 7 tests nuevos de la cola y del parser de progreso (27 en total)

### Changed
- El progreso se envía como **lista completa de la cola** en el evento `queue-updated` (antes un evento parcial por trabajo)
- `start_download` recibe ahora el título junto al enlace y las opciones
- Deshabilitado el drop nativo de Tauri (`dragDropEnabled`) para permitir arrastrar y soltar en HTML dentro del webview (necesario en Windows)

## [0.2.0] - 2026-10-15

### Added
- **Selector de formatos visual**: pestañas Video / Solo audio con las resoluciones reales del enlace
- **Contenedores**: MP4 (H.264+AAC forzado para compatibilidad), MKV y WEBM
- **Formatos de audio**: MP3, M4A/AAC, OGG/Vorbis, OPUS, FLAC, WAV y «Original» (sin recomprimir)
- **Calidad de audio**: 320 / 256 / 192 / 128 kbps
- **Control de volumen** (±20 dB) y **normalización** (loudnorm a -16 LUFS) vía ffmpeg
- **Metadatos y miniatura incrustados** en audio y video
- **Presets de un click**: Máxima calidad, Video 1080p, MP3 320k, FLAC, Audio original
- Resumen de opciones en cada fila de descarga y estado de ffmpeg en Ajustes
- 9 tests nuevos del armado de argumentos (16 en total)

### Notes
- El ajuste de volumen en **video** requiere re-codificar (`--recode-video`): se avisa en la UI
- En MP4 se prefiere H.264 + AAC; en MKV/WEBM se conservan los códecs originales

## [0.1.1] - 2026-10-15

### Added
- **Cookies desde el navegador** (`--cookies-from-browser`) o desde archivo `cookies.txt`, configurables en la nueva vista Ajustes
- **Detección automática de runtime JS** (deno/node/bun/qjs) y solver de desafíos EJS para YouTube
- Vista **Ajustes**: estado del motor (versión de yt-dlp, runtime JS) y botón «Probar conexión» con un video de prueba
- Errores accionables: el anti-bot de YouTube sugiere configurar cookies con acceso directo a Ajustes
- 7 tests unitarios del armado de argumentos y del parser de errores

### Changed
- La UI se organiza en vistas (Descargas / Ajustes) con sidebar navegable

## [0.1.0] - 2026-10-15

### Added
- **UI base estilo Linear**: layout con sidebar, tema oscuro, acento violeta (Tailwind 4)
- **Análisis de enlaces**: pega un link (o Ctrl+V en cualquier parte) → preview con thumbnail, título, canal y duración
- **Descargas en tiempo real**: barra de progreso, velocidad y ETA vía eventos Tauri; cancelar en marcha
- Backend Rust: comandos `probe_url`, `start_download`, `cancel_download`; JobManager con tokio
- Scaffold inicial: Tauri 2 + Svelte 5 (SvelteKit, adapter-static)
- CI en GitHub Actions: svelte-check + build (frontend), fmt + clippy (Rust, Linux y Windows)
- README, CONTRIBUTING y estructura base del repo

### Fixed
- Error 71 (Protocol error) en Wayland con NVIDIA: se deshabilita el renderer dmabuf de WebKitGTK al arrancar
