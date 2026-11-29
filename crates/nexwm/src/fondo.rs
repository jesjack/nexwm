//! Fondo de escritorio NexFluid: «materia» difusa con los colores del tema.
//!
//! Dos resplandores suaves (acento arriba a la derecha, materia oscura abajo a la
//! izquierda) sobre `bg`, con viñeteado y un tramado leve que
//! evita las bandas del degradado.
//!
//! Optimización: es un único elemento que no cambia nunca (salvo si cambia el
//! tamaño de la salida). El damage tracker solo lo vuelve a pintar en las zonas
//! que una ventana destapa al moverse; en reposo no cuesta nada.

use smithay::{
    backend::renderer::{
        element::Kind,
        gles::{element::PixelShaderElement, GlesPixelProgram, GlesRenderer, Uniform, UniformName, UniformType},
    },
    utils::{Logical, Rectangle},
};

use crate::estilo::{pm, tema};

const SHADER: &str = r#"
precision highp float;
varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;
uniform vec4 u_bg;
uniform vec4 u_acento;
uniform vec4 u_fluido;

float mancha(vec2 p, vec2 c, vec2 r) {
    vec2 d = (p - c) / r;
    return exp(-dot(d, d));
}

// Ruido barato para el tramado (no animado).
float hash(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void main() {
    vec2 p = v_coords * size;
    vec3 c = u_bg.rgb;
    // Radios por eje: el mismo carácter en horizontal y en vertical.
    c = mix(c, u_acento.rgb, 0.12 * mancha(p, size * vec2(0.90, 0.04), size * vec2(0.55, 0.28)));
    c = mix(c, u_fluido.rgb, 0.45 * mancha(p, size * vec2(0.04, 0.97), size * vec2(0.60, 0.32)));
    // Viñeteado: los bordes un poco más hundidos, el centro respira.
    vec2 q = v_coords - 0.5;
    c *= 1.0 - 0.25 * dot(q, q);
    c += (hash(p) - 0.5) / 255.0;
    gl_FragColor = vec4(c, 1.0) * alpha;
}
"#;

pub fn compilar(renderer: &mut GlesRenderer) -> GlesPixelProgram {
    let nombres = [
        UniformName::new("u_bg", UniformType::_4f),
        UniformName::new("u_acento", UniformType::_4f),
        UniformName::new("u_fluido", UniformType::_4f),
    ];
    renderer.compile_custom_pixel_shader(SHADER, &nombres).expect("shader del fondo")
}

pub struct Fondo {
    programa: GlesPixelProgram,
    elemento: Option<PixelShaderElement>,
}

impl Fondo {
    pub fn new(programa: GlesPixelProgram) -> Self {
        Self {
            programa,
            elemento: None,
        }
    }

    /// El elemento del fondo para la salida `area` (opaco: nada de debajo se pinta).
    pub fn elemento(&mut self, area: Rectangle<i32, Logical>) -> PixelShaderElement {
        match &mut self.elemento {
            Some(e) => e.resize(area, Some(vec![Rectangle::from_size(area.size)])),
            None => {
                let t = tema();
                self.elemento = Some(PixelShaderElement::new(
                    self.programa.clone(),
                    area,
                    Some(vec![Rectangle::from_size(area.size)]),
                    1.0,
                    vec![
                        Uniform::new("u_bg", pm(t.bg)),
                        Uniform::new("u_acento", pm(t.accent)),
                        Uniform::new("u_fluido", pm(t.fluid_soft)),
                    ],
                    Kind::Unspecified,
                ));
            }
        }
        self.elemento.clone().unwrap()
    }
}
