//! Decoraciones de servidor con el lenguaje NexFluid.
//!
//! Cada ventana lleva una «membrana»: barra de título con esquinas superelípticas,
//! borde que se engrosa con el foco y sombra teñida con `depth`. Todo lo dibuja
//! un único shader GLES; el título se rasteriza con Geist **solo cuando cambia**.
//!
//! Optimización: el marco se reparte en cuatro piezas (arriba, abajo, izquierda,
//! derecha) que rodean al cliente, para que el shader nunca se ejecute bajo la
//! ventana. Las piezas solo se marcan como dañadas si su estado cambió.

use std::{cell::RefCell, sync::OnceLock};

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            element::{
                memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
                utils::RescaleRenderElement,
                surface::WaylandSurfaceRenderElement,
                Kind,
            },
            gles::{element::PixelShaderElement, GlesPixelProgram, GlesRenderer, Uniform, UniformName, UniformType},
        },
    },
    desktop::Window,
    reexports::wayland_protocols::xdg::{
        decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as ModoDecoracion,
        shell::server::xdg_toplevel,
    },
    utils::{Logical, Point, Rectangle, Size, Transform},
    wayland::{compositor::with_states, shell::xdg::XdgToplevelSurfaceData},
};

use crate::{estilo::*, grabs::resize_grab::ResizeEdge};

smithay::backend::renderer::element::render_elements! {
    /// Lo que compone una ventana: su cliente (con popups), el marco y el título.
    pub ElementoVentana<=GlesRenderer>;
    Superficie=WaylandSurfaceRenderElement<GlesRenderer>,
    Marco=PixelShaderElement,
    Texto=MemoryRenderBufferRenderElement<GlesRenderer>,
}

smithay::backend::renderer::element::render_elements! {
    /// Elemento de la escena: una pieza de ventana tal cual o escalada (al aparecer).
    pub ElementoNex<=GlesRenderer>;
    Ventana=ElementoVentana,
    Escalado=RescaleRenderElement<ElementoVentana>,
}

/// Estado visual continuo de una ventana (salida de sus animaciones).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visual {
    /// 0 = sin foco, 1 = con foco.
    pub foco: f32,
    /// Hover de los botones; puede pasar de 1 por el rebote elástico.
    pub hover_cerrar: f32,
    pub hover_max: f32,
    pub opacidad: f32,
}

/// Parte de la decoración bajo el puntero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zona {
    Titulo,
    Cerrar,
    Maximizar,
    Borde(ResizeEdge),
}

// ------------------------------------------------------------------ geometría

/// ¿Esta ventana pidió (o aceptó) decoraciones de servidor? Las que se dibujan
/// su propia barra (GTK con CSD) no llevan marco, para no duplicarlo.
pub fn tiene_marco(window: &Window) -> bool {
    window
        .toplevel()
        .is_some_and(|t| t.current_state().decoration_mode == Some(ModoDecoracion::ServerSide))
}

pub fn esta_maximizada(window: &Window) -> bool {
    window
        .toplevel()
        .is_some_and(|t| t.current_state().states.contains(xdg_toplevel::State::Maximized))
}

/// Rectángulo exterior del marco (borde + barra + cliente).
pub fn marco(contenido: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    Rectangle::new(
        (contenido.loc.x - BORDE, contenido.loc.y - BORDE - ALTO_TITULO).into(),
        (contenido.size.w + 2 * BORDE, contenido.size.h + 2 * BORDE + ALTO_TITULO).into(),
    )
}

/// Centros de los botones [cerrar, maximizar] en coordenadas absolutas.
fn centros_botones(m: Rectangle<i32, Logical>) -> [Point<f64, Logical>; 2] {
    let y = (m.loc.y + BORDE) as f64 + ALTO_TITULO as f64 / 2.0;
    let cerrar = (m.loc.x + m.size.w - BORDE - (ALTO_TITULO - BOTON) / 2) as f64 - BOTON as f64 / 2.0;
    let maximizar = cerrar - (BOTON + BOTON_GAP) as f64;
    [(cerrar, y).into(), (maximizar, y).into()]
}

/// Qué parte de la decoración hay en `p`, o `None` si está fuera o sobre el cliente.
pub fn zona(contenido: Rectangle<i32, Logical>, p: Point<f64, Logical>, maximizada: bool) -> Option<Zona> {
    let m = marco(contenido);
    let agarre = if maximizada { 0 } else { AGARRE };
    let ext = Rectangle::new(
        (m.loc.x - agarre, m.loc.y - agarre).into(),
        (m.size.w + 2 * agarre, m.size.h + 2 * agarre).into(),
    )
    .to_f64();
    if !ext.contains(p) || contenido.to_f64().contains(p) {
        return None;
    }

    let r = BOTON as f64 / 2.0;
    let [cerrar, maximizar] = centros_botones(m);
    let dist = |c: Point<f64, Logical>| ((p.x - c.x).powi(2) + (p.y - c.y).powi(2)).sqrt();
    if dist(cerrar) <= r {
        return Some(Zona::Cerrar);
    }
    if dist(maximizar) <= r {
        return Some(Zona::Maximizar);
    }

    if !maximizada {
        // Esquinas generosas: es más fácil acertar a 16 px que a 2 px.
        let esquina = (BORDE + AGARRE) as f64 * 2.0;
        let m = m.to_f64();
        let (izq, der) = (p.x - m.loc.x, m.loc.x + m.size.w - p.x);
        let (arr, aba) = (p.y - m.loc.y, m.loc.y + m.size.h - p.y);
        let lim = BORDE as f64;
        let mut bordes = ResizeEdge::empty();
        if izq < lim || (izq < esquina && (arr < esquina || aba < esquina)) {
            bordes |= ResizeEdge::LEFT;
        }
        if der < lim || (der < esquina && (arr < esquina || aba < esquina)) {
            bordes |= ResizeEdge::RIGHT;
        }
        if arr < lim || (arr < esquina && (izq < esquina || der < esquina)) {
            bordes |= ResizeEdge::TOP;
        }
        if aba < lim || (aba < esquina && (izq < esquina || der < esquina)) {
            bordes |= ResizeEdge::BOTTOM;
        }
        if !bordes.is_empty() {
            return Some(Zona::Borde(bordes));
        }
    }

    (p.y < contenido.loc.y as f64).then_some(Zona::Titulo)
}

// ------------------------------------------------------------------ shader

const SHADER: &str = r#"
precision highp float;
varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;

uniform vec2 u_origen;     // esquina de esta pieza dentro del lienzo del marco
uniform vec4 u_marco;      // x, y, ancho, alto del marco en el lienzo
uniform float u_radio;
uniform float u_exp;       // exponente superelíptico (2 = círculo)
uniform float u_titulo;    // y donde acaba la barra
uniform float u_trazo;     // grosor visible del borde
uniform vec4 u_barra;
uniform vec4 u_linea;
uniform vec4 u_sombra;
uniform float u_difuso;
uniform float u_sombra_y;
uniform vec4 u_cerrar;     // centro x, centro y, radio, hover (0/1)
uniform vec4 u_max;
uniform vec4 u_icono;
uniform vec4 u_hover;
uniform vec4 u_peligro;
uniform vec4 u_icono_peligro;
uniform float u_opacidad;

// Distancia aproximada a la membrana: esquinas superiores superelípticas, inferiores rectas.
float membrana(vec2 p, float rad) {
    vec2 h = u_marco.zw * 0.5;
    vec2 q = p - (u_marco.xy + h);
    float rr = q.y < 0.0 ? rad : 0.0;
    vec2 d = abs(q) - h + vec2(rr);
    vec2 dp = max(d, 0.0);
    float esquina = pow(pow(dp.x, u_exp) + pow(dp.y, u_exp), 1.0 / u_exp);
    return esquina + min(max(d.x, d.y), 0.0) - rr;
}

float segmento(vec2 p, vec2 a, vec2 b) {
    vec2 pa = p - a, ba = b - a;
    float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h);
}

vec4 sobre(vec4 arriba, vec4 abajo) { return arriba + abajo * (1.0 - arriba.a); }

vec4 boton(vec2 p, vec4 b, bool cerrar) {
    // b.w es el hover animado (resorte elástico): el círculo crece con el rebote.
    float h = clamp(b.w, 0.0, 1.0);
    float radio = b.z * (0.78 + 0.22 * b.w);
    float fondo = clamp(0.5 - (length(p - b.xy) - radio), 0.0, 1.0) * h;
    vec4 c = (cerrar ? u_peligro : u_hover) * fondo;
    float k = b.z * 0.34;
    float di;
    if (cerrar) {
        di = min(segmento(p, b.xy + vec2(-k, -k), b.xy + vec2(k, k)),
                 segmento(p, b.xy + vec2(-k, k), b.xy + vec2(k, -k)));
    } else {
        vec2 q = abs(p - b.xy) - vec2(k);
        di = abs(length(max(q, 0.0)) + min(max(q.x, q.y), 0.0));
    }
    float trazo = clamp(1.15 - di, 0.0, 1.0);
    vec4 icono = cerrar ? mix(u_icono, u_icono_peligro, h) : u_icono;
    return sobre(icono * trazo, c);
}

void main() {
    vec2 p = u_origen + v_coords * size;
    float d = membrana(p, u_radio);

    // Sombra teñida: densa junto al borde y disuelta hacia fuera; nunca bajo el marco.
    float s = clamp(1.0 - membrana(p - vec2(0.0, u_sombra_y), u_radio) / u_difuso, 0.0, 1.0);
    vec4 color = u_sombra * (s * s * s) * clamp(d + 0.5, 0.0, 1.0);

    float cobertura = clamp(0.5 - d, 0.0, 1.0);
    if (cobertura > 0.0) {
        float dentro = clamp(0.5 - (d + u_trazo), 0.0, 1.0);
        bool barra = p.y < u_titulo;
        vec4 m = mix(u_linea, barra ? u_barra : vec4(0.0), dentro);
        if (barra) {
            m = sobre(boton(p, u_cerrar, true), m);
            m = sobre(boton(p, u_max, false), m);
        }
        color = sobre(m * cobertura, color);
    }
    gl_FragColor = color * alpha * u_opacidad;
}
"#;

const UNIFORMES: [(&str, UniformType); 18] = [
    ("u_origen", UniformType::_2f),
    ("u_marco", UniformType::_4f),
    ("u_radio", UniformType::_1f),
    ("u_exp", UniformType::_1f),
    ("u_titulo", UniformType::_1f),
    ("u_trazo", UniformType::_1f),
    ("u_barra", UniformType::_4f),
    ("u_linea", UniformType::_4f),
    ("u_sombra", UniformType::_4f),
    ("u_difuso", UniformType::_1f),
    ("u_sombra_y", UniformType::_1f),
    ("u_cerrar", UniformType::_4f),
    ("u_max", UniformType::_4f),
    ("u_icono", UniformType::_4f),
    ("u_hover", UniformType::_4f),
    ("u_peligro", UniformType::_4f),
    ("u_icono_peligro", UniformType::_4f),
    ("u_opacidad", UniformType::_1f),
];

pub fn compilar(renderer: &mut GlesRenderer) -> GlesPixelProgram {
    let nombres: Vec<UniformName<'_>> = UNIFORMES.iter().map(|(n, t)| UniformName::new(*n, *t)).collect();
    renderer
        .compile_custom_pixel_shader(SHADER, &nombres)
        .expect("shader de decoraciones")
}

// ------------------------------------------------------------------ texto

static FUENTE: &[u8] = include_bytes!("../assets/fonts/Geist-Medium.ttf");

fn fuente() -> &'static FontRef<'static> {
    static F: OnceLock<FontRef<'static>> = OnceLock::new();
    F.get_or_init(|| FontRef::try_from_slice(FUENTE).expect("Geist-Medium.ttf"))
}

/// Rasteriza `texto` en ARGB8888 premultiplicado, recortando con «…» a `ancho_max`.
fn rasterizar(texto: &str, color: nexfluid_tokens::Rgba, ancho_max: i32) -> Option<(Vec<u8>, Size<i32, Logical>)> {
    let f = fuente().as_scaled(PxScale::from(TAM_TEXTO));
    let ancho = |s: &str| -> f32 {
        let mut x = 0.0;
        let mut prev = None;
        for c in s.chars() {
            let g = f.glyph_id(c);
            if let Some(p) = prev {
                x += f.kern(p, g);
            }
            x += f.h_advance(g);
            prev = Some(g);
        }
        x
    };

    let mut s: String = texto.chars().filter(|c| !c.is_control()).collect();
    if ancho(&s) > ancho_max as f32 {
        while !s.is_empty() && ancho(&format!("{s}…")) > ancho_max as f32 {
            s.pop();
        }
        s.push('…');
    }
    let w = ancho(&s).ceil() as i32;
    let h = (f.ascent() - f.descent()).ceil() as i32;
    if w <= 0 || h <= 0 {
        return None;
    }

    let mut px = vec![0u8; (w * h * 4) as usize];
    let (mut x, mut prev) = (0.0f32, None);
    for c in s.chars() {
        let id = f.glyph_id(c);
        if let Some(p) = prev {
            x += f.kern(p, id);
        }
        let glyph = id.with_scale_and_position(PxScale::from(TAM_TEXTO), ab_glyph::point(x, f.ascent()));
        if let Some(o) = fuente().outline_glyph(glyph) {
            let b = o.px_bounds();
            o.draw(|gx, gy, cov| {
                let (px_x, px_y) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                if px_x < 0 || px_y < 0 || px_x >= w || px_y >= h {
                    return;
                }
                let i = ((px_y * w + px_x) * 4) as usize;
                let a = (color.a * cov).min(1.0);
                // ARGB8888 en memoria (little endian): B, G, R, A — premultiplicado.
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

fn titulo(window: &Window) -> String {
    window
        .toplevel()
        .and_then(|t| {
            with_states(t.wl_surface(), |states| {
                states
                    .data_map
                    .get::<XdgToplevelSurfaceData>()
                    .and_then(|d| d.lock().unwrap().title.clone())
            })
        })
        .unwrap_or_default()
}

// ------------------------------------------------------------------ estado por ventana

#[derive(Clone, Copy, PartialEq)]
struct Estado {
    contenido: Rectangle<i32, Logical>,
    visual: Visual,
    maximizada: bool,
}

#[derive(Default)]
struct Decoracion {
    piezas: Vec<PixelShaderElement>,
    estado: Option<Estado>,
    /// (texto, enfocada, ancho máximo) → búfer ya rasterizado.
    texto: Option<(String, bool, i32, MemoryRenderBuffer)>,
}

/// Añade a `salida` el título y las piezas del marco de `window` (en ese orden de apilado).
pub fn elementos(
    renderer: &mut GlesRenderer,
    programa: &GlesPixelProgram,
    window: &Window,
    contenido: Rectangle<i32, Logical>,
    visual: Visual,
    salida: &mut Vec<ElementoVentana>,
) {
    window.user_data().insert_if_missing(|| RefCell::new(Decoracion::default()));
    let mut deco = window.user_data().get::<RefCell<Decoracion>>().unwrap().borrow_mut();
    let maximizada = esta_maximizada(window);
    let estado = Estado {
        contenido,
        visual,
        maximizada,
    };
    // El texto cambia de color a mitad de la transición: así se rasteriza dos veces, no en cada fotograma.
    let enfocada = visual.foco >= 0.5;
    let f = visual.foco.clamp(0.0, 1.0);
    let m = marco(contenido);
    let t = tema();

    // ---- título (solo se rasteriza si cambió el texto, el foco o el espacio)
    let ancho_max = m.size.w - 2 * BORDE - 2 * PAD_X - 2 * (BOTON + BOTON_GAP);
    let texto = titulo(window);
    let vigente = matches!(&deco.texto, Some((s, f, a, _)) if *s == texto && *f == enfocada && *a == ancho_max);
    if !vigente {
        let color = if enfocada { t.fg } else { t.fg_muted };
        deco.texto = rasterizar(&texto, color, ancho_max.max(0)).map(|(px, tam)| {
            let buf = MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (tam.w, tam.h), 1, Transform::Normal, None);
            (texto, enfocada, ancho_max, buf)
        });
    }
    if let Some((_, _, _, buf)) = &deco.texto {
        let alto = (fuente().as_scaled(PxScale::from(TAM_TEXTO)).ascent()
            - fuente().as_scaled(PxScale::from(TAM_TEXTO)).descent())
        .ceil() as i32;
        let pos = (
            (m.loc.x + BORDE + PAD_X) as f64,
            (m.loc.y + BORDE + (ALTO_TITULO - alto) / 2) as f64,
        );
        if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            pos,
            buf,
            Some(visual.opacidad),
            None,
            None,
            Kind::Unspecified,
        ) {
            salida.push(ElementoVentana::Texto(e));
        }
    }

    // ---- marco: reconstruir uniforms y áreas solo si algo cambió
    if deco.estado != Some(estado) || deco.piezas.is_empty() {
        let sombra_y = SOMBRA_Y;
        let lienzo = Rectangle::<i32, Logical>::new(
            (m.loc.x - SOMBRA, m.loc.y - SOMBRA).into(),
            (m.size.w + 2 * SOMBRA, m.size.h + 2 * SOMBRA + sombra_y).into(),
        );
        let (ax0, ay0) = (lienzo.loc.x, lienzo.loc.y);
        let (ax1, ay1) = (ax0 + lienzo.size.w, ay0 + lienzo.size.h);
        let (cx0, cy0) = (contenido.loc.x, contenido.loc.y);
        let (cx1, cy1) = (cx0 + contenido.size.w, cy0 + contenido.size.h);
        let rect = |x0: i32, y0: i32, x1: i32, y1: i32| Rectangle::<i32, Logical>::new((x0, y0).into(), (x1 - x0, y1 - y0).into());
        let areas = [
            rect(ax0, ay0, ax1, cy0), // arriba: sombra + barra
            rect(ax0, cy1, ax1, ay1), // abajo
            rect(ax0, cy0, cx0, cy1), // izquierda
            rect(cx1, cy0, ax1, cy1), // derecha
        ];

        let local = |p: Point<f64, Logical>| [(p.x - ax0 as f64) as f32, (p.y - ay0 as f64) as f32];
        let [c_cerrar, c_max] = centros_botones(m);
        let r = BOTON as f32 / 2.0;
        let [cx, cy] = local(c_cerrar);
        let [mx, my] = local(c_max);
        let fuerza_sombra = if maximizada { 0.0 } else { mezcla(0.55, 1.0, f) };

        let comunes = vec![
            Uniform::new("u_marco", [SOMBRA as f32, SOMBRA as f32, m.size.w as f32, m.size.h as f32]),
            Uniform::new("u_radio", if maximizada { 0.0 } else { radio() }),
            Uniform::new("u_exp", exponente_esquina()),
            Uniform::new("u_titulo", (SOMBRA + BORDE + ALTO_TITULO) as f32),
            Uniform::new("u_trazo", mezcla(trazo(false), trazo(true), f)),
            Uniform::new("u_barra", pm(mezclar(t.surface, t.surface_raised, f))),
            Uniform::new("u_linea", pm(mezclar(t.border, t.accent, f))),
            Uniform::new("u_sombra", pm_alfa(t.depth, fuerza_sombra)),
            Uniform::new("u_difuso", SOMBRA as f32),
            Uniform::new("u_sombra_y", sombra_y as f32),
            Uniform::new("u_cerrar", [cx, cy, r, visual.hover_cerrar]),
            Uniform::new("u_max", [mx, my, r, visual.hover_max]),
            Uniform::new("u_icono", pm(mezclar(t.fg_subtle, t.fg_muted, f))),
            Uniform::new("u_hover", pm(t.surface_sunken)),
            Uniform::new("u_peligro", pm(t.danger)),
            Uniform::new("u_icono_peligro", pm(t.surface)),
            Uniform::new("u_opacidad", visual.opacidad),
        ];

        if deco.piezas.is_empty() {
            deco.piezas = areas
                .iter()
                .map(|a| PixelShaderElement::new(programa.clone(), *a, None, 1.0, vec![], Kind::Unspecified))
                .collect();
        }
        for (pieza, area) in deco.piezas.iter_mut().zip(areas) {
            let mut u = comunes.clone();
            u.push(Uniform::new("u_origen", [(area.loc.x - ax0) as f32, (area.loc.y - ay0) as f32]));
            pieza.resize(area, None);
            pieza.update_uniforms(u);
        }
        deco.estado = Some(estado);
    }

    salida.extend(deco.piezas.iter().cloned().map(ElementoVentana::Marco));
}

fn mezcla(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Interpolación de colores sRGB (suficiente para transiciones breves entre roles vecinos).
fn mezclar(a: nexfluid_tokens::Rgba, b: nexfluid_tokens::Rgba, t: f32) -> nexfluid_tokens::Rgba {
    nexfluid_tokens::Rgba::new(mezcla(a.r, b.r, t), mezcla(a.g, b.g, t), mezcla(a.b, b.b, t), mezcla(a.a, b.a, t))
}

// ------------------------------------------------------------------ vista previa de acople

const SHADER_ZONA: &str = r#"
precision highp float;
varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;
uniform float u_radio;
uniform float u_exp;
uniform float u_trazo;
uniform vec4 u_relleno;
uniform vec4 u_linea;
uniform float u_opacidad;

void main() {
    vec2 h = size * 0.5;
    vec2 p = v_coords * size - h;
    vec2 d = abs(p) - h + vec2(u_radio);
    vec2 dp = max(d, 0.0);
    float dist = pow(pow(dp.x, u_exp) + pow(dp.y, u_exp), 1.0 / u_exp) + min(max(d.x, d.y), 0.0) - u_radio;
    float cobertura = clamp(0.5 - dist, 0.0, 1.0);
    float dentro = clamp(0.5 - (dist + u_trazo), 0.0, 1.0);
    gl_FragColor = mix(u_linea, u_relleno, dentro) * cobertura * alpha * u_opacidad;
}
"#;

pub fn compilar_zona(renderer: &mut GlesRenderer) -> GlesPixelProgram {
    let nombres = [
        UniformName::new("u_radio", UniformType::_1f),
        UniformName::new("u_exp", UniformType::_1f),
        UniformName::new("u_trazo", UniformType::_1f),
        UniformName::new("u_relleno", UniformType::_4f),
        UniformName::new("u_linea", UniformType::_4f),
        UniformName::new("u_opacidad", UniformType::_1f),
    ];
    renderer
        .compile_custom_pixel_shader(SHADER_ZONA, &nombres)
        .expect("shader de vista previa")
}

/// Membrana de la zona de acople: color `zone` del tema con borde de acento.
pub fn uniformes_zona(opacidad: f32) -> Vec<Uniform<'static>> {
    let t = tema();
    vec![
        Uniform::new("u_radio", radio()),
        Uniform::new("u_exp", exponente_esquina()),
        Uniform::new("u_trazo", trazo(true)),
        Uniform::new("u_relleno", pm(t.zone)),
        Uniform::new("u_linea", pm_alfa(t.accent, 0.7)),
        Uniform::new("u_opacidad", opacidad),
    ]
}
