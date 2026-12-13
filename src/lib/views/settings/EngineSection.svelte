<script lang="ts">
  import {
    checkFfmpegUpdate,
    checkJsRuntimeUpdate,
    checkYtdlpUpdate,
    updateFfmpeg,
    updateJsRuntime,
    updateYtdlp,
  } from "$lib/api";
  import EngineUpdateRow from "$lib/components/EngineUpdateRow.svelte";
  import { settings } from "$lib/settings.svelte";
  import { isAndroid } from "$lib/utils";
  import type { EngineInfo } from "$lib/types";

  interface Props {
    engine: EngineInfo | null;
    logPath: string | null;
    onChanged: () => void;
  }

  let { engine, logPath, onChanged }: Props = $props();
</script>

  <!-- Motor -->
  <section class="mb-8">
    <h2 class="mb-1 text-[13px] font-medium text-ink-strong">Motor</h2>
    <div
      class="rounded-2xl border border-line bg-surface/25 px-3.5 py-3 text-sm"
    >
      <div class="flex items-center justify-between py-0.5">
        <span class="text-ink-muted">yt-dlp</span>
        <span class="flex items-center gap-2">
          <span class="font-mono text-xs text-ink-strong">
            {engine?.ytdlpVersion ?? "no encontrado"}
          </span>
          {#if engine?.ytdlpSource}
            <span
              class="rounded bg-elevated px-1.5 py-0.5 text-[10px] text-ink-soft"
              title={engine.ytdlpPath ?? undefined}
            >
              {engine.ytdlpSource}
            </span>
          {/if}
        </span>
      </div>
      <div class="flex items-center justify-between py-0.5">
        <span class="text-ink-muted">Runtime JS (desafíos YouTube)</span>
        {#if engine?.jsRuntime}
          <span class="flex items-center gap-2">
            <span class="font-mono text-xs text-ok">
              {engine.jsRuntime} ✓
            </span>
            {#if engine.jsRuntimeSource}
              <span class="rounded bg-elevated px-1.5 py-0.5 text-[10px] text-ink-soft">
                {engine.jsRuntimeSource}
              </span>
            {/if}
          </span>
        {:else}
          <span class="text-xs text-warn">
            no detectado — necesario para YouTube
          </span>
        {/if}
      </div>
      <div class="flex items-center justify-between py-0.5">
        <span class="text-ink-muted">ffmpeg (conversión y audio)</span>
        {#if engine?.ffmpegVersion}
          <span class="flex items-center gap-2">
            <span class="font-mono text-xs text-ok">
              {engine.ffmpegVersion} ✓
            </span>
            {#if engine.ffmpegSource}
              <span
                class="rounded bg-elevated px-1.5 py-0.5 text-[10px] text-ink-soft"
                title={engine.ffmpegPath ?? undefined}
              >
                {engine.ffmpegSource}
              </span>
            {/if}
          </span>
        {:else}
          <span class="text-xs text-warn">
            no detectado — instálalo para convertir formatos
          </span>
        {/if}
      </div>
    </div>

    <!-- Actualización de los motores -->
    <EngineUpdateRow
      engine="yt-dlp"
      name="yt-dlp"
      idleLabel="Buscar actualizaciones de yt-dlp"
      autoLabel="Buscar actualizaciones al iniciar la app"
      bind:autoChecked={settings.value.autoUpdateYtdlp}
      check={checkYtdlpUpdate}
      update={updateYtdlp}
      onChanged={onChanged}
    />

    <EngineUpdateRow
      engine="ffmpeg"
      name="ffmpeg"
      idleLabel="Descargar ffmpeg"
      missingLabel="No hay un ffmpeg que funcione en el sistema"
      autoLabel="Descargar ffmpeg al iniciar si falta"
      hint={isAndroid()
        ? "ffmpeg va incluido con la aplicación: no hay que descargarlo ni actualizarlo."
        : "Los builds de ffmpeg pesan ~150 MB. Si ya tienes ffmpeg instalado se respeta el tuyo."}
      bundled={isAndroid()}
      bind:autoChecked={settings.value.autoDownloadFfmpeg}
      check={checkFfmpegUpdate}
      update={updateFfmpeg}
      onChanged={onChanged}
    />

    <EngineUpdateRow
      engine="quickjs"
      name="runtime JS"
      idleLabel="Descargar runtime JS (quickjs)"
      missingLabel="YouTube necesita un runtime JS y no hay ninguno disponible"
      autoLabel="Descargar el runtime JS al iniciar si falta"
      hint={isAndroid()
        ? "quickjs va incluido con la aplicación: no hay que descargarlo ni actualizarlo."
        : "Es un binario diminuto (~2,5 MB) para resolver los desafíos de YouTube; evita tener que instalar Node.js. Si ya tienes node, deno o bun, se respeta el tuyo."}
      bundled={isAndroid()}
      bind:autoChecked={settings.value.autoDownloadJsRuntime}
      check={checkJsRuntimeUpdate}
      update={updateJsRuntime}
      onChanged={onChanged}
    />

    {#if logPath && !isAndroid()}
      <p class="mt-3 text-[11px] text-ink-faint">
        Registro: <span class="copyable font-mono break-all text-ink-muted">{logPath}</span>
      </p>
    {/if}
  </section>
