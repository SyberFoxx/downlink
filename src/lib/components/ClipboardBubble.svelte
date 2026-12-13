<script lang="ts">
  /**
   * Burbuja de escritorio: aparece cuando hay un enlace nuevo en el portapapeles.
   * No descarga nada; solo ofrece hacerlo.
   */
  interface Props {
    url: string;
    onDownload: () => void;
    onDismiss: () => void;
  }

  let { url, onDownload, onDismiss }: Props = $props();
</script>

<div
  class="fixed bottom-4 right-4 z-40 w-[340px] max-w-[calc(100vw-2rem)] rounded-xl border border-line bg-elevated/95 p-3"
  role="status"
  aria-live="polite"
>
  <div class="flex items-start justify-between gap-2">
    <p class="text-[11px] font-medium text-ink-soft">Enlace copiado</p>
    <button
      class="tap tap-center -mr-1 -mt-1 rounded-md p-1 text-ink-muted transition-colors hover:bg-surface hover:text-ink"
      aria-label="Descartar el enlace copiado"
      onclick={onDismiss}
    >
      <svg class="size-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
        <path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12" />
      </svg>
    </button>
  </div>
  <p class="mt-1 truncate font-mono text-[11px] text-ink-muted" title={url}>{url}</p>
  <div class="mt-2.5 flex items-center justify-end gap-2">
    <button
      class="tap rounded-md border border-line px-2.5 py-1 text-[11px] text-ink-soft transition-colors hover:bg-surface hover:text-ink"
      onclick={onDismiss}
    >
      Ahora no
    </button>
    <button
      class="tap rounded-md bg-accent px-2.5 py-1 text-[11px] font-medium text-accent-ink transition-colors hover:bg-accent-hover"
      onclick={onDownload}
    >
      Descargar
    </button>
  </div>
</div>
