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

/// Guarda `contents` en `path` sin poder dejar el archivo a medias.
///
/// Un temporal huérfano de un intento anterior (proceso muerto entre la
/// escritura y el renombrado) no estorba: se pisa en el guardado siguiente y
/// nadie lo lee, porque los lectores solo miran el destino.
pub fn write(path: &Path, contents: &str) -> std::io::Result<()> {
    let temporal = temporal_de(path);
    let resultado = escribir_y_renombrar(&temporal, path, contents);
    if resultado.is_err() {
        let _ = std::fs::remove_file(&temporal);
    }
    resultado
}

fn temporal_de(path: &Path) -> PathBuf {
    let mut nombre = path.file_name().unwrap_or_default().to_os_string();
    nombre.push(".tmp");
    path.with_file_name(nombre)
}

fn escribir_y_renombrar(temporal: &Path, path: &Path, contents: &str) -> std::io::Result<()> {
    let mut archivo = std::fs::File::create(temporal)?;
    archivo.write_all(contents.as_bytes())?;
    // Sin `sync_all` el renombrado puede llegar al disco antes que el contenido
    // y dejar un archivo vacío tras un corte de corriente.
    archivo.sync_all()?;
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
}
