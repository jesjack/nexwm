//! Barra NexFluid integrada en el compositor.
//!
//! Va dentro de NexWM y no como cliente aparte: sin IPC, con el mismo motor de
//! render y los mismos resortes, y con acceso directo a la lista de ventanas.
//!
//! Membrana flotante abajo: gota de inicio, una cápsula por ventana (en orden de
//! apertura) con un indicador líquido que viaja hasta la activa, y el reloj.
//! Solo se repinta cuando algo de ella cambia; el reloj despierta una vez por minuto.

use std::time::Instant;

use nexfluid_tokens::{motion_family, DENSITY_COMFORTABLE};
use smithay::{
    backend::renderer::{
        element::{memory::MemoryRenderBufferRenderElement, Kind},
        gles::{element::PixelShaderElement, GlesPixelProgram, GlesRenderer, Uniform, UniformName, UniformType},
    },
    desktop::Window,
    utils::{Logical, Point, Rectangle},
};

use crate::{
    animacion::Valor,
    decoracion::{ElementoNex, ElementoVentana},
    estilo::{exponente_esquina, pm, pm_alfa, radio, tema, DIRECCION, SOMBRA, SOMBRA_Y},
    state::NexWm,
    texto::{self, CacheTexto},
};

/// Alto de la barra: control cómodo de NexFluid (44 px, objetivo táctil).
pub const ALTO: i32 = DENSITY_COMFORTABLE.control as i32;
const ALTO_CAPSULA: i32 = 32;
const TAM: f32 = 13.0;
const PAD_TEXTO: i32 = 14;
const GAP: i32 = 6;
const ANCHO_TAREA_MIN: i32 = 44;
const ANCHO_TAREA_MAX: i32 = 220;

fn margen() -> i32 {
    DIRECCION.direction().gap as i32
}

/// Alto reservado abajo para la barra (barra + su margen inferior).
pub fn reservado() -> i32 {
    ALTO + margen()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZonaBarra {
    Inicio,
    Tarea(usize),
    Reloj,
    Fondo,
}

pub struct Tarea {
    pub window: Window,
    pub rect: Rectangle<i32, Logical>,
    pub texto: String,
    pub activa: bool,
    pub minimizada: bool,
}

pub struct Disposicion {
    pub panel: Rectangle<i32, Logical>,
    pub inicio: Rectangle<i32, Logical>,
    pub tareas: Vec<Tarea>,
    pub reloj: Rectangle<i32, Logical>,
}

fn titulo(window: &Window) -> String {
    use smithay::wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData};
    window
        .toplevel()
        .and_then(|t| {
            with_states(t.wl_surface(), |s| {
                s.data_map
                    .get::<XdgToplevelSurfaceData>()
                    .and_then(|d| {
                        let d = d.lock().unwrap();
                        d.title.clone().or_else(|| d.app_id.clone())
                    })
            })
        })
        .unwrap_or_else(|| "Ventana".into())
}

/// Calcula dónde va cada cosa. La usan el pintado y la detección de clics.
pub fn disponer(state: &NexWm) -> Option<Disposicion> {
    let s = state.salida()?;
    let m = margen();
    let panel = Rectangle::new(
        (s.loc.x + m, s.loc.y + s.size.h - m - ALTO).into(),
        (s.size.w - 2 * m, ALTO).into(),
    );
    let pad = (ALTO - ALTO_CAPSULA) / 2;
    let y = panel.loc.y + pad;
    let inicio = Rectangle::new((panel.loc.x + pad, y).into(), (ALTO_CAPSULA, ALTO_CAPSULA).into());

    let ancho_reloj = texto::medir(&state.reloj, TAM).ceil() as i32 + 2 * PAD_TEXTO;
    let reloj = Rectangle::new(
        (panel.loc.x + panel.size.w - pad - ancho_reloj, y).into(),
        (ancho_reloj, ALTO_CAPSULA).into(),
    );

    // Tareas: ancho natural del título, reducido por igual si no caben.
    let x0 = inicio.loc.x + inicio.size.w + 2 * GAP;
    let x1 = reloj.loc.x - 2 * GAP;
    let disponible = (x1 - x0).max(0);
    let enfocada = state.enfocada();
    let titulos: Vec<(Window, String)> = state.ventanas.iter().map(|w| (w.clone(), titulo(w))).collect();
    let naturales: Vec<i32> = titulos
        .iter()
        .map(|(_, t)| (texto::medir(t, TAM).ceil() as i32 + 2 * PAD_TEXTO).clamp(ANCHO_TAREA_MIN, ANCHO_TAREA_MAX))
        .collect();
    let total: i32 = naturales.iter().sum::<i32>() + GAP * (naturales.len() as i32 - 1).max(0);
    let escala = if total > disponible && total > 0 {
        disponible as f64 / total as f64
    } else {
        1.0
    };
    let mut x = x0;
    let tareas = titulos
        .into_iter()
        .zip(naturales)
        .map(|((window, t), w)| {
            let w = ((w as f64 * escala) as i32).max(24);
            let rect = Rectangle::new((x, y).into(), (w, ALTO_CAPSULA).into());
            x += w + (GAP as f64 * escala) as i32;
            Tarea {
                texto: texto::recortar(&t, TAM, (w - 2 * PAD_TEXTO).max(0) as f32),
                activa: enfocada.as_ref() == Some(&window) && !state.esta_minimizada(&window),
                minimizada: state.esta_minimizada(&window),
                window,
                rect,
            }
        })
        .collect();

    Some(Disposicion {
        panel,
        inicio,
        tareas,
        reloj,
    })
}

pub fn zona(d: &Disposicion, p: Point<f64, Logical>) -> Option<ZonaBarra> {
    if !d.panel.to_f64().contains(p) {
        return None;
    }
    if d.inicio.to_f64().contains(p) {
        return Some(ZonaBarra::Inicio);
    }
    if let Some(i) = d.tareas.iter().position(|t| t.rect.to_f64().contains(p)) {
        return Some(ZonaBarra::Tarea(i));
    }
    if d.reloj.to_f64().contains(p) {
        return Some(ZonaBarra::Reloj);
    }
    Some(ZonaBarra::Fondo)
}

// ------------------------------------------------------------------ reloj

/// «sáb 29 nov · 05:12» en hora local.
pub fn texto_reloj() -> String {
    const DIAS: [&str; 7] = ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"];
    const MESES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic"];
    // SAFETY: time/localtime_r solo escriben en el `tm` que les pasamos.
    let tm = unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        tm
    };
    format!(
        "{} {} {} · {:02}:{:02}",
        DIAS[tm.tm_wday.clamp(0, 6) as usize],
        tm.tm_mday,
        MESES[tm.tm_mon.clamp(0, 11) as usize],
        tm.tm_hour,
        tm.tm_min
    )
}

/// Tiempo hasta el próximo cambio de minuto (para despertar justo entonces).
pub fn hasta_el_proximo_minuto() -> std::time::Duration {
    let ahora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    std::time::Duration::from_millis(60_000 - (ahora.as_millis() % 60_000) as u64 + 50)
}

// ------------------------------------------------------------------ pintado

const SHADER: &str = r#"
precision highp float;
varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;

uniform vec4 u_panel;
uniform float u_radio;
uniform float u_exp;
uniform vec4 u_fondo;
uniform vec4 u_linea;
uniform float u_trazo;
uniform vec4 u_sombra;
uniform float u_difuso;
uniform float u_sombra_y;
uniform vec4 u_ind;        // indicador líquido (x, y, ancho, alto); ancho 0 = oculto
uniform vec4 u_ind_fondo;
uniform vec4 u_ind_linea;
uniform vec4 u_hov;        // cápsula bajo el puntero
uniform vec4 u_hov_fondo;
uniform vec4 u_inicio;     // gota de inicio: centro x, centro y, radio
uniform vec4 u_acento;

float caja(vec2 p, vec4 r, float rad, float e) {
    vec2 h = r.zw * 0.5;
    vec2 q = p - (r.xy + h);
    rad = min(rad, min(h.x, h.y));
    vec2 d = abs(q) - h + vec2(rad);
    vec2 dp = max(d, 0.0);
    return pow(pow(dp.x, e) + pow(dp.y, e), 1.0 / e) + min(max(d.x, d.y), 0.0) - rad;
}

vec4 sobre(vec4 a, vec4 b) { return a + b * (1.0 - a.a); }

void main() {
    vec2 p = v_coords * size;
    float d = caja(p, u_panel, u_radio, u_exp);
    float s = clamp(1.0 - caja(p - vec2(0.0, u_sombra_y), u_panel, u_radio, u_exp) / u_difuso, 0.0, 1.0);
    vec4 color = u_sombra * (s * s * s) * clamp(d + 0.5, 0.0, 1.0);

    float cob = clamp(0.5 - d, 0.0, 1.0);
    if (cob > 0.0) {
        vec4 m = mix(u_linea, u_fondo, clamp(0.5 - (d + u_trazo), 0.0, 1.0));
        if (u_hov.z > 0.0) {
            m = sobre(u_hov_fondo * clamp(0.5 - caja(p, u_hov, 999.0, 2.0), 0.0, 1.0), m);
        }
        if (u_ind.z > 0.5) {
            float di = caja(p, u_ind, 999.0, 2.0);
            vec4 ind = mix(u_ind_linea, u_ind_fondo, clamp(0.5 - (di + 1.0), 0.0, 1.0));
            m = sobre(ind * clamp(0.5 - di, 0.0, 1.0), m);
        }
        // Gota de inicio: acento con un brillo, la «materia» de NexFluid.
        float dg = length(p - u_inicio.xy) - u_inicio.z;
        float cg = clamp(0.5 - dg, 0.0, 1.0);
        float db = length(p - u_inicio.xy + vec2(u_inicio.z * 0.32)) - u_inicio.z * 0.26;
        vec4 gota = sobre(vec4(0.32) * clamp(0.5 - db, 0.0, 1.0), u_acento) * cg;
        m = sobre(gota, m);
        color = sobre(m * cob, color);
    }
    gl_FragColor = color * alpha;
}
"#;

pub fn compilar(renderer: &mut GlesRenderer) -> GlesPixelProgram {
    let u = |n: &'static str, t| UniformName::new(n, t);
    use UniformType::*;
    let nombres = [
        u("u_panel", _4f),
        u("u_radio", _1f),
        u("u_exp", _1f),
        u("u_fondo", _4f),
        u("u_linea", _4f),
        u("u_trazo", _1f),
        u("u_sombra", _4f),
        u("u_difuso", _1f),
        u("u_sombra_y", _1f),
        u("u_ind", _4f),
        u("u_ind_fondo", _4f),
        u("u_ind_linea", _4f),
        u("u_hov", _4f),
        u("u_hov_fondo", _4f),
        u("u_inicio", _4f),
        u("u_acento", _4f),
    ];
    renderer.compile_custom_pixel_shader(SHADER, &nombres).expect("shader de la barra")
}

/// Estado de pintado de la barra (vive en el backend).
pub struct PintorBarra {
    programa: GlesPixelProgram,
    panel: Option<PixelShaderElement>,
    ultimo: Option<Vec<Uniform<'static>>>,
    ind_x: Valor,
    ind_w: Valor,
    ind_visible: bool,
    textos: CacheTexto,
}

impl PintorBarra {
    pub fn new(programa: GlesPixelProgram) -> Self {
        let px = || Valor::new(motion_family::INDICATOR, 0.0).en_pixeles();
        Self {
            programa,
            panel: None,
            ultimo: None,
            ind_x: px(),
            ind_w: px(),
            ind_visible: false,
            textos: CacheTexto::default(),
        }
    }

    /// Añade la barra al principio de `salida` (encima de todo). `true` si el indicador se mueve.
    pub fn elementos(&mut self, renderer: &mut GlesRenderer, state: &NexWm, ahora: Instant, salida: &mut Vec<ElementoNex>) -> bool {
        let Some(d) = disponer(state) else { return false };
        let t = tema();

        // ---- indicador líquido: viaja (resorte magnético) hasta la tarea activa.
        let activa = d.tareas.iter().find(|t| t.activa);
        if let Some(a) = activa {
            if !self.ind_visible {
                // Primera vez (o tras no haber activa): aparece directamente en su sitio.
                self.ind_x.fijar(a.rect.loc.x as f32);
                self.ind_w.fijar(a.rect.size.w as f32);
            }
            self.ind_x.ir_a(a.rect.loc.x as f32, ahora);
            self.ind_w.ir_a(a.rect.size.w as f32, ahora);
        }
        self.ind_visible = activa.is_some();
        let moviendo = self.ind_x.avanzar(ahora) | self.ind_w.avanzar(ahora);

        // ---- textos (encima del panel)
        let mut capa: Vec<ElementoVentana> = Vec::new();
        let alto_txt = texto::alto(TAM);
        for tarea in &d.tareas {
            let color = if tarea.activa {
                t.fg
            } else if tarea.minimizada {
                t.fg_subtle
            } else {
                t.fg_muted
            };
            if let Some((buf, tam)) = self.textos.obtener(&tarea.texto, color, TAM) {
                let pos = (
                    (tarea.rect.loc.x + (tarea.rect.size.w - tam.w) / 2) as f64,
                    (tarea.rect.loc.y + (ALTO_CAPSULA - alto_txt) / 2) as f64,
                );
                if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(renderer, pos, &buf, None, None, None, Kind::Unspecified) {
                    capa.push(ElementoVentana::Texto(e));
                }
            }
        }
        if let Some((buf, tam)) = self.textos.obtener(&state.reloj, t.fg_muted, TAM) {
            let pos = (
                (d.reloj.loc.x + (d.reloj.size.w - tam.w) / 2) as f64,
                (d.reloj.loc.y + (ALTO_CAPSULA - alto_txt) / 2) as f64,
            );
            if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(renderer, pos, &buf, None, None, None, Kind::Unspecified) {
                capa.push(ElementoVentana::Texto(e));
            }
        }
        self.textos.fin_de_fotograma();

        // ---- panel: uniforms; el elemento solo se marca como cambiado si cambiaron.
        let lienzo = Rectangle::<i32, Logical>::new(
            (d.panel.loc.x - SOMBRA, d.panel.loc.y - SOMBRA).into(),
            (d.panel.size.w + 2 * SOMBRA, d.panel.size.h + 2 * SOMBRA + SOMBRA_Y).into(),
        );
        let local = |r: Rectangle<i32, Logical>| {
            [
                (r.loc.x - lienzo.loc.x) as f32,
                (r.loc.y - lienzo.loc.y) as f32,
                r.size.w as f32,
                r.size.h as f32,
            ]
        };
        let hover = state.hover_barra.and_then(|z| match z {
            ZonaBarra::Inicio => Some(d.inicio),
            ZonaBarra::Tarea(i) => d.tareas.get(i).map(|t| t.rect),
            ZonaBarra::Reloj => Some(d.reloj),
            ZonaBarra::Fondo => None,
        });
        let ind = if self.ind_visible {
            [
                self.ind_x.valor() - lienzo.loc.x as f32,
                (d.panel.loc.y + (ALTO - ALTO_CAPSULA) / 2 - lienzo.loc.y) as f32,
                self.ind_w.valor().max(1.0),
                ALTO_CAPSULA as f32,
            ]
        } else {
            [0.0; 4]
        };
        let r_inicio = local(d.inicio);
        let uniforms = vec![
            Uniform::new("u_panel", local(d.panel)),
            Uniform::new("u_radio", radio()),
            Uniform::new("u_exp", exponente_esquina()),
            Uniform::new("u_fondo", pm(t.surface_raised)),
            Uniform::new("u_linea", pm(t.border)),
            Uniform::new("u_trazo", DIRECCION.direction().edge),
            Uniform::new("u_sombra", pm(t.depth)),
            Uniform::new("u_difuso", SOMBRA as f32),
            Uniform::new("u_sombra_y", SOMBRA_Y as f32),
            Uniform::new("u_ind", ind),
            Uniform::new("u_ind_fondo", pm(t.accent_soft)),
            Uniform::new("u_ind_linea", pm_alfa(t.accent, 0.8)),
            Uniform::new("u_hov", hover.map(local).unwrap_or([0.0; 4])),
            Uniform::new("u_hov_fondo", pm(t.surface_sunken)),
            Uniform::new(
                "u_inicio",
                [r_inicio[0] + r_inicio[2] / 2.0, r_inicio[1] + r_inicio[3] / 2.0, 9.0, 0.0],
            ),
            Uniform::new("u_acento", pm(t.accent)),
        ];
        match &mut self.panel {
            Some(p) => {
                if self.ultimo.as_ref() != Some(&uniforms) {
                    p.resize(lienzo, None);
                    p.update_uniforms(uniforms.clone());
                }
            }
            None => {
                self.panel = Some(PixelShaderElement::new(
                    self.programa.clone(),
                    lienzo,
                    None,
                    1.0,
                    uniforms.clone(),
                    Kind::Unspecified,
                ))
            }
        }
        self.ultimo = Some(uniforms);
        capa.push(ElementoVentana::Marco(self.panel.clone().unwrap()));

        // Encima de todas las ventanas.
        salida.splice(0..0, capa.into_iter().map(ElementoNex::Ventana));
        moviendo
    }
}
