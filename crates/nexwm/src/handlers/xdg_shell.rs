use crate::ventana::VentanaExt;
use smithay::{
    delegate_xdg_decoration, delegate_xdg_shell,
    desktop::{find_popup_root_surface, get_popup_toplevel_coords, PopupKind, PopupManager, Space, Window},
    input::{
        pointer::{Focus, GrabStartData as PointerGrabStartData},
        Seat,
    },
    reexports::{
        wayland_protocols::xdg::{
            decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as ModoDecoracion,
            shell::server::xdg_toplevel,
        },
        wayland_server::{
            protocol::{wl_seat, wl_surface::WlSurface},
            Resource,
        },
    },
    utils::{Rectangle, Serial},
    wayland::{
        compositor::with_states,
        shell::xdg::{
            decoration::XdgDecorationHandler, PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
            XdgToplevelSurfaceData,
        },
    },
};

use crate::{
    estilo::{ALTO_TITULO, BORDE},
    grabs::{MoveSurfaceGrab, ResizeSurfaceGrab},
    NexWm,
};

impl XdgShellHandler for NexWm {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        // Pedir decoraciones de servidor desde el primer configure.
        surface.with_pending_state(|s| s.decoration_mode = Some(ModoDecoracion::ServerSide));
        let wl_surface = surface.wl_surface().clone();
        let window = Window::new_wayland_window(surface);
        self.ventanas.push(window.clone());
        // Cascada: cada ventana nueva un poco más abajo y a la derecha, con su barra visible.
        let n = self.space.elements().count() as i32 % 8;
        let loc = (BORDE + 32 + 36 * n, BORDE + ALTO_TITULO + 32 + 36 * n);
        tracing::debug!(n, ?loc, "ventana nueva");
        self.space.map_element(window, loc, true);
        // La ventana nueva recibe el teclado (y su marco pasa a «enfocado» con su animación).
        if let Some(teclado) = self.seat.get_keyboard() {
            teclado.set_focus(self, Some(wl_surface), smithay::utils::SERIAL_COUNTER.next_serial());
        }
        self.schedule_redraw();
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        if let Some(w) = self.ventanas.iter().find(|w| w.toplevel() == Some(&surface)).cloned() {
            self.ventana_cerrada(&w);
        }
    }

    fn minimize_request(&mut self, surface: ToplevelSurface) {
        if let Some(w) = self.ventanas.iter().find(|w| w.toplevel() == Some(&surface)).cloned() {
            self.minimizar(&w);
        }
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        self.unconstrain_popup(&surface);
        let _ = self.popups.track_popup(PopupKind::Xdg(surface));
    }

    fn reposition_request(&mut self, surface: PopupSurface, positioner: PositionerState, token: u32) {
        surface.with_pending_state(|state| {
            let geometry = positioner.get_geometry();
            state.geometry = geometry;
            state.positioner = positioner;
        });
        self.unconstrain_popup(&surface);
        surface.send_repositioned(token);
    }

    fn move_request(&mut self, surface: ToplevelSurface, seat: wl_seat::WlSeat, serial: Serial) {
        let seat = Seat::from_resource(&seat).unwrap();

        let wl_surface = surface.wl_surface();

        if let Some(start_data) = check_grab(&seat, wl_surface, serial) {
            let pointer = seat.get_pointer().unwrap();

            // Si no está en el escritorio (p. ej. minimizada), no hay nada que mover.
            let Some(window) = self.space.elements().find(|w| w.es_superficie(wl_surface)).cloned() else {
                return;
            };
            let Some(initial_window_location) = self.space.element_location(&window) else {
                return;
            };

            let grab = MoveSurfaceGrab::new(start_data, window, initial_window_location);

            pointer.set_grab(self, grab, serial, Focus::Clear);
        }
    }

    fn resize_request(
        &mut self,
        surface: ToplevelSurface,
        seat: wl_seat::WlSeat,
        serial: Serial,
        edges: xdg_toplevel::ResizeEdge,
    ) {
        let seat = Seat::from_resource(&seat).unwrap();

        let wl_surface = surface.wl_surface();

        if let Some(start_data) = check_grab(&seat, wl_surface, serial) {
            let pointer = seat.get_pointer().unwrap();

            // Si no está en el escritorio (p. ej. minimizada), no hay nada que mover.
            let Some(window) = self.space.elements().find(|w| w.es_superficie(wl_surface)).cloned() else {
                return;
            };
            let Some(initial_window_location) = self.space.element_location(&window) else {
                return;
            };
            let initial_window_size = window.geometry().size;

            surface.with_pending_state(|state| {
                state.states.set(xdg_toplevel::State::Resizing);
            });

            surface.send_pending_configure();

            let grab = ResizeSurfaceGrab::start(
                start_data,
                window,
                edges.into(),
                Rectangle::new(initial_window_location, initial_window_size),
            );

            pointer.set_grab(self, grab, serial, Focus::Clear);
        }
    }

    fn maximize_request(&mut self, surface: ToplevelSurface) {
        if let Some(w) = self.ventana_de(surface.wl_surface()) {
            if !crate::decoracion::esta_maximizada(&w) {
                self.alternar_maximizar(&w);
            }
        }
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        if let Some(w) = self.ventana_de(surface.wl_surface()) {
            if crate::decoracion::esta_maximizada(&w) {
                self.alternar_maximizar(&w);
            }
        }
    }

    fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {
        // TODO popup grabs
    }
}

// Xdg Shell
delegate_xdg_shell!(NexWm);

impl NexWm {
    pub fn ventana_de(&self, surface: &WlSurface) -> Option<Window> {
        self.space
            .elements()
            .find(|w| w.es_superficie(surface))
            .cloned()
    }
}

// Decoraciones: NexWM siempre las dibuja él (lenguaje NexFluid uniforme).
impl XdgDecorationHandler for NexWm {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        forzar_servidor(&toplevel);
    }
    fn request_mode(&mut self, toplevel: ToplevelSurface, _mode: ModoDecoracion) {
        forzar_servidor(&toplevel);
    }
    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        forzar_servidor(&toplevel);
    }
}

fn forzar_servidor(toplevel: &ToplevelSurface) {
    toplevel.with_pending_state(|s| s.decoration_mode = Some(ModoDecoracion::ServerSide));
    if toplevel.is_initial_configure_sent() {
        toplevel.send_pending_configure();
    }
}

delegate_xdg_decoration!(NexWm);

fn check_grab(
    seat: &Seat<NexWm>,
    surface: &WlSurface,
    serial: Serial,
) -> Option<PointerGrabStartData<NexWm>> {
    let pointer = seat.get_pointer()?;

    // Check that this surface has a click grab.
    if !pointer.has_grab(serial) {
        return None;
    }

    let start_data = pointer.grab_start_data()?;

    let (focus, _) = start_data.focus.as_ref()?;
    // If the focus was for a different surface, ignore the request.
    if !focus.id().same_client_as(&surface.id()) {
        return None;
    }

    Some(start_data)
}

/// Should be called on `WlSurface::commit`
pub fn handle_commit(popups: &mut PopupManager, space: &Space<Window>, surface: &WlSurface) {
    // Handle toplevel commits.
    // Solo ventanas xdg: las X11 no tienen configure inicial de xdg.
    if let Some(t) = space
        .elements()
        .find(|w| w.es_superficie(surface))
        .and_then(|w| w.toplevel().cloned())
    {
        let initial_configure_sent = with_states(surface, |states| {
            states
                .data_map
                .get::<XdgToplevelSurfaceData>()
                .is_some_and(|d| d.lock().unwrap().initial_configure_sent)
        });
        if !initial_configure_sent {
            t.send_configure();
        }
    }

    // Handle popup commits.
    popups.commit(surface);
    if let Some(popup) = popups.find_popup(surface) {
        match popup {
            PopupKind::Xdg(ref xdg) => {
                if !xdg.is_initial_configure_sent() {
                    // NOTE: This should never fail as the initial configure is always
                    // allowed.
                    xdg.send_configure().expect("initial configure failed");
                }
            }
            PopupKind::InputMethod(ref _input_method) => {}
        }
    }
}

impl NexWm {
    fn unconstrain_popup(&self, popup: &PopupSurface) {
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else {
            return;
        };
        let Some(window) = self
            .space
            .elements()
            .find(|w| w.es_superficie(&root))
        else {
            return;
        };

        let output = self.space.outputs().next().unwrap();
        let output_geo = self.space.output_geometry(output).unwrap();
        let window_geo = self.space.element_geometry(window).unwrap();

        // The target geometry for the positioner should be relative to its parent's geometry, so
        // we will compute that here.
        let mut target = output_geo;
        target.loc -= get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone()));
        target.loc -= window_geo.loc;

        popup.with_pending_state(|state| {
            state.geometry = state.positioner.get_unconstrained_geometry(target);
        });
    }
}
