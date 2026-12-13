<script lang="ts">
  import type { QueueJob } from "$lib/types";
  import DownloadRow from "$lib/components/DownloadRow.svelte";
  import { prioritizeOrder } from "$lib/queue-order";

  interface Props {
    jobs: QueueJob[];
    /** El backend aún no ha enviado la primera foto de la cola. */
    loading?: boolean;
    onPause: (id: number) => void;
    onResume: (id: number) => void;
    onCancel: (id: number) => void;
    onRetry: (id: number) => void;
    onReveal: (job: QueueJob) => void;
    onReorder: (ids: number[]) => void;
    onClearFinished: () => void;
  }

  let {
    jobs,
    loading = false,
    onPause,
    onResume,
    onCancel,
    onRetry,
    onReveal,
    onReorder,
    onClearFinished,
  }: Props = $props();

  let dragId = $state<number | null>(null);
  let dragOverId = $state<number | null>(null);
  /** Terminadas ocultas mientras corre la ventana de «Deshacer». */
  let ocultas = $state<number[]>([]);
  let deshacer = $state(false);
  let temporizador: ReturnType<typeof setTimeout> | null = null;

  let visibles = $derived(jobs.filter((j) => !ocultas.includes(j.id)));

  /** Modo de selección múltiple y los trabajos marcados. */
  let selecting = $state(false);
  let selected = $state<Set<number>>(new Set());
  let failed = $derived(
    visibles.filter((j) => j.status === "error" || j.status === "cancelled").length,
  );
  let selectedJobs = $derived(visibles.filter((j) => selected.has(j.id)));
  let hasRetryableSelected = $derived(
    selectedJobs.some((j) => j.status === "error" || j.status === "cancelled"),
  );
  let dragCenters: { id: number; center: number }[] = [];
  let pendingY: number | null = null;
  let frame = 0;
  let listEl = $state<HTMLElement | null>(null);

  let active = $derived(
    visibles.filter((j) => j.status !== "done" && j.status !== "error" && j.status !== "cancelled")
      .length,
  );
  let finished = $derived(visibles.length - active);

  // Cuando el backend ya quitó las terminadas, la lista oculta sobra.
  $effect(() => {
    if (ocultas.length > 0 && !jobs.some((j) => ocultas.includes(j.id))) {
      ocultas = [];
    }
  });

  function toggleSelecting() {
    selecting = !selecting;
    if (!selecting) selected = new Set();
  }

  function toggleSelect(id: number) {
    const next = new Set(selected);
    if (next.has(id)) {
      next.delete(id);
    } else {
      next.add(id);
    }
    selected = next;
  }

  /** Reencola todos los fallidos o cancelados de una vez. */
  function retryAllFailed() {
    for (const job of visibles) {
      if (job.status === "error" || job.status === "cancelled") onRetry(job.id);
    }
  }

  function retrySelected() {
    for (const job of selectedJobs) {
      if (job.status === "error" || job.status === "cancelled") onRetry(job.id);
    }
    selected = new Set();
  }

  function removeSelected() {
    for (const job of selectedJobs) onCancel(job.id);
    selected = new Set();
  }

  /** Manda un pendiente al principio de la cola (prioridad por fila). */
  function prioritize(id: number) {
    const order = queuedIds();
    const siguiente = prioritizeOrder(order, id);
    if (siguiente !== order) onReorder(siguiente);
  }

  // Un trabajo que desaparece no puede seguir seleccionado.
  $effect(() => {
    if (selected.size > 0 && !jobs.some((j) => selected.has(j.id))) {
      selected = new Set();
    }
  });

  /** Oculta las terminadas y deja 6 s para deshacer antes de borrarlas de verdad. */
  function limpiarTerminadas() {
    const ids = visibles
      .filter((j) => j.status === "done" || j.status === "error" || j.status === "cancelled")
      .map((j) => j.id);
    if (ids.length === 0) return;
    ocultas = [...ocultas, ...ids];
    deshacer = true;
    if (temporizador) clearTimeout(temporizador);
    temporizador = setTimeout(() => {
      deshacer = false;
      onClearFinished();
    }, 6000);
  }

  function deshacerLimpiar() {
    if (temporizador) clearTimeout(temporizador);
    temporizador = null;
    deshacer = false;
    ocultas = [];
  }

  /** Ids de los pendientes, en el orden que ve el usuario. */
  function queuedIds(): number[] {
    return visibles.filter((j) => j.status === "queued").map((j) => j.id);
  }

  function move(sourceId: number, targetId: number) {
    const order = queuedIds();
    const from = order.indexOf(sourceId);
    const to = order.indexOf(targetId);
    if (from === -1 || to === -1 || from === to) return;
    order.splice(to, 0, ...order.splice(from, 1));
    onReorder(order);
  }

  /**
   * Empieza el reordenamiento con el puntero.
   *
   * Se usa Pointer Events en vez de arrastre HTML5 porque en una pantalla
   * táctil `dragstart` no existe: con HTML5 el reordenamiento solo funcionaba
   * con ratón. La captura del puntero mantiene los eventos en el asa aunque el
   * dedo salga de la fila.
   */
  function handleReorderStart(id: number, event: PointerEvent) {
    if (event.button !== 0 || !queuedIds().includes(id)) return;
    event.preventDefault();
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    dragId = id;
    dragOverId = id;
    // Los centros se miden una sola vez: leer el layout de cada fila en cada
    // `pointermove` fuerza un reflow por movimiento y se siente como un tirón.
    dragCenters = [];
    if (listEl) {
      for (const row of listEl.querySelectorAll<HTMLElement>("[data-job-id]")) {
        const rowId = Number(row.dataset.jobId);
        if (!queuedIds().includes(rowId)) continue;
        const box = row.getBoundingClientRect();
        dragCenters.push({ id: rowId, center: box.top + box.height / 2 });
      }
    }
  }

  function handleReorderMove(event: PointerEvent) {
    if (dragId === null) return;
    // Un cálculo por frame como mucho, no uno por evento.
    pendingY = event.clientY;
    if (frame !== 0) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      const y = pendingY;
      if (y === null) return;
      let closest: number | null = null;
      let closestDistance = Number.POSITIVE_INFINITY;
      for (const row of dragCenters) {
        const distance = Math.abs(y - row.center);
        if (distance < closestDistance) {
          closestDistance = distance;
          closest = row.id;
        }
      }
      if (closest !== null) dragOverId = closest;
    });
  }

  function handleReorderEnd(event: PointerEvent) {
    const source = dragId;
    const target = dragOverId;
    dragId = null;
    dragOverId = null;
    dragCenters = [];
    pendingY = null;
    if (frame !== 0) {
      cancelAnimationFrame(frame);
      frame = 0;
    }
    if (source === null || target === null) return;
    if ((event.currentTarget as HTMLElement).hasPointerCapture(event.pointerId)) {
      (event.currentTarget as HTMLElement).releasePointerCapture(event.pointerId);
    }
    move(source, target);
  }

  /** Alternativa con teclado: flechas arriba/abajo sobre el asa. */
  function handleReorderKey(id: number, direction: -1 | 1) {
    const order = queuedIds();
    const from = order.indexOf(id);
    const to = from + direction;
    if (from === -1 || to < 0 || to >= order.length) return;
    move(id, order[to]);
  }
</script>

<section class="mt-12">
  <div class="mb-2.5 flex items-baseline justify-between gap-3 px-1">
    <div class="flex items-baseline gap-2">
      <h2 class="text-[13px] font-medium text-ink-strong">Cola</h2>
      {#if visibles.length > 0}
        <span class="text-xs text-ink-faint">
          {#if active > 0}
            {active} activa{active === 1 ? "" : "s"}
          {/if}
          {#if active > 0 && finished > 0}·{/if}
          {#if finished > 0}
            {finished} terminada{finished === 1 ? "" : "s"}
          {/if}
        </span>
      {/if}
    </div>

    <div class="flex items-center gap-1">
      {#if failed > 0 && !selecting}
        <button
          class="tap shrink-0 rounded-md px-2 py-1 text-[11px] text-ink-muted transition-colors hover:bg-surface hover:text-accent"
          onclick={retryAllFailed}
        >
          Reintentar fallidos
        </button>
      {/if}
      {#if visibles.length > 0}
        <button
          class="tap shrink-0 rounded-md px-2 py-1 text-[11px] text-ink-muted transition-colors hover:bg-surface hover:text-ink-strong"
          onclick={toggleSelecting}
        >
          {selecting ? "Listo" : "Seleccionar"}
        </button>
      {/if}
      {#if finished > 0 && !selecting}
        <button
          class="tap shrink-0 rounded-md px-2 py-1 text-[11px] text-ink-muted transition-colors hover:bg-surface hover:text-ink-strong"
          onclick={limpiarTerminadas}
        >
          Limpiar completadas
        </button>
      {/if}
    </div>
  </div>

  {#if selecting}
    <div
      class="mb-2.5 flex flex-wrap items-center justify-between gap-2 rounded-lg border border-line bg-surface/40 px-4 py-2 text-xs text-ink-soft"
    >
      <span>{selected.size} seleccionado{selected.size === 1 ? "" : "s"}</span>
      <div class="flex items-center gap-1">
        <button
          class="tap rounded-md px-2 py-1 text-[11px] transition-colors hover:bg-surface disabled:opacity-40 {hasRetryableSelected
            ? 'text-accent'
            : 'text-ink-muted'}"
          disabled={!hasRetryableSelected}
          onclick={retrySelected}
        >
          Reintentar
        </button>
        <button
          class="tap rounded-md px-2 py-1 text-[11px] text-ink-muted transition-colors hover:bg-surface hover:text-ink-strong disabled:opacity-40"
          disabled={selected.size === 0}
          onclick={removeSelected}
        >
          Quitar
        </button>
      </div>
    </div>
  {/if}

  {#if deshacer}
    <div
      class="mb-2.5 flex items-center justify-between gap-3 rounded-lg border border-line bg-surface/40 px-4 py-2 text-xs text-ink-soft"
    >
      <span>Se quitaron las terminadas; se borran del todo en unos segundos.</span>
      <button
        class="tap shrink-0 rounded-md border border-line px-2.5 py-1 text-[11px] text-ink transition-colors hover:bg-surface"
        onclick={deshacerLimpiar}
      >
        Deshacer
      </button>
    </div>
  {/if}

  {#if loading}
    <div class="space-y-2" aria-hidden="true">
      {#each [0, 1] as i (i)}
        <div class="rounded-2xl border border-line bg-surface/25 px-4 py-3">
          <div class="flex items-center gap-3">
            <div class="size-6 shrink-0 animate-pulse rounded-full bg-elevated"></div>
            <div class="min-w-0 flex-1 space-y-1.5">
              <div class="h-3.5 w-1/2 animate-pulse rounded bg-elevated"></div>
              <div class="h-2.5 w-1/3 animate-pulse rounded bg-elevated"></div>
            </div>
            <div class="flex w-44 shrink-0 justify-end max-md:w-auto">
              <div class="size-6 animate-pulse rounded-md bg-elevated"></div>
            </div>
          </div>
        </div>
      {/each}
    </div>
  {:else if visibles.length === 0}
    <!-- Estado vacío sin recuadro punteado: una bandeja quieta con sus dos
         formas de entrar, para que la vista no parezca un formulario sin usar. -->
    <div
      class="flex flex-col items-center rounded-2xl border border-line bg-surface/20 px-6 py-14 text-center"
    >
      <span
        class="grid size-10 place-items-center rounded-xl border border-line bg-elevated/60 text-ink-muted"
      >
        <svg
          class="size-[18px]"
          fill="none"
          viewBox="0 0 24 24"
          stroke="currentColor"
          stroke-width="1.75"
          aria-hidden="true"
        >
          <path
            stroke-linecap="round"
            stroke-linejoin="round"
            d="M3 16.5v2.25A2.25 2.25 0 0 0 5.25 21h13.5A2.25 2.25 0 0 0 21 18.75V16.5M16.5 12 12 16.5m0 0L7.5 12m4.5 4.5V3"
          />
        </svg>
      </span>
      <p class="mt-3 text-[13px] font-medium text-ink-soft">La cola está vacía</p>
      <p class="mt-1 text-[11px] text-ink-faint">
        Lo que descargues aparece acá con su progreso
      </p>
      <div
        class="mt-4 flex flex-wrap items-center justify-center gap-x-4 gap-y-2 text-[11px] text-ink-faint"
      >
        <span class="flex items-center gap-1.5">
          <kbd
            class="rounded border border-line bg-elevated px-1.5 py-0.5 font-mono text-[10px] text-ink-soft"
            >Ctrl</kbd
          >
          <kbd
            class="rounded border border-line bg-elevated px-1.5 py-0.5 font-mono text-[10px] text-ink-soft"
            >V</kbd
          >
          pegar un enlace
        </span>
        <span class="text-line-strong">·</span>
        <span>arrastrarlo a la ventana</span>
      </div>
    </div>
  {:else}
    <div
      class="divide-y divide-line/50 overflow-hidden rounded-2xl border border-line bg-surface/25"
      role="list"
      bind:this={listEl}
    >
      {#each visibles as job (job.id)}
        <DownloadRow
          {job}
          reorderable={job.status === "queued"}
          dragging={dragId === job.id}
          dragOver={dragOverId === job.id && dragId !== null && dragId !== job.id}
          {onPause}
          {onResume}
          {onCancel}
          {onRetry}
          {onReveal}
          onReorderStart={handleReorderStart}
          onReorderMove={handleReorderMove}
          onReorderEnd={handleReorderEnd}
          onReorderKey={handleReorderKey}
          selecting={selecting}
          selected={selected.has(job.id)}
          onSelect={() => toggleSelect(job.id)}
          canPrioritize={job.status === "queued" && queuedIds()[0] !== job.id}
          onPrioritize={prioritize}
        />
      {/each}
    </div>
  {/if}
</section>
