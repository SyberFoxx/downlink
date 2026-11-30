# Landing de Downlink

Sitio público en GitHub Pages para el repositorio, construido aparte de la app
Svelte para no tocar el build de Tauri. Rama `feat/site`, sin PR (el push y la
creación de PR los decide el dueño). Runner: no aplica test automático; la
verificación es Playwright sobre el sitio servido en local.

## Specs

- **S1** Página estática en `site/` (HTML, CSS, JS sin dependencias), publicada
  con un workflow de Pages en `.github/workflows/pages.yml`. La app no cambia:
  `npm run build` y `npm run tauri build` siguen funcionando igual.
- **S2** Copy en inglés, sin afirmaciones inventadas: solo hechos del README
  (1800+ sitios, 10 temas, `yt-dlp`/`ffmpeg`/QuickJS autogestionados y
  verificados, SponsorBlock, cookies, recorte, subtítulos, historial, cola
  persistente, 6 instaladores).
- **S3** La vista previa del producto es la app real maquetada en HTML con su
  propio sistema: barra lateral, campo de enlace protagonista, cola con el riel
  de 2 px por estado, tipografías y medidas de `design-system/downlink/MASTER.md`.
- **S4** Los 10 temas de `src/lib/themes.ts` repintan la página al hacer clic,
  con el acento y el esquema claro/oscuro correctos, persistidos en
  `localStorage` y aplicados antes del primer pintado.
- **S5** Sin errores ni callejones: anclas internas existentes, enlaces externos
  reales, `404.html` que vuelve al inicio, sin overflow horizontal, sin errores
  de consola ni peticiones fallidas.
- **S6** Accesible: contraste AA en cada tema, foco visible, navegación por
  teclado, `prefers-reduced-motion` respetado (la cola no anima).
- **S7** Tarjeta social 1200×630 en `site/og.png` con las mismas tipografías.
- **S8** Instalación usable: elegir plataforma da el comando real del README, con
  botón de copiar y enlace a *Releases*.
- **S9** Un fondo animado a pantalla completa: campo de corriente en canvas,
  con estelas finas que caen con un sesgo hacia abajo, dos planos de
  profundidad, unas pocas en el acento del tema. Sigue a los diez temas, se
  retira al entrar en el documento y queda quieto con `prefers-reduced-motion`.

## Tasks

- T1 Documento y tokens (S2, S4) — hecho
- T2 Estructura y hoja de estilos (S1, S3, S6) — hecho
- T3 Comportamiento: temas, cola, instalación, copiar (S4, S5, S8) — hecho
- T4 Tarjeta social, 404, workflow, badge del README (S1, S5, S7) — hecho
- T5 Fondo animado (S9) — hecho

## Log

- **L1** «pues, hagamos lo de dowlink que tanto, monta todo tienes la skills
  profesional para eso, algo sorprendente y unico, necesitamos algo de
  ultracalidad, funcionalidad bien o bueno, lo que se pueda y que no deje
  errores a redirecciones y eso»
- **L2** Dirección de diseño (skill `unslop`): producto = descargador para quien
  quiere archivos, no pestañas; carácter = exacto, táctil, de turno de noche;
  mundo = panel de instrumentos, contadores de transferencia; momentos = la
  ventana con la cola viva y el selector de temas que repinta la página; firma =
  el riel de estado de 2 px, también como marca de cada sección.
- **L3** La página va en inglés (el README principal es inglés y el público es
  internacional) y la ventana de la app queda en español, como se distribuye.
  Commits y comentarios en español, según `AGENTS.md`.
- **L4** Se probó primero una traza a página completa, fija detrás del contenido:
  al hacer scroll la línea cruzaba la lista de estados y el texto de la sección
  «01» y se leía como un fallo de render. Descartada. También se probó un pulso
  viajando por cada divisoria: a la opacidad que no parecía una barra de carga
  era invisible, así que se quitó. Lo que quedó es una franja entre el texto y
  la ventana, a sangre, sin poder cruzarse con nada.
- **L5** La franja de caudal no se percibía como fondo («no veo nada»): era un
  registro de 112 px, no atmósfera. Se reemplaza por un campo de corriente a
  pantalla completa. Probado a densidad y opacidad altas, ensuciaba el texto de
  las secciones; la solución fue dos planos de profundidad, densidad media y
  retirar el fondo al 40% al hacer scroll. En temas claros las líneas bajan al
  62% porque parecían rayones.
