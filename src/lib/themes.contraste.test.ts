/**
 * Auditoría de contraste de los temas.
 *
 * El sistema de diseño pide contraste medido, no a ojo: cada par de tokens que
 * el usuario lee de verdad se comprueba contra el mínimo de WCAG AA. Los
 * números salen de la fórmula de luminancia relativa de la especificación, sin
 * dependencias externas.
 */
import { describe, expect, it } from "vitest";
import { THEMES, type ThemeTokens } from "./themes";

/** Canal sRGB (0–255) a luminancia lineal. */
function lineal(valor: number): number {
  const canal = valor / 255;
  return canal <= 0.03928 ? canal / 12.92 : ((canal + 0.055) / 1.055) ** 2.4;
}

function luminancia(hex: string): number {
  const limpio = hex.trim().replace("#", "");
  const [r, g, b] = [0, 2, 4].map((inicio) =>
    parseInt(limpio.slice(inicio, inicio + 2), 16),
  );
  return 0.2126 * lineal(r) + 0.7152 * lineal(g) + 0.0722 * lineal(b);
}

/** Relación de contraste WCAG entre dos colores (de 1 a 21). */
export function contraste(uno: string, otro: string): number {
  const [claro, oscuro] = [luminancia(uno), luminancia(otro)].sort(
    (a, b) => b - a,
  );
  return (claro + 0.05) / (oscuro + 0.05);
}

interface Par {
  /** Qué se lee, en palabras. */
  nombre: string;
  texto: keyof ThemeTokens;
  fondo: keyof ThemeTokens;
  minimo: number;
}

/**
 * Lo que se lee de verdad, con su mínimo de WCAG AA (4.5:1 para texto normal).
 *
 * `inkFaint` queda en 3:1: está reservado a texto deshabilitado y notas
 * decorativas, que la especificación exime; si se usa para algo legible, el
 * problema es de uso, no del token.
 */
const PARES: Par[] = [
  { nombre: "texto principal sobre la ventana", texto: "ink", fondo: "canvas", minimo: 4.5 },
  { nombre: "texto principal sobre tarjeta", texto: "ink", fondo: "surface", minimo: 4.5 },
  { nombre: "texto destacado sobre tarjeta", texto: "inkStrong", fondo: "surface", minimo: 4.5 },
  { nombre: "texto destacado sobre la ventana", texto: "inkStrong", fondo: "canvas", minimo: 4.5 },
  { nombre: "texto secundario sobre tarjeta", texto: "inkSoft", fondo: "surface", minimo: 4.5 },
  { nombre: "texto secundario sobre la ventana", texto: "inkSoft", fondo: "canvas", minimo: 4.5 },
  { nombre: "texto atenuado sobre tarjeta", texto: "inkMuted", fondo: "surface", minimo: 4.5 },
  { nombre: "texto atenuado sobre la ventana", texto: "inkMuted", fondo: "canvas", minimo: 4.5 },
  { nombre: "texto apenas visible sobre tarjeta", texto: "inkFaint", fondo: "surface", minimo: 3 },
  { nombre: "acento suave sobre la ventana", texto: "accentSoft", fondo: "canvas", minimo: 4.5 },
  { nombre: "acento suave sobre tarjeta", texto: "accentSoft", fondo: "surface", minimo: 4.5 },
  { nombre: "texto sobre el acento", texto: "accentInk", fondo: "accent", minimo: 4.5 },
  { nombre: "éxito sobre tarjeta", texto: "ok", fondo: "surface", minimo: 4.5 },
  { nombre: "error sobre tarjeta", texto: "danger", fondo: "surface", minimo: 4.5 },
  { nombre: "advertencia sobre tarjeta", texto: "warn", fondo: "surface", minimo: 4.5 },
];

describe("contraste de los temas", () => {
  for (const tema of THEMES) {
    it(`el tema «${tema.label}» cumple WCAG AA en lo que se lee`, () => {
      const fallos = PARES.flatMap((par) => {
        const ratio = contraste(tema.tokens[par.texto], tema.tokens[par.fondo]);
        if (ratio >= par.minimo) return [];
        return [
          `${par.nombre}: ${ratio.toFixed(2)}:1 (mínimo ${par.minimo}:1) — ` +
            `${par.texto} ${tema.tokens[par.texto]} sobre ${par.fondo} ${tema.tokens[par.fondo]}`,
        ];
      });
      expect(fallos).toEqual([]);
    });
  }

  it("la fórmula coincide con valores conocidos", () => {
    // Blanco sobre negro es el máximo (21:1) y un color consigo mismo, 1:1.
    expect(contraste("#ffffff", "#000000")).toBeCloseTo(21, 0);
    expect(contraste("#7c3aed", "#7c3aed")).toBeCloseTo(1, 5);
  });
});
