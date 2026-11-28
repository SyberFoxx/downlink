//! Escritura de los datos que la app guarda entre sesiones (cola, historial y
//! ajustes).
//!
//! Un `write` directo deja el archivo a medias si el proceso muere a mitad: en
//! Android el sistema puede matar la app sin avisar, y entonces el JSON queda
//! truncado y se pierde todo lo que contenía. Aquí el contenido va primero a un
//! temporal en la misma carpeta y solo cuando está entero en disco se renombra
//! sobre el destino, que es la única operación atómica en Android, Linux y
//! Windows. Si algo falla, el destino conserva la versión anterior.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Serializa los guardados.
///
/// Los tres archivos de datos se guardan desde tareas distintas y pueden
/// coincidir en el tiempo (la cola se guarda fuera del lock). Sin este candado
/// dos escrituras compartirían el mismo `.tmp` y lo dejarían a medias, con lo
/// que el renombrado publicaría un archivo corrupto. El candado dura lo que
/// tarda en escribirse un JSON de unos kilobytes.
static CERROJO: Mutex<()> = Mutex::new(());

/// Guarda `contents` en `path` sin poder dejar el archivo a medias.
///
/// Un temporal huérfano de un intento anterior (proceso muerto entre la
/// escritura y el renombrado) no estorba: se pisa en el guardado siguiente y
/// nadie lo lee, porque los lectores solo miran el destino.
pub fn write(path: &Path, contents: &str) -> std::io::Result<()> {
    let _turno = CERROJO
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner());
    let temporal = temporal_de(path);
    let resultado = escribir_y_renombrar(&temporal, path, contents);
    if resultado.is_err() {
        let _ = std::fs::remove_file(&temporal);
    }
    resultado
}

/// Borra un archivo de datos y el temporal que haya quedado huérfano.
///
/// Sin esto, desactivar la persistencia de la cola después de un corte dejaría
/// el `.tmp` con las URLs y los títulos guardados para siempre.
pub fn remove(path: &Path) -> std::io::Result<()> {
    let _turno = CERROJO
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner());
    let resultado = match std::fs::remove_file(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        otro => otro,
    };
    let _ = std::fs::remove_file(temporal_de(path));
    resultado
}

fn temporal_de(path: &Path) -> PathBuf {
    let mut nombre = path.file_name().unwrap_or_default().to_os_string();
    nombre.push(".tmp");
    path.with_file_name(nombre)
}

fn escribir_y_renombrar(temporal: &Path, path: &Path, contents: &str) -> std::io::Result<()> {
    // El renombrado reemplaza el inodo, así que los permisos del archivo viejo
    // (por ejemplo 0600 en la configuración) se perderían si no se copiaran.
    let permisos = std::fs::metadata(path).ok().map(|meta| meta.permissions());
    let mut archivo = std::fs::File::create(temporal)?;
    archivo.write_all(contents.as_bytes())?;
    // Sin `sync_all` el renombrado puede llegar al disco antes que el contenido
    // y dejar un archivo vacío tras un corte de corriente.
    archivo.sync_all()?;
    if let Some(permisos) = permisos {
        let _ = archivo.set_permissions(permisos);
    }
    drop(archivo);
    std::fs::rename(temporal, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carpeta_de_prueba(nombre: &str) -> PathBuf {
        let unico = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("reloj del sistema")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "downlink-persist-{}-{unico}-{nombre}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("carpeta de prueba");
        dir
    }

    #[test]
    fn escribe_el_contenido_y_no_deja_temporales() {
        let dir = carpeta_de_prueba("contenido");
        let path = dir.join("datos.json");

        write(&path, "{\"a\":1}").expect("guarda");

        assert_eq!(std::fs::read_to_string(&path).expect("lee"), "{\"a\":1}");
        assert!(!dir.join("datos.json.tmp").exists(), "quedó el temporal");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn reemplaza_el_archivo_anterior_entero() {
        let dir = carpeta_de_prueba("reemplazo");
        let path = dir.join("datos.json");
        write(&path, "viejo").expect("guarda el viejo");

        write(&path, "nuevo y más largo").expect("guarda el nuevo");

        assert_eq!(
            std::fs::read_to_string(&path).expect("lee"),
            "nuevo y más largo"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn un_fallo_deja_intacto_lo_anterior() {
        let dir = carpeta_de_prueba("fallo");
        let path = dir.join("datos.json");
        write(&path, "bueno").expect("guarda la copia buena");
        std::fs::create_dir(dir.join("datos.json.tmp")).expect("ocupa el temporal");

        assert!(write(&path, "nuevo").is_err(), "el guardado debía fallar");
        assert_eq!(std::fs::read_to_string(&path).expect("lee"), "bueno");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn un_destino_que_es_directorio_no_deja_temporal() {
        let dir = carpeta_de_prueba("destino-directorio");
        let path = dir.join("datos.json");
        std::fs::create_dir(&path).expect("destino directorio");

        assert!(write(&path, "{\"a\":1}").is_err(), "debía fallar");

        assert!(path.is_dir(), "el destino no debe tocarse");
        assert!(!dir.join("datos.json.tmp").exists(), "quedó el temporal");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn sin_carpeta_padre_falla_sin_crear_nada() {
        let dir = carpeta_de_prueba("sin-carpeta");
        let path = dir.join("no-existe").join("datos.json");

        assert!(write(&path, "{\"a\":1}").is_err(), "debía fallar");

        assert!(!path.exists());
        assert!(!dir.join("no-existe").exists(), "creó la carpeta ausente");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn un_contenido_pretty_se_guarda_byte_a_byte() {
        let dir = carpeta_de_prueba("pretty");
        let path = dir.join("settings.json");
        let json = "{\n  \"tema\": \"oscuro\",\n  \"saludo\": \"ñ á 😀\",\n  \"n\": 1\n}";

        write(&path, json).expect("guarda");

        assert_eq!(std::fs::read_to_string(&path).expect("lee"), json);

        std::fs::remove_dir_all(&dir).ok();
    }

    /// Muerte simulada a mitad del guardado: el temporal queda a medias, el
    /// destino conserva la copia buena y el guardado siguiente lo pisa.
    #[test]
    fn un_temporal_a_medias_no_toca_el_destino_y_el_siguiente_lo_pisa() {
        let dir = carpeta_de_prueba("muerte-a-medias");
        let path = dir.join("datos.json");
        write(&path, "bueno").expect("guarda la copia buena");
        let temporal = dir.join("datos.json.tmp");
        {
            let mut a_medias = std::fs::File::create(&temporal).expect("abre el temporal");
            a_medias.write_all(b"a medi").expect("escribe a medias");
        }

        assert_eq!(std::fs::read_to_string(&path).expect("lee"), "bueno");

        write(&path, "nuevo entero").expect("pisa el temporal");

        assert_eq!(std::fs::read_to_string(&path).expect("lee"), "nuevo entero");
        assert!(!temporal.exists(), "quedó el temporal");

        std::fs::remove_dir_all(&dir).ok();
    }

    /// Dos guardados que coinciden no pueden compartir el temporal: si lo
    /// hicieran, el renombrado publicaría un archivo a medias.
    #[test]
    fn dos_guardados_a_la_vez_dejan_un_archivo_entero() {
        let dir = carpeta_de_prueba("concurrente");
        let path = dir.join("datos.json");
        let uno = "a".repeat(20_000);
        let dos = "b".repeat(20_000);
        let barrera = std::sync::Arc::new(std::sync::Barrier::new(2));

        let mut hilos = Vec::new();
        for contenido in [uno.clone(), dos.clone()] {
            let path = path.clone();
            let barrera = barrera.clone();
            hilos.push(std::thread::spawn(move || {
                barrera.wait();
                write(&path, &contenido).expect("guarda");
            }));
        }
        for hilo in hilos {
            hilo.join().expect("sin pánico");
        }

        let guardado = std::fs::read_to_string(&path).expect("lee");
        assert!(
            guardado == uno || guardado == dos,
            "quedó a medias: {} bytes",
            guardado.len()
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn borrar_se_lleva_tambien_el_temporal_huerfano() {
        let dir = carpeta_de_prueba("borrar");
        let path = dir.join("datos.json");
        write(&path, "bueno").expect("guarda");
        std::fs::write(dir.join("datos.json.tmp"), "a medias").expect("temporal huérfano");

        remove(&path).expect("borra");

        assert!(!path.exists(), "quedó el archivo");
        assert!(!dir.join("datos.json.tmp").exists(), "quedó el temporal");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn borrar_lo_que_no_existe_no_es_error() {
        let dir = carpeta_de_prueba("borrar-inexistente");

        assert!(remove(&dir.join("datos.json")).is_ok());

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    #[cfg(unix)]
    fn guarda_respetando_los_permisos_del_archivo_anterior() {
        use std::os::unix::fs::PermissionsExt;

        let dir = carpeta_de_prueba("permisos");
        let path = dir.join("datos.json");
        write(&path, "viejo").expect("guarda el viejo");
        let mut permisos = std::fs::metadata(&path).expect("metadatos").permissions();
        permisos.set_mode(0o600);
        std::fs::set_permissions(&path, permisos.clone()).expect("permisos 0600");

        write(&path, "nuevo").expect("guarda el nuevo");

        let despues = std::fs::metadata(&path).expect("metadatos").permissions();
        assert_eq!(despues.mode() & 0o777, 0o600, "cambiaron los permisos");

        std::fs::remove_dir_all(&dir).ok();
    }
}
