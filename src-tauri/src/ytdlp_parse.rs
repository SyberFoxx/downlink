//! Sondeo de metadatos y lectura de la salida de yt-dlp.
//!
//! Vive aparte de `ytdlp.rs` para que el archivo principal no pase de ~800
//! líneas; sigue siendo un submódulo de `ytdlp` (`use super::*`) y sus
//! elementos se reexportan desde allí.

use super::*;

// ---------------------------------------------------------------------------
// Sondeo de metadatos
// ---------------------------------------------------------------------------

/// Tipo de contenido detectado al analizar un enlace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Video,
    Playlist,
}

/// Un elemento dentro de una playlist.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    pub id: String,
    pub title: String,
    /// URL lista para descargar (nunca relativa).
    pub url: String,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProbeInfo {
    pub kind: MediaKind,
    pub title: String,
    pub channel: Option<String>,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
    pub webpage_url: String,
    pub extractor: Option<String>,
    pub formats_count: usize,
    /// Resoluciones de video disponibles, de mayor a menor (vacío en playlists).
    pub heights: Vec<u32>,
    /// Elementos de la playlist (vacío si es un video suelto).
    pub entries: Vec<PlaylistEntry>,
    /// `true` si la lista se recortó (p. ej. una radio de YouTube sin fin).
    pub truncated: bool,
}

/// Traduce errores de yt-dlp a mensajes accionables para el usuario.
pub(crate) fn friendly_error(stderr: &str) -> String {
    let raw = last_error_line(stderr).unwrap_or_else(|| "La operación falló.".to_string());
    let lower = raw.to_lowercase();
    // La detección mira todo el stderr: si yt-dlp termina con un traceback, la
    // última línea no siempre es el mensaje de error.
    let all = stderr.to_lowercase();

    if lower.contains("sign in to confirm") || lower.contains("page needs to be reloaded") {
        // El consejo tiene que ser el que de verdad se puede seguir donde corre
        // la app: en Android no existe «cookies desde el navegador» (ver la vista
        // de Ajustes), así que mandarle ahí era mandarle a un callejón sin salida.
        return if cfg!(target_os = "android") {
            format!(
                "YouTube pidió verificación anti-bot. Abre Ajustes → Cookies y elige «Archivo cookies.txt» \
                 (expórtalo en el ordenador con la sesión de YouTube iniciada y pásalo al teléfono).\n\nDetalle: {raw}"
            )
        } else {
            format!(
                "YouTube pidió verificación anti-bot. Abre Ajustes y activa «cookies desde el navegador» (con sesión iniciada en YouTube).\n\nDetalle: {raw}"
            )
        };
    }
    if lower.contains("n challenge") || lower.contains("ejs") {
        return format!(
            "No se pudieron resolver los desafíos JS de YouTube. Instala Node.js o Deno, o revisa tu conexión.\n\nDetalle: {raw}"
        );
    }
    // En Windows, el navegador bloquea su base de cookies mientras está abierto
    // y yt-dlp no puede copiarla (yt-dlp#7271). Es el error más común al usar
    // «cookies desde el navegador» y siempre se ve en Windows.
    if all.contains("could not copy") {
        return format!(
            "No se pudieron leer las cookies porque el navegador tiene bloqueado su archivo de cookies (habitual en Windows, mientras el navegador está abierto).\n\
             Cierra el navegador por completo —también de la bandeja y de segundo plano— y vuelve a probar.\n\
             Alternativa: exporta las cookies a un archivo cookies.txt y usa «Cookies → Desde archivo».\n\n\
             Detalle: {raw}"
        );
    }
    if all.contains("failed to decrypt") {
        return format!(
            "El navegador cifró sus cookies y no se pudieron descifrar. Exporta las cookies a un archivo cookies.txt y usa «Cookies → Desde archivo».\n\nDetalle: {raw}"
        );
    }
    raw
}

/// Consulta los metadatos de un enlace sin descargar nada.
/// Usa `--flat-playlist` para listar playlists enteras muy rápido.
pub async fn probe(settings: &Settings, url: &str) -> Result<ProbeInfo, String> {
    let args = probe_args(settings, url);

    let output = tokio::time::timeout(
        Duration::from_secs(120),
        engine::ytdlp_command()
            .args(&args)
            .stdin(Stdio::null())
            .output(),
    )
    .await
    .map_err(|_| "El sitio no respondió a tiempo. Intenta de nuevo.".to_string())?
    .map_err(|e| engine::spawn_error(&e))?;

    if !output.status.success() {
        return Err(friendly_error(&String::from_utf8_lossy(&output.stderr)));
    }

    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| "yt-dlp devolvió una respuesta inválida.".to_string())?;

    let entries = playlist_entries(&json, url);
    let radio = is_youtube_radio(url);

    Ok(ProbeInfo {
        kind: if entries.is_empty() {
            MediaKind::Video
        } else {
            MediaKind::Playlist
        },
        title: json
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Sin título")
            .to_string(),
        channel: json
            .get("channel")
            .or_else(|| json.get("uploader"))
            .and_then(|v| v.as_str())
            .map(String::from),
        duration: json.get("duration").and_then(|v| v.as_f64()),
        thumbnail: thumbnail_url(&json),
        webpage_url: json
            .get("webpage_url")
            .and_then(|v| v.as_str())
            .unwrap_or(url)
            .to_string(),
        extractor: json
            .get("extractor_key")
            .or_else(|| json.get("extractor"))
            .and_then(|v| v.as_str())
            .map(String::from),
        formats_count: json
            .get("formats")
            .and_then(|v| v.as_array())
            .map(|f| f.len())
            .unwrap_or(0),
        heights: available_heights(&json),
        truncated: radio && entries.len() >= RADIO_PLAYLIST_LIMIT,
        entries,
    })
}

/// Argumentos del sondeo. Limita las radios de YouTube, que no tienen fin.
pub(crate) fn probe_args(settings: &Settings, url: &str) -> Vec<String> {
    let mut args = common_args(settings, url);
    args.extend([
        "--skip-download".into(),
        "--flat-playlist".into(),
        "--no-warnings".into(),
    ]);

    if is_youtube_radio(url) {
        args.push("--playlist-end".into());
        args.push(RADIO_PLAYLIST_LIMIT.to_string());
    }

    args.push("--dump-single-json".into());
    // Igual que en la descarga: `--` impide que un enlace con guiones se lea
    // como una opción de yt-dlp.
    args.push("--".into());
    args.push(url.to_string());
    args
}

/// Mejor miniatura disponible en un objeto de yt-dlp.
pub(crate) fn thumbnail_url(json: &serde_json::Value) -> Option<String> {
    if let Some(url) = json.get("thumbnail").and_then(|v| v.as_str()) {
        return Some(url.to_string());
    }
    json.get("thumbnails")
        .and_then(|v| v.as_array())
        .and_then(|list| list.last())
        .and_then(|thumb| thumb.get("url"))
        .and_then(|v| v.as_str())
        .map(String::from)
}

/// Elementos de una playlist, si el JSON describe una.
/// Se eliminan los repetidos por `id`: las radios/mixes de YouTube repiten
/// vídeos y con claves duplicadas el listado del frontend se rompe.
pub(crate) fn playlist_entries(json: &serde_json::Value, parent_url: &str) -> Vec<PlaylistEntry> {
    let is_playlist = json.get("_type").and_then(|v| v.as_str()) == Some("playlist")
        || json.get("entries").is_some_and(|v| v.is_array());
    if !is_playlist {
        return Vec::new();
    }

    let mut seen = std::collections::HashSet::new();
    json.get("entries")
        .and_then(|v| v.as_array())
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| playlist_entry(entry, parent_url))
                .filter(|entry| entry.id.is_empty() || seen.insert(entry.id.clone()))
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn playlist_entry(entry: &serde_json::Value, parent_url: &str) -> Option<PlaylistEntry> {
    if entry.is_null() {
        return None;
    }
    let id = entry
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let url = entry_url(entry, parent_url, &id)?;
    Some(PlaylistEntry {
        id,
        title: entry
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Sin título")
            .to_string(),
        url,
        duration: entry.get("duration").and_then(|v| v.as_f64()),
        thumbnail: thumbnail_url(entry),
    })
}

/// Resuelve la URL de descarga de una entrada de playlist. Muchos extractores,
/// con `--flat-playlist`, solo devuelven el id del video.
pub(crate) fn entry_url(entry: &serde_json::Value, parent_url: &str, id: &str) -> Option<String> {
    for key in ["webpage_url", "original_url", "url"] {
        if let Some(value) = entry.get(key).and_then(|v| v.as_str())
            && value.starts_with("http")
        {
            return Some(value.to_string());
        }
    }
    if !id.is_empty() && is_youtube(parent_url) {
        return Some(format!("https://www.youtube.com/watch?v={id}"));
    }
    None
}

/// Resoluciones de video presentes en la respuesta de yt-dlp.
pub(crate) fn available_heights(json: &serde_json::Value) -> Vec<u32> {
    let mut heights: Vec<u32> = json
        .get("formats")
        .and_then(|v| v.as_array())
        .map(|formats| {
            formats
                .iter()
                .filter_map(|f| f.get("height").and_then(|h| h.as_u64()))
                .filter(|h| *h > 0)
                .map(|h| h as u32)
                .collect()
        })
        .unwrap_or_default();
    heights.sort_unstable_by(|a, b| b.cmp(a));
    heights.dedup();
    heights.truncate(8);
    heights
}

// ---------------------------------------------------------------------------
// Proceso de descarga
// ---------------------------------------------------------------------------

/// Which stream a progress line belongs to. yt-dlp downloads the video and the
/// audio as separate files and counts each one from zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StreamKind {
    Video,
    Audio,
    #[default]
    Unknown,
}

impl StreamKind {
    /// Audio-only formats report `vcodec = none`; `NA`/empty mean "no idea".
    fn from_vcodec(raw: &str) -> Self {
        match raw.trim() {
            "none" => Self::Audio,
            "" | "NA" => Self::Unknown,
            _ => Self::Video,
        }
    }
}

/// Un tick de progreso del protocolo `__DL__`.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgressTick {
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub speed_bps: Option<f64>,
    pub eta_secs: Option<u64>,
    pub percent: Option<f64>,
    pub stream: StreamKind,
}

/// Evento interpretado de una línea de la salida de yt-dlp.
#[derive(Debug, Clone, PartialEq)]
pub enum LineEvent {
    Progress(ProgressTick),
    /// Total size of the whole job, before it starts (video + audio).
    Plan(u64),
    File(String),
    Phase(String),
}

/// Adds up the streams of one download. yt-dlp fetches the video and the audio
/// as two separate files and restarts the counter for each one, which used to
/// make the bar jump from 100% back to 0% halfway through.
#[derive(Debug, Default)]
pub struct ProgressMeter {
    /// Bytes of the streams already finished (everything before this stream).
    banked_bytes: u64,
    last_downloaded: u64,
    last_total: Option<u64>,
    /// Streams already seen (`> 0` means there was at least one before).
    streams: u32,
    kind: StreamKind,
    /// Size of the whole job, when yt-dlp announced it up front.
    planned: Option<u64>,
}

impl ProgressMeter {
    /// Total size of the job (video + audio), announced before downloading.
    pub fn plan(&mut self, total: u64) {
        self.planned = Some(total);
    }

    /// Feeds one tick and returns it with the totals of the whole job.
    pub fn feed(&mut self, tick: ProgressTick) -> ProgressTick {
        let downloaded = tick.downloaded_bytes.unwrap_or(0);
        if downloaded < self.last_downloaded {
            // The counter went back to zero: the previous stream is done.
            self.banked_bytes += self.last_total.unwrap_or(self.last_downloaded);
            self.streams += 1;
        }
        self.last_downloaded = downloaded;
        self.last_total = tick.total_bytes;
        self.kind = tick.stream;

        let all = self
            .planned
            .or(tick.total_bytes.map(|stream| self.banked_bytes + stream));
        let done = self.banked_bytes + downloaded;
        let done = all.map_or(done, |all| done.min(all));
        let percent = match all {
            Some(all) if all > 0 => Some((done as f64 / all as f64 * 100.0).min(100.0)),
            _ => None,
        };
        let eta_secs = match (all, tick.speed_bps) {
            (Some(all), Some(speed)) if speed > 0.0 && all > done => {
                Some(((all - done) as f64 / speed) as u64)
            }
            _ => tick.eta_secs,
        };

        ProgressTick {
            downloaded_bytes: Some(done),
            total_bytes: all,
            speed_bps: tick.speed_bps,
            eta_secs,
            percent,
            stream: tick.stream,
        }
    }

    /// Stream being downloaded, for the row label. The ordinal is a fallback
    /// when yt-dlp does not report the codec: the audio comes second.
    pub fn stream_label(&self) -> Option<&'static str> {
        match self.kind {
            StreamKind::Video => Some("video"),
            StreamKind::Audio => Some("audio"),
            StreamKind::Unknown if self.streams > 0 => Some("audio"),
            StreamKind::Unknown => None,
        }
    }
}

/// Postprocesadores cuyo inicio se muestra como «Procesando» en la cola.
pub(crate) const PHASE_MARKERS: [&str; 9] = [
    "[ExtractAudio]",
    "[Merger]",
    "[VideoConvertor]",
    "[VideoRemuxer]",
    "[Metadata]",
    "[EmbedThumbnail]",
    "[FixupM3u8]",
    "[FixupStretched]",
    "[MoveFiles]",
];

/// Interpreta una línea de stdout de yt-dlp.
pub fn parse_line(line: &str) -> Option<LineEvent> {
    if let Some(rest) = line.strip_prefix("__DL__") {
        let parts: Vec<&str> = rest.split('|').collect();
        if parts.len() >= 5 {
            return Some(LineEvent::Progress(progress_tick(&parts)));
        }
        return None;
    }
    if let Some(path) = line.strip_prefix("__FILE__") {
        return Some(LineEvent::File(path.trim().to_string()));
    }
    if let Some(raw) = line.strip_prefix("__PLAN__")
        && let Some(total) = opt_f64(raw).map(|v| v as u64)
        && total > 0
    {
        return Some(LineEvent::Plan(total));
    }
    if let Some(marker) = PHASE_MARKERS.iter().find(|m| line.starts_with(**m)) {
        let name = marker.trim_start_matches('[').trim_end_matches(']');
        return Some(LineEvent::Phase(name.to_string()));
    }
    None
}

/// Construye un `ProgressTick` a partir de los campos del template.
/// El porcentaje y el ETA se calculan aquí: `progress.percent` de yt-dlp
/// devuelve `NA` en muchas versiones.
pub(crate) fn progress_tick(parts: &[&str]) -> ProgressTick {
    let downloaded = opt_f64(parts[0]).map(|v| v as u64);
    let total = opt_f64(parts[1])
        .map(|v| v as u64)
        .or_else(|| opt_f64(parts[2]).map(|v| v as u64));
    let speed_bps = opt_f64(parts[3]);

    let percent = match (downloaded, total) {
        (Some(done), Some(all)) if all > 0 => Some((done as f64 / all as f64 * 100.0).min(100.0)),
        _ => None,
    };

    let eta_secs =
        opt_f64(parts[4])
            .map(|v| v as u64)
            .or_else(|| match (downloaded, total, speed_bps) {
                (Some(done), Some(all), Some(speed)) if speed > 0.0 && all > done => {
                    Some(((all - done) as f64 / speed) as u64)
                }
                _ => None,
            });

    let stream = parts
        .get(5)
        .map(|s| StreamKind::from_vcodec(s))
        .unwrap_or_default();

    ProgressTick {
        downloaded_bytes: downloaded,
        total_bytes: total,
        speed_bps,
        eta_secs,
        percent,
        stream,
    }
}
