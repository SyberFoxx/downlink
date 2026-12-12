//! Informe de diagnóstico: versiones, sistema, ajustes y las últimas líneas de
//! `stderr` de yt-dlp. Sirve para que el usuario pueda mandar algo concreto
//! cuando una descarga falla, sin tener que describir el problema a mano.

use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex};

/// Cuántas líneas de `stderr` se conservan.
pub const MAX_LINEAS: usize = 200;

/// Buffer en memoria de las últimas líneas de `stderr` de yt-dlp. Se llena
/// desde el drenaje de cada trabajo; sobrevive a los cambios de vista, no al
/// cierre de la app (el log rotado sí sobrevive).
static ULTIMAS: LazyLock<Mutex<VecDeque<String>>> = LazyLock::new(|| Mutex::new(VecDeque::new()));

/// Añade una línea al final del buffer y recorta. Función pura para probarla
/// sin tocar el estado global (los tests corren en paralelo).
fn push_line(lineas: &mut VecDeque<String>, line: &str) {
    let linea = line.trim_end();
    if linea.trim().is_empty() {
        return;
    }
    lineas.push_back(linea.to_string());
    while lineas.len() > MAX_LINEAS {
        lineas.pop_front();
    }
}

/// Guarda una línea de `stderr` de yt-dlp (ignora las vacías).
pub fn record(line: &str) {
    let Ok(mut lineas) = ULTIMAS.lock() else {
        return;
    };
    push_line(&mut lineas, line);
}

/// Copia de las líneas guardadas, de la más vieja a la más reciente.
pub fn last_stderr() -> Vec<String> {
    ULTIMAS
        .lock()
        .map(|lineas| lineas.iter().cloned().collect())
        .unwrap_or_default()
}

/// Todo lo que va en el informe, ya recogido.
pub struct Report {
    pub version: String,
    pub os: String,
    pub arch: String,
    pub ytdlp_version: Option<String>,
    pub ytdlp_source: Option<String>,
    pub ffmpeg_version: Option<String>,
    pub ffmpeg_source: Option<String>,
    pub js_runtime: Option<String>,
    pub settings: Vec<(String, String)>,
    pub stderr: Vec<String>,
}

fn o_sin_dato(valor: Option<&str>) -> String {
    valor
        .filter(|v| !v.is_empty())
        .unwrap_or("no detectado")
        .to_string()
}

impl Report {
    /// Texto plano listo para copiar. Función pura: los tests fijan el formato.
    pub fn render(&self) -> String {
        let mut out = String::new();

        out.push_str("## Downlink\n");
        out.push_str(&format!("Versión: {}\n", self.version));
        out.push_str(&format!("Sistema: {} {}\n", self.os, self.arch));

        out.push_str("\n## Motores\n");
        out.push_str(&format!(
            "yt-dlp: {} ({})\n",
            o_sin_dato(self.ytdlp_version.as_deref()),
            o_sin_dato(self.ytdlp_source.as_deref())
        ));
        out.push_str(&format!(
            "ffmpeg: {} ({})\n",
            o_sin_dato(self.ffmpeg_version.as_deref()),
            o_sin_dato(self.ffmpeg_source.as_deref())
        ));
        out.push_str(&format!(
            "Runtime JS: {}\n",
            o_sin_dato(self.js_runtime.as_deref())
        ));

        out.push_str("\n## Ajustes\n");
        if self.settings.is_empty() {
            out.push_str("(sin datos)\n");
        } else {
            for (clave, valor) in &self.settings {
                out.push_str(&format!("{clave}: {valor}\n"));
            }
        }

        out.push_str(&format!("\n## Últimas {} líneas de yt-dlp\n", MAX_LINEAS));
        if self.stderr.is_empty() {
            out.push_str("(sin salida)\n");
        } else {
            let inicio = self.stderr.len().saturating_sub(MAX_LINEAS);
            for linea in &self.stderr[inicio..] {
                out.push_str(linea);
                out.push('\n');
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reporte(stderr: Vec<String>) -> Report {
        Report {
            version: "1.0.1".into(),
            os: "linux".into(),
            arch: "x86_64".into(),
            ytdlp_version: Some("2026.12.01".into()),
            ytdlp_source: Some("gestionado".into()),
            ffmpeg_version: Some("n9.1".into()),
            ffmpeg_source: Some("sistema".into()),
            js_runtime: Some("deno".into()),
            settings: vec![
                ("Descargas simultáneas".into(), "2".into()),
                ("Archivo de historial".into(), "sí".into()),
            ],
            stderr,
        }
    }

    #[test]
    fn incluye_versiones_sistema_y_ajustes() {
        let texto = reporte(vec!["ERROR: algo falló".into()]).render();
        assert!(texto.contains("Versión: 1.0.1"));
        assert!(texto.contains("Sistema: linux x86_64"));
        assert!(texto.contains("yt-dlp: 2026.12.01 (gestionado)"));
        assert!(texto.contains("ffmpeg: n9.1 (sistema)"));
        assert!(texto.contains("Runtime JS: deno"));
        assert!(texto.contains("Descargas simultáneas: 2"));
        assert!(texto.contains("ERROR: algo falló"));
    }

    #[test]
    fn sin_datos_no_inventa_valores() {
        let mut report = reporte(Vec::new());
        report.ytdlp_version = None;
        report.ytdlp_source = None;
        report.js_runtime = None;
        report.settings.clear();
        let texto = report.render();
        assert!(texto.contains("yt-dlp: no detectado (no detectado)"));
        assert!(texto.contains("Runtime JS: no detectado"));
        assert!(texto.contains("(sin datos)"));
        assert!(texto.contains("(sin salida)"));
    }

    #[test]
    fn el_buffer_conserva_solo_las_ultimas_lineas() {
        let mut lineas = VecDeque::new();
        for i in 0..(MAX_LINEAS + 25) {
            push_line(&mut lineas, &format!("línea {i}"));
        }
        assert_eq!(lineas.len(), MAX_LINEAS);
        assert_eq!(lineas.back().map(String::as_str), Some("línea 224"));
        assert!(!lineas.iter().any(|l| l == "línea 24"));
    }

    #[test]
    fn el_buffer_ignora_lineas_vacias() {
        let mut lineas = VecDeque::new();
        push_line(&mut lineas, "");
        push_line(&mut lineas, "   ");
        push_line(&mut lineas, "algo");
        assert_eq!(lineas.len(), 1);
        assert_eq!(lineas[0], "algo");
    }

    /// El informe no repite más de `MAX_LINEAS` aunque el buffer traiga más.
    #[test]
    fn el_informe_recorta_las_lineas_de_mas() {
        let stderr: Vec<String> = (0..MAX_LINEAS)
            .map(|i| format!("viejo {i}"))
            .chain((0..10).map(|i| format!("nuevo {i}")))
            .collect();
        let texto = reporte(stderr).render();
        assert!(!texto.contains("viejo 0\n"));
        assert!(texto.contains("nuevo 9"));
    }
}
