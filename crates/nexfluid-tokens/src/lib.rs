//! Tokens de NexFluid para Rust, sin dependencias ni asignaciones.
//!
//! `generated.rs` sale de `tools/gen-tokens.mjs` (paquetes npm oficiales);
//! aquí sólo viven los tipos y la física, que es un puerto de `@nexfluid/core`.
mod generated;
pub mod spring;

pub use generated::*;
pub use spring::{Spring, SpringState};

/// Color sRGB no premultiplicado, 0..1 (orden que espera `smithay::backend::renderer::Color32F`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
    pub const fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
    /// Premultiplicado, que es lo que consumen los renderizadores de Smithay.
    pub fn premultiplied(self) -> [f32; 4] {
        [self.r * self.a, self.g * self.a, self.b * self.a, self.a]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Radius {
    Px(f32),
    /// Media altura del elemento.
    Pill,
}

impl Radius {
    /// Radio efectivo para un rectángulo de alto `height`.
    pub fn resolve(self, height: f32) -> f32 {
        match self {
            Radius::Px(r) => r.min(height / 2.0),
            Radius::Pill => height / 2.0,
        }
    }
}

/// Familia geométrica (`SHAPES` en @nexfluid/foundation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub radius: Radius,
    /// 0 = esquina circular, 1 = squircle.
    pub smoothing: f32,
    /// Abombamiento máximo hacia el puntero, px.
    pub attract: f32,
    /// Aplastamiento al pulsar.
    pub press: f32,
}

/// Preset de movimiento resuelto (`MOTION_PRESETS` en @nexfluid/core).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub spring: Spring,
    pub viscosity: f32,
    pub deform: f32,
}

/// Dirección de diseño (`DIRECTIONS`): cuánta «materia» lleva la interfaz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Direction {
    pub name: &'static str,
    pub surface_shape: ShapeId,
    pub control_shape: ShapeId,
    pub content_shape: ShapeId,
    pub attract: f32,
    pub press: f32,
    /// Grosor del borde en reposo / con foco, px.
    pub edge: f32,
    pub edge_active: f32,
    pub meniscus: f32,
    pub glow: f32,
    pub zone: f32,
    /// Separación entre ventanas, px.
    pub gap: f32,
    pub amplitude: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(hex: u32) -> f64 {
        let ch = |c: u32| {
            let s = c as f64 / 255.0;
            if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch((hex >> 16) & 255) + 0.7152 * ch((hex >> 8) & 255) + 0.0722 * ch(hex & 255)
    }
    fn contrast(a: u32, b: u32) -> f64 {
        let (la, lb) = (lum(a), lum(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    /// Mismos mínimos que el CONTRAST_REQUIREMENTS de NexFluid para lo que pinta un WM.
    #[test]
    fn contraste_de_los_temas() {
        let pares = [
            (Role::Fg, Role::Bg, 7.0),
            (Role::Fg, Role::Surface, 7.0),
            (Role::FgMuted, Role::Surface, 4.5),
            (Role::AccentFg, Role::Accent, 4.5),
            (Role::Accent, Role::Bg, 3.0),
        ];
        for id in ThemeId::ALL {
            for (fg, bg, min) in pares {
                let r = contrast(theme_hex(id, fg).unwrap(), theme_hex(id, bg).unwrap());
                assert!(r >= min, "{}: {fg:?}/{bg:?} = {r:.2} < {min}", id.slug());
            }
        }
    }

    #[test]
    fn pill_es_media_altura() {
        assert_eq!(ShapeId::Capsule.shape().radius.resolve(34.0), 17.0);
        assert_eq!(ShapeId::Fluid.shape().radius.resolve(20.0), 10.0);
    }
}
