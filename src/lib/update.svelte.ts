import {
  appUpdateAuto,
  checkAppUpdate,
  installAppUpdate,
  onAppUpdateProgress,
} from "./api";
import { toast } from "./toast.svelte";
import type { AppUpdate, AppUpdateProgress } from "./types";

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
  /**
   * La última búsqueda la pidió el usuario y no había nada nuevo. Sin esto el
   * botón parecía no hacer nada: buscaba, no encontraba y volvía a su estado.
   */
  upToDate: false,
  /** `true` si el updater de escritorio tiene clave pública configurada. */
  auto: false,
  installing: false,
  /** Último progreso recibido por el evento `app-update`. */
  progress: null as AppUpdateProgress | null,
});

/** Se avisa una sola vez por sesión para no repetir el aviso en cada vista. */
let avisado = false;
/** La capacidad de auto-update no cambia en la sesión: se pregunta una vez. */
let autoConsultada = false;

export async function checkForAppUpdate(silencioso = false): Promise<void> {
  if (appUpdate.checking) return;
  appUpdate.checking = true;
  if (!silencioso) {
    appUpdate.error = null;
    appUpdate.upToDate = false;
  }
  try {
    if (!autoConsultada) {
      autoConsultada = true;
      appUpdate.auto = await appUpdateAuto().catch(() => false);
    }
    const encontrada = await checkAppUpdate();
    appUpdate.available = encontrada;
    if (!silencioso) appUpdate.upToDate = encontrada === null;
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

/**
 * Descarga, verifica e instala la actualización de escritorio. El backend emite
 * el progreso por `app-update` y, al terminar, reinicia la app.
 */
export async function installUpdate(): Promise<void> {
  if (appUpdate.installing) return;
  appUpdate.installing = true;
  appUpdate.error = null;
  appUpdate.progress = null;
  let unlisten: (() => void) | null = null;
  try {
    unlisten = await onAppUpdateProgress((progress) => {
      appUpdate.progress = progress;
      if (progress.phase === "error") {
        appUpdate.error = progress.message ?? "La actualización falló";
        appUpdate.installing = false;
      }
    });
    await installAppUpdate();
  } catch (error) {
    const mensaje = String(error);
    appUpdate.error = mensaje;
    appUpdate.installing = false;
    toast.error(`No se pudo actualizar. ${mensaje}`);
  } finally {
    unlisten?.();
  }
}
