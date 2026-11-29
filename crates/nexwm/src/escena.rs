//! Composición de la escena, común a todos los backends.
//!
//! De arriba abajo: lanzador, barra, menú de diseños, ventanas (cada una con su
//! cliente, título y marco; la vista previa de acople bajo la de arriba) y fondo.
//! Los backends solo deciden cuándo y dónde se pinta; qué se pinta sale de aquí.

use std::{cell::RefCell, time::Instant};

use smithay::{
    backend::renderer::{
        element::{utils::RescaleRenderElement, AsRenderElements, Element, Id, Kind},
        gles::{element::PixelShaderElement, GlesPixelProgram, GlesRenderer},
        utils::with_renderer_surface_state,
    },
    utils::{Logical, Point, Rectangle, Scale},
};

use crate::{
    animacion::{AnimVentana, Valor},
    decoracion::{self, ElementoNex, ElementoVentana, Visual, Zona},
    NexWm,
};

/// Programas y estado de pintado de todo lo que dibuja NexWM (no los clientes).
pub struct Escena {
    programa_marco: GlesPixelProgram,
    programa_recorte: smithay::backend::renderer::gles::GlesTexProgram,
    programa_zona: GlesPixelProgram,
    previa: Previa,
    barra: crate::barra::PintorBarra,
    disenos: crate::disenos::PintorDisenos,
    fondo: crate::fondo::Fondo,
    lanzador: crate::lanzador::PintorLanzador,
}

impl Escena {
    /// Compila los shaders con el renderizador del backend.
    pub fn new(renderer: &mut GlesRenderer) -> Self {
        let programa_marco = decoracion::compilar(renderer);
        let programa_zona = decoracion::compilar_zona(renderer);
        let programa_barra = crate::barra::compilar(renderer);
        let programa_fondo = crate::fondo::compilar(renderer);
        Self {
            programa_marco,
            programa_recorte: crate::recorte::compilar(renderer),
            programa_zona: programa_zona.clone(),
            previa: Previa::default(),
            barra: crate::barra::PintorBarra::new(programa_barra.clone()),
            disenos: crate::disenos::PintorDisenos::new(programa_barra.clone(), programa_zona),
            fondo: crate::fondo::Fondo::new(programa_fondo),
            lanzador: crate::lanzador::PintorLanzador::new(programa_barra),
        }
    }

    /// Elementos de la escena (coordenadas globales = de la salida en (0, 0)).
    /// Devuelve también si alguna animación sigue en marcha.
    pub fn construir(&mut self, renderer: &mut GlesRenderer, state: &NexWm, ahora: Instant) -> (Vec<ElementoNex>, bool) {
        let (mut elementos, animando, fin_primera) = elementos_de_escena(renderer, &self.programa_marco, &self.programa_recorte, state, ahora);
        // La vista previa de acople va justo debajo de la ventana arrastrada (la de arriba).
        let previa_activa = self.previa.actualizar(state, &self.programa_zona, ahora);
        if let Some(e) = self.previa.elemento() {
            elementos.insert(fin_primera, ElementoNex::Ventana(ElementoVentana::Marco(e)));
        }
        self.disenos.elementos(state, &mut elementos);
        let barra_activa = self.barra.elementos(renderer, state, ahora, &mut elementos);
        let lanzador_activo = self.lanzador.elementos(renderer, state, ahora, &mut elementos);
        // El fondo, debajo de todo (opaco: el color de borrado ya no se ve).
        if let Some(s) = state.salida() {
            elementos.push(ElementoNex::Ventana(ElementoVentana::Marco(self.fondo.elemento(s))));
        }
        (elementos, animando || previa_activa || barra_activa || lanzador_activo)
    }
}

/// Elementos de la escena de arriba abajo: por cada ventana, su cliente (con
/// popups), su título y su marco; después las ventanas que tiene debajo.
///
/// Avanza también las animaciones; devuelve `true` si alguna sigue en marcha
/// (entonces hay que pedir otro fotograma).
fn elementos_de_escena(
    renderer: &mut GlesRenderer,
    programa: &GlesPixelProgram,
    programa_recorte: &smithay::backend::renderer::gles::GlesTexProgram,
    state: &NexWm,
    ahora: Instant,
) -> (Vec<ElementoNex>, bool, usize) {
    let foco = state.seat.get_keyboard().and_then(|k| k.current_focus());
    let mut salida = Vec::new();
    let mut animando = false;
    let mut fin_primera = 0;
    for window in state.space.elements().rev() {
        let Some(contenido) = state.contenido(window) else { continue };

        let con_buffer = window.toplevel().is_some_and(|t| {
            with_renderer_surface_state(t.wl_surface(), |s| s.buffer().is_some()).unwrap_or(false)
        });
        if !con_buffer {
            // Aún sin búfer: no hay nada que mostrar ni animar todavía.
            continue;
        }

        // ---- animaciones de esta ventana (se crean con su primer fotograma visible)
        window.user_data().insert_if_missing(|| RefCell::new(AnimVentana::new(ahora)));
        let mut anim = window.user_data().get::<RefCell<AnimVentana>>().unwrap().borrow_mut();
        let enfocada = foco.as_ref().is_some_and(|f| window.toplevel().is_some_and(|t| t.wl_surface() == f));
        let hover = state.hover.as_ref().filter(|(w, _)| w == window).map(|(_, z)| *z);
        anim.foco.ir_a(if enfocada { 1.0 } else { 0.0 }, ahora);
        anim.hover_cerrar.ir_a(if hover == Some(Zona::Cerrar) { 1.0 } else { 0.0 }, ahora);
        anim.hover_max.ir_a(if hover == Some(Zona::Maximizar) { 1.0 } else { 0.0 }, ahora);
        anim.hover_min.ir_a(if hover == Some(Zona::Minimizar) { 1.0 } else { 0.0 }, ahora);
        animando |= anim.avanzar(ahora);

        // Donde se dibuja: la posición real más el desplazamiento que el resorte está deshaciendo.
        let desplazamiento = Point::<i32, Logical>::from((anim.dx.valor().round() as i32, anim.dy.valor().round() as i32));
        let contenido = Rectangle::new(contenido.loc + desplazamiento, contenido.size);
        let origen = (contenido.loc - window.geometry().loc).to_physical_precise_round(1.0);
        let opacidad = anim.aparicion.unidad();
        let mut piezas: Vec<ElementoVentana> = window.render_elements(renderer, origen, Scale::from(1.0), opacidad);
        // Esquinas inferiores redondeadas: solo la superficie principal y si lleva marco sin maximizar.
        if decoracion::tiene_marco(window) && !decoracion::esta_maximizada(window) {
            if let Some(principal) = window.toplevel().map(|t| Id::from_wayland_resource(t.wl_surface())) {
                let radio = (crate::estilo::radio() - crate::estilo::BORDE as f32).max(0.0);
                let exp = crate::estilo::exponente_esquina();
                piezas = piezas
                    .into_iter()
                    .map(|e| match e {
                        ElementoVentana::Superficie(s) if s.id() == &principal => ElementoVentana::Recortada(
                            crate::recorte::SuperficieRecortada::new(s, programa_recorte.clone(), radio, exp),
                        ),
                        otro => otro,
                    })
                    .collect();
            }
        }
        if decoracion::tiene_marco(window) {
            let visual = Visual {
                foco: anim.foco.valor(),
                hover_cerrar: anim.hover_cerrar.valor(),
                hover_max: anim.hover_max.valor(),
                hover_min: anim.hover_min.valor(),
                opacidad,
            };
            decoracion::elementos(renderer, programa, window, contenido, visual, &mut piezas);
        }

        // Aparición: de 92 % a 100 % desde el centro de la ventana.
        let escala = 0.92 + 0.08 * anim.aparicion.valor() as f64;
        if escala < 0.9999 {
            let centro = (contenido.loc + contenido.size.downscale(2).to_point()).to_physical(1);
            salida.extend(
                piezas
                    .into_iter()
                    .map(|e| ElementoNex::Escalado(RescaleRenderElement::from_element(e, centro, escala))),
            );
        } else {
            salida.extend(piezas.into_iter().map(ElementoNex::Ventana));
        }
        if fin_primera == 0 {
            fin_primera = salida.len();
        }
    }
    (salida, animando, fin_primera)
}

/// Vista previa animada de la zona de acople mientras se arrastra una ventana.
struct Previa {
    x: Valor,
    y: Valor,
    w: Valor,
    h: Valor,
    opacidad: Valor,
    elemento: Option<PixelShaderElement>,
    ultimo: Option<(Rectangle<i32, Logical>, u8)>,
}

impl Default for Previa {
    fn default() -> Self {
        let px = || Valor::new(nexfluid_tokens::motion_family::SURFACE, 0.0).en_pixeles();
        Self {
            x: px(),
            y: px(),
            w: px(),
            h: px(),
            opacidad: Valor::new(nexfluid_tokens::motion_family::CONTENT, 0.0),
            elemento: None,
            ultimo: None,
        }
    }
}

impl Previa {
    /// Lleva los resortes hacia la zona actual (o la desvanece). `true` si sigue moviéndose.
    fn actualizar(&mut self, state: &NexWm, programa: &GlesPixelProgram, ahora: Instant) -> bool {
        match state.vista_previa.zip(state.area_util()) {
            Some((zona, salida)) => {
                let r = zona.marco(salida);
                if self.opacidad.valor() < 0.02 {
                    // Aparece desde el marco de la ventana arrastrada y se estira hasta la zona.
                    let desde = state
                        .arrastrando
                        .as_ref()
                        .and_then(|w| state.contenido(w))
                        .map(decoracion::marco)
                        .unwrap_or(r);
                    self.x.fijar(desde.loc.x as f32);
                    self.y.fijar(desde.loc.y as f32);
                    self.w.fijar(desde.size.w as f32);
                    self.h.fijar(desde.size.h as f32);
                }
                self.x.ir_a(r.loc.x as f32, ahora);
                self.y.ir_a(r.loc.y as f32, ahora);
                self.w.ir_a(r.size.w as f32, ahora);
                self.h.ir_a(r.size.h as f32, ahora);
                self.opacidad.ir_a(1.0, ahora);
            }
            None => self.opacidad.ir_a(0.0, ahora),
        }
        let activa = self.x.avanzar(ahora)
            | self.y.avanzar(ahora)
            | self.w.avanzar(ahora)
            | self.h.avanzar(ahora)
            | self.opacidad.avanzar(ahora);

        let o = self.opacidad.unidad();
        if o < 0.004 {
            self.elemento = None;
            self.ultimo = None;
            return activa;
        }
        let area = Rectangle::<i32, Logical>::new(
            (self.x.valor().round() as i32, self.y.valor().round() as i32).into(),
            (self.w.valor().round().max(1.0) as i32, self.h.valor().round().max(1.0) as i32).into(),
        );
        let clave = (area, (o * 255.0) as u8);
        // Solo se toca el elemento (y por tanto se daña la pantalla) si cambió algo visible.
        if self.ultimo != Some(clave) {
            match &mut self.elemento {
                Some(e) => {
                    e.resize(area, None);
                    e.update_uniforms(decoracion::uniformes_zona(o));
                }
                None => {
                    self.elemento = Some(PixelShaderElement::new(
                        programa.clone(),
                        area,
                        None,
                        1.0,
                        decoracion::uniformes_zona(o),
                        Kind::Unspecified,
                    ))
                }
            }
            self.ultimo = Some(clave);
        }
        activa
    }

    fn elemento(&self) -> Option<PixelShaderElement> {
        self.elemento.clone()
    }
}
