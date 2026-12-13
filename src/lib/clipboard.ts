/**
 * Detección de enlaces copiados para la burbuja de escritorio.
 *
 * Nada se descarga solo: la burbuja solo propone y el usuario confirma. Se
 * separa la decisión de la UI para poder probarla sin portapapeles ni ventana.
 */

/** Primer enlace http(s) del texto copiado, si lo hay. */
export function clipboardUrl(text: string | null | undefined): string | null {
  if (!text) return null;
  const match = text.trim().match(/https?:\/\/[^\s"'<>]+/i);
  return match ? match[0] : null;
}

/**
 * ¿Merece una burbuja? No si no hay enlace, si es el mismo que ya se propuso o
 * si es lo que el usuario ya tiene escrito en el campo de Descargas.
 */
export function shouldSuggest(
  url: string | null,
  lastSuggested: string | null,
  currentInput: string,
): boolean {
  if (!url) return false;
  if (url === lastSuggested) return false;
  return url !== currentInput.trim();
}
