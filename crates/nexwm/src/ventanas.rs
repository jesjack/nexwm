//! Gestión de ventanas: orden de apertura, minimizar/activar, foco y área útil.

use std::{cell::RefCell, time::Instant};

use smithay::{
    desktop::Window,
    wayland::shell::xdg::ToplevelSurface,
    utils::{Logical, Point, Rectangle, SERIAL_COUNTER},
};

use crate::{animacion::AnimVentana, barra, state::NexWm};

/// Última posición de una ventana antes de minimizarla.
struct UltimaPos(Point<i32, Logical>);

impl NexWm {
    /// Salida completa (la única, de momento).
    pub fn salida(&self) -> Option<Rectangle<i32, Logical>> {
        self.space.outputs().next().and_then(|o| self.space.output_geometry(o))
    }

    /// Salida menos la barra: lo que pueden ocupar las ventanas maximizadas o acopladas.
    pub fn area_util(&self) -> Option<Rectangle<i32, Logical>> {
        let s = self.salida()?;
        let reservado = barra::reservado();
        Some(Rectangle::new(s.loc, (s.size.w, s.size.h - reservado).into()))
    }

    pub fn esta_minimizada(&self, window: &Window) -> bool {
        self.minimizadas.contains(window)
    }

    pub fn enfocada(&self) -> Option<Window> {
        let foco = self.seat.get_keyboard()?.current_focus()?;
        self.ventana_de(&foco)
    }

    pub fn enfocar(&mut self, window: Option<&Window>) {
        let surface = window.and_then(|w| w.toplevel()).map(|t| t.wl_surface().clone());
        if let Some(w) = window {
            self.space.raise_element(w, true);
        }
        if let Some(teclado) = self.seat.get_keyboard() {
            teclado.set_focus(self, surface, SERIAL_COUNTER.next_serial());
        }
        self.space.elements().for_each(|w| {
            if let Some(t) = w.toplevel() {
                t.send_pending_configure();
            }
        });
        self.schedule_redraw();
    }

    /// Da el foco a la ventana visible de más arriba (tras cerrar o minimizar).
    pub fn enfocar_superior(&mut self) {
        let arriba = self.space.elements().last().cloned();
        self.enfocar(arriba.as_ref());
    }

    pub fn minimizar(&mut self, window: &Window) {
        if self.esta_minimizada(window) {
            return;
        }
        if let Some(loc) = self.space.element_location(window) {
            window.user_data().insert_if_missing(|| RefCell::new(UltimaPos(loc)));
            window.user_data().get::<RefCell<UltimaPos>>().unwrap().borrow_mut().0 = loc;
        }
        self.space.unmap_elem(window);
        self.minimizadas.push(window.clone());
        if self.hover.as_ref().is_some_and(|(w, _)| w == window) {
            self.hover = None;
        }
        self.enfocar_superior();
    }

    /// Trae la ventana al frente con el foco (restaurándola si estaba minimizada).
    pub fn activar(&mut self, window: &Window) {
        if let Some(i) = self.minimizadas.iter().position(|w| w == window) {
            self.minimizadas.remove(i);
            let loc = window
                .user_data()
                .get::<RefCell<UltimaPos>>()
                .map(|p| p.borrow().0)
                .unwrap_or_default();
            self.space.map_element(window.clone(), loc, true);
            // Vuelve a emerger con la animación de aparición.
            if let Some(anim) = window.user_data().get::<RefCell<AnimVentana>>() {
                let mut a = anim.borrow_mut();
                a.aparicion.fijar(0.0);
                a.aparicion.ir_a(1.0, Instant::now());
            }
        }
        self.enfocar(Some(window));
    }

    /// Clic en la barra: activa la ventana, o la minimiza si ya era la activa.
    pub fn alternar_desde_barra(&mut self, window: &Window) {
        let activa = self.enfocada().as_ref() == Some(window) && !self.esta_minimizada(window);
        if activa {
            self.minimizar(window);
        } else {
            self.activar(window);
        }
    }

    /// Una ventana se cerró: sacarla del espacio y de las listas, y pasar el foco.
    pub fn ventana_cerrada(&mut self, toplevel: &ToplevelSurface) {
        let es = |w: &Window| w.toplevel() == Some(toplevel);
        let tenia_foco = self.enfocada().as_ref().is_some_and(es);
        if let Some(w) = self.ventanas.iter().find(|w| es(w)).cloned() {
            self.space.unmap_elem(&w);
        }
        self.ventanas.retain(|w| !es(w));
        self.minimizadas.retain(|w| !es(w));
        if self.hover.as_ref().is_some_and(|(w, _)| es(w)) {
            self.hover = None;
        }
        if self.arrastrando.as_ref().is_some_and(es) {
            self.arrastrando = None;
            self.vista_previa = None;
        }
        if tenia_foco || self.enfocada().is_none() {
            self.enfocar_superior();
        }
        self.schedule_redraw();
    }
}
