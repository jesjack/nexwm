//! Xwayland: apps que solo hablan X11 dentro de NexWM.
//!
//! Las ventanas X11 normales se tratan como las nativas (barra, cascada, marco
//! NexFluid, acople); los menús y tooltips (override-redirect) van tal cual.
//! Se puede desactivar con `xwayland = false` en config.toml.

use std::process::Stdio;

use smithay::{
    desktop::Window,
    input::pointer::{Focus, GrabStartData},
    utils::{Logical, Rectangle, SERIAL_COUNTER},
    wayland::xwayland_shell::{XWaylandShellHandler, XWaylandShellState},
    xwayland::{
        xwm::{Reorder, ResizeEdge as X11ResizeEdge, XwmId},
        X11Surface, X11Wm, XWayland, XWaylandEvent, XwmHandler,
    },
};

use crate::{
    estilo::{ALTO_TITULO, BORDE},
    grabs::{resize_grab::ResizeEdge, MoveSurfaceGrab, ResizeSurfaceGrab},
    ventana::VentanaExt,
    NexWm,
};

/// Número de display X de Xwayland, para lanzar apps X11 (`DISPLAY=:N`).
pub static DISPLAY_X: std::sync::OnceLock<u32> = std::sync::OnceLock::new();

impl NexWm {
    pub fn iniciar_xwayland(&mut self) {
        if !crate::config::config().xwayland {
            return;
        }
        // En modo anidado, nunca el display del anfitrión: se busca a partir del siguiente.
        let anfitrion = std::env::var("DISPLAY")
            .ok()
            .and_then(|d| d.trim_start_matches(':').split('.').next()?.parse::<u32>().ok());
        let candidatos: Vec<Option<u32>> = match anfitrion {
            Some(n) => (n + 1..n + 9).map(Some).collect(),
            None => vec![None],
        };
        let mut lanzado = None;
        for numero in candidatos {
            match XWayland::spawn(
                &self.display_handle,
                numero,
                std::iter::empty::<(String, String)>(),
                true,
                Stdio::null(),
                // Sus errores, al log de NexWM: si no arranca, ahí se ve por qué.
                Stdio::inherit(),
                |_| (),
            ) {
                Ok(x) => {
                    lanzado = Some(x);
                    break;
                }
                Err(e) => tracing::debug!(%e, ?numero, "display X ocupado, pruebo el siguiente"),
            }
        }
        let Some((xwayland, cliente)) = lanzado else {
            tracing::warn!("Xwayland no está disponible: las apps solo X11 no abrirán");
            return;
        };
        let r = self.handle.insert_source(xwayland, move |evento, _, st: &mut NexWm| match evento {
            XWaylandEvent::Ready { x11_socket, display_number } => {
                match X11Wm::start_wm(st.handle.clone(), x11_socket, cliente.clone()) {
                    Ok(wm) => {
                        st.xwm = Some(wm);
                        let _ = DISPLAY_X.set(display_number);
                        tracing::info!(display = display_number, "Xwayland listo");
                    }
                    Err(e) => tracing::warn!(%e, "no se pudo iniciar el gestor de ventanas X11"),
                }
            }
            XWaylandEvent::Error => tracing::warn!("Xwayland terminó con un error"),
        });
        if let Err(e) = r {
            tracing::warn!(%e, "no se pudo registrar Xwayland en el bucle");
        }
    }

    fn ventana_x11(&self, x: &X11Surface) -> Option<Window> {
        self.space
            .elements()
            .chain(self.minimizadas.iter())
            .find(|w| w.x11_surface() == Some(x))
            .cloned()
    }

    fn inicio_arrastre(&self) -> Option<GrabStartData<NexWm>> {
        let p = self.seat.get_pointer()?;
        Some(GrabStartData {
            focus: None,
            button: 0x110,
            location: p.current_location(),
        })
    }
}

impl XWaylandShellHandler for NexWm {
    fn xwayland_shell_state(&mut self) -> &mut XWaylandShellState {
        &mut self.xwayland_shell_state
    }
}
smithay::delegate_xwayland_shell!(NexWm);

impl XwmHandler for NexWm {
    fn xwm_state(&mut self, _xwm: XwmId) -> &mut X11Wm {
        self.xwm.as_mut().expect("gestor X11 sin iniciar")
    }

    fn new_window(&mut self, _xwm: XwmId, _window: X11Surface) {}
    fn new_override_redirect_window(&mut self, _xwm: XwmId, _window: X11Surface) {}

    fn map_window_request(&mut self, _xwm: XwmId, x: X11Surface) {
        let _ = x.set_mapped(true);
        let w = Window::new_x11_window(x.clone());
        self.ventanas.push(w.clone());
        // Cascada, como las nativas; dejando sitio para el marco si lo lleva.
        let n = self.space.elements().count() as i32 % 8;
        let (b, t) = if w.tiene_marco() { (BORDE, ALTO_TITULO) } else { (0, 0) };
        let loc = (b + 32 + 36 * n, b + t + 32 + 36 * n).into();
        self.space.map_element(w.clone(), loc, true);
        let _ = x.configure(Some(Rectangle::new(loc, x.geometry().size)));
        // El foco llega cuando Xwayland asocie su superficie Wayland (primer commit).
        self.foco_pendiente = Some(w);
        self.schedule_redraw();
    }

    fn mapped_override_redirect_window(&mut self, _xwm: XwmId, x: X11Surface) {
        // Menús, tooltips, desplegables: donde el cliente diga, sin marco ni barra.
        let loc = x.geometry().loc;
        self.space.map_element(Window::new_x11_window(x), loc, true);
        self.schedule_redraw();
    }

    fn unmapped_window(&mut self, _xwm: XwmId, x: X11Surface) {
        if let Some(w) = self.ventana_x11(&x) {
            if x.is_override_redirect() {
                self.space.unmap_elem(&w);
            } else {
                self.ventana_cerrada(&w);
            }
        }
        if !x.is_override_redirect() {
            let _ = x.set_mapped(false);
        }
        self.schedule_redraw();
    }

    fn destroyed_window(&mut self, _xwm: XwmId, x: X11Surface) {
        if let Some(w) = self.ventanas.iter().find(|w| w.x11_surface() == Some(&x)).cloned() {
            self.ventana_cerrada(&w);
        }
    }

    fn configure_request(
        &mut self,
        _xwm: XwmId,
        x: X11Surface,
        px: Option<i32>,
        py: Option<i32>,
        w: Option<u32>,
        h: Option<u32>,
        _reorder: Option<Reorder>,
    ) {
        let mut geo = x.geometry();
        // Ya gestionada: se acepta el tamaño, la posición la decide NexWM.
        let gestionada = self.ventana_x11(&x).is_some();
        if !gestionada {
            if let Some(px) = px {
                geo.loc.x = px;
            }
            if let Some(py) = py {
                geo.loc.y = py;
            }
        }
        if let Some(w) = w {
            geo.size.w = w as i32;
        }
        if let Some(h) = h {
            geo.size.h = h as i32;
        }
        let _ = x.configure(geo);
    }

    fn configure_notify(&mut self, _xwm: XwmId, x: X11Surface, geometria: Rectangle<i32, Logical>, _above: Option<u32>) {
        // Solo los override-redirect se colocan solos.
        if x.is_override_redirect() {
            if let Some(w) = self.ventana_x11(&x) {
                self.space.map_element(w, geometria.loc, false);
                self.schedule_redraw();
            }
        }
    }

    fn maximize_request(&mut self, _xwm: XwmId, x: X11Surface) {
        if let Some(w) = self.ventana_x11(&x) {
            if !w.maximizada() {
                self.alternar_maximizar(&w);
            }
        }
    }

    fn unmaximize_request(&mut self, _xwm: XwmId, x: X11Surface) {
        if let Some(w) = self.ventana_x11(&x) {
            if w.maximizada() {
                self.alternar_maximizar(&w);
            }
        }
    }

    fn minimize_request(&mut self, _xwm: XwmId, x: X11Surface) {
        if let Some(w) = self.ventana_x11(&x) {
            self.minimizar(&w);
        }
    }

    fn resize_request(&mut self, _xwm: XwmId, x: X11Surface, _button: u32, borde: X11ResizeEdge) {
        let (Some(w), Some(inicio)) = (self.ventana_x11(&x), self.inicio_arrastre()) else { return };
        let Some(rect) = self.contenido(&w) else { return };
        let bordes = match borde {
            X11ResizeEdge::Top => ResizeEdge::TOP,
            X11ResizeEdge::Bottom => ResizeEdge::BOTTOM,
            X11ResizeEdge::Left => ResizeEdge::LEFT,
            X11ResizeEdge::Right => ResizeEdge::RIGHT,
            X11ResizeEdge::TopLeft => ResizeEdge::TOP_LEFT,
            X11ResizeEdge::TopRight => ResizeEdge::TOP_RIGHT,
            X11ResizeEdge::BottomLeft => ResizeEdge::BOTTOM_LEFT,
            X11ResizeEdge::BottomRight => ResizeEdge::BOTTOM_RIGHT,
        };
        let grab = ResizeSurfaceGrab::start(inicio, w, bordes, rect);
        if let Some(p) = self.seat.get_pointer() {
            p.set_grab(self, grab, SERIAL_COUNTER.next_serial(), Focus::Clear);
        }
    }

    fn move_request(&mut self, _xwm: XwmId, x: X11Surface, _button: u32) {
        let (Some(w), Some(inicio)) = (self.ventana_x11(&x), self.inicio_arrastre()) else { return };
        let Some(loc) = self.space.element_location(&w) else { return };
        let grab = MoveSurfaceGrab::new(inicio, w, loc);
        if let Some(p) = self.seat.get_pointer() {
            p.set_grab(self, grab, SERIAL_COUNTER.next_serial(), Focus::Clear);
        }
    }
}
