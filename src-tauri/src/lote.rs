//! Lectura de un lote de enlaces desde un archivo de texto (`.txt`).
//!
//! El archivo se elige con el diálogo del sistema, así que el comando recibe una
//! ruta cualquiera: se lee con un tope de tamaño y solo como UTF-8.

use std::path::Path;

/// Tope del archivo de lote: 1 MB (un `.txt` con miles de enlaces entra de sobra).
pub const MAX_BYTES: u64 = 1024 * 1024;

/// Lee un archivo de texto validando que sea un archivo y que no pase del tope.
pub fn read_bounded(path: &Path) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|_| "No se pudo leer el archivo.".to_string())?;
    if !meta.is_file() {
        return Err("Eso no es un archivo.".to_string());
    }
    if meta.len() > MAX_BYTES {
        return Err("El archivo es demasiado grande (máximo 1 MB).".to_string());
    }
    std::fs::read_to_string(path).map_err(|_| "El archivo no es texto UTF-8.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn ruta_de_prueba(nombre: &str) -> PathBuf {
        let unico = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("reloj del sistema")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "downlink-lote-{}-{unico}-{nombre}",
            std::process::id()
        ))
    }

    #[test]
    fn lee_un_txt_normal() {
        let ruta = ruta_de_prueba("ok.txt");
        std::fs::write(&ruta, "https://a/1\nhttps://b/2\n").expect("escribe");
        assert_eq!(
            read_bounded(&ruta).expect("lee"),
            "https://a/1\nhttps://b/2\n"
        );
        std::fs::remove_file(&ruta).ok();
    }

    #[test]
    fn rechaza_lo_que_no_es_un_archivo() {
        let ruta = ruta_de_prueba("carpeta");
        std::fs::create_dir_all(&ruta).expect("carpeta");
        assert!(read_bounded(&ruta).is_err());
        std::fs::remove_dir_all(&ruta).ok();
    }

    #[test]
    fn rechaza_un_archivo_demasiado_grande() {
        let ruta = ruta_de_prueba("grande.txt");
        let grande = vec![b'a'; (MAX_BYTES + 1) as usize];
        std::fs::write(&ruta, &grande).expect("escribe");
        let error = read_bounded(&ruta).expect_err("debería rechazarlo");
        assert!(error.contains("1 MB"));
        std::fs::remove_file(&ruta).ok();
    }

    #[test]
    fn rechaza_binario_que_no_es_utf8() {
        let ruta = ruta_de_prueba("binario.txt");
        std::fs::write(&ruta, [0xff, 0xfe, 0x00, 0x01]).expect("escribe");
        assert!(read_bounded(&ruta).is_err());
        std::fs::remove_file(&ruta).ok();
    }
}
