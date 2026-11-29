//! Texto con Geist (la fuente de texto de NexFluid), rasterizado en CPU con ab_glyph.
//!
//! Optimización: cada texto se rasteriza una sola vez y se guarda en una caché por
//! (texto, color, tamaño, ancho máximo). Un búfer cacheado conserva su `Id`, así que
//! el damage tracker sabe que no cambió y no lo vuelve a pintar.

use std::{collections::HashMap, sync::OnceLock};

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use nexfluid_tokens::Rgba;
use smithay::{
    backend::{allocator::Fourcc, renderer::element::memory::MemoryRenderBuffer},
    utils::{Logical, Size, Transform},
};

static FUENTE: &[u8] = include_bytes!("../assets/fonts/Geist-Medium.ttf");

fn fuente() -> &'static FontRef<'static> {
    static F: OnceLock<FontRef<'static>> = OnceLock::new();
    F.get_or_init(|| FontRef::try_from_slice(FUENTE).expect("Geist-Medium.ttf"))
}

/// Ancho en px de `texto` a `tam` px.
pub fn medir(texto: &str, tam: f32) -> f32 {
    let f = fuente().as_scaled(PxScale::from(tam));
    let mut x = 0.0;
    let mut prev = None;
    for c in texto.chars() {
        let g = f.glyph_id(c);
        if let Some(p) = prev {
            x += f.kern(p, g);
        }
        x += f.h_advance(g);
        prev = Some(g);
    }
    x
}

/// Alto de línea (ascendente − descendente) a `tam` px.
pub fn alto(tam: f32) -> i32 {
    let f = fuente().as_scaled(PxScale::from(tam));
    (f.ascent() - f.descent()).ceil() as i32
}

/// Recorta con «…» para que quepa en `ancho_max`.
pub fn recortar(texto: &str, tam: f32, ancho_max: f32) -> String {
    let mut s: String = texto.chars().filter(|c| !c.is_control()).collect();
    if medir(&s, tam) <= ancho_max {
        return s;
    }
    while !s.is_empty() && medir(&format!("{s}…"), tam) > ancho_max {
        s.pop();
    }
    s.push('…');
    s
}

/// Rasteriza en ARGB8888 premultiplicado (B, G, R, A en memoria).
fn rasterizar(texto: &str, color: Rgba, tam: f32) -> Option<(Vec<u8>, Size<i32, Logical>)> {
    let f = fuente().as_scaled(PxScale::from(tam));
    let w = medir(texto, tam).ceil() as i32;
    let h = alto(tam);
    if w <= 0 || h <= 0 {
        return None;
    }
    let mut px = vec![0u8; (w * h * 4) as usize];
    let (mut x, mut prev) = (0.0f32, None);
    for c in texto.chars() {
        let id = f.glyph_id(c);
        if let Some(p) = prev {
            x += f.kern(p, id);
        }
        let glyph = id.with_scale_and_position(PxScale::from(tam), ab_glyph::point(x, f.ascent()));
        if let Some(o) = fuente().outline_glyph(glyph) {
            let b = o.px_bounds();
            o.draw(|gx, gy, cov| {
                let (px_x, px_y) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                if px_x < 0 || px_y < 0 || px_x >= w || px_y >= h {
                    return;
                }
                let i = ((px_y * w + px_x) * 4) as usize;
                let a = (color.a * cov).min(1.0);
                px[i] = (color.b * a * 255.0) as u8;
                px[i + 1] = (color.g * a * 255.0) as u8;
                px[i + 2] = (color.r * a * 255.0) as u8;
                px[i + 3] = (a * 255.0) as u8;
            });
        }
        x += f.h_advance(id);
        prev = Some(id);
    }
    Some((px, (w, h).into()))
}

/// Rasteriza `texto` y lo envuelve en un búfer listo para el renderizador.
pub fn buffer(texto: &str, color: Rgba, tam: f32) -> Option<(MemoryRenderBuffer, Size<i32, Logical>)> {
    let (px, t) = rasterizar(texto, color, tam)?;
    Some((MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (t.w, t.h), 1, Transform::Normal, None), t))
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Clave {
    texto: String,
    color: [u8; 4],
    tam: u32,
}

/// Caché de textos ya rasterizados. Se vacía de lo no usado en cada fotograma
/// (`fin_de_fotograma`), así que no crece aunque cambien los títulos.
#[derive(Default)]
pub struct CacheTexto {
    vivos: HashMap<Clave, (MemoryRenderBuffer, Size<i32, Logical>)>,
    usados: HashMap<Clave, (MemoryRenderBuffer, Size<i32, Logical>)>,
}

impl CacheTexto {
    /// Búfer del texto (ya recortado por quien llama) y su tamaño.
    pub fn obtener(&mut self, texto: &str, color: Rgba, tam: f32) -> Option<(MemoryRenderBuffer, Size<i32, Logical>)> {
        let clave = Clave {
            texto: texto.to_owned(),
            color: [color.r, color.g, color.b, color.a].map(|c| (c * 255.0) as u8),
            tam: (tam * 10.0) as u32,
        };
        if let Some(v) = self.usados.get(&clave) {
            return Some(v.clone());
        }
        let v = match self.vivos.remove(&clave) {
            Some(v) => v,
            None => buffer(texto, color, tam)?,
        };
        self.usados.insert(clave, v.clone());
        Some(v)
    }

    /// Descarta lo que no se usó en este fotograma.
    pub fn fin_de_fotograma(&mut self) {
        self.vivos = std::mem::take(&mut self.usados);
    }
}
