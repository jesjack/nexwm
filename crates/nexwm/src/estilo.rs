//! Estilo de NexWM derivado de los tokens NexFluid.
//!
//! Todo es `const` o se calcula de constantes: no hay nada que leer al arrancar.
//! Cuando exista `config.toml`, el tema y la dirección saldrán de ahí.

use nexfluid_tokens::{DirectionId, Rgba, Theme, ThemeId, DENSITY_COMPACT};

pub const TEMA: ThemeId = ThemeId::EditorialDark;
pub const DIRECCION: DirectionId = DirectionId::Native;

pub fn tema() -> &'static Theme {
    TEMA.theme()
}

/// Alto de la barra de título: control compacto de NexFluid (34 px).
pub const ALTO_TITULO: i32 = DENSITY_COMPACT.control as i32;

/// Grosor reservado para el borde. El trazo visible varía con el foco
/// (`edge` / `edge_active` de la dirección) dentro de este espacio.
pub const BORDE: i32 = 2;

/// Zona invisible fuera del borde donde se puede agarrar para redimensionar.
pub const AGARRE: i32 = 8;

/// Sombra: alcance y desplazamiento vertical (luz cenital).
pub const SOMBRA: i32 = 28;
pub const SOMBRA_Y: i32 = 8;

/// Botones de la barra: diámetro del círculo y separación.
pub const BOTON: i32 = 22;
pub const BOTON_GAP: i32 = 6;
/// Margen horizontal del contenido de la barra (padX compacto es 14 px).
pub const PAD_X: i32 = DENSITY_COMPACT.pad_x as i32;

pub const TAM_TEXTO: f32 = 13.0;

pub fn radio() -> f32 {
    let dir = DIRECCION.direction();
    dir.surface_shape.shape().radius.resolve(ALTO_TITULO as f32 * 2.0)
}

/// Exponente de la esquina superelíptica: 2 = círculo, más alto = squircle.
pub fn exponente_esquina() -> f32 {
    2.0 + 2.0 * DIRECCION.direction().surface_shape.shape().smoothing
}

pub fn trazo(enfocada: bool) -> f32 {
    let dir = DIRECCION.direction();
    if enfocada {
        dir.edge_active
    } else {
        dir.edge
    }
}

/// Color premultiplicado listo para un uniform.
pub fn pm(c: Rgba) -> [f32; 4] {
    c.premultiplied()
}

pub fn pm_alfa(c: Rgba, alfa: f32) -> [f32; 4] {
    Rgba { a: c.a * alfa, ..c }.premultiplied()
}
