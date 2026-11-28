use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::queue::JobView;

/// Lo que se guarda en `queue.json`: los trabajos pendientes y el siguiente id,
/// para que al reabrir la app no se repitan identificadores.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedQueue {
    pub next_id: u64,
    pub jobs: Vec<JobView>,
}

/// Ruta del archivo de la cola dentro de la carpeta de configuración.
fn queue_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|_| "No se pudo resolver la carpeta de configuración.".to_string())?;
    Ok(dir.join("queue.json"))
}

/// Lee la cola guardada. Devuelve `None` si no existe o está corrupta: es un
/// dato de conveniencia, nunca debe impedir que la app arranque.
pub fn load(app: &AppHandle) -> Option<PersistedQueue> {
    load_from(&queue_path(app).ok()?)
}

/// Guarda la cola pendiente. Los fallos se devuelven para poder registrarlos.
pub fn save(app: &AppHandle, queue: &PersistedQueue) -> Result<(), String> {
    save_to(&queue_path(app)?, queue)
}

fn load_from(path: &Path) -> Option<PersistedQueue> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_to(path: &Path, queue: &PersistedQueue) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear la carpeta de configuración: {e}"))?;
    }
    let json =
        serde_json::to_string(queue).map_err(|e| format!("No se pudo serializar la cola: {e}"))?;
    crate::persist::write(path, &json).map_err(|e| format!("No se pudo guardar la cola: {e}"))
}

/// Borra la cola guardada (al desactivar la persistencia en Ajustes).
pub fn clear(app: &AppHandle) -> Result<(), String> {
    let path = queue_path(app)?;
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("No se pudo borrar la cola guardada: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queue::{JobStatus, JobView};
    use crate::ytdlp::DownloadOptions;

    fn sample() -> PersistedQueue {
        let mut job = JobView::new(
            3,
            "https://example.com/v".to_string(),
            "Un vídeo".to_string(),
            None,
            DownloadOptions::default(),
        );
        job.status = JobStatus::Paused;
        PersistedQueue {
            next_id: 5,
            jobs: vec![job],
        }
    }

    #[test]
    fn la_cola_va_y_vuelve_en_json() {
        let original = sample();
        let json = serde_json::to_string(&original).expect("serializa");
        let restored: PersistedQueue = serde_json::from_str(&json).expect("deserializa");
        assert_eq!(restored.next_id, 5);
        assert_eq!(restored.jobs.len(), 1);
        assert_eq!(restored.jobs[0].id, 3);
        assert_eq!(restored.jobs[0].title, "Un vídeo");
        assert_eq!(restored.jobs[0].status, JobStatus::Paused);
    }

    #[test]
    fn una_cola_corrupta_no_revienta() {
        assert!(serde_json::from_str::<PersistedQueue>("{no soy json").is_err());
    }

    /// Carpeta de trabajo fuera del repositorio, única por prueba.
    fn carpeta_de_prueba(nombre: &str) -> PathBuf {
        let unico = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("reloj del sistema")
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("downlink-{}-{unico}-{nombre}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("carpeta de prueba");
        dir
    }

    fn otra_cola() -> PersistedQueue {
        let mut otra = sample();
        otra.next_id = 9;
        otra.jobs[0].title = "Otro vídeo".to_string();
        otra
    }

    #[test]
    fn la_cola_guardada_se_vuelve_a_leer() {
        let dir = carpeta_de_prueba("ida-y-vuelta");
        let path = dir.join("queue.json");

        save_to(&path, &sample()).expect("guarda");

        let leida = load_from(&path).expect("lee lo guardado");
        assert_eq!(leida.next_id, 5);
        assert_eq!(leida.jobs[0].title, "Un vídeo");

        std::fs::remove_dir_all(&dir).ok();
    }

    /// Si el proceso muere a mitad del guardado (Android lo mata sin avisar),
    /// la cola anterior tiene que seguir entera: lo que no se completa no toca
    /// la copia buena.
    #[test]
    fn un_guardado_que_falla_no_toca_la_cola_guardada() {
        let dir = carpeta_de_prueba("guardado-a-medias");
        let path = dir.join("queue.json");
        save_to(&path, &sample()).expect("guarda la primera");
        let antes = std::fs::read_to_string(&path).expect("lee la copia buena");

        // El guardado no puede completarse: donde va el temporal hay una carpeta.
        std::fs::create_dir(dir.join("queue.json.tmp")).expect("ocupa el temporal");
        let resultado = save_to(&path, &otra_cola());

        assert!(resultado.is_err(), "el guardado debía fallar");
        assert_eq!(
            std::fs::read_to_string(&path).expect("lee la copia buena"),
            antes,
            "la cola buena quedó a medias"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn guardar_no_deja_temporales_sueltos() {
        let dir = carpeta_de_prueba("sin-temporales");
        let path = dir.join("queue.json");

        save_to(&path, &sample()).expect("guarda");

        let sobrantes: Vec<_> = std::fs::read_dir(&dir)
            .expect("lee la carpeta")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|nombre| nombre != "queue.json")
            .collect();
        assert!(sobrantes.is_empty(), "quedaron temporales: {sobrantes:?}");

        std::fs::remove_dir_all(&dir).ok();
    }

    /// Un temporal huérfano de un intento anterior no puede impedir leer la cola.
    #[test]
    fn un_temporal_huerfano_no_impide_leer() {
        let dir = carpeta_de_prueba("temporal-huerfano");
        let path = dir.join("queue.json");
        save_to(&path, &sample()).expect("guarda");
        std::fs::write(dir.join("queue.json.tmp"), "{a medias").expect("temporal huérfano");

        let leida = load_from(&path).expect("lee la cola");
        assert_eq!(leida.next_id, 5);

        save_to(&path, &otra_cola()).expect("el siguiente guardado pisa el temporal");
        assert_eq!(
            load_from(&path).expect("lee la nueva").jobs[0].title,
            "Otro vídeo"
        );

        std::fs::remove_dir_all(&dir).ok();
    }
}
