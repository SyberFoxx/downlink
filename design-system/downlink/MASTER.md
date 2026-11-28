# Sistema de diseño de Downlink

Fuente de verdad para la interfaz de escritorio y móvil. Las decisiones están
ancladas a los tokens que ya existen en `src/app.css` y `src/lib/themes.ts`, así
que este documento no inventa una segunda realidad: la ordena.

Generado con la skill `ui-ux-pro-max` (estilo `apple-native-experience`, el que
su catálogo recomienda para «media and utility products») y revisado a mano.

## Por qué no se usa el patrón que sugiere por defecto

La skill, con la consulta del producto, propone `Hero-Centric Design` y una
paleta roja de página de aterrizaje. **Se descarta**: Downlink es una app de
utilidad con navegación persistente, no una landing. Un hero con CTA dominante
no tiene dónde vivir en una ventana de escritorio ni en una barra inferior de
Android. Lo que sí se toma de esa recomendación es el criterio de tipografía
—una sola familia, jerarquía por peso y tamaño— y el de contraste alto.

## Principios

1. **La descarga es la protagonista.** Todo lo demás (ajustes, temas, historial)
   está a un clic, no en el camino.
2. **Estado visible siempre.** Una cola sin estado claro es una caja negra: cada
   trabajo dice qué hace, cuánto falta y qué pasó si falló.
3. **Nativo en cada plataforma.** Barra lateral en escritorio; navegación
   inferior y áreas seguras en Android. Mismo lenguaje, distinta ergonomía.
4. **Un token, ningún hex suelto.** Si un color no está en `app.css` como token,
   no va en un componente.

## Tokens

Los existentes en `src/app.css` son la base; los temas sobrescriben las mismas
variables en tiempo de ejecución (`themes.ts`), sin recompilar.

| Rol | Token | Uso |
|---|---|---|
| Fondo de la ventana | `--canvas` | Detrás de todo |
| Superficie de tarjeta | `--surface` | Filas, paneles, secciones |
| Superficie elevada | `--elevated` | Popovers, menús, inputs |
| Separadores | `--line` / `--line-strong` | Bordes de 1 px; el fuerte para foco de contenedor |
| Texto | `--ink` / `--ink-strong` | Cuerpo / títulos |
| Texto secundario | `--ink-soft` / `--ink-muted` | Descripciones / metadatos |
| Texto deshabilitado | `--ink-faint` | Solo sobre superficies, nunca sobre canvas |
| Acción | `--accent`, `--accent-hover`, `--accent-soft` | Botón primario, foco, énfasis |
| Semánticos | `--danger`, `--ok`, `--warn` | Error, completado, advertencia |

Reglas:
- Texto sobre `--canvas` y `--surface` con **contraste ≥ 4.5:1**. Los temas
  claros son los que más riesgo tienen: se auditan con el medidor, no a ojo.
- `--accent` nunca es color de texto suelto sobre canvas: va con `--accent-soft`
  o con `--accent-ink` encima.
- Estados semánticos siempre acompañados de icono o texto, nunca solo color.

## Tipografía

- **Una familia.** La del sistema (`system-ui`) en escritorio para sentirse
  nativa; el WebView de Android resuelve la suya (Roboto). Nada de cargar fuentes
  para una app de utilidad.
- **Escala**: 11 px metadatos (solo sobre superficies), 12 px etiquetas, 13–14 px
  UI y cuerpo en escritorio, **15–16 px en móvil** (por debajo de 15 el texto se
  lee mal a un brazo de distancia).
- **Jerarquía por peso**: 500 para títulos de sección, 400 para el resto. Sin
  mayúsculas sostenidas ni `letter-spacing` decorativo.
- Números de progreso, tamaños y tiempos con `font-variant-numeric: tabular-nums`
  para que no salten al actualizarse.

## Espaciado, radios y elevación

- Base **4 px**; la escala práctica es 4/8/12/16/24/32. Los grupos relacionados
  van a 8 y las secciones a 24–32.
- Radios: 6 px (inputs, chips), 8 px (botones), 10–12 px (tarjetas y paneles).
- Sin sombras decorativas: la jerarquía se resuelve con `--surface`,
  `--elevated` y bordes de 1 px. Una sola sombra suave para popovers.

## Movimiento

- 150 ms para cambios de estado, 200–250 ms para aparición de paneles, con
  `ease-out`.
- Se anima `transform` y `opacity`, **nunca `width`/`height`** (la barra de
  progreso ya usa escala interna).
- `@media (prefers-reduced-motion: reduce)` desactiva transiciones y deja los
  estados finales. Ya está contemplado en la vista de vistas; vale para todo.

## Componentes: estados obligatorios

Cada control define y se ve en: **reposo, hover, foco, activo, deshabilitado,
cargando** y **error** cuando aplique.

- **Foco**: anillo de 2 px con `--accent` y `:focus-visible`. Nunca `outline:
  none` sin reemplazo.
- **Táctil**: objetivo mínimo **44×44 px** y feedback de pulsación (escala 0.98)
  donde `(pointer: coarse)`.
- **Botón primario**: uno por vista. El resto son secundarios con borde.
- **Deshabilitado**: opacidad 0.5 y `cursor: not-allowed`; nunca esconderlo.

## Patrones de producto

- **Navegación**: barra lateral con iconos + etiqueta en escritorio; barra
  inferior de máximo 5 destinos en Android, con `env(safe-area-inset-bottom)`.
- **Cola**: cada fila muestra estado, progreso, velocidad/ETA y acciones
  contextuales (pausar, reanudar, cancelar, reintentar). El estado no se
  comunica solo por color.
- **Reordenar**: `Pointer Events` para que funcione al tacto (hoy usa arrastre
  HTML5, que no existe en móvil) y una alternativa por teclado.
- **Progreso**: barra con `aria-live="polite"` en el porcentaje; sin parpadeos.
  Cuando no hay porcentaje, indeterminada pero quieta si el sistema pide menos
  movimiento.
- **Avisos (toasts)**: apilados, descartables, por encima de la navegación
  inferior, con `role="status"` (éxito) o `role="alert"` (error).
- **Formularios**: etiqueta visible siempre; ayuda debajo; error junto al campo,
  no en un bloque al final.

## Accesibilidad: checklist de entrega

- [ ] Contraste ≥ 4.5:1 de texto y ≥ 3:1 de iconos y bordes funcionales, en
      **cada tema**, claro y oscuro.
- [ ] Foco visible en todos los controles y orden de tabulación lógico.
- [ ] Objetivos táctiles ≥ 44×44 px en móvil.
- [ ] Todo control con icono tiene `aria-label`.
- [ ] Estados (progreso, avisos, errores) anunciados con `aria-live` o `role`.
- [ ] Sin emojis como iconos: SVG del set propio.
- [ ] Áreas seguras respetadas en Android (barra inferior y cabecera).
- [ ] `prefers-reduced-motion` respetado.

## Cómo se aplica

1. **Móvil primero** (es donde hoy hay carencias reales): reordenar la cola con
   Pointer Events, objetivos táctiles en todas las filas, estados de carga.
2. **Escritorio**: jerarquía de la barra lateral, densidad de la cola, atajos.
3. **Auditoría de contraste por tema** con evidencia, no a ojo.

## Firma de la cola

Cada fila de la cola lleva un **riel de estado de 2 px** pegado al borde
izquierdo (`absolute inset-y-0 left-0 w-0.5`), coloreado por estado: acento al
descargar, verde al terminar, rojo al fallar, ámbar en pausa y hairline en
espera. La cola es **una sola bandeja** con separadores (`divide-y`), no una
pila de tarjetas: se recorre como una lista y el riel se lee de un vistazo.

## Caja y paneles (v1.0.1+)

- **Una sola caja**: toda vista va en `max-w-[1040px] px-6 py-10 md:px-10`. No
  hay columnas angostas centradas (768 px) salvo en móvil.
- **Título de página**: `text-[28px] font-semibold leading-tight tracking-tight`,
  con subtítulo `text-sm text-ink-muted max-w-[46ch]`.
- **Panel**: `rounded-2xl border border-line bg-surface/25`. Título de sección
  `text-[13px] font-medium text-ink-strong`. Ojo: un `span` con `size-6` necesita
  `block`, si no es en línea y colapsa a 1 px.
- **Control**: `rounded-lg`; los campos de texto no llevan borde propio cuando
  están dentro de un panel con `focus-within`.
- **Acción primaria**: acento, `rounded-lg`, sin sombra de color.
