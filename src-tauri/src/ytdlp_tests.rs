//! Tests de `ytdlp.rs`, en su propio archivo para que el de producción no
//! pase de ~1200 líneas. Siguen siendo el módulo `tests` de `ytdlp`, así que
//! ven los elementos privados con `use super::*`.

use super::*;

fn settings_with(mode: CookiesMode, browser: Option<&str>, file: Option<&str>) -> Settings {
    Settings {
        cookies_mode: mode,
        cookies_browser: browser.map(String::from),
        cookies_file: file.map(String::from),
        ..Settings::default()
    }
}

fn no_cookies() -> Settings {
    Settings::default()
}

#[test]
fn incluye_cookies_del_navegador() {
    let settings = settings_with(CookiesMode::Browser, Some("brave"), None);
    let args = common_args(&settings, "https://example.com/video");
    assert!(
        args.windows(2)
            .any(|w| w == ["--cookies-from-browser", "brave"])
    );
}

#[test]
fn incluye_archivo_de_cookies() {
    let settings = settings_with(CookiesMode::File, None, Some("/tmp/cookies.txt"));
    let args = common_args(&settings, "https://example.com/video");
    assert!(
        args.windows(2)
            .any(|w| w == ["--cookies", "/tmp/cookies.txt"])
    );
}

#[test]
fn sin_cookies_no_agrega_flags() {
    let settings = settings_with(CookiesMode::None, Some("brave"), None);
    let args = common_args(&settings, "https://example.com/video");
    assert!(!args.iter().any(|a| a == "--cookies-from-browser"));
    assert!(!args.iter().any(|a| a == "--cookies"));
}

#[test]
fn agrega_ejs_solo_para_youtube() {
    let settings = Settings::default();
    let youtube = common_args(&settings, "https://youtu.be/abc");
    let otro = common_args(&settings, "https://vimeo.com/123");
    assert!(youtube.iter().any(|a| a == "ejs:github"));
    assert!(!otro.iter().any(|a| a == "ejs:github"));
}

#[test]
fn detecta_dominios_de_youtube() {
    assert!(is_youtube("https://www.youtube.com/watch?v=x"));
    assert!(is_youtube("https://YOUTU.BE/x"));
    assert!(!is_youtube("https://vimeo.com/1"));
}

/// yt-dlp reconoce el runtime como `quickjs`, pero el binario se llama `qjs`.
/// Antes la lista usaba `qjs` como nombre y yt-dlp lo ignoraba.
#[test]
fn el_runtime_quickjs_usa_el_nombre_que_yt_dlp_reconoce() {
    assert!(JS_RUNTIMES.contains(&("quickjs", "qjs")));
    assert_eq!(MANAGED_JS_RUNTIME_BIN, "qjs");
}

#[test]
fn detecta_radios_de_youtube() {
    assert!(is_youtube_radio(
        "https://www.youtube.com/watch?v=4iSvoQNfrrk&list=RD4iSvoQNfrrk&start_radio=1"
    ));
    assert!(is_youtube_radio(
        "https://www.youtube.com/playlist?list=RDCLAK5uy_abc"
    ));
    assert!(!is_youtube_radio(
        "https://www.youtube.com/playlist?list=PLabc"
    ));
    assert!(!is_youtube_radio("https://vimeo.com/album/1/start_radio=1"));
}

#[test]
fn limita_las_radios_al_sondear() {
    let radio = probe_args(
        &no_cookies(),
        "https://www.youtube.com/watch?v=x&list=RDx&start_radio=1",
    );
    assert!(
        radio.windows(2).any(|w| w == ["--playlist-end", "50"]),
        "la radio debería limitar el número de elementos"
    );

    let playlist = probe_args(&no_cookies(), "https://www.youtube.com/playlist?list=PLabc");
    assert!(!playlist.iter().any(|a| a == "--playlist-end"));
    assert_eq!(
        playlist.last().unwrap(),
        "https://www.youtube.com/playlist?list=PLabc"
    );
}

#[test]
fn elimina_entradas_repetidas_de_la_playlist() {
    let json = serde_json::json!({
        "_type": "playlist",
        "entries": [
            { "id": "aaa", "title": "Primera" },
            { "id": "bbb", "title": "Segunda" },
            { "id": "aaa", "title": "Primera (repetida)" },
            { "id": "ccc", "title": "Tercera" }
        ]
    });
    let entries = playlist_entries(&json, "https://www.youtube.com/playlist?list=RD1");
    assert_eq!(
        entries.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(),
        vec!["aaa", "bbb", "ccc"]
    );
    assert_eq!(entries[0].title, "Primera");
}

#[test]
fn errores_anti_bot_sugieren_ajustes() {
    let msg = friendly_error(
        "WARNING: algo\nERROR: [youtube] x: Sign in to confirm you're not a bot. Use --cookies-from-browser",
    );
    assert!(msg.contains("Ajustes"));
    assert!(msg.contains("Sign in to confirm"));
}

/// En Windows el navegador bloquea su base de cookies y yt-dlp no puede
/// copiarla (yt-dlp#7271). El mensaje debe decir qué hacer.
#[test]
fn error_de_cookies_bloqueadas_explica_que_cierre_el_navegador() {
    let stderr = "Extracting cookies from brave\n\
                      [debug] Extracting cookies from: \"C:\\Users\\x\\AppData\\Local\\BraveSoftware\\Brave-Browser\\User Data\\Default\\Network\\Cookies\"\n\
                      ERROR: Could not copy Chrome cookie database. See https://github.com/yt-dlp/yt-dlp/issues/7271";
    let msg = friendly_error(stderr);
    assert!(msg.contains("Cierra el navegador por completo"), "{msg}");
    assert!(msg.contains("cookies.txt"), "{msg}");
    assert!(msg.contains("Detalle:"), "{msg}");
    assert!(
        msg.contains("Could not copy Chrome cookie database"),
        "{msg}"
    );
}

/// La detección mira todo el stderr, no solo la última línea: con pip o
/// verbose, yt-dlp puede terminar en un traceback.
#[test]
fn error_de_cookies_bloqueadas_se_detecta_tambien_con_traceback() {
    let stderr = "ERROR: Could not copy Chrome cookie database. See https://github.com/yt-dlp/yt-dlp/issues/7271\n\
                      Traceback (most recent call last):\n\
                      File \"yt_dlp\\cookies.py\", line 365, in _extract_chrome_cookies\n\
                      raise DownloadError(message)  # force exit";
    let msg = friendly_error(stderr);
    assert!(msg.contains("Cierra el navegador por completo"), "{msg}");
}

/// Cookies cifradas por el navegador: otro problema distinto (no es bloqueo).
#[test]
fn error_de_cookies_sin_descifrar_sugiere_cookies_txt() {
    let msg = friendly_error("ERROR: [youtube] x: failed to decrypt chrome cookies");
    assert!(msg.contains("cookies.txt"), "{msg}");
    assert!(msg.contains("descifrar"), "{msg}");
}

#[test]
fn lee_numeros_con_valores_na() {
    assert_eq!(opt_f64("NA"), None);
    assert_eq!(opt_f64(""), None);
    assert_eq!(opt_f64("12.5"), Some(12.5));
    assert_eq!(opt_f64("100"), Some(100.0));
}

#[test]
fn video_1080p_mp4_con_metadatos() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        video_height: Some(1080),
        container: Some("mp4".into()),
        embed_metadata: true,
        embed_thumbnail: true,
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);

    assert!(
        args.windows(2)
            .any(|w| w == ["-f", "bv*[height<=1080]+ba/b[height<=1080]/b"])
    );
    assert!(
        args.windows(2)
            .any(|w| w == ["-S", "vcodec:h264,acodec:aac"])
    );
    assert!(
        args.windows(2)
            .any(|w| w == ["--merge-output-format", "mp4"])
    );
    assert!(args.iter().any(|a| a == "--embed-metadata"));
    assert!(args.iter().any(|a| a == "--embed-thumbnail"));
    assert!(!args.iter().any(|a| a == "--recode-video"));
}

#[test]
fn mp4_por_encima_de_1080p_pasa_a_mkv() {
    // 1440p+ (o "mejor") en MP4 se quedaría en 1080p por culpa de H.264.
    for height in [Some(1440), Some(2160), None] {
        let options = DownloadOptions {
            mode: MediaMode::Video,
            video_height: height,
            container: Some("mp4".into()),
            ..Default::default()
        };
        let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
        assert!(
            args.windows(2)
                .any(|w| w == ["--merge-output-format", "mkv"]),
            "altura {height:?}: {args:?}"
        );
        assert!(!args.iter().any(|a| a == "-S"), "altura {height:?}");
    }
}

#[test]
fn mkv_y_webm_ignoran_el_limite_de_mp4() {
    let en_4k = |container: &str| DownloadOptions {
        mode: MediaMode::Video,
        video_height: Some(2160),
        container: Some(container.into()),
        ..Default::default()
    };

    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &en_4k("mkv"));
    assert!(
        args.windows(2)
            .any(|w| w == ["--merge-output-format", "mkv"])
    );
    assert!(
        args.windows(2)
            .any(|w| w == ["-f", "bv*[height<=2160]+ba/b[height<=2160]/b"])
    );

    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &en_4k("webm"));
    assert!(
        args.windows(2)
            .any(|w| w == ["--merge-output-format", "webm"])
    );
}

#[test]
fn el_limite_de_mp4_no_toca_el_audio() {
    let options = DownloadOptions {
        mode: MediaMode::Audio,
        video_height: Some(2160),
        container: Some("mp4".into()),
        audio_format: Some("mp3".into()),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(args.iter().any(|a| a == "-x"));
    assert!(!args.iter().any(|a| a == "--merge-output-format"));
}

#[test]
fn video_webm_prefiere_webm() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        container: Some("webm".into()),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(
        args.iter()
            .any(|a| a == "bv*[ext=webm]+ba[ext=webm]/bv*+ba/b")
    );
    assert!(!args.iter().any(|a| a == "-S"));
}

#[test]
fn mp3_con_volumen_y_normalizacion() {
    let options = DownloadOptions {
        mode: MediaMode::Audio,
        audio_format: Some("mp3".into()),
        audio_quality: Some("320K".into()),
        volume_db: Some(6.0),
        normalize_audio: true,
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);

    assert!(args.contains(&"-x".to_string()));
    assert!(args.windows(2).any(|w| w == ["--audio-format", "mp3"]));
    assert!(args.windows(2).any(|w| w == ["--audio-quality", "320K"]));
    let ppa = args
        .windows(2)
        .find(|w| w[0] == "--postprocessor-args")
        .expect("falta --postprocessor-args");
    assert!(
        ppa[1]
            .starts_with("ExtractAudio+ffmpeg:-af volume=6dB,alimiter=limit=0.95:level=0,loudnorm")
    );
}

#[test]
fn audio_original_con_volumen_fuerza_conversion() {
    let options = DownloadOptions {
        mode: MediaMode::Audio,
        audio_format: Some("best".into()),
        volume_db: Some(-4.0),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(args.windows(2).any(|w| w == ["--audio-format", "m4a"]));
}

#[test]
fn audio_original_sin_filtros_no_convierte() {
    let options = DownloadOptions {
        mode: MediaMode::Audio,
        audio_format: Some("best".into()),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(!args.iter().any(|a| a == "--audio-format"));
    assert!(args.contains(&"-x".to_string()));
}

#[test]
fn volumen_cero_no_genera_filtro() {
    let options = DownloadOptions {
        mode: MediaMode::Audio,
        audio_format: Some("flac".into()),
        volume_db: Some(0.0),
        ..Default::default()
    };
    assert!(options.audio_filters().is_empty());
    assert!(!options.needs_audio_reencode());
}

#[test]
fn video_con_volumen_copia_el_video() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        video_height: Some(720),
        container: Some("mp4".into()),
        volume_db: Some(3.0),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);

    // El vídeo se copia y solo se re-codifica el audio, con limitador para
    // que la ganancia no recorte. `--recode-video` re-codificaba la imagen
    // entera con los valores por defecto de ffmpeg.
    let ppa = args
        .windows(2)
        .find(|w| w[0] == "--postprocessor-args")
        .expect("falta --postprocessor-args");
    assert!(ppa[1].starts_with(
        "Merger+ffmpeg:-c:v copy -c:a aac -b:a 192k -af volume=3dB,alimiter=limit=0.95:level=0"
    ));
    assert!(
        args.windows(2)
            .any(|w| w == ["--merge-output-format", "mp4"])
    );
    assert!(!args.iter().any(|a| a == "--recode-video"));
}

#[test]
fn video_sin_filtros_no_toca_el_audio() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        video_height: Some(1080),
        container: Some("mp4".into()),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);

    assert!(!args.iter().any(|a| a == "--postprocessor-args"));
    assert!(
        args.windows(2)
            .any(|w| w == ["--merge-output-format", "mp4"])
    );
}

#[test]
fn webm_re_codifica_el_audio_en_opus() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        container: Some("webm".into()),
        normalize_audio: true,
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);

    let ppa = args
        .windows(2)
        .find(|w| w[0] == "--postprocessor-args")
        .expect("falta --postprocessor-args");
    assert!(ppa[1].starts_with("Merger+ffmpeg:-c:v copy -c:a libopus -b:a 160k -af loudnorm"));
}

#[test]
fn mp4_sin_contenedor_elegido_no_fuerza_mp4() {
    // Sin contenedor, yt-dlp elige el suyo (MKV para lo mejor de cada
    // sitio); forzar MP4 obligaría a convertir códecs.
    let options = DownloadOptions {
        mode: MediaMode::Video,
        volume_db: Some(2.0),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);

    assert!(!args.iter().any(|a| a == "--merge-output-format"));
    assert!(!args.iter().any(|a| a == "--recode-video"));
    let ppa = args
        .windows(2)
        .find(|w| w[0] == "--postprocessor-args")
        .expect("falta --postprocessor-args");
    assert!(ppa[1].starts_with("Merger+ffmpeg:-c:v copy -c:a aac"));
}

#[test]
fn el_paso_de_audio_solo_aplica_a_video_sin_merge() {
    let video_con_volumen = DownloadOptions {
        mode: MediaMode::Video,
        volume_db: Some(4.0),
        ..Default::default()
    };
    assert!(needs_filter_pass(&video_con_volumen, false));
    // Con merge, el filtro ya se aplicó en el Merger.
    assert!(!needs_filter_pass(&video_con_volumen, true));

    // En modo audio el filtro lo aplica ExtractAudio: repetirlo aquí
    // duplicaría la ganancia y re-codificaría dos veces.
    let audio_con_volumen = DownloadOptions {
        mode: MediaMode::Audio,
        audio_format: Some("mp3".into()),
        volume_db: Some(4.0),
        ..Default::default()
    };
    assert!(!needs_filter_pass(&audio_con_volumen, false));

    let video_sin_filtros = DownloadOptions {
        mode: MediaMode::Video,
        ..Default::default()
    };
    assert!(!needs_filter_pass(&video_sin_filtros, false));
}

/// El paso de ffmpeg para los sitios de archivo único: vídeo copiado y
/// audio filtrado, en MP4 con `faststart` y en WEBM con Opus.
#[test]
fn paso_de_audio_copia_el_video_y_filtra_el_sonido() {
    let options = DownloadOptions {
        volume_db: Some(4.0),
        ..Default::default()
    };
    let args = audio_filter_pass_args(
        Path::new("/tmp/video.mp4"),
        Path::new("/tmp/video.audio.mp4"),
        &options,
    );
    let leidos: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();

    assert!(leidos.windows(2).any(|w| w == ["-c", "copy"]));
    assert!(leidos.windows(2).any(|w| w == ["-c:a", "aac"]));
    assert!(leidos.windows(2).any(|w| w == ["-b:a", "192k"]));
    assert!(leidos.windows(2).any(|w| w == ["-movflags", "+faststart"]));
    let filtro = leidos
        .windows(2)
        .find(|w| w[0] == "-af")
        .expect("falta -af");
    assert_eq!(filtro[1], "volume=4dB,alimiter=limit=0.95:level=0");
    assert_eq!(leidos.last().unwrap(), "/tmp/video.audio.mp4");
}

#[test]
fn paso_de_audio_en_webm_usa_opus_y_sin_movflags() {
    let options = DownloadOptions {
        normalize_audio: true,
        ..Default::default()
    };
    let args = audio_filter_pass_args(
        Path::new("/tmp/video.webm"),
        Path::new("/tmp/video.audio.webm"),
        &options,
    );
    let leidos: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();

    assert!(leidos.windows(2).any(|w| w == ["-c:a", "libopus"]));
    assert!(leidos.windows(2).any(|w| w == ["-b:a", "160k"]));
    assert!(!leidos.iter().any(|a| a == "-movflags"));
}

#[test]
fn la_url_va_al_final() {
    let options = DownloadOptions::default();
    let args = build_download_args(&no_cookies(), "https://vimeo.com/999", &options);
    assert_eq!(args.last().unwrap(), "https://vimeo.com/999");
}

/// Ninguna URL puede interpretarse como opción de yt-dlp: va después de `--`,
/// que corta el análisis de argumentos.
#[test]
fn la_url_va_despues_del_separador() {
    let options = DownloadOptions::default();
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    let separador = args.iter().position(|a| a == "--").expect("falta --");
    assert_eq!(
        separador + 1,
        args.len() - 1,
        "la URL debe ir justo tras --"
    );

    let probe = probe_args(&no_cookies(), "https://vimeo.com/1");
    let separador = probe.iter().position(|a| a == "--").expect("falta --");
    assert_eq!(
        separador + 1,
        probe.len() - 1,
        "la URL debe ir justo tras --"
    );
}

/// Un enlace que empieza por guiones se trata como URL, nunca como opción.
#[test]
fn una_url_con_guiones_no_se_convierte_en_opcion() {
    let options = DownloadOptions::default();
    let args = build_download_args(&no_cookies(), "--config-location /tmp/x", &options);
    assert_eq!(args[args.len() - 1], "--config-location /tmp/x");
    assert_eq!(args[args.len() - 2], "--");
}

#[test]
fn los_fragmentos_simultaneos_van_a_yt_dlp() {
    let mut settings = no_cookies();
    settings.concurrent_fragments = 8;
    let args = build_download_args(
        &settings,
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    assert!(
        args.windows(2)
            .any(|w| w == ["--concurrent-fragments", "8"]),
        "faltan los fragmentos configurados"
    );
}

#[test]
fn los_fragmentos_se_acotan_al_rango_valido() {
    let mut settings = no_cookies();
    settings.concurrent_fragments = 0;
    let args = build_download_args(
        &settings,
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    assert!(
        args.windows(2)
            .any(|w| w == ["--concurrent-fragments", "1"])
    );

    settings.concurrent_fragments = 99;
    let args = build_download_args(
        &settings,
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    assert!(
        args.windows(2)
            .any(|w| w == ["--concurrent-fragments", "16"])
    );
}

#[test]
fn limite_y_proxy_solo_cuando_estan_definidos() {
    let mut settings = no_cookies();
    let sin = build_download_args(
        &settings,
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    assert!(!sin.iter().any(|a| a == "--limit-rate" || a == "--proxy"));

    settings.limit_rate = Some("4.2M".into());
    settings.proxy = Some("socks5://127.0.0.1:1080".into());
    let con = build_download_args(
        &settings,
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    assert!(con.windows(2).any(|w| w == ["--limit-rate", "4.2M"]));
    assert!(
        con.windows(2)
            .any(|w| w == ["--proxy", "socks5://127.0.0.1:1080"])
    );

    // El proxy también se usa al sondear el enlace.
    assert!(
        probe_args(&settings, "https://vimeo.com/1")
            .windows(2)
            .any(|w| w == ["--proxy", "socks5://127.0.0.1:1080"])
    );
}

#[test]
fn partir_por_capitulos_solo_agrega_la_bandera() {
    let options = DownloadOptions {
        split_chapters: true,
        ..DownloadOptions::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(args.iter().any(|a| a == "--split-chapters"));
    // La plantilla de salida no cambia: con `%(section_*)` en la descarga
    // principal se generaba un «NA - NA» que yt-dlp no usaba para los cortes.
    assert!(
        args.windows(2)
            .any(|w| w == ["--output", crate::settings::DEFAULT_FILENAME_TEMPLATE])
    );
    assert!(!args.iter().any(|a| a.contains("section_number")));
}

#[test]
fn sin_capitulos_no_hay_bandera_ni_plantilla_especial() {
    let args = build_download_args(
        &no_cookies(),
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    assert!(!args.iter().any(|a| a == "--split-chapters"));
    assert!(!args.iter().any(|a| a.contains("section_number")));
}

#[test]
fn la_plantilla_de_nombre_llega_a_yt_dlp() {
    let settings = no_cookies();
    let args = build_download_args(
        &settings,
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    assert!(
        args.windows(2)
            .any(|w| w == ["--output", crate::settings::DEFAULT_FILENAME_TEMPLATE])
    );

    let propia = no_cookies();
    let propia = crate::settings::Settings {
        filename_template: Some("%(upload_date)s - %(title)s.%(ext)s".into()),
        ..propia
    };
    let args = build_download_args(&propia, "https://vimeo.com/1", &DownloadOptions::default());
    assert!(
        args.windows(2)
            .any(|w| w == ["--output", "%(upload_date)s - %(title)s.%(ext)s"])
    );
}

#[test]
fn un_enlace_sin_resolucion_conocida_tiene_reserva() {
    // Un MP4 directo con height "unknown" queda fuera de `[height<=1080]`;
    // el `/b` final evita que la descarga falle.
    let seleccion = video_format(Some(1080), Some("mp4"));
    assert!(seleccion.ends_with("/b"), "falta la reserva: {seleccion}");
    let webm = video_format(Some(1080), Some("webm"));
    assert!(webm.ends_with("/b"), "falta la reserva: {webm}");
}

#[test]
fn el_archivo_de_historial_va_antes_de_la_url() {
    let mut args = build_download_args(
        &no_cookies(),
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    let carpeta = Path::new("/tmp/descargas");
    add_archive_arg(&mut args, carpeta);

    // La ruta se compara tal como la genera la plataforma (Windows usa «\\»).
    let esperado = carpeta.join(ARCHIVE_FILE).display().to_string();
    assert!(
        args.windows(2)
            .any(|w| w[0] == "--download-archive" && w[1] == esperado)
    );
    // La URL y su separador siguen al final.
    assert_eq!(args[args.len() - 2], "--");
    assert_eq!(args.last().unwrap(), "https://vimeo.com/1");
}

#[test]
fn recorta_con_secciones() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        clip_start: Some(65.0),
        clip_end: Some(125.0),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(
        args.windows(2)
            .any(|w| w == ["--download-sections", "*00:01:05-00:02:05"])
    );
    // No forzamos keyframes: re-codificaría con los códecs por defecto de ffmpeg
    // y rompería la preferencia H.264/AAC del MP4.
    assert!(!args.iter().any(|a| a == "--force-keyframes-at-cuts"));
}

#[test]
fn recorte_sin_fin_llega_hasta_el_final() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        clip_start: Some(30.0),
        clip_end: None,
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(
        args.iter().any(|a| a == "*00:00:30-inf"),
        "esperaba el recorte abierto, args: {args:?}"
    );
}

#[test]
fn recorte_en_audio_tambien_usa_secciones() {
    let options = DownloadOptions {
        mode: MediaMode::Audio,
        audio_format: Some("mp3".into()),
        clip_start: Some(10.0),
        clip_end: Some(20.0),
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(
        args.windows(2)
            .any(|w| w == ["--download-sections", "*00:00:10-00:00:20"])
    );
}

#[test]
fn sponsorblock_anade_remove_con_categorias() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        sponsorblock: true,
        sponsorblock_mode: SponsorBlockMode::Remove,
        sponsorblock_categories: vec!["sponsor".to_string(), "intro".to_string()],
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(args.iter().any(|a| a == "--sponsorblock-remove"));
    assert!(args.iter().any(|a| a == "sponsor,intro"));
}

#[test]
fn sponsorblock_usa_defecto_si_vacio() {
    let options = DownloadOptions {
        mode: MediaMode::Audio,
        sponsorblock: true,
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(args.iter().any(|a| a == "sponsor"));
}

#[test]
fn sponsorblock_mark_anade_flag() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        sponsorblock: true,
        sponsorblock_mode: SponsorBlockMode::Mark,
        sponsorblock_categories: vec!["interaction".to_string()],
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(args.iter().any(|a| a == "--sponsorblock-mark"));
}

#[test]
fn sponsorblock_sin_activo_no_anade_flags() {
    let options = DownloadOptions::default();
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(!args.iter().any(|a| a.contains("sponsorblock")));
}

#[test]
fn sin_recorte_no_pasa_download_sections() {
    let options = DownloadOptions::default();
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(!args.iter().any(|a| a == "--download-sections"));
}

#[test]
fn subtitulos_incrustados_en_video() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        subtitles: true,
        subtitle_langs: Some("es,en".into()),
        subtitle_auto: true,
        embed_subtitles: true,
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(args.iter().any(|a| a == "--write-subs"));
    assert!(args.iter().any(|a| a == "--write-auto-subs"));
    assert!(args.windows(2).any(|w| w == ["--sub-langs", "es,en"]));
    assert!(args.iter().any(|a| a == "--embed-subs"));
    assert!(!args.iter().any(|a| a == "--convert-subs"));
}

#[test]
fn subtitulos_como_archivos_srt() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        subtitles: true,
        subtitle_langs: None,
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    // Idioma por defecto cuando no se indica.
    assert!(args.windows(2).any(|w| w == ["--sub-langs", "es"]));
    assert!(!args.iter().any(|a| a == "--embed-subs"));
    assert!(args.windows(2).any(|w| w == ["--convert-subs", "srt"]));
}

#[test]
fn subtitulos_en_audio_no_se_incrustan() {
    let options = DownloadOptions {
        mode: MediaMode::Audio,
        subtitles: true,
        embed_subtitles: true,
        ..Default::default()
    };
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(!args.iter().any(|a| a == "--embed-subs"));
    assert!(args.windows(2).any(|w| w == ["--convert-subs", "srt"]));
}

#[test]
fn sin_subtitulos_no_agrega_flags() {
    let options = DownloadOptions::default();
    let args = build_download_args(&no_cookies(), "https://vimeo.com/1", &options);
    assert!(!args.iter().any(|a| a == "--write-subs"));
    assert!(!args.iter().any(|a| a == "--sub-langs"));
    assert!(!args.iter().any(|a| a == "--embed-subs"));
}

#[test]
fn formatea_timecodes() {
    assert_eq!(timecode(0.0), "00:00:00");
    assert_eq!(timecode(65.0), "00:01:05");
    assert_eq!(timecode(3725.0), "01:02:05");
    // Redondea al segundo más cercano.
    assert_eq!(timecode(4.6), "00:00:05");
}

#[test]
fn resoluciones_disponibles_ordenadas_y_sin_repetir() {
    let json = serde_json::json!({
        "formats": [
            {"height": 720}, {"height": 1440}, {"height": 720},
            {"height": null}, {"height": 0}, {"height": 1080}
        ]
    });
    assert_eq!(available_heights(&json), vec![1440, 1080, 720]);
}

#[test]
fn detecta_playlist_y_sus_entradas() {
    let json = serde_json::json!({
        "_type": "playlist",
        "title": "Mi playlist",
        "webpage_url": "https://www.youtube.com/playlist?list=PL1",
        "entries": [
            { "id": "aaa", "title": "Primera", "duration": 60.0 },
            { "id": "bbb", "title": "Segunda", "duration": null },
            null
        ]
    });
    let entries = playlist_entries(&json, "https://www.youtube.com/playlist?list=PL1");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].title, "Primera");
    assert_eq!(entries[0].url, "https://www.youtube.com/watch?v=aaa");
    assert_eq!(entries[0].duration, Some(60.0));
    assert!(entries[1].duration.is_none());
}

#[test]
fn video_suelto_no_tiene_entradas() {
    let json = serde_json::json!({
        "title": "Un video",
        "webpage_url": "https://vimeo.com/123",
        "formats": [{ "height": 720 }]
    });
    assert!(playlist_entries(&json, "https://vimeo.com/123").is_empty());
}

#[test]
fn usa_la_url_completa_de_la_entrada_si_existe() {
    let json = serde_json::json!({
        "_type": "playlist",
        "entries": [{ "id": "x", "title": "Con URL", "url": "https://vimeo.com/999" }]
    });
    let entries = playlist_entries(&json, "https://vimeo.com/album/1");
    assert_eq!(entries[0].url, "https://vimeo.com/999");
}

#[test]
fn toma_la_ultima_miniatura_disponible() {
    let json = serde_json::json!({
        "thumbnails": [
            { "url": "https://x/small.jpg" },
            { "url": "https://x/big.jpg" }
        ]
    });
    assert_eq!(thumbnail_url(&json).as_deref(), Some("https://x/big.jpg"));
}

#[test]
fn sponsorblock_categorias_desconocidas_se_ignoran() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        sponsorblock: true,
        sponsorblock_categories: vec!["sponsor".to_string(), "hack".to_string()],
        ..Default::default()
    };
    assert_eq!(options.sponsorblock_categories(), "sponsor");
}

#[test]
fn sponsorblock_categorias_repetidas_se_quitan() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        sponsorblock: true,
        sponsorblock_categories: vec!["intro".to_string(), "intro".to_string()],
        ..Default::default()
    };
    assert_eq!(options.sponsorblock_categories(), "intro");
}

#[test]
fn sponsorblock_acepta_categorias_con_espacios() {
    let options = DownloadOptions {
        mode: MediaMode::Video,
        sponsorblock: true,
        sponsorblock_categories: vec![" Selfpromo ".to_string()],
        ..Default::default()
    };
    assert_eq!(options.sponsorblock_categories(), "selfpromo");
}

#[test]
fn interpreta_lineas_de_progreso() {
    // downloaded | total | total_estimate | speed | eta | vcodec
    let event = parse_line("__DL__1000|4000|NA|524288.0|12|vp9");
    assert_eq!(
        event,
        Some(LineEvent::Progress(ProgressTick {
            downloaded_bytes: Some(1000),
            total_bytes: Some(4000),
            speed_bps: Some(524288.0),
            eta_secs: Some(12),
            percent: Some(25.0),
            stream: StreamKind::Video,
        }))
    );
}

#[test]
fn calcula_porcentaje_y_eta_si_faltan() {
    // Sin total real pero con estimación, y sin eta (se calcula con la velocidad).
    let event = parse_line("__DL__1000|NA|4000|1000.0|NA|none");
    assert_eq!(
        event,
        Some(LineEvent::Progress(ProgressTick {
            downloaded_bytes: Some(1000),
            total_bytes: Some(4000),
            speed_bps: Some(1000.0),
            eta_secs: Some(3),
            percent: Some(25.0),
            stream: StreamKind::Audio,
        }))
    );
}

#[test]
fn interpreta_lineas_con_valores_vacios() {
    let event = parse_line("__DL__NA|NA|NA|NA|NA");
    assert_eq!(
        event,
        Some(LineEvent::Progress(ProgressTick {
            downloaded_bytes: None,
            total_bytes: None,
            speed_bps: None,
            eta_secs: None,
            percent: None,
            stream: StreamKind::Unknown,
        }))
    );
}

#[test]
fn interpreta_la_ruta_del_archivo() {
    assert_eq!(
        parse_line("__FILE__/home/user/video.mp4"),
        Some(LineEvent::File("/home/user/video.mp4".to_string()))
    );
}

fn tick(done: u64, total: Option<u64>, stream: StreamKind) -> ProgressTick {
    ProgressTick {
        downloaded_bytes: Some(done),
        total_bytes: total,
        speed_bps: None,
        eta_secs: None,
        percent: None,
        stream,
    }
}

#[test]
fn interpreta_el_total_anunciado() {
    assert_eq!(parse_line("__PLAN__475961"), Some(LineEvent::Plan(475961)));
    assert_eq!(parse_line("__PLAN__NA"), None);
    assert_eq!(parse_line("__PLAN__0"), None);
}

#[test]
fn el_medidor_suma_los_dos_streams() {
    let mut meter = ProgressMeter::default();

    // Video: 0 → 4000 de 4000.
    assert_eq!(
        meter
            .feed(tick(2000, Some(4000), StreamKind::Video))
            .percent,
        Some(50.0)
    );
    let end = meter.feed(tick(4000, Some(4000), StreamKind::Video));
    assert_eq!(end.percent, Some(100.0));

    // Audio: el contador vuelve a cero, pero lo anterior ya está guardado.
    let start = meter.feed(tick(0, Some(1000), StreamKind::Audio));
    assert_eq!(start.percent, Some(80.0), "no debe volver al 0 %");
    assert_eq!(start.downloaded_bytes, Some(4000));

    let end = meter.feed(tick(1000, Some(1000), StreamKind::Audio));
    assert_eq!(end.percent, Some(100.0));
    assert_eq!(end.total_bytes, Some(5000));
    assert_eq!(end.downloaded_bytes, Some(5000));
}

#[test]
fn el_medidor_usa_el_total_anunciado() {
    let mut meter = ProgressMeter::default();
    meter.plan(5000);

    let mut percents = vec![];
    for (done, total) in [(1000, 4000), (4000, 4000)] {
        percents.push(
            meter
                .feed(tick(done, Some(total), StreamKind::Video))
                .percent,
        );
    }
    // El audio empieza y la barra sigue donde iba, sin bajar.
    percents.push(meter.feed(tick(0, Some(1000), StreamKind::Audio)).percent);
    percents.push(
        meter
            .feed(tick(1000, Some(1000), StreamKind::Audio))
            .percent,
    );

    assert_eq!(
        percents,
        vec![Some(20.0), Some(80.0), Some(80.0), Some(100.0)]
    );
}

#[test]
fn el_medidor_etiqueta_el_stream_que_baja() {
    let mut meter = ProgressMeter::default();
    assert_eq!(meter.stream_label(), None);
    meter.feed(tick(100, Some(4000), StreamKind::Video));
    assert_eq!(meter.stream_label(), Some("video"));
    meter.feed(tick(0, Some(1000), StreamKind::Audio));
    assert_eq!(meter.stream_label(), Some("audio"));

    // Sin códec reportado, el segundo stream se supone audio.
    let mut meter = ProgressMeter::default();
    meter.feed(tick(4000, Some(4000), StreamKind::Unknown));
    assert_eq!(meter.stream_label(), None);
    meter.feed(tick(0, Some(1000), StreamKind::Unknown));
    assert_eq!(meter.stream_label(), Some("audio"));
}

/// Salida real de yt-dlp (recortada) de una descarga 240p con mezcla a MKV:
/// plan, video de 223779 B, audio de 252182 B, fases y ruta final.
const SALIDA_REAL: [&str; 8] = [
    "__PLAN__475961",
    "__DL__1024|223779|NA|NA|NA|av01.0.00M.08",
    "__DL__223779|223779|NA|18856041.0|0|av01.0.00M.08",
    "__DL__1024|252182|NA|NA|NA|none",
    "__DL__252182|252182|NA|60204221.0|NA|none",
    "[Merger] Merging formats into \"v.mkv\"",
    "[Metadata] Adding metadata to \"v.mkv\"",
    "__FILE__/tmp/v.mkv",
];

#[test]
fn la_salida_real_de_yt_dlp_acaba_en_100() {
    let mut meter = ProgressMeter::default();
    let mut last_percent = 0.0;
    let mut phases = Vec::new();
    let mut file = None;

    for line in SALIDA_REAL {
        match parse_line(line) {
            Some(LineEvent::Plan(total)) => meter.plan(total),
            Some(LineEvent::Progress(raw)) => {
                let tick = meter.feed(raw);
                let percent = tick.percent.expect("el plan da el total");
                assert!(
                    percent >= last_percent,
                    "la barra retrocedió en «{line}»: {percent} < {last_percent}"
                );
                last_percent = percent;
                assert!(tick.total_bytes == Some(475961), "total del trabajo");
            }
            Some(LineEvent::Phase(name)) => phases.push(name),
            Some(LineEvent::File(path)) => file = Some(path),
            None => panic!("línea sin interpretar: {line}"),
        }
    }

    assert_eq!(last_percent, 100.0);
    assert_eq!(phases, vec!["Merger".to_string(), "Metadata".to_string()]);
    assert_eq!(file.as_deref(), Some("/tmp/v.mkv"));
    assert_eq!(meter.stream_label(), Some("audio"));
}

#[test]
fn detecta_fases_de_postprocesado() {
    assert_eq!(
        parse_line("[ExtractAudio] Destination: cancion.mp3"),
        Some(LineEvent::Phase("ExtractAudio".to_string()))
    );
    assert_eq!(
        parse_line("[Merger] Merging formats into \"video.mp4\""),
        Some(LineEvent::Phase("Merger".to_string()))
    );
    // Las líneas normales de descarga no son fases.
    assert_eq!(parse_line("[download] Destination: video.webm"), None);
    assert_eq!(parse_line("[youtube] Extracting URL"), None);
}

/// En Windows los nombres se sanean y se acotan: un título larguísimo no puede
/// pasar el límite de ruta (260) y la descarga tiene que completarse igual.
#[test]
fn en_windows_usa_nombres_seguros_y_acotados() {
    assert_eq!(filename_safety_args(false), Vec::<String>::new());
    assert_eq!(
        filename_safety_args(true),
        vec![
            "--windows-filenames".to_string(),
            "--trim-filenames".to_string(),
            "120".to_string()
        ]
    );
    let args = build_download_args(
        &no_cookies(),
        "https://vimeo.com/1",
        &DownloadOptions::default(),
    );
    if cfg!(windows) {
        assert!(args.iter().any(|a| a == "--windows-filenames"));
        assert!(args.windows(2).any(|w| w == ["--trim-filenames", "120"]));
    } else {
        assert!(!args.iter().any(|a| a == "--windows-filenames"));
    }
}
