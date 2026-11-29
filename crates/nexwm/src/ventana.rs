//! Operaciones sobre una ventana, sea Wayland nativa (xdg_toplevel) o X11 (Xwayland).
//!
//! El resto de NexWM habla con las ventanas a través de esta extensión y no tiene
//! que saber de qué tipo son.

use smithay::{
    desktop::Window,
    reexports::{
        wayland_protocols::xdg::{
            decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as ModoDecoracion,
            shell::server::xdg_toplevel,
        },
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Rectangle, Size},
    wayland::{
        compositor::with_states,
        seat::WaylandFocus,
        shell::xdg::{SurfaceCachedState, XdgToplevelSurfaceData},
    },
};

pub trait VentanaExt {
    /// Superficie Wayland (en X11, la asociada por Xwayland; puede tardar en existir).
    fn superficie(&self) -> Option<WlSurface>;
    fn es_superficie(&self, s: &WlSurface) -> bool {
        self.superficie().as_ref() == Some(s)
    }
    fn cerrar(&self);
    fn titulo(&self) -> String;
    /// ¿Dibuja NexWM su marco? (decoración de servidor aceptada, o X11 sin decoración propia).
    fn tiene_marco(&self) -> bool;
    fn maximizada(&self) -> bool;
    /// Pide el tamaño (y en X11 la posición) del contenido y el estado de acople.
    fn configurar(&self, rect: Rectangle<i32, Logical>, maximizada: bool, acoplada: bool);
    /// Envía al cliente lo pendiente (foco, estados). En X11 no hace falta.
    fn enviar_pendiente(&self);
    /// Tamaño mínimo y máximo que acepta el cliente (0 = sin límite).
    fn limites(&self) -> (Size<i32, Logical>, Size<i32, Logical>);
    /// Estado «redimensionando» (solo xdg lo usa).
    fn redimensionando(&self, si: bool);
}

impl VentanaExt for Window {
    fn superficie(&self) -> Option<WlSurface> {
        self.wl_surface().map(|s| s.into_owned())
    }

    fn cerrar(&self) {
        if let Some(t) = self.toplevel() {
            t.send_close();
        } else if let Some(x) = self.x11_surface() {
            let _ = x.close();
        }
    }

    fn titulo(&self) -> String {
        if let Some(t) = self.toplevel() {
            return with_states(t.wl_surface(), |s| {
                s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| {
                    let d = d.lock().unwrap();
                    d.title.clone().or_else(|| d.app_id.clone())
                })
            })
            .unwrap_or_default();
        }
        self.x11_surface()
            .map(|x| {
                let t = x.title();
                if t.is_empty() {
                    x.class()
                } else {
                    t
                }
            })
            .unwrap_or_default()
    }

    fn tiene_marco(&self) -> bool {
        if let Some(t) = self.toplevel() {
            return t.current_state().decoration_mode == Some(ModoDecoracion::ServerSide);
        }
        self.x11_surface()
            .is_some_and(|x| !x.is_override_redirect() && !x.is_decorated())
    }

    fn maximizada(&self) -> bool {
        if let Some(t) = self.toplevel() {
            return t.current_state().states.contains(xdg_toplevel::State::Maximized);
        }
        self.x11_surface().is_some_and(|x| x.is_maximized())
    }

    fn configurar(&self, rect: Rectangle<i32, Logical>, maximizada: bool, acoplada: bool) {
        if let Some(t) = self.toplevel() {
            t.with_pending_state(|s| {
                use xdg_toplevel::State::*;
                for e in [Maximized, TiledLeft, TiledRight, TiledTop, TiledBottom] {
                    s.states.unset(e);
                }
                if maximizada {
                    s.states.set(Maximized);
                } else if acoplada {
                    for e in [TiledLeft, TiledRight, TiledTop, TiledBottom] {
                        s.states.set(e);
                    }
                }
                s.size = Some(rect.size);
            });
            t.send_pending_configure();
        } else if let Some(x) = self.x11_surface() {
            let _ = x.set_maximized(maximizada);
            let _ = x.configure(Some(rect));
        }
    }

    fn enviar_pendiente(&self) {
        if let Some(t) = self.toplevel() {
            t.send_pending_configure();
        }
    }

    fn limites(&self) -> (Size<i32, Logical>, Size<i32, Logical>) {
        if let Some(t) = self.toplevel() {
            return with_states(t.wl_surface(), |s| {
                let mut g = s.cached_state.get::<SurfaceCachedState>();
                let d = g.current();
                (d.min_size, d.max_size)
            });
        }
        self.x11_surface()
            .map(|x| (x.min_size().unwrap_or_default(), x.max_size().unwrap_or_default()))
            .unwrap_or_default()
    }

    fn redimensionando(&self, si: bool) {
        if let Some(t) = self.toplevel() {
            t.with_pending_state(|s| {
                if si {
                    s.states.set(xdg_toplevel::State::Resizing);
                } else {
                    s.states.unset(xdg_toplevel::State::Resizing);
                }
            });
        }
    }
}
