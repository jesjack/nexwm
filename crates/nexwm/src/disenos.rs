//! Menú de diseños (como los «Snap Layouts» de Windows 11).
//!
//! Al dejar el puntero ~350 ms sobre el botón maximizar aparece, bajo él, una
//! membrana con cuatro diseños: ½|½, ⅔|⅓, tercios y cuartos. Cada celda se
//! ilumina con el acento al pasar por encima; un clic acopla la ventana ahí.

use std::time::Duration;

use smithay::{
    backend::renderer::{
        element::Kind,
        gles::{element::PixelShaderElement, GlesPixelProgram, Uniform},
    },
    desktop::Window,
    reexports::calloop::timer::{TimeoutAction, Timer},
    utils::{Logical, Point, Rectangle},
};

use crate::{
    acople::ZonaAcople,
    decoracion::{self, ElementoNex, ElementoVentana, Zona},
    estilo::{exponente_esquina, pm, radio, tema, DIRECCION, SOMBRA, SOMBRA_Y},
    state::NexWm,
};

pub const RETARDO: Duration = Duration::from_millis(350);
const CAJA_W: i32 = 72;
const CAJA_H: i32 = 48;
const GAP: i32 = 8;
const PAD: i32 = 10;

const DISENOS: [&[ZonaAcople]; 4] = [
    &[ZonaAcople::Izq, ZonaAcople::Der],
    &[ZonaAcople::DosTerciosIzq, ZonaAcople::TercioDer],
    &[ZonaAcople::TercioIzq, ZonaAcople::TercioCentro, ZonaAcople::TercioDer],
    &[ZonaAcople::SupIzq, ZonaAcople::SupDer, ZonaAcople::InfIzq, ZonaAcople::InfDer],
];

pub struct MenuDisenos {
    pub window: Window,
    pub panel: Rectangle<i32, Logical>,
    pub hover: Option<ZonaAcople>,
}

/// Celdas del menú: (zona, rectángulo).
fn celdas(panel: Rectangle<i32, Logical>) -> Vec<(ZonaAcople, Rectangle<i32, Logical>)> {
    let mut v = Vec::new();
    for (i, diseno) in DISENOS.iter().enumerate() {
        let (col, fila) = ((i % 2) as i32, (i / 2) as i32);
        let origen = Point::<i32, Logical>::from((panel.loc.x + PAD + col * (CAJA_W + GAP), panel.loc.y + PAD + fila * (CAJA_H + GAP)));
        for &z in diseno.iter() {
            // La celda es la zona dibujada en miniatura (el gap de la zona aquí sobra).
            let m = z.marco(Rectangle::new((0, 0).into(), (CAJA_W * 100, CAJA_H * 100).into()));
            let r = Rectangle::<i32, Logical>::new(
                (origen.x + m.loc.x / 100 + 1, origen.y + m.loc.y / 100 + 1).into(),
                ((m.size.w / 100 - 2).max(1), (m.size.h / 100 - 2).max(1)).into(),
            );
            v.push((z, r));
        }
    }
    v
}

impl NexWm {
    /// El puntero entró en el botón maximizar: abrir el menú si sigue ahí tras el retardo.
    pub fn programar_menu_disenos(&mut self, window: &Window) {
        let w = window.clone();
        let _ = self.handle.insert_source(Timer::from_duration(RETARDO), move |_, _, data| {
            let st = &mut data.state;
            let sigue = st.hover.as_ref().is_some_and(|(hw, z)| hw == &w && *z == Zona::Maximizar);
            if sigue && st.menu_disenos.is_none() {
                st.abrir_menu_disenos(&w);
            }
            TimeoutAction::Drop
        });
    }

    fn abrir_menu_disenos(&mut self, window: &Window) {
        let (Some(contenido), Some(salida)) = (self.contenido(window), self.salida()) else { return };
        let m = decoracion::marco(contenido);
        let ancho = 2 * CAJA_W + GAP + 2 * PAD;
        let alto = 2 * CAJA_H + GAP + 2 * PAD;
        // Bajo la barra de título, alineado a la derecha del marco y dentro de la salida.
        let x = (m.loc.x + m.size.w - ancho).clamp(salida.loc.x + 4, salida.loc.x + salida.size.w - ancho - 4);
        let y = (m.loc.y + crate::estilo::ALTO_TITULO + 4).clamp(salida.loc.y + 4, salida.loc.y + salida.size.h - alto - 4);
        self.menu_disenos = Some(MenuDisenos {
            window: window.clone(),
            panel: Rectangle::new((x, y).into(), (ancho, alto).into()),
            hover: None,
        });
        self.schedule_redraw();
    }

    /// Puntero en movimiento con el menú abierto. `true` si el punto es del menú.
    pub fn puntero_menu_disenos(&mut self, p: Point<f64, Logical>) -> bool {
        let Some(menu) = self.menu_disenos.as_mut() else { return false };
        if menu.panel.to_f64().contains(p) {
            menu.hover = celdas(menu.panel).into_iter().find(|(_, r)| r.to_f64().contains(p)).map(|(z, _)| z);
            return true;
        }
        // Fuera del menú: se mantiene solo mientras el puntero siga en el botón maximizar.
        let w = menu.window.clone();
        let en_boton = self
            .contenido(&w)
            .and_then(|c| decoracion::zona(c, p, decoracion::esta_maximizada(&w)))
            == Some(Zona::Maximizar);
        if !en_boton {
            self.menu_disenos = None;
        }
        false
    }

    /// Clic con el menú abierto. `true` si el menú lo consumió.
    pub fn clic_menu_disenos(&mut self, p: Point<f64, Logical>) -> bool {
        let Some(menu) = self.menu_disenos.take() else { return false };
        if !menu.panel.to_f64().contains(p) {
            return false;
        }
        if let Some((z, _)) = celdas(menu.panel).into_iter().find(|(_, r)| r.to_f64().contains(p)) {
            let w = menu.window.clone();
            self.acoplar(&w, Some(z));
            self.enfocar(Some(&w));
        }
        true
    }
}

// ------------------------------------------------------------------ pintado

pub struct PintorDisenos {
    programa_panel: GlesPixelProgram,
    programa_celda: GlesPixelProgram,
    panel: Option<PixelShaderElement>,
    celdas: Vec<(ZonaAcople, bool, PixelShaderElement)>,
    ultimo_panel: Option<Rectangle<i32, Logical>>,
}

impl PintorDisenos {
    /// `programa_panel`: el de la barra; `programa_celda`: el de la vista previa de acople.
    pub fn new(programa_panel: GlesPixelProgram, programa_celda: GlesPixelProgram) -> Self {
        Self {
            programa_panel,
            programa_celda,
            panel: None,
            celdas: Vec::new(),
            ultimo_panel: None,
        }
    }

    fn uniformes_celda(hover: bool) -> Vec<Uniform<'static>> {
        let t = tema();
        vec![
            Uniform::new("u_radio", 4.0f32),
            Uniform::new("u_exp", 2.0f32),
            Uniform::new("u_trazo", 1.0f32),
            Uniform::new("u_relleno", pm(if hover { t.accent_soft } else { t.surface_sunken })),
            Uniform::new("u_linea", pm(if hover { t.accent } else { t.border_strong })),
            Uniform::new("u_opacidad", 1.0f32),
        ]
    }

    pub fn elementos(&mut self, state: &NexWm, salida: &mut Vec<ElementoNex>) {
        let Some(menu) = state.menu_disenos.as_ref() else {
            self.panel = None;
            self.celdas.clear();
            self.ultimo_panel = None;
            return;
        };
        let t = tema();
        let p = menu.panel;
        if self.ultimo_panel != Some(p) {
            let lienzo = Rectangle::<i32, Logical>::new(
                (p.loc.x - SOMBRA, p.loc.y - SOMBRA).into(),
                (p.size.w + 2 * SOMBRA, p.size.h + 2 * SOMBRA + SOMBRA_Y).into(),
            );
            let local = [SOMBRA as f32, SOMBRA as f32, p.size.w as f32, p.size.h as f32];
            let u = vec![
                Uniform::new("u_panel", local),
                Uniform::new("u_radio", radio().min(14.0)),
                Uniform::new("u_exp", exponente_esquina()),
                Uniform::new("u_fondo", pm(t.surface_raised)),
                Uniform::new("u_linea", pm(t.border)),
                Uniform::new("u_trazo", DIRECCION.direction().edge),
                Uniform::new("u_sombra", pm(t.depth)),
                Uniform::new("u_difuso", SOMBRA as f32),
                Uniform::new("u_sombra_y", SOMBRA_Y as f32),
                Uniform::new("u_ind", [0.0f32; 4]),
                Uniform::new("u_ind_fondo", [0.0f32; 4]),
                Uniform::new("u_ind_linea", [0.0f32; 4]),
                Uniform::new("u_hov", [0.0f32; 4]),
                Uniform::new("u_hov_fondo", [0.0f32; 4]),
                Uniform::new("u_inicio", [0.0, 0.0, -1.0, 0.0f32]),
                Uniform::new("u_acento", pm(t.accent)),
            ];
            self.panel = Some(PixelShaderElement::new(self.programa_panel.clone(), lienzo, None, 1.0, u, Kind::Unspecified));
            self.celdas = celdas(p)
                .into_iter()
                .map(|(z, r)| {
                    let e = PixelShaderElement::new(self.programa_celda.clone(), r, None, 1.0, Self::uniformes_celda(false), Kind::Unspecified);
                    (z, false, e)
                })
                .collect();
            self.ultimo_panel = Some(p);
        }
        // Solo las celdas cuyo hover cambió se actualizan (y se dañan).
        for (z, hover, e) in &mut self.celdas {
            let h = menu.hover == Some(*z);
            if *hover != h {
                *hover = h;
                e.update_uniforms(Self::uniformes_celda(h));
            }
        }
        let mut capa: Vec<ElementoNex> = self
            .celdas
            .iter()
            .map(|(_, _, e)| ElementoNex::Ventana(ElementoVentana::Marco(e.clone())))
            .collect();
        if let Some(panel) = &self.panel {
            capa.push(ElementoNex::Ventana(ElementoVentana::Marco(panel.clone())));
        }
        salida.splice(0..0, capa);
    }
}
