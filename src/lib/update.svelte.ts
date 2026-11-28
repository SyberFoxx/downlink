import { checkAppUpdate } from "./api";
import { toast } from "./toast.svelte";
import type { AppUpdate } from "./types";

/**
 * Aviso de versión nueva de la app.
 *
 * Solo informa y enlaza a la release: descargar e instalar lo decide el usuario
 * en GitHub (en Android el APK pide confirmación igual). El chequeo del arranque
 * es silencioso; el botón de Ajustes sí muestra el error, porque ahí la búsqueda
 * la pidió el usuario.
 */
export const appUpdate = $state({
  /** Versión nueva encontrada, o `null` si está al día. */
  available: null as AppUpdate | null,
  checking: false,
  /** Último fallo, solo desde el botón de Ajustes. */
  error: null as string | null,
});

/** Se avisa una sola vez por sesión para no repetir el aviso en cada vista. */
let avisado = false;

export async function checkForAppUpdate(silencioso = false): Promise<void> {
  if (appUpdate.checking) return;
  appUpdate.checking = true;
  if (!silencioso) appUpdate.error = null;
  try {
    const encontrada = await checkAppUpdate();
    appUpdate.available = encontrada;
    if (encontrada && !avisado) {
      avisado = true;
      toast.info(
        `Hay una versión nueva: v${encontrada.version}. Mirá Ajustes → Acerca de.`,
      );
    }
  } catch (error) {
    if (!silencioso) appUpdate.error = String(error);
  } finally {
    appUpdate.checking = false;
  }
}
