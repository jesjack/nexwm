//! Configuración de NexWM: `~/.config/nexwm/config.toml`.
//!
//! Se lee una sola vez al arrancar y queda en memoria (`config()`); nada la vuelve
//! a leer durante la sesión. Si no existe, se escribe una de ejemplo comentada.

use std::{path::PathBuf, sync::OnceLock};

use nexfluid_tokens::{DirectionId, ThemeId};
use serde::Deserialize;

const EJEMPLO: &str = r#"# Configuración de NexWM. Se lee al iniciar sesión.

# Tema de color NexFluid:
#   editorial-dark, editorial-light, pulse-dark, pulse-light, monochrome-ink, chromatic-fluid
tema = "editorial-dark"

# Dirección de diseño (cuánta «materia» lleva la interfaz):
#   native, fluid-editorial, living-matter, kinetic-minimal
direccion = "native"

# Movimiento: "completo" o "reducido" (todo inmediato, sin animaciones).
movimiento = "completo"

# Distribución de teclado (XKB): latam, es, us, …  y variante opcional (p. ej. "deadtilde").
teclado = "latam"
variante = ""

# Terminal para las apps con Terminal=true.
terminal = "foot"

# Xwayland para apps que solo hablan X11 (desactívalo para ahorrar memoria si no las usas).
xwayland = true

# Programas que se abren al iniciar.
inicio = ["foot"]
"#;

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Archivo {
    tema: String,
    direccion: String,
    movimiento: String,
    teclado: String,
    variante: String,
    terminal: String,
    xwayland: bool,
    inicio: Vec<String>,
}

impl Default for Archivo {
    fn default() -> Self {
        Self {
            tema: "editorial-dark".into(),
            direccion: "native".into(),
            movimiento: "completo".into(),
            teclado: "latam".into(),
            variante: String::new(),
            terminal: "foot".into(),
            xwayland: true,
            inicio: vec!["foot".into()],
        }
    }
}

#[derive(Debug)]
pub struct Config {
    pub tema: ThemeId,
    pub direccion: DirectionId,
    pub movimiento_reducido: bool,
    pub teclado: String,
    pub variante: String,
    pub terminal: String,
    pub xwayland: bool,
    pub inicio: Vec<String>,
}

fn ruta() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("nexwm/config.toml"))
}

fn leer() -> Config {
    let archivo = match ruta() {
        Some(r) if r.exists() => match std::fs::read_to_string(&r).map(|s| toml::from_str::<Archivo>(&s)) {
            Ok(Ok(a)) => a,
            Ok(Err(e)) => {
                tracing::warn!(ruta = %r.display(), %e, "config.toml no es válido; uso los valores por defecto");
                Archivo::default()
            }
            Err(e) => {
                tracing::warn!(ruta = %r.display(), %e, "no se pudo leer config.toml");
                Archivo::default()
            }
        },
        Some(r) => {
            // Primera vez: dejar un ejemplo comentado para que se pueda descubrir y editar.
            if let Some(dir) = r.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            match std::fs::write(&r, EJEMPLO) {
                Ok(()) => tracing::info!(ruta = %r.display(), "config.toml creado con valores por defecto"),
                Err(e) => tracing::warn!(%e, "no se pudo crear config.toml"),
            }
            Archivo::default()
        }
        None => Archivo::default(),
    };

    let tema = ThemeId::ALL.into_iter().find(|t| t.slug() == archivo.tema).unwrap_or_else(|| {
        tracing::warn!(tema = archivo.tema, "tema desconocido; uso editorial-dark");
        ThemeId::EditorialDark
    });
    let direccion = DirectionId::ALL
        .into_iter()
        .find(|d| d.slug() == archivo.direccion)
        .unwrap_or_else(|| {
            tracing::warn!(direccion = archivo.direccion, "dirección desconocida; uso native");
            DirectionId::Native
        });
    // La variable de entorno manda sobre el archivo (útil para probar).
    let movimiento_reducido = std::env::var_os("NEXWM_SIN_MOVIMIENTO").map_or(archivo.movimiento == "reducido", |v| v != "0");
    Config {
        tema,
        direccion,
        movimiento_reducido,
        teclado: archivo.teclado,
        variante: archivo.variante,
        terminal: archivo.terminal,
        xwayland: archivo.xwayland,
        inicio: archivo.inicio,
    }
}

pub fn config() -> &'static Config {
    static C: OnceLock<Config> = OnceLock::new();
    C.get_or_init(leer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_ejemplo_es_valido() {
        let a: Archivo = toml::from_str(EJEMPLO).unwrap();
        assert_eq!(a.tema, "editorial-dark");
        assert!(ThemeId::ALL.iter().any(|t| t.slug() == a.tema));
        assert!(DirectionId::ALL.iter().any(|d| d.slug() == a.direccion));
    }
}
