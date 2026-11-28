//! Aviso de versión nueva de la app.
//!
//! Consulta la última release publicada en GitHub y la compara con la versión
//! del binario. No descarga ni instala nada: el aviso enlaza a la página de la
//! release, que sirve igual en escritorio (instalador) y en Android (APK).

use serde::{Deserialize, Serialize};

/// Repositorio del que se leen las releases.
const REPO: &str = "SyberFoxx/downlink";
/// La API de GitHub responde 403 sin `User-Agent`.
const USER_AGENT: &str = "Downlink-App";
/// Cuántos caracteres de las notas de la release se muestran como mucho.
const NOTAS_MAX: usize = 600;

/// Aviso de versión nueva, listo para la interfaz.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdate {
    /// Versión publicada, sin la `v` del tag.
    pub version: String,
    /// Página de la release, donde está el instalador o el APK.
    pub url: String,
    /// Notas de la release, recortadas.
    pub notes: String,
}

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// Consulta la última release y devuelve el aviso solo si es más nueva que
/// `current`. Los fallos se devuelven como error para que quien llama decida:
/// comprobar actualizaciones nunca debe molestar al usuario.
pub async fn check(current: &str) -> Result<Option<AppUpdate>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let respuesta = reqwest::Client::new()
        .get(url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("No se pudo consultar la última versión: {e}"))?;

    if !respuesta.status().is_success() {
        return Err(format!(
            "GitHub respondió {} al buscar la última versión.",
            respuesta.status().as_u16()
        ));
    }

    // `reqwest` no trae la feature `json` en este proyecto: se parsea el texto,
    // igual que hace el actualizador de los motores.
    let cuerpo = respuesta
        .text()
        .await
        .map_err(|e| format!("No se pudo leer la respuesta de GitHub: {e}"))?;
    let release: Release = serde_json::from_str(&cuerpo)
        .map_err(|e| format!("Respuesta inesperada de GitHub: {e}"))?;

    // Un borrador o una versión de prueba no se anuncian a quien usa la app.
    if release.draft || release.prerelease || !es_mas_nueva(current, &release.tag_name) {
        return Ok(None);
    }

    Ok(Some(AppUpdate {
        version: sin_prefijo(&release.tag_name),
        url: release.html_url,
        notes: recortar(release.body.as_deref().unwrap_or_default()),
    }))
}

/// `true` si `latest` es posterior a `current`.
///
/// Los tres números se comparan por separado: `0.10.10` es más nueva que
/// `0.10.9`, cosa que comparar el texto entero diría al revés. Acepta el
/// prefijo `v` y las partes opcionales (`v1.0` equivale a `1.0.0`). Una cadena
/// que no es una versión nunca se anuncia, para no avisar por un tag raro.
pub(crate) fn es_mas_nueva(current: &str, latest: &str) -> bool {
    match (numeros(current), numeros(latest)) {
        (Some(actual), Some(nueva)) => nueva > actual,
        _ => false,
    }
}

fn numeros(version: &str) -> Option<(u64, u64, u64)> {
    let base = sin_prefijo(version);
    // Se descarta lo que va detrás del guion (`-rc.1`) o del `+` (`+build`).
    let base = base.split(['-', '+']).next().unwrap_or(&base);
    let mut partes = base.split('.');
    let mayor = partes.next()?.parse().ok()?;
    let menor = partes.next().unwrap_or("0").parse().ok()?;
    let parche = partes.next().unwrap_or("0").parse().ok()?;
    Some((mayor, menor, parche))
}

fn sin_prefijo(version: &str) -> String {
    version.trim().trim_start_matches(['v', 'V']).to_string()
}

/// Recorta las notas sin partir un carácter por la mitad ni arrastrar Markdown
/// de más a un aviso corto.
fn recortar(notas: &str) -> String {
    let limpias = notas.trim();
    if limpias.chars().count() <= NOTAS_MAX {
        return limpias.to_string();
    }
    let recortadas: String = limpias.chars().take(NOTAS_MAX).collect();
    format!("{}…", recortadas.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_version_mayor_se_anuncia() {
        assert!(es_mas_nueva("0.10.4", "v0.10.5"));
        assert!(es_mas_nueva("0.10.4", "1.0.0"));
        assert!(es_mas_nueva("0.9.9", "v1.0"));
    }

    #[test]
    fn los_numeros_no_se_comparan_como_texto() {
        // Como texto, "0.10.10" < "0.10.9": la comparación por partes es lo que
        // evita que una versión nueva pase desapercibida.
        assert!(es_mas_nueva("0.10.9", "v0.10.10"));
        assert!(!es_mas_nueva("0.10.10", "v0.10.9"));
    }

    #[test]
    fn la_misma_version_no_avisa() {
        assert!(!es_mas_nueva("0.10.4", "v0.10.4"));
        assert!(!es_mas_nueva("v0.10.4", "0.10.4"));
    }

    #[test]
    fn una_version_anterior_no_avisa() {
        assert!(!es_mas_nueva("1.0.0", "v0.10.4"));
    }

    #[test]
    fn un_tag_que_no_es_version_no_avisa() {
        assert!(!es_mas_nueva("0.10.4", "nightly"));
        assert!(!es_mas_nueva("0.10.4", ""));
        assert!(!es_mas_nueva("", "v1.0.0"));
    }

    #[test]
    fn las_notas_largas_se_recortan_sin_romper_caracteres() {
        let largas = "ñ".repeat(NOTAS_MAX + 40);
        let recortadas = recortar(&largas);
        assert_eq!(recortadas.chars().count(), NOTAS_MAX + 1); // + la elipsis
        assert!(recortadas.ends_with('…'));
    }

    #[test]
    fn las_notas_cortas_pasan_enteras() {
        assert_eq!(recortar("  Arreglos varios  "), "Arreglos varios");
    }
}
