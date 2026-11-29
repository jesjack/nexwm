//! Acople de ventanas: maximizar, mitades, cuartos, tercios y dos tercios.
//!
//! Se acopla arrastrando la ventana a un borde o esquina (con vista previa) o
//! con Super + flechas (también Ctrl + Alt + flechas, para teclados sin Super).
//! Las ventanas acopladas dejan entre sí el `gap` de la dirección NexFluid;
//! maximizar ocupa toda la salida.

use std::{cell::RefCell, time::Instant};

use smithay::{
    desktop::Window,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    utils::{Logical, Point, Rectangle},
};

use crate::{
    animacion::AnimVentana,
    decoracion,
    estilo::{ALTO_TITULO, BORDE, DIRECCION},
    state::NexWm,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZonaAcople {
    Max,
    Izq,
    Der,
    Arriba,
    Abajo,
    SupIzq,
    SupDer,
    InfIzq,
    InfDer,
    TercioIzq,
    TercioCentro,
    TercioDer,
    DosTerciosIzq,
    DosTerciosDer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flecha {
    Izq,
    Der,
    Arriba,
    Abajo,
}

impl ZonaAcople {
    /// Fracciones de la salida: (x0, x1, y0, y1).
    fn fracciones(self) -> (f64, f64, f64, f64) {
        use ZonaAcople::*;
        const T: f64 = 1.0 / 3.0;
        match self {
            Max => (0.0, 1.0, 0.0, 1.0),
            Izq => (0.0, 0.5, 0.0, 1.0),
            Der => (0.5, 1.0, 0.0, 1.0),
            Arriba => (0.0, 1.0, 0.0, 0.5),
            Abajo => (0.0, 1.0, 0.5, 1.0),
            SupIzq => (0.0, 0.5, 0.0, 0.5),
            SupDer => (0.5, 1.0, 0.0, 0.5),
            InfIzq => (0.0, 0.5, 0.5, 1.0),
            InfDer => (0.5, 1.0, 0.5, 1.0),
            TercioIzq => (0.0, T, 0.0, 1.0),
            TercioCentro => (T, 2.0 * T, 0.0, 1.0),
            TercioDer => (2.0 * T, 1.0, 0.0, 1.0),
            DosTerciosIzq => (0.0, 2.0 * T, 0.0, 1.0),
            DosTerciosDer => (T, 1.0, 0.0, 1.0),
        }
    }

    /// Rectángulo del **marco** (exterior) de la zona dentro de `salida`.
    pub fn marco(self, salida: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
        let (x0, x1, y0, y1) = self.fracciones();
        let g = if self == ZonaAcople::Max { 0.0 } else { DIRECCION.direction().gap as f64 };
        // Medio gap entre ventanas vecinas y gap completo contra el borde de la salida.
        let lado = |borde: bool| if borde { g } else { g / 2.0 };
        let (w, h) = (salida.size.w as f64, salida.size.h as f64);
        let izq = x0 * w + lado(x0 == 0.0);
        let der = x1 * w - lado(x1 == 1.0);
        let arr = y0 * h + lado(y0 == 0.0);
        let aba = y1 * h - lado(y1 == 1.0);
        Rectangle::new(
            (salida.loc.x + izq.round() as i32, salida.loc.y + arr.round() as i32).into(),
            ((der - izq).round() as i32, (aba - arr).round() as i32).into(),
        )
    }

    /// Siguiente zona al pulsar una flecha (como en Windows, más ciclo de anchos).
    pub fn con_flecha(actual: Option<ZonaAcople>, f: Flecha) -> Option<ZonaAcople> {
        use ZonaAcople::*;
        Some(match (actual, f) {
            // ← / →: mitad, y si ya está en ese lado, ciclo de anchos ½ → ⅓ → ⅔.
            (Some(Izq), Flecha::Izq) => TercioIzq,
            (Some(TercioIzq), Flecha::Izq) => DosTerciosIzq,
            (Some(DosTerciosIzq), Flecha::Izq) => Izq,
            (Some(Der), Flecha::Der) => TercioDer,
            (Some(TercioDer), Flecha::Der) => DosTerciosDer,
            (Some(DosTerciosDer), Flecha::Der) => Der,
            (Some(SupDer), Flecha::Izq) => SupIzq,
            (Some(InfDer), Flecha::Izq) => InfIzq,
            (Some(SupIzq), Flecha::Der) => SupDer,
            (Some(InfIzq), Flecha::Der) => InfDer,
            // Tercios: de un lado al centro y del centro al otro lado.
            (Some(TercioIzq), Flecha::Der) => TercioCentro,
            (Some(TercioDer), Flecha::Izq) => TercioCentro,
            (Some(TercioCentro), Flecha::Izq) => TercioIzq,
            (Some(TercioCentro), Flecha::Der) => TercioDer,
            // La flecha contraria a una mitad restaura, como en Windows.
            (Some(Der | DosTerciosDer), Flecha::Izq) => return None,
            (Some(Izq | DosTerciosIzq), Flecha::Der) => return None,
            (_, Flecha::Izq) => Izq,
            (_, Flecha::Der) => Der,
            // ↑: de una mitad lateral al cuarto superior; desde abajo, vuelve a la mitad.
            (Some(Izq | TercioIzq | DosTerciosIzq), Flecha::Arriba) => SupIzq,
            (Some(Der | TercioDer | DosTerciosDer), Flecha::Arriba) => SupDer,
            (Some(InfIzq), Flecha::Arriba) => Izq,
            (Some(InfDer), Flecha::Arriba) => Der,
            (Some(Abajo), Flecha::Arriba) => return None,
            (_, Flecha::Arriba) => Max,
            // ↓: de una mitad lateral al cuarto inferior; desde arriba, vuelve a la mitad.
            (Some(Izq | TercioIzq | DosTerciosIzq), Flecha::Abajo) => InfIzq,
            (Some(Der | TercioDer | DosTerciosDer), Flecha::Abajo) => InfDer,
            (Some(SupIzq), Flecha::Abajo) => Izq,
            (Some(SupDer), Flecha::Abajo) => Der,
            (None, Flecha::Abajo) => Abajo,
            // Max, Arriba, Abajo, TercioCentro + ↓ → restaurar.
            (Some(_), Flecha::Abajo) => return None,
        })
    }
}

/// Zona según dónde está el puntero al arrastrar una ventana (bordes y esquinas).
pub fn zona_por_borde(salida: Rectangle<i32, Logical>, p: Point<f64, Logical>) -> Option<ZonaAcople> {
    use ZonaAcople::*;
    // Umbral generoso: en una pantalla táctil es difícil llegar al último píxel.
    const UMBRAL: f64 = 18.0;
    let s = salida.to_f64();
    let (x, y) = (p.x - s.loc.x, p.y - s.loc.y);
    let (w, h) = (s.size.w, s.size.h);
    let esquina_x = (w / 6.0).min(180.0);
    let esquina_y = (h / 6.0).min(180.0);
    let (izq, der) = (x < UMBRAL, x > w - UMBRAL);
    let (arr, aba) = (y < UMBRAL, y > h - UMBRAL);
    Some(if arr {
        if x < esquina_x {
            SupIzq
        } else if x > w - esquina_x {
            SupDer
        } else {
            Max
        }
    } else if izq {
        if y < esquina_y {
            SupIzq
        } else if y > h - esquina_y {
            InfIzq
        } else {
            Izq
        }
    } else if der {
        if y < esquina_y {
            SupDer
        } else if y > h - esquina_y {
            InfDer
        } else {
            Der
        }
    } else if aba {
        if x < esquina_x {
            InfIzq
        } else if x > w - esquina_x {
            InfDer
        } else {
            return None;
        }
    } else {
        return None;
    })
}

/// Estado de acople de una ventana.
#[derive(Debug, Default, Clone, Copy)]
pub struct Acople {
    pub zona: Option<ZonaAcople>,
    /// Contenido antes de acoplar, para restaurar.
    pub restaurar: Option<Rectangle<i32, Logical>>,
}

pub fn acople(window: &Window) -> Acople {
    window
        .user_data()
        .get::<RefCell<Acople>>()
        .map(|a| *a.borrow())
        .unwrap_or_default()
}

fn guardar(window: &Window, a: Acople) {
    window.user_data().insert_if_missing(|| RefCell::new(Acople::default()));
    *window.user_data().get::<RefCell<Acople>>().unwrap().borrow_mut() = a;
}

/// Desplaza visualmente la ventana desde donde estaba: el resorte `surface`
/// la lleva a su sitio nuevo en vez de saltar.
fn deslizar(window: &Window, antes: Point<i32, Logical>, despues: Point<i32, Logical>) {
    if let Some(anim) = window.user_data().get::<RefCell<AnimVentana>>() {
        let ahora = Instant::now();
        let mut a = anim.borrow_mut();
        a.dx.empujar((antes.x - despues.x) as f32, ahora);
        a.dy.empujar((antes.y - despues.y) as f32, ahora);
    }
}

impl NexWm {
    fn salida(&self) -> Option<Rectangle<i32, Logical>> {
        self.space.outputs().next().and_then(|o| self.space.output_geometry(o))
    }

    /// Lleva `window` a la zona `zona` (o la restaura con `None`).
    pub fn acoplar(&mut self, window: &Window, zona: Option<ZonaAcople>) {
        let (Some(toplevel), Some(salida), Some(actual)) = (window.toplevel(), self.salida(), self.contenido(window)) else {
            return;
        };
        let mut a = acople(window);
        let destino = match zona {
            Some(z) => {
                if a.zona.is_none() {
                    a.restaurar = Some(actual);
                }
                let m = z.marco(salida);
                if decoracion::tiene_marco(window) {
                    Rectangle::new(
                        (m.loc.x + BORDE, m.loc.y + BORDE + ALTO_TITULO).into(),
                        (m.size.w - 2 * BORDE, m.size.h - 2 * BORDE - ALTO_TITULO).into(),
                    )
                } else {
                    m
                }
            }
            None => a.restaurar.take().unwrap_or_else(|| {
                Rectangle::new((salida.loc.x + 48, salida.loc.y + 48 + ALTO_TITULO).into(), (640, 420).into())
            }),
        };
        a.zona = zona;
        guardar(window, a);

        toplevel.with_pending_state(|s| {
            for t in [
                xdg_toplevel::State::Maximized,
                xdg_toplevel::State::TiledLeft,
                xdg_toplevel::State::TiledRight,
                xdg_toplevel::State::TiledTop,
                xdg_toplevel::State::TiledBottom,
            ] {
                s.states.unset(t);
            }
            match zona {
                Some(ZonaAcople::Max) => {
                    s.states.set(xdg_toplevel::State::Maximized);
                }
                // Acoplada: cada lado toca el borde de la salida o a una vecina.
                Some(_) => {
                    for t in [
                        xdg_toplevel::State::TiledLeft,
                        xdg_toplevel::State::TiledRight,
                        xdg_toplevel::State::TiledTop,
                        xdg_toplevel::State::TiledBottom,
                    ] {
                        s.states.set(t);
                    }
                }
                None => {}
            }
            s.size = Some(destino.size);
        });
        deslizar(window, actual.loc, destino.loc);
        self.space.map_element(window.clone(), destino.loc, true);
        toplevel.send_pending_configure();
        self.schedule_redraw();
    }

    pub fn alternar_maximizar(&mut self, window: &Window) {
        let zona = if acople(window).zona == Some(ZonaAcople::Max) { None } else { Some(ZonaAcople::Max) };
        self.acoplar(window, zona);
    }

    /// Super/Ctrl+Alt + flecha sobre la ventana con el foco.
    pub fn acople_teclado(&mut self, f: Flecha) {
        let Some(foco) = self.seat.get_keyboard().and_then(|k| k.current_focus()) else { return };
        let Some(window) = self.ventana_de(&foco) else { return };
        let siguiente = ZonaAcople::con_flecha(acople(&window).zona, f);
        if siguiente != acople(&window).zona {
            self.acoplar(&window, siguiente);
        }
    }

    /// Al empezar a arrastrar una ventana acoplada: recupera su tamaño anterior y
    /// la recoloca para que el puntero quede en la misma proporción de la barra.
    /// Devuelve la nueva posición del contenido.
    pub fn desacoplar_al_arrastrar(&mut self, window: &Window, puntero: Point<f64, Logical>) -> Option<Point<i32, Logical>> {
        let a = acople(window);
        a.zona?;
        let actual = self.contenido(window)?;
        let previo = a.restaurar?;
        let frac = ((puntero.x - actual.loc.x as f64) / actual.size.w.max(1) as f64).clamp(0.0, 1.0);
        let x = puntero.x - frac * previo.size.w as f64;
        let loc = Point::from((x.round() as i32, actual.loc.y));
        // Restaurar con el tamaño de antes pero aquí, bajo el puntero.
        guardar(
            window,
            Acople {
                restaurar: Some(Rectangle::new(loc, previo.size)),
                ..a
            },
        );
        self.acoplar(window, None);
        // Arrastrando no hay deslizamiento: la ventana va pegada al dedo.
        if let Some(anim) = window.user_data().get::<RefCell<AnimVentana>>() {
            let mut a = anim.borrow_mut();
            a.dx.detener();
            a.dy.detener();
        }
        Some(loc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn salida() -> Rectangle<i32, Logical> {
        Rectangle::new((0, 0).into(), (1200, 800).into())
    }

    #[test]
    fn mitades_con_gap() {
        let g = DIRECCION.direction().gap as i32;
        let i = ZonaAcople::Izq.marco(salida());
        let d = ZonaAcople::Der.marco(salida());
        assert_eq!(i.loc.x, g);
        assert_eq!(d.loc.x + d.size.w, 1200 - g);
        // Entre las dos mitades queda exactamente un gap.
        assert_eq!(d.loc.x - (i.loc.x + i.size.w), g);
        assert_eq!(ZonaAcople::Max.marco(salida()), salida());
    }

    #[test]
    fn flechas_como_windows() {
        use ZonaAcople::*;
        assert_eq!(ZonaAcople::con_flecha(None, Flecha::Izq), Some(Izq));
        assert_eq!(ZonaAcople::con_flecha(Some(Izq), Flecha::Arriba), Some(SupIzq));
        assert_eq!(ZonaAcople::con_flecha(Some(SupIzq), Flecha::Der), Some(SupDer));
        assert_eq!(ZonaAcople::con_flecha(None, Flecha::Arriba), Some(Max));
        assert_eq!(ZonaAcople::con_flecha(Some(Max), Flecha::Abajo), None);
        assert_eq!(ZonaAcople::con_flecha(Some(Izq), Flecha::Izq), Some(TercioIzq));
        assert_eq!(ZonaAcople::con_flecha(Some(TercioIzq), Flecha::Der), Some(TercioCentro));
        assert_eq!(ZonaAcople::con_flecha(Some(Der), Flecha::Izq), None);
    }

    #[test]
    fn bordes_y_esquinas() {
        let s = salida();
        assert_eq!(zona_por_borde(s, (5.0, 400.0).into()), Some(ZonaAcople::Izq));
        assert_eq!(zona_por_borde(s, (600.0, 3.0).into()), Some(ZonaAcople::Max));
        assert_eq!(zona_por_borde(s, (5.0, 5.0).into()), Some(ZonaAcople::SupIzq));
        assert_eq!(zona_por_borde(s, (1195.0, 790.0).into()), Some(ZonaAcople::InfDer));
        assert_eq!(zona_por_borde(s, (600.0, 400.0).into()), None);
    }
}
