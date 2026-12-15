<script lang="ts">
  import { onMount } from "svelte";
  import {
    appFolders,
    appVersion,
    copyText,
    defaultDownloadDir,
    diagnosticReport,
    detectBrowsers,
    engineInfo,
    logFilePath,
    pickDownloadTree,
    openExternal,
    pickDownloadFolder,
    probeUrl,
    trayAvailable,
  } from "$lib/api";
  import Logo from "$lib/components/Logo.svelte";
  import CookiesSection from "$lib/views/settings/CookiesSection.svelte";
  import EngineSection from "$lib/views/settings/EngineSection.svelte";
  import { DEFAULT_FILENAME_TEMPLATE, previewTemplate } from "$lib/options";
  import { settings } from "$lib/settings.svelte";
  import { toast } from "$lib/toast.svelte";
  import { appUpdate, checkForAppUpdate, installUpdate } from "$lib/update.svelte";
  import { extractError, isAndroid } from "$lib/utils";
  import type { BrowserInfo, EngineInfo, ShareAction } from "$lib/types";

  /** Repositorio del proyecto, para enlazarlo desde «Acerca de». */
  const REPO_URL = "https://github.com/SyberFoxx/downlink";
  /** Documentación en línea (el README del repositorio). */
  const DOCS_URL = `${REPO_URL}#readme`;

  /**
   * Prueba que exige cookies: YouTube responde «Sign in to confirm you're not a
   * bot» a las IP que considera sospechosas, así que este botón solo sirve para
   * comprobar que las cookies están bien puestas.
   */
  const TEST_URL_YOUTUBE = "https://www.youtube.com/watch?v=jNQXAC9IVRw";
  /**
   * Prueba que **no** necesita cookies: un vídeo libre de Wikimedia Commons.
   * Sirve para saber si el motor funciona cuando el problema es solo YouTube;
   * si esta falla, el fallo está en la conexión o en los motores, no en las
   * cookies.
   */
  const TEST_URL_NO_COOKIES =
    "https://commons.wikimedia.org/wiki/File:Big_Buck_Bunny_medium.ogv";

  let browsers = $state<BrowserInfo[]>([]);
  let engine = $state<EngineInfo | null>(null);
  let loaded = $state(false);
  let saving = $state(false);
  let saved = $state(false);

  /** Carpeta de descargas del sistema (se muestra como referencia). */
  let systemDir = $state<string | null>(null);
  /** Carpetas propias de la app (Android), donde sí se puede escribir. */
  let androidFolders = $state<string[]>([]);
  /** Versión del binario, para la sección «Acerca de». */
  let version = $state("");
  /** Archivo de registro, para poder enseñarlo (solo escritorio). */
  let logPath = $state<string | null>(null);
  let copying = $state(false);

  async function chooseTree() {
    try {
      const uri = await pickDownloadTree();
      if (!uri) return;
      settings.value.androidTreeUri = uri;
      toast.success("Carpeta elegida. Guardá los cambios para usarla.");
    } catch (e) {
      toast.error(extractError(e));
    }
  }

  /** «primary:Download» → «Download», para enseñar la carpeta elegida. */
  function treeLabel(uri: string): string {
    const last = decodeURIComponent(uri.split("/").pop() ?? uri);
    return last.includes(":") ? (last.split(":").pop() ?? last) : last;
  }

  /** Copia el informe de diagnóstico al portapapeles. */
  async function copyReport() {
    copying = true;
    try {
      const reporte = await diagnosticReport();
      await copyText(reporte);
      toast.success("Informe copiado al portapapeles.");
    } catch (e) {
      toast.error(`No se pudo copiar el informe. ${extractError(e)}`);
    } finally {
      copying = false;
    }
  }

  /**
   * Nombre corto y legible de una carpeta propia de la app. La ruta completa es
   * larguísima (`/storage/emulated/0/Android/data/com.ramses.downlink/files/…`),
   * así que se muestra solo la parte que el usuario reconoce.
   */
  function shortFolder(folder: string): string {
    const last = folder.split("/").filter(Boolean).pop() ?? folder;
    return last === "files" ? "General" : last;
  }
  /** `true`/`false` si el sistema confirma; `null` si aún no se sabe. */
  let trayOk = $state<boolean | null>(null);

  /**
   * Qué prueba está en marcha, o `null`. Se usa para que cada botón muestre
   * «Probando…» solo el suyo.
   */
  let testing = $state<"youtube" | "no-cookies" | null>(null);
  let testResult = $state<{ ok: boolean; message: string } | null>(null);


  /// Modos que tienen sentido donde corre la app. En Android «desde el navegador»
  /// es imposible y además engañoso, así que no se muestra:
  ///
  /// - Cada app vive en su propia jaula (`/data/data/<paquete>`) y las cookies de
  ///   Chrome, Brave o Samsung son **suyas**, no nuestras: no se pueden leer. Es
  ///   el mismo aislamiento que impide ejecutar binarios fuera de
  ///   `nativeLibraryDir`.
  /// - Aunque se pudieran copiar, Android las cifra con una clave del sistema:
  ///   harían falta root o ser el propio navegador.
  /// - `--cookies-from-browser` busca ficheros de perfil locales que en Android no
  ///   existen.
  ///
  /// La única vía real es pasar un `cookies.txt`, así que ahí esa pasa a ser la
  /// opción recomendada.

  const shareModes: { id: ShareAction; label: string; description: string }[] = [
    {
      id: "download",
      label: "Descargar directamente",
      description:
        "Empieza a descargar con las opciones de la vista Descargar, sin pasos intermedios",
    },
    {
      id: "preview",
      label: "Mostrar la vista previa",
      description:
        "Te deja elegir calidad, formato y carpeta antes de descargar",
    },
  ];

  onMount(async () => {
    // Carga tolerante: si algo falla, los botones se habilitan igualmente y el
    // usuario ve el aviso. Lo importante es que `loaded` se marque **pase lo que
    // pase**: si `settings.load()` revienta (en Android puede, porque toca
    // rutas y servicios que no existen), antes se salía de la función sin pasar
    // por el `finally` y los botones —«Probar conexión», «Guardar»— se quedaban
    // deshabilitados para siempre.
    try {
      await settings.load();
      const [detected, info, defaultDir, hasTray, ownFolders, ver, log] =
        await Promise.all([
          detectBrowsers(),
          engineInfo(),
          defaultDownloadDir(),
          trayAvailable(),
          isAndroid() ? appFolders() : Promise.resolve([]),
          appVersion().catch(() => ""),
          logFilePath().catch(() => null),
        ]);
      browsers = detected;
      engine = info;
      systemDir = defaultDir;
      trayOk = hasTray;
      androidFolders = ownFolders;
      version = ver;
      logPath = log;
      if (!settings.value.cookiesBrowser && detected.length > 0) {
        settings.value.cookiesBrowser = detected[0].id;
      }
    } catch (e) {
      toast.error(
        `No se pudo leer el estado de este equipo. ${extractError(e)}`,
      );
    } finally {
      loaded = true;
    }
  });

  async function refreshEngine() {
    try {
      engine = await engineInfo();
    } catch {
      // Si falla, se conserva la información previa.
    }
  }

  async function save() {
    saving = true;
    saved = false;
    // `settings.save()` ya avisa con toast si falla; solo celebramos si fue bien.
    const ok = await settings.save();
    if (ok) {
      saved = true;
      setTimeout(() => (saved = false), 2500);
    }
    saving = false;
  }

  async function chooseFolder() {
    try {
      const folder = await pickDownloadFolder();
      if (folder) settings.value.downloadDir = folder;
    } catch (e) {
      toast.error(`No se pudo abrir el selector de carpetas. ${extractError(e)}`);
    }
  }

  async function testConnection(url: string) {
    testing = url === TEST_URL_YOUTUBE ? "youtube" : "no-cookies";
    testResult = null;
    try {
      await settings.save();
      const info = await probeUrl(url);
      testResult = {
        ok: true,
        message: `Funciona: "${info.title}" (${info.formatsCount} formatos disponibles)`,
      };
    } catch (e) {
      testResult = {
        ok: false,
        message: typeof e === "string" ? e : "La prueba falló",
      };
    } finally {
      testing = null;
    }
  }

</script>

<div class="mx-auto max-w-[1040px] px-6 py-10 md:px-10">
  <header class="mb-8">
    <h1 class="text-[28px] font-semibold leading-tight tracking-tight text-ink">Ajustes</h1>
    <p class="mt-1 text-sm text-ink-muted">
      Configuración del motor de descargas
    </p>
  </header>

  <CookiesSection {browsers} />
  <EngineSection {engine} {logPath} onChanged={refreshEngine} />

  <!-- Compartir desde otras apps (solo Android) -->
  {#if isAndroid()}
    <section class="mb-8">
      <h2 class="mb-1 text-[13px] font-medium text-ink-strong">
        Compartir desde otras apps
      </h2>
      <p class="mb-4 text-xs text-ink-muted">
        Al compartir un enlace desde YouTube o cualquier otra app, Downlink lo recibe
        al momento. Elige qué quieres que haga con él.
      </p>

      <div class="space-y-2">
        {#each shareModes as mode (mode.id)}
          <label
            class="flex cursor-pointer items-start gap-3 rounded-lg border px-3.5 py-2.5 transition-colors {settings.value
              .shareAction === mode.id
              ? 'border-accent/60 bg-accent/5'
              : 'border-line bg-surface/30 hover:border-line-strong'}"
          >
            <input
              type="radio"
              name="share-action"
              value={mode.id}
              bind:group={settings.value.shareAction}
              class="mt-0.5 size-3.5 max-md:size-5 accent-accent"
            />
            <span class="min-w-0">
              <span class="block text-sm text-ink">{mode.label}</span>
              <span class="block text-xs text-ink-muted">{mode.description}</span>
            </span>
          </label>
        {/each}
      </div>
    </section>
  {/if}

  <!-- Cola -->
  <section class="mb-8">
    <h2 class="mb-1 text-[13px] font-medium text-ink-strong">Cola de descargas</h2>
    <p class="mb-4 text-xs text-ink-muted">
      Más descargas simultáneas aprovechan mejor la conexión, pero compiten entre sí
      y con el resto de tus aplicaciones.
    </p>
    <div class="flex items-center gap-3">
      <select
        bind:value={settings.value.concurrency}
        aria-label="Descargas simultáneas"
        class="tap w-40 rounded-lg border border-line bg-surface/50 px-3 py-2 text-sm text-ink outline-none focus:border-accent"
      >
        {#each [1, 2, 3, 4, 6, 8] as n (n)}
          <option value={n}>{n} simultánea{n === 1 ? "" : "s"}</option>
        {/each}
      </select>
    </div>
    <p class="mt-1.5 text-[11px] text-ink-faint">
      Aplica de inmediato: si subes el número, arrancan los pendientes de la cola.
    </p>

    <div class="mt-4 flex items-center gap-3">
      <select
        bind:value={settings.value.concurrentFragments}
        aria-label="Fragmentos simultáneos por descarga"
        class="tap w-40 rounded-lg border border-line bg-surface/50 px-3 py-2 text-sm text-ink outline-none focus:border-accent"
      >
        {#each [1, 2, 4, 8, 16] as n (n)}
          <option value={n}>{n} fragmento{n === 1 ? "" : "s"}</option>
        {/each}
      </select>
      <p class="text-[11px] text-ink-faint">
        Por descarga; se aplica a la siguiente.
      </p>
    </div>
  </section>

  <!-- Descargas y comportamiento -->
  <section class="mb-8">
    <h2 class="mb-1 text-[13px] font-medium text-ink-strong">Descargas</h2>
    <p class="mb-4 text-xs text-ink-muted">
      Dónde se guardan los archivos y qué ocurre al terminar o al cerrar la ventana.
    </p>

    <span class="mb-1 block text-xs text-ink-muted">Carpeta de destino</span>
    {#if isAndroid()}
      <!-- En Android no se ofrece el selector del sistema: devuelve un
           `content://` que el motor de descarga no puede usar como carpeta. Se
           eligen las carpetas propias de la app, que sí son rutas reales y no
           piden permisos. -->
      <select
        value={settings.value.downloadDir ?? ""}
        aria-label="Carpeta de destino de las descargas"
        class="tap w-full rounded-lg border border-line bg-surface/50 px-3 py-2 text-sm text-ink outline-none focus:border-accent"
        onchange={(event) => {
          const value = event.currentTarget.value;
          settings.value.downloadDir = value || null;
        }}
      >
        <option value="">Predeterminada</option>
        {#each androidFolders as folder (folder)}
          <option value={folder}>{shortFolder(folder)}</option>
        {/each}
      </select>
      <p class="mt-1.5 text-[11px] text-ink-faint">
        El vídeo o audio terminado se copia a la galería del teléfono, así que lo
        verás en tu app de Fotos o de Música. Esta carpeta solo decide dónde se
        prepara la descarga mientras llega.
      </p>

      <div class="mt-3 flex flex-wrap items-center gap-2">
        <button
          class="tap rounded-lg border border-line px-3 py-2 text-sm text-ink-strong transition-colors hover:bg-surface"
          onclick={chooseTree}
        >
          Elegir carpeta del sistema…
        </button>
        {#if settings.value.androidTreeUri}
          <span class="text-[11px] text-ink-muted">
            Se copia a «{treeLabel(settings.value.androidTreeUri)}»
          </span>
          <button
            class="tap rounded-lg border border-line px-2.5 py-1.5 text-xs text-ink-soft transition-colors hover:bg-surface hover:text-ink"
            onclick={() => (settings.value.androidTreeUri = null)}
          >
            Volver a la galería
          </button>
        {/if}
      </div>
      <p class="mt-1.5 text-[11px] text-ink-faint">
        Con una carpeta elegida, el archivo terminado se copia ahí (con permiso
        persistente); sin ella, a la galería.
      </p>
    {:else}
      <div class="flex flex-wrap gap-2">
        <input
          type="text"
          readonly
          value={settings.value.downloadDir ?? ""}
          placeholder={systemDir
            ? `Sistema · ${systemDir}`
            : "Carpeta de Descargas del sistema"}
          aria-label="Carpeta de destino de las descargas"
          class="tap min-w-0 flex-1 rounded-lg border border-line bg-surface/50 px-3 py-2 text-sm text-ink outline-none placeholder:text-ink-faint focus:border-accent"
        />
        <button
          class="tap rounded-lg border border-line px-3 text-sm text-ink-strong transition-colors hover:bg-surface"
          onclick={chooseFolder}
        >
          Elegir…
        </button>
        {#if settings.value.downloadDir}
          <button
            class="tap rounded-lg border border-line px-3 text-sm text-ink-soft transition-colors hover:bg-surface hover:text-ink"
            onclick={() => (settings.value.downloadDir = null)}
          >
            Usar la del sistema
          </button>
        {/if}
      </div>
      <p class="mt-1.5 text-[11px] text-ink-faint">
        Se crea si no existe. Se aplica a las descargas nuevas.
      </p>
    {/if}

    <label class="mt-4 block">
      <span class="mb-1 block text-xs text-ink-muted">Plantilla de nombre de archivo</span>
      <input
        type="text"
        value={settings.value.filenameTemplate ?? ""}
        oninput={(event) =>
          (settings.value.filenameTemplate = event.currentTarget.value || null)}
        placeholder={DEFAULT_FILENAME_TEMPLATE}
        aria-label="Plantilla de nombre de archivo"
        class="tap w-full rounded-lg border border-line bg-surface/50 px-3 py-2 font-mono text-sm text-ink outline-none placeholder:text-ink-faint focus:border-accent"
      />
      <span class="mt-1 block text-[11px] text-ink-faint">
        Campos de yt-dlp; tiene que incluir <code class="font-mono">%(ext)s</code> y no
        puede llevar «/». Vista previa: <span class="text-ink-soft">{previewTemplate(
            settings.value.filenameTemplate ?? DEFAULT_FILENAME_TEMPLATE,
          )}</span>
      </span>
    </label>

    <div class="mt-4 grid gap-3 sm:grid-cols-2">
      <label class="block">
        <span class="mb-1 block text-xs text-ink-muted">Límite de velocidad</span>
        <input
          type="text"
          value={settings.value.limitRate ?? ""}
          oninput={(event) =>
            (settings.value.limitRate = event.currentTarget.value || null)}
          placeholder="Sin límite (ej. 4.2M)"
          aria-label="Límite de velocidad"
          class="tap w-full rounded-lg border border-line bg-surface/50 px-3 py-2 text-sm text-ink outline-none placeholder:text-ink-faint focus:border-accent"
        />
        <span class="mt-1 block text-[11px] text-ink-faint">
          Un número con K, M o G. Vacío = sin límite.
        </span>
      </label>
      <label class="block">
        <span class="mb-1 block text-xs text-ink-muted">Proxy</span>
        <input
          type="text"
          value={settings.value.proxy ?? ""}
          oninput={(event) =>
            (settings.value.proxy = event.currentTarget.value || null)}
          placeholder="Sin proxy (ej. socks5://127.0.0.1:1080)"
          aria-label="Proxy"
          class="tap w-full rounded-lg border border-line bg-surface/50 px-3 py-2 text-sm text-ink outline-none placeholder:text-ink-faint focus:border-accent"
        />
        <span class="mt-1 block text-[11px] text-ink-faint">
          http, https, socks4 o socks5. Vale para descargar y analizar.
        </span>
      </label>
    </div>

    <div class="mt-4 space-y-3">
      <label class="tap flex cursor-pointer items-start gap-3">
        <input
          type="checkbox"
          bind:checked={settings.value.persistQueue}
          class="mt-0.5 size-3.5 max-md:size-5 accent-accent"
        />
        <span class="min-w-0">
          <span class="block text-sm text-ink">Reanudar la cola al abrir la app</span>
          <span class="block text-xs text-ink-muted">
            Las descargas pendientes se recuperan y continúan donde quedaron.
          </span>
        </span>
      </label>

      <label class="tap flex cursor-pointer items-start gap-3">
        <input
          type="checkbox"
          bind:checked={settings.value.notifyOnFinish}
          class="mt-0.5 size-3.5 max-md:size-5 accent-accent"
        />
        <span class="min-w-0">
          <span class="block text-sm text-ink">Avisar al terminar cada descarga</span>
          <span class="block text-xs text-ink-muted">
            Notificación del sistema cuando la ventana no está delante.
          </span>
        </span>
      </label>

      <label
        class="tap flex items-start gap-3 {trayOk === false
          ? 'cursor-not-allowed opacity-50'
          : 'cursor-pointer'}"
      >
        <input
          type="checkbox"
          bind:checked={settings.value.closeToTray}
          disabled={trayOk === false}
          class="mt-0.5 size-3.5 max-md:size-5 accent-accent"
        />
        <span class="min-w-0">
          <span class="block text-sm text-ink">
            Mantener en la bandeja al cerrar la ventana
          </span>
          <span class="block text-xs text-ink-muted">
            {trayOk === false
              ? "La bandeja del sistema no está disponible en este equipo."
              : "Las descargas siguen en marcha; vuelve desde el icono de la bandeja."}
          </span>
        </span>
      </label>
    </div>
  </section>

  <!-- Diagnóstico -->
  <section class="mb-8">
    <h2 class="mb-1 text-[13px] font-medium text-ink-strong">Diagnóstico</h2>
    <p class="mb-3 text-xs text-ink-muted">
      Copia versiones, sistema, ajustes y las últimas 200 líneas de yt-dlp para
      pegarlas al pedir ayuda. No incluye el proxy ni tus cookies.
    </p>
    <button
      class="tap rounded-lg border border-line px-3 py-2 text-sm text-ink-strong transition-colors hover:bg-surface disabled:opacity-50"
      onclick={copyReport}
      disabled={copying}
    >
      {copying ? "Copiando…" : "Copiar informe"}
    </button>
  </section>

  <!-- Prueba -->
  <section class="mb-8">
    <h2 class="mb-1 text-[13px] font-medium text-ink-strong">Probar configuración</h2>
    <p class="mb-3 text-xs text-ink-muted">
      Analiza un video de prueba para comprobar que el motor responde. La prueba
      de YouTube necesita cookies; la otra no, así que sirve para distinguir un
      problema de cookies de uno de conexión.
    </p>
    <div class="flex flex-wrap items-center gap-3">
      <button
        class="tap rounded-md bg-accent px-3.5 py-1.5 text-sm font-medium text-accent-ink transition-colors hover:bg-accent-hover disabled:opacity-50"
        disabled={testing !== null || !loaded}
        onclick={() => testConnection(TEST_URL_YOUTUBE)}
      >
        {testing === "youtube" ? "Probando…" : "Probar con YouTube"}
      </button>
      <button
        class="tap rounded-md border border-line px-3.5 py-1.5 text-[13px] font-medium text-ink-strong transition-colors hover:bg-surface disabled:opacity-50"
        disabled={testing !== null || !loaded}
        onclick={() => testConnection(TEST_URL_NO_COOKIES)}
      >
        {testing === "no-cookies" ? "Probando…" : "Probar sin cookies"}
      </button>
      {#if testResult}
        <p
          class="copyable max-w-2xl whitespace-pre-wrap text-xs {testResult.ok
            ? 'text-ok'
            : 'text-danger'}"
          role="status"
        >
          {testResult.ok ? "✅" : "❌"}
          {testResult.message}
        </p>
      {/if}
    </div>
  </section>

  <!-- Acerca de -->
  <section class="mb-8">
    <h2 class="mb-1 text-[13px] font-medium text-ink-strong">Acerca de</h2>
    <p class="mb-4 text-xs text-ink-muted">
      Qué es Downlink, cómo empezar y dónde encontrar más información.
    </p>

    <div class="rounded-2xl border border-line bg-surface/25 px-3.5 py-3.5">
      <div class="flex items-center gap-3">
        <Logo size={40} />
        <div class="min-w-0">
          <p class="text-[13px] font-medium text-ink-strong">
            Downlink{#if version} <span class="text-ink-faint">v{version}</span>{/if}
          </p>
          <p class="text-xs text-ink-muted">
            Descarga vídeo y audio de más de 1800 sitios.
          </p>
        </div>
      </div>

      <!-- Aviso de versión nueva -->
      <div class="mt-3 border-t border-line/70 pt-3">
        {#if appUpdate.installing}
          <p class="text-xs text-accent-soft">
            {#if appUpdate.progress?.phase === "installing"}
              Instalando la actualización… la app se va a reiniciar
            {:else if typeof appUpdate.progress?.percent === "number"}
              Descargando la actualización… {Math.round(appUpdate.progress.percent)} %
            {:else}
              Descargando la actualización…
            {/if}
          </p>
          {#if typeof appUpdate.progress?.percent === "number" && appUpdate.progress.phase === "downloading"}
            <div class="mt-2 h-1 overflow-hidden rounded-full bg-elevated">
              <div
                class="h-full rounded-full bg-accent transition-[width] duration-200"
                style="width: {appUpdate.progress.percent}%"
              ></div>
            </div>
          {/if}
        {:else if appUpdate.available}
          <p class="text-xs text-accent-soft">
            Hay una versión nueva: <span class="font-medium"
              >v{appUpdate.available.version}</span
            >
            {#if version}<span class="text-ink-faint">(tenés v{version})</span>{/if}
          </p>
          <div class="mt-2 flex flex-wrap gap-2">
            {#if appUpdate.auto}
              <button
                class="tap rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-accent-ink transition-colors hover:bg-accent-hover disabled:opacity-50"
                disabled={appUpdate.installing}
                onclick={() => void installUpdate()}
              >
                Actualizar ahora
              </button>
            {/if}
            <button
              class="tap rounded-md border border-line px-3 py-1.5 text-xs text-ink-strong transition-colors hover:bg-surface"
              onclick={() =>
                appUpdate.available && openExternal(appUpdate.available.url)}
            >
              Ver novedades y descargar
            </button>
            <button
              class="tap rounded-md border border-line px-3 py-1.5 text-xs text-ink-strong transition-colors hover:bg-surface disabled:opacity-50"
              disabled={appUpdate.checking}
              onclick={() => void checkForAppUpdate()}
            >
              {appUpdate.checking ? "Buscando…" : "Volver a buscar"}
            </button>
          </div>
          {#if appUpdate.error}
            <p class="mt-2 text-[11px] text-danger">{appUpdate.error}</p>
          {/if}
        {:else}
          <div class="flex flex-wrap items-center gap-2">
            <p class="text-xs text-ink-muted">Actualizaciones</p>
            <button
              class="tap rounded-md border border-line px-3 py-1.5 text-xs text-ink-strong transition-colors hover:bg-surface disabled:opacity-50"
              disabled={appUpdate.checking}
              onclick={() => void checkForAppUpdate()}
            >
              {appUpdate.checking ? "Buscando…" : "Buscar actualizaciones"}
            </button>
            {#if appUpdate.error}
              <span class="text-[11px] text-danger">{appUpdate.error}</span>
            {:else if appUpdate.upToDate}
              <span class="text-[11px] text-ok">Estás al día</span>
            {/if}
          </div>
        {/if}
      </div>

      <!-- Guía rápida -->
      <ol class="mt-4 space-y-2.5 text-xs text-ink-muted">
        <li class="flex gap-2.5">
          <span
            class="mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full bg-accent/15 text-[10px] font-semibold text-accent-soft"
            >1</span
          >
          <span>
            Pega un enlace en <span class="text-ink-strong">Descargas</span> y
            pulsa el botón. Si activas la vista previa, antes podrás elegir
            calidad, formato y carpeta.
          </span>
        </li>
        <li class="flex gap-2.5">
          <span
            class="mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full bg-accent/15 text-[10px] font-semibold text-accent-soft"
            >2</span
          >
          <span>
            {#if isAndroid()}
              Al terminar, el archivo se copia a la <span class="text-ink-strong"
                >galería del teléfono</span
              >: lo verás en tu app de Fotos o Música.
            {:else}
              Al terminar, el archivo queda en la
              <span class="text-ink-strong">carpeta de destino</span> que hayas
              elegido arriba.
            {/if}
          </span>
        </li>
        <li class="flex gap-2.5">
          <span
            class="mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full bg-accent/15 text-[10px] font-semibold text-accent-soft"
            >3</span
          >
          <span>
            Si un sitio (YouTube, Instagram…) pide sesión, importa tu archivo
            <span class="text-ink-strong">cookies.txt</span> en la sección Cookies.
            Sin él, esos sitios pueden responder que no te reconoce.
          </span>
        </li>
        <li class="flex gap-2.5">
          <span
            class="mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full bg-accent/15 text-[10px] font-semibold text-accent-soft"
            >4</span
          >
          <span>
            ¿Algo no funciona? Usa <span class="text-ink-strong"
              >Probar configuración</span
            >
            más arriba: el botón «sin cookies» distingue un fallo de conexión de
            uno de cookies.
          </span>
        </li>
      </ol>

      <!-- Enlaces -->
      <div class="mt-4 flex flex-wrap gap-2 border-t border-line/70 pt-3.5">
        <button
          class="tap rounded-md border border-line px-3 py-1.5 text-xs text-ink-strong transition-colors hover:bg-surface"
          onclick={() => openExternal(REPO_URL)}
        >
          Repositorio en GitHub
        </button>
        <button
          class="tap rounded-md border border-line px-3 py-1.5 text-xs text-ink-strong transition-colors hover:bg-surface"
          onclick={() => openExternal(DOCS_URL)}
        >
          Documentación
        </button>
      </div>
      <p class="mt-2.5 text-[11px] text-ink-faint">
        Open source (MIT) · potenciado por yt-dlp y ffmpeg
      </p>
    </div>
  </section>

  <!-- Guardar -->
  <div class="flex items-center gap-3">
    <button
      class="tap rounded-md border border-line-strong px-4 py-1.5 text-sm text-ink transition-colors hover:bg-surface disabled:opacity-50"
      disabled={saving || !loaded}
      onclick={save}
    >
      {saving ? "Guardando…" : "Guardar cambios"}
    </button>
    {#if saved}
      <span class="text-xs text-ok">Guardado ✓</span>
    {/if}
  </div>
</div>
