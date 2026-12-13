/**
 * `options.ts` es el mapeo puro entre los ajustes de la UI y lo que se manda al
 * backend. No toca el DOM ni Tauri: estas pruebas fijan las reglas que se
 * rompieron antes (contenedor MP4, calidad sin recompresión, resumen de la fila).
 */
import { describe, expect, it } from "vitest";
import {
  AUDIO_FORMATS,
  DEFAULT_FILENAME_TEMPLATE,
  DEFAULT_HEIGHTS,
  MAX_MP4_HEIGHT,
  availableHeightsFor,
  closestHeight,
  defaultOptions,
  effectiveContainer,
  formatTimecode,
  modeLabel,
  parseTimecode,
  previewTemplate,
  qualityApplies,
  summarizeOptions,
  videoPreset,
} from "./options";
import type { DownloadOptions } from "./types";

function opts(partial: Partial<DownloadOptions> = {}): DownloadOptions {
  return { ...defaultOptions(), ...partial };
}

describe("formatTimecode", () => {
  it("muestra minutos y segundos", () => {
    expect(formatTimecode(90)).toBe("1:30");
    expect(formatTimecode(0)).toBe("0:00");
    expect(formatTimecode(59.9)).toBe("0:59");
  });

  it("añade las horas cuando hacen falta", () => {
    expect(formatTimecode(3723)).toBe("1:02:03");
  });

  it("devuelve vacío para valores que no son un tiempo", () => {
    expect(formatTimecode(null)).toBe("");
    expect(formatTimecode(undefined)).toBe("");
    expect(formatTimecode(-1)).toBe("");
    expect(formatTimecode(Number.NaN)).toBe("");
    expect(formatTimecode(Number.POSITIVE_INFINITY)).toBe("");
  });
});

describe("parseTimecode", () => {
  it("acepta segundos sueltos", () => {
    expect(parseTimecode("90")).toBe(90);
    expect(parseTimecode("  90  ")).toBe(90);
  });

  it("acepta mm:ss y h:mm:ss", () => {
    expect(parseTimecode("1:30")).toBe(90);
    expect(parseTimecode("1:02:03")).toBe(3723);
    expect(parseTimecode("1:2.5")).toBe(62.5);
  });

  it("rechaza lo que no es un tiempo", () => {
    expect(parseTimecode("")).toBeNull();
    expect(parseTimecode("   ")).toBeNull();
    expect(parseTimecode("abc")).toBeNull();
    expect(parseTimecode("1:-2")).toBeNull();
    expect(parseTimecode("1:2:3:4")).toBeNull();
  });
});

describe("availableHeightsFor", () => {
  it("usa las resoluciones reales del enlace", () => {
    expect(availableHeightsFor([1080, 720])).toEqual([1080, 720]);
  });

  it("cae en el set estándar cuando no hay datos", () => {
    expect(availableHeightsFor([])).toBe(DEFAULT_HEIGHTS);
  });
});

describe("effectiveContainer", () => {
  it("mantiene MP4 hasta el límite de H.264", () => {
    expect(effectiveContainer(opts({ videoHeight: MAX_MP4_HEIGHT }))).toBe("mp4");
  });

  it("sube a MKV por encima del límite o sin resolución", () => {
    expect(effectiveContainer(opts({ videoHeight: 2160 }))).toBe("mkv");
    expect(effectiveContainer(opts({ videoHeight: null }))).toBe("mkv");
  });

  it("no toca otros contenedores ni el audio", () => {
    expect(
      effectiveContainer(opts({ videoHeight: 2160, container: "webm" })),
    ).toBe("webm");
    expect(
      effectiveContainer(opts({ mode: "audio", videoHeight: 2160 })),
    ).toBe("mp4");
  });
});

describe("closestHeight", () => {
  it("elige la mayor resolución que no pase del límite", () => {
    expect(closestHeight([2160, 1440, 1080, 720], 1080)).toBe(1080);
    expect(closestHeight([2160, 1440, 1080], 1500)).toBe(1440);
  });

  it("si ninguna cabe, usa la más baja disponible", () => {
    expect(closestHeight([2160], 720)).toBe(2160);
  });

  it("sin resoluciones no hay nada que elegir", () => {
    expect(closestHeight([], 1080)).toBeNull();
  });
});

describe("qualityApplies", () => {
  it("los formatos sin pérdida u originales no llevan kbps", () => {
    expect(qualityApplies(opts({ audioFormat: "flac" }))).toBe(false);
    expect(qualityApplies(opts({ audioFormat: "wav" }))).toBe(false);
    expect(qualityApplies(opts({ audioFormat: "best" }))).toBe(false);
    expect(qualityApplies(opts({ audioFormat: null }))).toBe(false);
  });

  it("los formatos con recompresión sí", () => {
    expect(qualityApplies(opts({ audioFormat: "mp3" }))).toBe(true);
    expect(qualityApplies(opts({ audioFormat: "opus" }))).toBe(true);
  });
});

describe("summarizeOptions", () => {
  it("resume el vídeo con su resolución y contenedor real", () => {
    expect(
      summarizeOptions(
        opts({ embedMetadata: false, embedThumbnail: false }),
      ),
    ).toBe("1080p · MP4");
    expect(
      summarizeOptions(
        opts({
          videoHeight: null,
          embedMetadata: false,
          embedThumbnail: false,
        }),
      ),
    ).toBe("Mejor · MKV");
  });

  it("resume el audio con la calidad solo si aplica", () => {
    expect(
      summarizeOptions(
        opts({
          mode: "audio",
          audioFormat: "mp3",
          audioQuality: "320K",
          embedMetadata: false,
          embedThumbnail: false,
        }),
      ),
    ).toBe("MP3 320 kbps");

    const flac = AUDIO_FORMATS.find((f) => f.id === "flac")?.label ?? "";
    expect(
      summarizeOptions(
        opts({
          mode: "audio",
          audioFormat: "flac",
          audioQuality: "320K",
          embedMetadata: false,
          embedThumbnail: false,
        }),
      ),
    ).toBe(flac);
  });

  it("añade volumen, normalización y metadatos", () => {
    expect(
      summarizeOptions(
        opts({
          volumeDb: 4,
          normalizeAudio: true,
          embedMetadata: true,
          embedThumbnail: false,
        }),
      ),
    ).toBe("1080p · MP4 · +4 dB · normalizado · con metadatos");

    expect(
      summarizeOptions(opts({ volumeDb: -3, embedMetadata: false, embedThumbnail: false })),
    ).toBe("1080p · MP4 · -3 dB");
  });

  it("añade «por capítulos» cuando se parte", () => {
    expect(
      summarizeOptions(
        opts({ splitChapters: true, embedMetadata: false, embedThumbnail: false }),
      ),
    ).toBe("1080p · MP4 · por capítulos");
  });

  it("describe el recorte, los subtítulos y SponsorBlock", () => {
    expect(
      summarizeOptions(
        opts({
          clipStart: 65,
          clipEnd: 125,
          embedMetadata: false,
          embedThumbnail: false,
        }),
      ),
    ).toBe("1080p · MP4 · recorte 1:05–2:05");

    expect(
      summarizeOptions(
        opts({
          subtitles: true,
          embedSubtitles: true,
          embedMetadata: false,
          embedThumbnail: false,
        }),
      ),
    ).toBe("1080p · MP4 · subs incrustados");

    expect(
      summarizeOptions(
        opts({
          sponsorblock: true,
          sponsorblockMode: "mark",
          embedMetadata: false,
          embedThumbnail: false,
        }),
      ),
    ).toBe("1080p · MP4 · segmentos marcados");

    expect(
      summarizeOptions(
        opts({
          sponsorblock: true,
          sponsorblockMode: "remove",
          embedMetadata: false,
          embedThumbnail: false,
        }),
      ),
    ).toBe("1080p · MP4 · sin patrocinios");
  });
});

describe("defaultOptions", () => {
  it("arranca en vídeo MP4 1080p con metadatos", () => {
    const options = defaultOptions();
    expect(options.mode).toBe("video");
    expect(options.container).toBe("mp4");
    expect(options.videoHeight).toBe(1080);
    expect(options.embedMetadata).toBe(true);
    expect(options.embedThumbnail).toBe(true);
    expect(options.sponsorblockCategories).toContain("sponsor");
    expect(options.splitChapters).toBe(false);
  });
});

describe("videoPreset", () => {
  it("etiqueta la resolución disponible", () => {
    const preset = videoPreset(720);
    expect(preset.label).toBe("Video 720p");
    expect(preset.values.videoHeight).toBe(720);
  });

  it("sin resolución dice que usa la mejor", () => {
    const preset = videoPreset(null);
    expect(preset.label).toBe("Video (mejor disponible)");
    expect(preset.values.videoHeight).toBeNull();
  });
});

describe("modeLabel", () => {
  it("traduce el modo", () => {
    expect(modeLabel("audio")).toBe("Audio");
    expect(modeLabel("video")).toBe("Video");
  });
});

describe("previewTemplate", () => {
  it("sustituye los campos conocidos por ejemplos", () => {
    expect(previewTemplate(DEFAULT_FILENAME_TEMPLATE)).toBe(
      "Mi vídeo [dQw4w9WgXcQ].mp4",
    );
    expect(previewTemplate("%(upload_date)s - %(title)s.%(ext)s")).toBe(
      "20260115 - Mi vídeo.mp4",
    );
  });

  it("entiende el truncado de yt-dlp", () => {
    expect(previewTemplate("%(title).80s.%(ext)s")).toBe("Mi vídeo.mp4");
  });

  it("deja intactos los campos que no conoce", () => {
    expect(previewTemplate("%(title)s %(raro)s.%(ext)s")).toBe(
      "Mi vídeo %(raro)s.mp4",
    );
  });
});
