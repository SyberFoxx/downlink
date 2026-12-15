use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::process::{Child, ChildStderr, ChildStdout};

use crate::engine;
use crate::settings::{CookiesMode, EngineInfo, Settings};

const PROGRESS_TEMPLATE: &str = "download:__DL__%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s|%(info.vcodec)s";
/// `before_dl` is printed once per job and `filesize` is already the sum of the
/// requested formats, so a merge gives the real total before it starts.
const PLAN_TEMPLATE: &str = "before_dl:__PLAN__%(filesize,filesize_approx)s";
const FILE_TEMPLATE: &str = "after_move:__FILE__%(filepath)s";
const JS_RUNTIMES: [(&str, &str); 4] = [
    ("deno", "deno"),
    ("node", "node"),
    ("bun", "bun"),
    ("quickjs", "qjs"),
];

/// Nombre del binario del runtime JS gestionado por la app (quickjs).
const MANAGED_JS_RUNTIME_BIN: &str = "qjs";
const NORMALIZE_FILTER: &str = "loudnorm=I=-16:TP=-1.5:LRA=11";

/// Tope de elementos al listar una radio/mix de YouTube. Son listas
/// autogeneradas que repiten vídeos y pueden ser casi infinitas.
const RADIO_PLAYLIST_LIMIT: usize = 50;

/// Runtime JS resuelto: nombre legible, valor para `--js-runtimes` y origen.
pub struct JsRuntime {
    /// Nombre que yt-dlp reconoce ("node", "quickjs"…), para mostrar en Ajustes.
    pub name: String,
    /// Valor de `--js-runtimes`: `runtime` o `runtime:ruta`.
    pub arg: String,
    pub source: engine::Source,
}

/// Resuelve el runtime JS a usar, en este orden:
///
/// 1. `DOWNLINK_JS_RUNTIME` (override manual).
/// 2. Un runtime del `PATH` (deno, node, bun o quickjs).
/// 3. El quickjs que **viaja dentro del APK** (Android).
/// 4. La copia **gestionada** de quickjs que descarga la app (no está en el
///    `PATH`, así que se le pasa su ruta a yt-dlp).
///
/// Es necesario para resolver los desafíos `n` de YouTube.
pub fn resolve_js_runtime() -> Option<JsRuntime> {
    if let Ok(value) = std::env::var("DOWNLINK_JS_RUNTIME")
        && !value.trim().is_empty()
    {
        let value = value.trim().to_string();
        let name = value.split(':').next().unwrap_or(&value).to_string();
        return Some(JsRuntime {
            name,
            arg: value,
            source: engine::Source::Env,
        });
    }

    for (name, bin) in JS_RUNTIMES {
        if let Some(path) = engine::which(bin) {
            return Some(JsRuntime {
                name: name.to_string(),
                arg: format!("{name}:{}", path.display()),
                source: engine::Source::System,
            });
        }
    }

    // En Android solo puede ser este: el sistema no deja ejecutar nada que se
    // descargue, así que quickjs va compilado dentro de la aplicación.
    if let Some(path) = engine::bundled(engine::BUNDLED_QUICKJS) {
        return Some(JsRuntime {
            name: "quickjs".to_string(),
            arg: format!("quickjs:{}", path.display()),
            source: engine::Source::Sidecar,
        });
    }

    if let Some(path) = managed_js_runtime_path() {
        return Some(JsRuntime {
            name: "quickjs".to_string(),
            arg: format!("quickjs:{}", path.display()),
            source: engine::Source::Managed,
        });
    }

    None
}

/// Ruta del runtime JS gestionado (quickjs) si ya está descargado.
pub fn managed_js_runtime_path() -> Option<PathBuf> {
    engine::managed_path(MANAGED_JS_RUNTIME_BIN).filter(|path| path.is_file())
}

/// Valor para `--js-runtimes` (runtime o `runtime:ruta`).
fn js_runtime_arg() -> Option<String> {
    resolve_js_runtime().map(|runtime| runtime.arg)
}

fn is_youtube(url: &str) -> bool {
    let url = url.to_lowercase();
    url.contains("youtube.com") || url.contains("youtu.be")
}

/// ¿Es una «radio»/«mix» autogenerada de YouTube (`list=RD…`, `start_radio=1`)?
/// Esas listas se generan al vuelo, repiten vídeos y pueden no tener fin, así
/// que conviene limitarlas al listarlas.
fn is_youtube_radio(url: &str) -> bool {
    if !is_youtube(url) {
        return false;
    }
    let url = url.to_lowercase();
    url.contains("start_radio=1") || url.contains("list=rd")
}

/// Argumentos comunes a todas las invocaciones de yt-dlp.
fn common_args(settings: &Settings, url: &str) -> Vec<String> {
    let mut args = vec!["--ignore-config".to_string()];

    match settings.cookies_mode {
        CookiesMode::Browser => {
            if let Some(browser) = settings.cookies_browser.as_deref() {
                args.push("--cookies-from-browser".into());
                args.push(browser.to_string());
            }
        }
        CookiesMode::File => {
            if let Some(file) = settings.cookies_file.as_deref() {
                args.push("--cookies".into());
                args.push(file.to_string());
            }
        }
        CookiesMode::None => {}
    }

    if let Some(runtime) = js_runtime_arg() {
        args.push("--js-runtimes".into());
        args.push(runtime);
    }

    // Si ffmpeg no está en el PATH (copia gestionada o sidecar), se lo indicamos.
    if let Some((path, source)) = engine::ffmpeg()
        && source != engine::Source::System
    {
        args.push("--ffmpeg-location".into());
        args.push(path.display().to_string());
    }

    // El proxy vale para descargar y para sondear.
    if let Some(proxy) = limpio(settings.proxy.as_deref()) {
        args.push("--proxy".into());
        args.push(proxy.to_string());
    }

    // YouTube exige resolver desafíos JS con el script oficial (EJS).
    if is_youtube(url) {
        args.push("--remote-components".into());
        args.push("ejs:github".into());
    }

    args
}

/// Tope del nombre base del archivo en Windows: con la carpeta y la extensión,
/// la ruta completa no llega al máximo histórico de 260 caracteres (`MAX_PATH`).
const WINDOWS_TRIM_FILENAMES: usize = 120;

/// Argumentos que evitan nombres inválidos o demasiado largos en Windows.
///
/// En otros sistemas no se añaden: `--windows-filenames` cambiaría de más los
/// nombres de un usuario de Linux y macOS.
fn filename_safety_args(windows: bool) -> Vec<String> {
    if !windows {
        return Vec::new();
    }
    vec![
        "--windows-filenames".into(),
        "--trim-filenames".into(),
        WINDOWS_TRIM_FILENAMES.to_string(),
    ]
}

/// Texto de un ajuste opcional, sin espacios y descartando el vacío.
fn limpio(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|texto| !texto.is_empty())
}

fn opt_f64(raw: &str) -> Option<f64> {
    let value = raw.trim();
    if value.is_empty() || value == "NA" || value == "None" {
        return None;
    }
    value.parse().ok()
}

// ---------------------------------------------------------------------------
// Opciones de descarga
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MediaMode {
    #[default]
    Video,
    Audio,
}

/// Qué hacer con los segmentos detectados por SponsorBlock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SponsorBlockMode {
    /// Quitar los segmentos del archivo final.
    #[default]
    Remove,
    /// Dejar los segmentos, marcados como capítulos.
    Mark,
}

/// Categorías de SponsorBlock que la app ofrece. Las desconocidas se ignoran
/// antes de llegar a la línea de comandos.
pub const SPONSORBLOCK_CATEGORIES: [&str; 8] = [
    "sponsor",
    "selfpromo",
    "interaction",
    "intro",
    "outro",
    "preview",
    "filler",
    "music_offtopic",
];

/// Categoría que se usa cuando SponsorBlock está activo sin ninguna marcada.
const DEFAULT_SPONSORBLOCK_CATEGORY: &str = "sponsor";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DownloadOptions {
    #[serde(default)]
    pub mode: MediaMode,
    /// Altura máxima en píxeles (720, 1080, 2160…). `None` = la mejor disponible.
    pub video_height: Option<u32>,
    /// Contenedor de video: mp4, mkv o webm.
    pub container: Option<String>,
    /// Formato de audio: mp3, m4a, opus, vorbis, flac, wav o "best" (sin recomprimir).
    pub audio_format: Option<String>,
    /// Calidad de audio de conversión: 320K, 256K, 192K, 128K.
    pub audio_quality: Option<String>,
    /// Ajuste de volumen en decibelios (-20 a +20). `None` = sin cambios.
    pub volume_db: Option<f64>,
    /// Normaliza el volumen a -16 LUFS (filtro loudnorm).
    #[serde(default)]
    pub normalize_audio: bool,
    #[serde(default)]
    pub embed_metadata: bool,
    #[serde(default)]
    pub embed_thumbnail: bool,
    /// Recorte: segundo en el que empieza el fragmento.
    #[serde(default)]
    pub clip_start: Option<f64>,
    /// Recorte: segundo en el que termina (None = hasta el final).
    #[serde(default)]
    pub clip_end: Option<f64>,
    /// Descarga los subtítulos del vídeo.
    #[serde(default)]
    pub subtitles: bool,
    /// Idiomas de subtítulos separados por coma (p. ej. "es,en").
    #[serde(default)]
    pub subtitle_langs: Option<String>,
    /// Incluye los subtítulos automáticos (generados por el sitio).
    #[serde(default)]
    pub subtitle_auto: bool,
    /// Incrusta los subtítulos en el vídeo en vez de dejar archivos .srt.
    #[serde(default)]
    pub embed_subtitles: bool,
    /// Parte el resultado por capítulos (`--split-chapters`).
    #[serde(default)]
    pub split_chapters: bool,
    /// Quita o marca segmentos promocionales con SponsorBlock (solo YouTube).
    #[serde(default)]
    pub sponsorblock: bool,
    /// Qué hacer con los segmentos: quitar (`remove`) o marcar (`mark`).
    #[serde(default)]
    pub sponsorblock_mode: SponsorBlockMode,
    /// Categorías a tratar. Vacío = la categoría por defecto (`sponsor`).
    #[serde(default)]
    pub sponsorblock_categories: Vec<String>,
}

impl DownloadOptions {
    /// Filtros de ffmpeg (`-af`) derivados de las opciones.
    pub(crate) fn audio_filters(&self) -> String {
        let mut parts = Vec::new();
        if let Some(db) = self.volume_db
            && db.abs() > f64::EPSILON
        {
            // La ganancia sola recorta los picos: el audio de origen ya llega
            // cerca de 0 dBFS, así que sumarle decibelios pasa de escala y el
            // recorte suena a saturación. El limitador deja el pico en -0.45
            // dBFS y `level=0` mantiene la ganancia pedida sin re-normalizar.
            parts.push(format!("volume={db}dB"));
            parts.push("alimiter=limit=0.95:level=0".to_string());
        }
        if self.normalize_audio {
            parts.push(NORMALIZE_FILTER.to_string());
        }
        parts.join(",")
    }

    /// ¿Los filtros de audio obligan a re-codificar el stream?
    pub(crate) fn needs_audio_reencode(&self) -> bool {
        !self.audio_filters().is_empty()
    }

    /// Sección de recorte para `--download-sections` (formato `*inicio-fin`).
    fn clip_section(&self) -> Option<String> {
        let start = self.clip_start?;
        let end = self
            .clip_end
            .map(timecode)
            .unwrap_or_else(|| "inf".to_string());
        Some(format!("*{}-{end}", timecode(start)))
    }

    /// Categorías de SponsorBlock listas para la línea de comandos: se quitan
    /// las desconocidas y los repetidos; si no queda ninguna, la de por defecto.
    fn sponsorblock_categories(&self) -> String {
        let mut seen = std::collections::HashSet::new();
        let selected: Vec<String> = self
            .sponsorblock_categories
            .iter()
            .map(|category| category.trim().to_lowercase())
            .filter(|category| SPONSORBLOCK_CATEGORIES.contains(&category.as_str()))
            .filter(|category| seen.insert(category.clone()))
            .collect();

        if selected.is_empty() {
            DEFAULT_SPONSORBLOCK_CATEGORY.to_string()
        } else {
            selected.join(",")
        }
    }
}

/// Convierte segundos a `HH:MM:SS` (formato que acepta yt-dlp).
fn timecode(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}",
        total / 3600,
        (total % 3600) / 60,
        total % 60
    )
}

/// Highest resolution MP4 can keep without losing quality.
///
/// MP4 asks for H.264 + AAC (see `build_download_args`) and YouTube stops
/// publishing H.264 above 1080p, so 1440p/2160p in MP4 silently ends up as
/// 1080p. Above this limit (or asking for "best") MKV keeps the original codec.
pub const MAX_MP4_HEIGHT: u32 = 1080;

/// Container actually used, with the MP4 resolution limit applied.
pub fn effective_container(options: &DownloadOptions) -> Option<&str> {
    let container = options.container.as_deref();
    let too_big_for_mp4 = options.mode == MediaMode::Video
        && options
            .video_height
            .is_none_or(|height| height > MAX_MP4_HEIGHT);
    if container == Some("mp4") && too_big_for_mp4 {
        Some("mkv")
    } else {
        container
    }
}

/// Cadena de selección de formato (`-f`) para video.
fn video_format(height: Option<u32>, container: Option<&str>) -> String {
    let limit = height.map(|h| format!("[height<={h}]")).unwrap_or_default();
    // Un MP4 directo no declara `height` y el filtro `[height<=N]` lo descarta;
    // la reserva `/b` (solo cuando hay filtro) deja el mejor formato disponible.
    let reserva = if limit.is_empty() { "" } else { "/b" };
    if container == Some("webm") {
        format!("bv*[ext=webm]{limit}+ba[ext=webm]/bv*{limit}+ba/b{limit}{reserva}")
    } else {
        format!("bv*{limit}+ba/b{limit}{reserva}")
    }
}

/// ¿Hay que aplicar los filtros de audio después de la descarga?
///
/// Solo cuando el modo es vídeo, hay filtros y yt-dlp **no** mezcló nada. En
/// modo audio el filtro lo aplica `ExtractAudio`, así que repetirlo aquí
/// duplicaría la ganancia; y si hubo merge, ya se aplicó en el Merger.
pub(crate) fn needs_filter_pass(options: &DownloadOptions, merged: bool) -> bool {
    options.mode == MediaMode::Video && !merged && options.needs_audio_reencode()
}

/// Argumentos de ffmpeg para aplicar los filtros de audio a un archivo que ya
/// está completo.
///
/// Cuando el sitio entrega audio y vídeo en un solo archivo no hay paso de
/// merge, así que el filtro que se le pasa al Merger nunca corre. Aquí se
/// aplica igual: el vídeo se copia y solo se re-codifica el audio.
pub(crate) fn audio_filter_pass_args(
    input: &Path,
    output: &Path,
    options: &DownloadOptions,
) -> Vec<OsString> {
    let extension = input
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default();
    let (codec, bitrate) = audio_target(Some(extension));
    let mut args: Vec<OsString> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-nostdin".into(),
        "-i".into(),
        input.as_os_str().to_os_string(),
        "-map".into(),
        "0".into(),
        // Los datos adjuntos (capítulos de Apple TV, binarios) revientan el muxer.
        "-dn".into(),
        "-ignore_unknown".into(),
        "-c".into(),
        "copy".into(),
        "-c:a".into(),
        codec.into(),
        "-b:a".into(),
        bitrate.into(),
        "-af".into(),
        options.audio_filters().into(),
    ];
    // `-movflags` solo lo entiende el muxer de MP4; en MKV o WEBM no aplica.
    if matches!(extension, "mp4" | "m4a" | "mov") {
        args.push("-movflags".into());
        args.push("+faststart".into());
    }
    args.push(output.as_os_str().to_os_string());
    args
}

/// Códec y bitrate del audio cuando hay que re-codificarlo.
///
/// WEBM solo admite Opus/Vorbis; MP4 y MKV van con AAC, que es lo que espera
/// cualquier reproductor.
fn audio_target(container: Option<&str>) -> (&'static str, &'static str) {
    match container {
        Some("webm") => ("libopus", "160k"),
        _ => ("aac", "192k"),
    }
}

/// Argumentos completos de descarga (comunes + opciones del usuario).
pub fn build_download_args(
    settings: &Settings,
    url: &str,
    options: &DownloadOptions,
) -> Vec<String> {
    let mut args = common_args(settings, url);
    args.extend([
        "--no-playlist".into(),
        "--no-warnings".into(),
        // `--print` implies `--quiet`, which would hide the postprocessor
        // markers (`[Merger]`, `[Metadata]`…) used to show "Processing".
        "--no-quiet".into(),
        "--newline".into(),
        "--progress".into(),
        "--progress-template".into(),
        PROGRESS_TEMPLATE.into(),
        "--print".into(),
        PLAN_TEMPLATE.into(),
        "--print".into(),
        FILE_TEMPLATE.into(),
        "--output".into(),
        crate::settings::filename_template(settings).to_string(),
    ]);
    args.extend(filename_safety_args(cfg!(windows)));

    if options.split_chapters {
        args.push("--split-chapters".into());
    }

    // Fragmentos simultáneos: acelera HLS/DASH sin cambiar el archivo final.
    args.push("--concurrent-fragments".into());
    args.push(
        settings
            .concurrent_fragments
            .clamp(
                crate::settings::MIN_FRAGMENTS,
                crate::settings::MAX_FRAGMENTS,
            )
            .to_string(),
    );

    if let Some(rate) = limpio(settings.limit_rate.as_deref()) {
        args.push("--limit-rate".into());
        args.push(rate.to_string());
    }

    // Recorte de un fragmento.
    if let Some(section) = options.clip_section() {
        args.push("--download-sections".into());
        args.push(section);
    }

    // Subtítulos (descarga y, opcionalmente, incrustado).
    if options.subtitles {
        args.push("--write-subs".into());
        if options.subtitle_auto {
            args.push("--write-auto-subs".into());
        }
        args.push("--sub-langs".into());
        args.push(
            options
                .subtitle_langs
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .unwrap_or("es")
                .to_string(),
        );

        // Incrustar solo tiene sentido en vídeo; en audio se dejan los .srt.
        if options.embed_subtitles && options.mode == MediaMode::Video {
            args.push("--embed-subs".into());
        } else {
            args.push("--convert-subs".into());
            args.push("srt".into());
        }
    }

    if options.sponsorblock {
        let flag = match options.sponsorblock_mode {
            SponsorBlockMode::Mark => "--sponsorblock-mark",
            SponsorBlockMode::Remove => "--sponsorblock-remove",
        };
        args.push(flag.to_string());
        args.push(options.sponsorblock_categories());
    }

    let filters = options.audio_filters();

    match options.mode {
        MediaMode::Video => {
            let container = effective_container(options);
            args.push("-f".into());
            args.push(video_format(options.video_height, container));

            if container == Some("mp4") {
                // Compatibility first: MP4 only carries H.264 + AAC here.
                args.push("-S".into());
                args.push("vcodec:h264,acodec:aac".into());
            }

            if options.needs_audio_reencode() {
                // Los filtros se aplican al unir vídeo y audio, que es donde
                // yt-dlp ya escribe el archivo final. `-c:v copy` deja la
                // imagen bit a bit igual a la descargada y `-c:a` (después del
                // `-c copy` interno del Merger, así que gana) re-codifica solo
                // el audio con un bitrate decente. Antes se usaba
                // `--recode-video`, que re-codificaba el vídeo entero con los
                // valores por defecto de ffmpeg solo para tocar el audio.
                if let Some(container) = container {
                    args.push("--merge-output-format".into());
                    args.push(container.to_string());
                }
                let (codec, bitrate) = audio_target(container);
                args.push("--postprocessor-args".into());
                args.push(format!(
                    "Merger+ffmpeg:-c:v copy -c:a {codec} -b:a {bitrate} -af {filters}"
                ));
            } else if let Some(container) = container {
                args.push("--merge-output-format".into());
                args.push(container.to_string());
            }
        }
        MediaMode::Audio => {
            args.push("-x".into());

            // Con filtros de audio hay que convertir, no se puede copiar el stream.
            let requested = options.audio_format.as_deref().unwrap_or("best");
            let format = if requested == "best" && !filters.is_empty() {
                "m4a"
            } else {
                requested
            };

            if format != "best" {
                args.push("--audio-format".into());
                args.push(format.to_string());
                if let Some(quality) = options.audio_quality.as_deref() {
                    args.push("--audio-quality".into());
                    args.push(quality.to_string());
                }
            }

            if !filters.is_empty() {
                args.push("--postprocessor-args".into());
                args.push(format!("ExtractAudio+ffmpeg:-af {filters}"));
            }
        }
    }

    if options.embed_metadata {
        args.push("--embed-metadata".into());
    }
    if options.embed_thumbnail {
        args.push("--embed-thumbnail".into());
    }

    // `--` corta el análisis de opciones: la URL va tal cual, aunque empiece por
    // guiones (algo que yt-dlp tomaría por una bandera).
    args.push("--".into());
    args.push(url.to_string());
    args
}

#[path = "ytdlp_parse.rs"]
mod parse;
pub(crate) use parse::*;

/// Nombre del archivo de historial de descargas (uno por carpeta de destino).
pub const ARCHIVE_FILE: &str = ".downlink-archive";

/// Añade `--download-archive` antes del separador `--` y la URL, que son los
/// dos últimos argumentos. El archivo vive en la carpeta de destino, así que
/// cada destino lleva su propio historial.
fn add_archive_arg(args: &mut Vec<String>, dir: &Path) {
    let pos = args.len().saturating_sub(2);
    let archivo = dir.join(ARCHIVE_FILE).display().to_string();
    args.splice(pos..pos, ["--download-archive".to_string(), archivo]);
}

/// Lanza el proceso de yt-dlp con las tuberías listas para leer.
pub fn spawn_process(
    settings: &Settings,
    url: &str,
    options: &DownloadOptions,
    out_dir: &Path,
) -> Result<(Child, ChildStdout, ChildStderr), String> {
    let mut args = build_download_args(settings, url, options);
    if settings.download_archive {
        add_archive_arg(&mut args, out_dir);
    }

    let mut child = engine::ytdlp_command()
        .args(&args)
        .current_dir(out_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| engine::spawn_error(&e))?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "No se pudo leer la salida de yt-dlp.".to_string())?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "No se pudo leer el error de yt-dlp.".to_string())?;

    Ok((child, stdout, stderr))
}

/// Versión que reporta el yt-dlp resuelto (`--version`), si se puede ejecutar.
///
/// Se pregunta tal y como se lanzaría una descarga: en Android el fichero es un
/// *zipapp* y lo lee el intérprete de Python que viaja en el APK, así que este
/// dato también sirve para comprobar que el motor está en condiciones.
pub async fn ytdlp_version() -> Option<String> {
    let output = engine::ytdlp_command()
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .await
        .ok()
        .filter(|out| out.status.success())?;
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Información del motor para mostrarla en Ajustes.
pub async fn engine_info() -> EngineInfo {
    let ytdlp = engine::ytdlp();
    let ytdlp_version = match ytdlp.as_ref() {
        Some(_) => ytdlp_version().await,
        None => None,
    };

    let ffmpeg = engine::ffmpeg();
    let ffmpeg_version = match ffmpeg.as_ref() {
        Some((path, _)) => ffmpeg_version_of(path).await,
        None => None,
    };

    let js_runtime = resolve_js_runtime();
    EngineInfo {
        ytdlp_version,
        ytdlp_source: ytdlp.as_ref().map(|(_, source)| source.label().to_string()),
        ytdlp_path: ytdlp.as_ref().map(|(path, _)| path.display().to_string()),
        js_runtime: js_runtime.as_ref().map(|runtime| runtime.name.clone()),
        js_runtime_source: js_runtime
            .as_ref()
            .map(|runtime| runtime.source.label().to_string()),
        ffmpeg_path: ffmpeg.as_ref().map(|(path, _)| path.display().to_string()),
        ffmpeg_version,
        ffmpeg_source: ffmpeg
            .as_ref()
            .map(|(_, source)| source.label().to_string()),
    }
}

/// Versión del ffmpeg resuelto (`-version`), si está instalado y se puede ejecutar.
pub async fn ffmpeg_version() -> Option<String> {
    let (path, _) = engine::ffmpeg()?;
    ffmpeg_version_of(&path).await
}

async fn ffmpeg_version_of(path: &Path) -> Option<String> {
    let output = engine::command(path)
        .arg("-version")
        .stdin(Stdio::null())
        .output()
        .await
        .ok()?;
    let first_line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()?
        .to_string();
    // "ffmpeg version 8.1.3 Copyright..." → "8.1.3"
    first_line.split_whitespace().nth(2).map(|v| v.to_string())
}

fn last_error_line(stderr: &str) -> Option<String> {
    stderr
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .map(String::from)
}

#[cfg(test)]
#[path = "ytdlp_tests.rs"]
mod tests;
