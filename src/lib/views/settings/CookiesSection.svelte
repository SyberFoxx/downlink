<script lang="ts">
  import { pickCookiesFile } from "$lib/api";
  import { settings } from "$lib/settings.svelte";
  import { toast } from "$lib/toast.svelte";
  import { extractError, isAndroid } from "$lib/utils";
  import type { BrowserInfo, CookiesMode } from "$lib/types";

  interface Props {
    browsers: BrowserInfo[];
  }

  let { browsers }: Props = $props();

  const modes: { id: CookiesMode; label: string; description: string }[] = [
    {
      id: "none",
      label: "Sin cookies",
      description: "Para sitios públicos que no exigen sesión",
    },
    {
      id: "browser",
      label: "Desde el navegador",
      description: "Recomendado para YouTube: usa tu sesión iniciada",
    },
    {
      id: "file",
      label: "Archivo cookies.txt",
      description: isAndroid()
        ? "Recomendado: expórtalo en el ordenador y pásalo al teléfono"
        : "Si usas un navegador portátil o quieres control manual",
    },
  ];

  const availableModes = $derived(
    isAndroid() ? modes.filter((mode) => mode.id !== "browser") : modes,
  );

  let browserMissing = $derived(
    settings.value.cookiesMode === "browser" && browsers.length === 0,
  );

  let fileMissing = $derived(
    settings.value.cookiesMode === "file" && !settings.value.cookiesFile,
  );

  async function chooseFile() {
    try {
      const file = await pickCookiesFile();
      if (file) settings.value.cookiesFile = file;
    } catch (e) {
      toast.error(`No se pudo abrir el selector de archivos. ${extractError(e)}`);
    }
  }
</script>

  <!-- Cookies -->
  <section class="mb-8">
    <h2 class="mb-1 text-[13px] font-medium text-ink-strong">Cookies</h2>
    <p class="mb-4 text-xs text-ink-muted">
      {#if isAndroid()}
        YouTube exige verificación anti-bot cada vez más seguido. En Android la única
        forma de usar tu sesión es un archivo <span class="text-ink">cookies.txt</span>
        exportado desde el navegador de tu ordenador.
      {:else}
        YouTube exige verificación anti-bot cada vez más seguido. Con las cookies de tu
        navegador (sesión iniciada) las descargas funcionan de forma confiable.
      {/if}
    </p>

    <div class="space-y-2">
      {#each availableModes as mode (mode.id)}
        <label
          class="flex cursor-pointer items-start gap-3 rounded-lg border px-3.5 py-2.5 transition-colors {settings.value.cookiesMode ===
          mode.id
            ? 'border-accent/60 bg-accent/5'
            : 'border-line bg-surface/30 hover:border-line-strong'}"
        >
          <input
            type="radio"
            name="cookies-mode"
            value={mode.id}
            bind:group={settings.value.cookiesMode}
            class="mt-0.5 size-3.5 max-md:size-5 accent-accent"
          />
          <span class="min-w-0">
            <span class="block text-sm text-ink">{mode.label}</span>
            <span class="block text-xs text-ink-muted">{mode.description}</span>
          </span>
        </label>
      {/each}
    </div>

    {#if settings.value.cookiesMode === "browser"}
      <div class="mt-3">
        {#if browserMissing}
          <p class="text-xs text-warn">
            No se detectó ningún navegador con perfil en este equipo.
          </p>
        {:else}
          <span class="mb-1 block text-xs text-ink-muted">Navegador</span>
          <select
            bind:value={settings.value.cookiesBrowser}
            aria-label="Navegador del que extraer cookies"
            class="tap w-full rounded-lg border border-line bg-surface/50 px-3 py-2 text-sm text-ink outline-none focus:border-accent"
          >
            {#each browsers as browser (browser.id)}
              <option value={browser.id}>{browser.label}</option>
            {/each}
          </select>
          <p class="mt-1.5 text-[11px] text-ink-faint">
            Debe estar iniciada la sesión en YouTube. Si falla, cierra el navegador e
            intenta de nuevo.
          </p>
        {/if}
      </div>
    {:else if settings.value.cookiesMode === "file"}
      <div class="mt-3">
        <div class="flex gap-2">
          <input
            type="text"
            bind:value={settings.value.cookiesFile}
            placeholder="/ruta/a/cookies.txt"
            class="tap min-w-0 flex-1 rounded-lg border border-line bg-surface/50 px-3 py-2 text-sm text-ink outline-none placeholder:text-ink-faint focus:border-accent"
          />
          <button
            class="tap rounded-lg border border-line px-3 text-sm text-ink-strong transition-colors hover:bg-surface"
            onclick={chooseFile}
          >
            Elegir…
          </button>
        </div>
        {#if fileMissing}
          <p class="mt-1.5 text-[11px] text-warn">
            Selecciona un archivo cookies.txt
          </p>
        {/if}
      </div>
    {/if}
  </section>
