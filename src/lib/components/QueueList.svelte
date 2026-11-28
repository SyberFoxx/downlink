<script lang="ts">
  import type { QueueJob } from "$lib/types";
  import DownloadRow from "$lib/components/DownloadRow.svelte";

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
  let dragCenters: { id: number; center: number }[] = [];
  let pendingY: number | null = null;
  let frame = 0;
  let listEl = $state<HTMLElement | null>(null);

  let active = $derived(
    jobs.filter((j) => j.status !== "done" && j.status !== "error" && j.status !== "cancelled")
      .length,
  );
  let finished = $derived(jobs.length - active);

  /** Ids de los pendientes, en el orden que ve el usuario. */
  function queuedIds(): number[] {
    return jobs.filter((j) => j.status === "queued").map((j) => j.id);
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

<section class="mt-10">
  <div class="mb-3 flex items-baseline justify-between gap-3">
    <div class="flex items-baseline gap-2">
      <h2 class="text-sm font-medium text-ink-strong">Cola de descargas</h2>
      {#if jobs.length > 0}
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

    {#if finished > 0}
      <button
        class="tap shrink-0 rounded-md border border-line px-2.5 py-1 text-[11px] text-ink-muted transition-colors hover:border-line-strong hover:text-ink-strong"
        onclick={onClearFinished}
      >
        Limpiar completadas
      </button>
    {/if}
  </div>

  {#if loading}
    <div class="space-y-2" aria-hidden="true">
      {#each [0, 1] as i (i)}
        <div class="rounded-xl border border-line bg-surface/40 px-4 py-3">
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
  {:else if jobs.length === 0}
    <div class="rounded-xl border border-dashed border-line px-6 py-10 text-center">
      <p class="text-sm text-ink-muted">Todavía no hay nada en la cola</p>
      <p class="mt-1 text-xs text-ink-faint">
        Pega enlaces con Ctrl+V o arrástralos a la ventana
      </p>
    </div>
  {:else}
    <div class="space-y-2" role="list" bind:this={listEl}>
      {#each jobs as job (job.id)}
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
        />
      {/each}
    </div>
  {/if}
</section>
