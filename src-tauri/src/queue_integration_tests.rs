//! Pruebas de integración de la cola con un `yt-dlp` falso.
//!
//! Ejercitan los comandos reales de la cola (arrancar, pausar, cancelar,
//! reintentar y restaurar) con procesos de verdad, pero contra un script de
//! mentira que habla el mismo protocolo de líneas (`__DL__`, `__PLAN__`,
//! `__FILE__`). Así no hace falta red ni un yt-dlp instalado y las pruebas
//! comprueban el ciclo completo: proceso → salida → estado → historial.

use super::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex as StdMutex, Once, OnceLock};
use std::time::{Duration, Instant};

use crate::queue_store::PersistedQueue;

const FAKE_SCRIPT: &str = r#"#!/bin/sh
url=""
for a in "$@"; do url="$a"; done
case "$url" in
  *slow*)
    echo "__PLAN__1000"
    i=10
    while [ "$i" -le 1000 ]; do
      echo "__DL__$i|1000|NA|100|1|h264"
      if [ -f "$PWD/release" ]; then break; fi
      sleep 0.05
      i=$((i+10))
    done
    echo "__DL__1000|1000|NA|100|0|h264"
    echo "__FILE__$PWD/slow.mp4"
    : > "$PWD/slow.mp4"
    ;;
  *fail-once*)
    if [ -f "$PWD/fail-once.marker" ]; then
      echo "__DL__100|100|NA|1|0|h264"
      echo "__FILE__$PWD/fail-once.mp4"
      : > "$PWD/fail-once.mp4"
      exit 0
    fi
    : > "$PWD/fail-once.marker"
    echo "ERROR: HTTP Error 404: Not Found" >&2
    exit 1
    ;;
  *)
    echo "__PLAN__500"
    echo "__DL__100|500|NA|50|4|h264"
    echo "__DL__500|500|NA|50|0|h264"
    echo "__FILE__$PWD/ok.mp4"
    : > "$PWD/ok.mp4"
    ;;
esac
"#;

fn fake_ytdlp() -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    static SCRIPT: OnceLock<PathBuf> = OnceLock::new();
    SCRIPT
        .get_or_init(|| {
            let dir =
                std::env::temp_dir().join(format!("downlink-fake-ytdlp-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("yt-dlp");
            std::fs::write(&path, FAKE_SCRIPT).unwrap();
            let mut perms = std::fs::metadata(&path).unwrap().permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&path, perms).unwrap();
            path
        })
        .clone()
}

fn ensure_fake_env() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let path = fake_ytdlp();
        // Safety: se fija una sola vez, antes de lanzar procesos, y es la misma
        // ruta en todas las pruebas del módulo.
        unsafe {
            std::env::set_var("DOWNLINK_YTDLP", &path);
        }
    });
}

struct FakeBackend {
    settings: Arc<Mutex<Settings>>,
    dir: PathBuf,
    emitted: StdMutex<Vec<Vec<JobView>>>,
    persisted: StdMutex<Option<PersistedQueue>>,
    history: StdMutex<Vec<HistoryEntry>>,
    notes: StdMutex<Vec<(String, bool)>>,
}

impl QueueBackend for FakeBackend {
    fn current_settings<'a>(&'a self) -> BoxFuture<'a, Settings> {
        let settings = self.settings.clone();
        Box::pin(async move { settings.lock().await.clone() })
    }

    fn download_dir(&self, _settings: &Settings) -> Result<PathBuf, String> {
        Ok(self.dir.clone())
    }

    fn emit(&self, jobs: &[JobView]) {
        self.emitted.lock().unwrap().push(jobs.to_vec());
    }

    fn load_queue(&self) -> Option<PersistedQueue> {
        self.persisted.lock().unwrap().take()
    }

    fn save_queue(&self, queue: &PersistedQueue) -> Result<(), String> {
        *self.persisted.lock().unwrap() = Some(queue.clone());
        Ok(())
    }

    fn record_history<'a>(&'a self, entry: HistoryEntry) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            self.history.lock().unwrap().push(entry);
        })
    }

    fn notify_finished(&self, title: &str, success: bool) {
        self.notes
            .lock()
            .unwrap()
            .push((title.to_string(), success));
    }
}

fn setup(extra: impl FnOnce(&mut Settings)) -> (Arc<Queue>, Arc<FakeBackend>, PathBuf, Settings) {
    ensure_fake_env();
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("downlink-queue-test-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let mut settings = Settings {
        download_dir: Some(dir.to_string_lossy().to_string()),
        persist_queue: true,
        notify_on_finish: true,
        ..Settings::default()
    };
    extra(&mut settings);

    let backend = Arc::new(FakeBackend {
        settings: Arc::new(Mutex::new(settings.clone())),
        dir: dir.clone(),
        emitted: StdMutex::new(Vec::new()),
        persisted: StdMutex::new(None),
        history: StdMutex::new(Vec::new()),
        notes: StdMutex::new(Vec::new()),
    });
    let queue = Arc::new(Queue::with_backend(backend.clone(), 2));
    (queue, backend, dir, settings)
}

async fn wait_for(queue: &Arc<Queue>, id: u64, wanted: &[JobStatus]) -> JobView {
    let start = Instant::now();
    loop {
        let job = queue
            .snapshot()
            .await
            .into_iter()
            .find(|job| job.id == id)
            .expect("el trabajo debería existir");
        if wanted.contains(&job.status) {
            return job;
        }
        if start.elapsed() > Duration::from_secs(5) {
            panic!(
                "tiempo agotado esperando {:?}; estado actual: {:?}",
                wanted, job.status
            );
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn wait_no_running(queue: &Arc<Queue>, id: u64) {
    let start = Instant::now();
    loop {
        if !queue.inner.lock().await.running.contains_key(&id) {
            return;
        }
        if start.elapsed() > Duration::from_secs(3) {
            panic!("el proceso del trabajo {id} no terminó");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn wait_progress(queue: &Arc<Queue>, id: u64) {
    let start = Instant::now();
    loop {
        let job = queue
            .snapshot()
            .await
            .into_iter()
            .find(|job| job.id == id)
            .unwrap();
        if job.percent.is_some() {
            return;
        }
        if start.elapsed() > Duration::from_secs(3) {
            panic!("el trabajo {id} no empezó a reportar progreso");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn arrancar_descarga_y_guardar_historial() {
    let (queue, backend, _dir, settings) = setup(|_| {});
    let id = queue
        .enqueue(
            &settings,
            "https://fake/ok".into(),
            "Vídeo OK".into(),
            None,
            DownloadOptions::default(),
        )
        .await;

    let job = wait_for(&queue, id, &[JobStatus::Done]).await;
    assert_eq!(job.percent, Some(100.0));
    assert!(
        job.file_path
            .as_deref()
            .is_some_and(|p| p.ends_with("ok.mp4"))
    );
    assert_eq!(backend.history.lock().unwrap().len(), 1);
    assert!(!backend.emitted.lock().unwrap().is_empty());
    assert_eq!(
        backend.notes.lock().unwrap().as_slice(),
        &[("Vídeo OK".to_string(), true)]
    );
}

#[tokio::test]
async fn pausar_mata_el_proceso_y_reanudar_lo_termina() {
    let (queue, backend, dir, settings) = setup(|_| {});
    let id = queue
        .enqueue(
            &settings,
            "https://fake/slow".into(),
            "Lento".into(),
            None,
            DownloadOptions::default(),
        )
        .await;

    wait_progress(&queue, id).await;
    queue.pause(id).await;
    let job = wait_for(&queue, id, &[JobStatus::Paused]).await;
    assert_eq!(job.speed_bps, None);
    wait_no_running(&queue, id).await;

    std::fs::write(dir.join("release"), "1").unwrap();
    queue.resume(&settings, id).await;
    let done = wait_for(&queue, id, &[JobStatus::Done]).await;
    assert!(done.file_path.is_some());
    assert_eq!(backend.history.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn cancelar_corta_el_proceso_y_no_guarda_historial() {
    let (queue, backend, _dir, settings) = setup(|_| {});
    let id = queue
        .enqueue(
            &settings,
            "https://fake/slow".into(),
            "Cancelado".into(),
            None,
            DownloadOptions::default(),
        )
        .await;

    wait_progress(&queue, id).await;
    queue.cancel(id).await;
    wait_for(&queue, id, &[JobStatus::Cancelled]).await;
    wait_no_running(&queue, id).await;

    assert_eq!(queue.snapshot().await[0].status, JobStatus::Cancelled);
    assert!(queue.snapshot().await[0].file_path.is_none());
    assert!(backend.history.lock().unwrap().is_empty());
}

#[tokio::test]
async fn reintentar_un_fallido_lo_vuelve_a_lanzar() {
    let (queue, backend, _dir, settings) = setup(|_| {});
    let id = queue
        .enqueue(
            &settings,
            "https://fake/fail-once".into(),
            "Falla una vez".into(),
            None,
            DownloadOptions::default(),
        )
        .await;

    let failed = wait_for(&queue, id, &[JobStatus::Error]).await;
    assert!(failed.message.is_some());
    assert_eq!(failed.attempts, 0);

    queue.retry(&settings, id).await;
    let done = wait_for(&queue, id, &[JobStatus::Done]).await;
    assert!(done.file_path.is_some());
    assert_eq!(backend.history.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn restaurar_la_cola_al_abrir_reanuda_lo_pendiente() {
    let (queue, backend, _dir, settings) = setup(|_| {});
    let saved = JobView::new(
        9,
        "https://fake/ok-restaurado".into(),
        "Restaurado".into(),
        None,
        DownloadOptions::default(),
    );
    *backend.persisted.lock().unwrap() = Some(PersistedQueue {
        next_id: 12,
        jobs: vec![saved],
    });

    queue.restore(&settings).await;
    let done = wait_for(&queue, 9, &[JobStatus::Done]).await;
    assert!(done.file_path.is_some());
    assert_eq!(backend.history.lock().unwrap().len(), 1);

    // El contador de ids continúa desde el guardado, sin repetir ids.
    let nuevo = queue
        .enqueue(
            &settings,
            "https://fake/ok".into(),
            "Nuevo".into(),
            None,
            DownloadOptions::default(),
        )
        .await;
    assert_eq!(nuevo, 13);
}
