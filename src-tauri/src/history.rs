use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

use crate::ytdlp::DownloadOptions;

/// Cuántas descargas se conservan en el historial.
const MAX_ENTRIES: usize = 500;

/// Una descarga completada, guardada en disco.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    /// Identificador estable de la entrada. Repetir el mismo enlace crea otra
    /// entrada, así que la URL ya no sirve para identificarla.
    #[serde(default)]
    pub id: u64,
    /// URL original de la descarga.
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub file_path: Option<String>,
    pub options: DownloadOptions,
    /// Tamaño del archivo final en bytes, si se pudo leer.
    pub size_bytes: Option<u64>,
    /// Momento de finalización en milisegundos desde el epoch.
    pub finished_at: u64,
}

impl HistoryEntry {
    pub fn new(
        url: String,
        title: String,
        thumbnail: Option<String>,
        file_path: Option<String>,
        options: DownloadOptions,
    ) -> Self {
        let size_bytes = file_path
            .as_deref()
            .and_then(|path| std::fs::metadata(path).ok())
            .map(|meta| meta.len());
        let finished_at = now_millis();
        Self {
            // El instante de finalización basta como id: dos descargas no
            // terminan en el mismo milisegundo, y `upsert` resuelve el choque
            // si alguna vez pasara.
            id: finished_at,
            url,
            title,
            thumbnail,
            file_path,
            options,
            size_bytes,
            finished_at,
        }
    }
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Inserta una entrada al frente y recorta la lista. No toca las anteriores:
/// volver a bajar el mismo enlace deja las dos descargas en el historial, cada
/// una con su fecha y su archivo. Función pura para poder probarla.
fn upsert(entries: &mut Vec<HistoryEntry>, mut entry: HistoryEntry) {
    if entry.id == 0 || entries.iter().any(|existing| existing.id == entry.id) {
        entry.id = entries
            .iter()
            .map(|existing| existing.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1)
            .max(1);
    }
    entries.insert(0, entry);
    entries.truncate(MAX_ENTRIES);
}

/// Asigna un id a las entradas que no lo tienen (historial de versiones previas,
/// guardado antes de que existiera el campo) y resuelve ids repetidos.
fn normalize_ids(entries: &mut [HistoryEntry]) {
    let mut next = entries.iter().map(|entry| entry.id).max().unwrap_or(0);
    let mut seen = std::collections::HashSet::new();
    for entry in entries.iter_mut() {
        if entry.id == 0 || !seen.insert(entry.id) {
            next = next.saturating_add(1);
            entry.id = next;
            seen.insert(entry.id);
        }
    }
}

pub struct HistoryState(pub Mutex<Vec<HistoryEntry>>);

fn history_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|_| "No se pudo resolver la carpeta de configuración.".to_string())?;
    Ok(dir.join("history.json"))
}

pub fn load(app: &AppHandle) -> Vec<HistoryEntry> {
    let Ok(path) = history_path(app) else {
        return Vec::new();
    };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut entries: Vec<HistoryEntry> = serde_json::from_str(&raw).unwrap_or_default();
    normalize_ids(&mut entries);
    entries
}

pub fn save(app: &AppHandle, entries: &[HistoryEntry]) -> Result<(), String> {
    let path = history_path(app)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear la carpeta de configuración: {e}"))?;
    }
    let json = serde_json::to_string(entries)
        .map_err(|e| format!("No se pudo serializar el historial: {e}"))?;
    crate::persist::write(&path, &json).map_err(|e| format!("No se pudo guardar el historial: {e}"))
}

impl HistoryState {
    /// Guarda una descarga completada (deduplicando por enlace).
    pub async fn record(&self, app: &AppHandle, entry: HistoryEntry) {
        let mut entries = self.0.lock().await;
        upsert(&mut entries, entry);
        let _ = save(app, &entries);
    }

    pub async fn list(&self) -> Vec<HistoryEntry> {
        self.0.lock().await.clone()
    }

    pub async fn remove(&self, app: &AppHandle, id: u64) {
        let mut entries = self.0.lock().await;
        entries.retain(|entry| entry.id != id);
        let _ = save(app, &entries);
    }

    pub async fn clear(&self, app: &AppHandle) {
        let mut entries = self.0.lock().await;
        entries.clear();
        let _ = save(app, &entries);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(url: &str) -> HistoryEntry {
        HistoryEntry {
            id: 0,
            url: url.to_string(),
            title: url.to_string(),
            thumbnail: None,
            file_path: None,
            options: DownloadOptions::default(),
            size_bytes: None,
            finished_at: 0,
        }
    }

    #[test]
    fn inserta_al_frente() {
        let mut entries = vec![entry("a")];
        upsert(&mut entries, entry("b"));
        assert_eq!(entries[0].url, "b");
        assert_eq!(entries[1].url, "a");
    }

    /// Repetir un enlace no borra la descarga anterior: conviven las dos.
    #[test]
    fn conserva_la_entrada_anterior() {
        // Como al cargar: las entradas viejas ya tienen su id.
        let mut entries = vec![entry("a"), entry("b")];
        normalize_ids(&mut entries);
        upsert(&mut entries, entry("a"));
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].url, "a");
        assert_eq!(entries[1].url, "a");
        assert_ne!(entries[0].id, entries[1].id);
        assert!(entries.iter().all(|entry| entry.id != 0));
    }

    /// Un historial guardado antes de que existiera `id` recibe ids únicos al
    /// cargarlo, sin perder ni reordenar nada.
    #[test]
    fn normaliza_el_historial_sin_ids() {
        let mut entries = vec![entry("a"), entry("b")];
        normalize_ids(&mut entries);
        assert_eq!(entries[0].url, "a");
        assert_eq!(entries[1].url, "b");
        assert_ne!(entries[0].id, entries[1].id);
        assert!(entries.iter().all(|entry| entry.id != 0));
    }

    #[test]
    fn recorta_el_maximo_de_entradas() {
        let mut entries: Vec<HistoryEntry> =
            (0..MAX_ENTRIES).map(|i| entry(&format!("u{i}"))).collect();
        upsert(&mut entries, entry("nueva"));
        assert_eq!(entries.len(), MAX_ENTRIES);
        assert_eq!(entries[0].url, "nueva");
    }
}
