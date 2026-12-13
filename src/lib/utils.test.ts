/**
 * Formateadores de la interfaz. Son funciones puras que la cola llama en cada
 * tick de progreso, así que un cambio de formato se nota en todas las filas.
 */
import { describe, expect, it } from "vitest";
import {
  displayPath,
  extractError,
  formatBytes,
  formatDate,
  formatDuration,
  formatEta,
  formatSpeed,
} from "./utils";

describe("formatDuration", () => {
  it("usa mm:ss y h:mm:ss", () => {
    expect(formatDuration(0)).toBe("0:00");
    expect(formatDuration(90)).toBe("1:30");
    expect(formatDuration(3723)).toBe("1:02:03");
  });

  it("marca como desconocida una duración inválida", () => {
    expect(formatDuration(null)).toBe("--:--");
    expect(formatDuration(undefined)).toBe("--:--");
    expect(formatDuration(-1)).toBe("--:--");
    expect(formatDuration(Number.NaN)).toBe("--:--");
  });
});

describe("formatBytes", () => {
  it("usa la unidad más grande que quepa", () => {
    expect(formatBytes(999)).toBe("999 B");
    expect(formatBytes(1024)).toBe("1.0 KiB");
    expect(formatBytes(1536)).toBe("1.5 KiB");
    expect(formatBytes(1048576)).toBe("1.0 MiB");
    expect(formatBytes(1073741824)).toBe("1.0 GiB");
  });

  it("sin tamaño no inventa cifras", () => {
    expect(formatBytes(null)).toBe("--");
    expect(formatBytes(0)).toBe("--");
    expect(formatBytes(-5)).toBe("--");
  });
});

describe("formatSpeed", () => {
  it("añade la unidad por segundo", () => {
    expect(formatSpeed(1024)).toBe("1.0 KiB/s");
  });

  it("sin velocidad no muestra nada", () => {
    expect(formatSpeed(null)).toBe("--");
    expect(formatSpeed(0)).toBe("--");
    expect(formatSpeed(-1)).toBe("--");
  });
});

describe("formatEta", () => {
  it("usa segundos, minutos y horas según el tamaño", () => {
    expect(formatEta(30)).toBe("30s");
    expect(formatEta(90)).toBe("1m 30s");
    expect(formatEta(3600)).toBe("1h 0m");
    expect(formatEta(3661)).toBe("1h 1m");
  });

  it("sin estimación no inventa un tiempo", () => {
    expect(formatEta(null)).toBe("--:--");
    expect(formatEta(-1)).toBe("--:--");
  });
});

describe("extractError", () => {
  it("acepta un string tal cual", () => {
    expect(extractError("boom")).toBe("boom");
  });

  it("lee el mensaje de un Error", () => {
    expect(extractError(new Error("falló"))).toBe("falló");
  });

  it("nunca deja el aviso vacío", () => {
    expect(extractError(42)).toBe("Error inesperado");
    expect(extractError(null)).toBe("Error inesperado");
    expect(extractError({})).toBe("Error inesperado");
  });
});

describe("displayPath", () => {
  it("traduce una URI de la galería a una frase legible", () => {
    expect(displayPath("content://media/external/video/media/1234")).toBe(
      "Guardado en la galería del dispositivo",
    );
  });

  it("distingue una carpeta SAF de la galería", () => {
    expect(
      displayPath(
        "content://com.android.externalstorage.documents/tree/primary%3ADownload/document/primary%3ADownload%2Fx.mp4",
      ),
    ).toBe("Guardado en la carpeta elegida");
  });

  it("en el escritorio deja la ruta real", () => {
    expect(displayPath("/home/ramses/Descargas/video.mp4")).toBe(
      "/home/ramses/Descargas/video.mp4",
    );
  });
});

describe("formatDate", () => {
  it("da una fecha legible para un instante válido", () => {
    const texto = formatDate(1737000000000);
    expect(texto).not.toBe("--");
    expect(texto).toContain("2025");
  });

  it("sin instante válido devuelve el marcador", () => {
    expect(formatDate(0)).toBe("--");
    expect(formatDate(-1)).toBe("--");
    expect(formatDate(Number.NaN)).toBe("--");
  });
});
