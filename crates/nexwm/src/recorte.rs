//! Esquinas inferiores redondeadas para el contenido de las ventanas.
//!
//! El cliente dibuja un rectángulo; para que la membrana NexFluid quede redonda
//! también abajo, la superficie principal se dibuja con un shader de textura que
//! recorta las dos esquinas inferiores con la misma curva superelíptica del marco.
//!
//! Optimización: la región opaca del cliente se conserva salvo las dos esquinas,
//! así lo que hay detrás de la ventana sigue sin pintarse.

use smithay::{
    backend::renderer::{
        element::{surface::WaylandSurfaceRenderElement, Element, Id, Kind, RenderElement, UnderlyingStorage},
        gles::{GlesError, GlesFrame, GlesRenderer, GlesTexProgram, Uniform, UniformName, UniformType},
        utils::{CommitCounter, DamageSet, OpaqueRegions},
    },
    utils::{Buffer, Physical, Point, Rectangle, Scale, Transform},
};

const SHADER: &str = r#"
//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

precision highp float;
#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;
uniform vec2 u_tam;
uniform float u_radio;
uniform float u_exp;

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

void main() {
    vec4 color = texture2D(tex, v_coords);
#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0);
#endif
    // Distancia a las esquinas inferiores (superelipse, como el marco).
    vec2 p = v_coords * u_tam;
    vec2 c = vec2(clamp(p.x, u_radio, u_tam.x - u_radio), u_tam.y - u_radio);
    vec2 d = max(abs(p - c), 0.0);
    float cobertura = 1.0;
    if (p.y > u_tam.y - u_radio && (p.x < u_radio || p.x > u_tam.x - u_radio)) {
        float dist = pow(pow(d.x, u_exp) + pow(d.y, u_exp), 1.0 / u_exp) - u_radio;
        cobertura = clamp(0.5 - dist, 0.0, 1.0);
    }
    color *= alpha * cobertura;
#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif
    gl_FragColor = color;
}
"#;

pub fn compilar(renderer: &mut GlesRenderer) -> GlesTexProgram {
    renderer
        .compile_custom_texture_shader(
            SHADER,
            &[
                UniformName::new("u_tam", UniformType::_2f),
                UniformName::new("u_radio", UniformType::_1f),
                UniformName::new("u_exp", UniformType::_1f),
            ],
        )
        .expect("shader de recorte")
}

/// La superficie principal de una ventana, dibujada con las esquinas inferiores recortadas.
#[derive(Debug)]
pub struct SuperficieRecortada {
    inner: WaylandSurfaceRenderElement<GlesRenderer>,
    programa: GlesTexProgram,
    radio: f32,
    exp: f32,
}

impl SuperficieRecortada {
    pub fn new(inner: WaylandSurfaceRenderElement<GlesRenderer>, programa: GlesTexProgram, radio: f32, exp: f32) -> Self {
        Self { inner, programa, radio, exp }
    }
}

impl Element for SuperficieRecortada {
    fn id(&self) -> &Id {
        self.inner.id()
    }
    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }
    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.inner.location(scale)
    }
    fn src(&self) -> Rectangle<f64, Buffer> {
        self.inner.src()
    }
    fn transform(&self) -> Transform {
        self.inner.transform()
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(scale, commit)
    }
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        // Lo opaco del cliente menos las dos esquinas recortadas (coordenadas relativas al elemento).
        let tam = self.inner.geometry(scale).size;
        let r = (self.radio as f64 * scale.x).ceil() as i32;
        let esquinas = [
            Rectangle::<i32, Physical>::new((0, tam.h - r).into(), (r, r).into()),
            Rectangle::<i32, Physical>::new((tam.w - r, tam.h - r).into(), (r, r).into()),
        ];
        self.inner
            .opaque_regions(scale)
            .iter()
            .flat_map(|o| {
                esquinas
                    .iter()
                    .fold(vec![*o], |restos, e| restos.into_iter().flat_map(|x| x.subtract_rect(*e)).collect())
            })
            .collect()
    }
    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }
    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl RenderElement<GlesRenderer> for SuperficieRecortada {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
    ) -> Result<(), GlesError> {
        // Tamaño en las unidades de v_coords: el búfer completo (src en coordenadas de búfer).
        let tam = src.size;
        let escala = (tam.w / dst.size.w.max(1) as f64) as f32;
        frame.override_default_tex_program(
            self.programa.clone(),
            vec![
                Uniform::new("u_tam", [src.loc.x as f32 + tam.w as f32, src.loc.y as f32 + tam.h as f32]),
                Uniform::new("u_radio", self.radio * escala),
                Uniform::new("u_exp", self.exp),
            ],
        );
        let r = self.inner.draw(frame, src, dst, damage, opaque_regions);
        frame.clear_tex_program_override();
        r
    }

    /// Nunca directo a un plano de la GPU: se saltaría el recorte.
    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}
