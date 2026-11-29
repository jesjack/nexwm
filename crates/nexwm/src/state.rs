use std::{cell::RefCell, ffi::OsString, sync::Arc};

use smithay::{
    desktop::{PopupManager, Space, Window, WindowSurfaceType},
    input::{Seat, SeatState},
    reexports::{
        calloop::{generic::Generic, EventLoop, Interest, LoopSignal, Mode, PostAction},
        wayland_server::{
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::wl_surface::WlSurface,
            Display, DisplayHandle,
        },
    },
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    utils::{Logical, Point, Rectangle},
    wayland::{
        compositor::{CompositorClientState, CompositorState},
        output::OutputManagerState,
        selection::data_device::DataDeviceState,
        shell::xdg::{decoration::XdgDecorationState, XdgShellState},
        shm::ShmState,
        socket::ListeningSocketSource,
    },
};

use crate::{
    decoracion::{self, Zona},
    estilo::{ALTO_TITULO, BORDE},
    CalloopData,
};

pub struct NexWm {
    pub start_time: std::time::Instant,
    pub socket_name: OsString,
    pub display_handle: DisplayHandle,

    pub space: Space<Window>,
    pub loop_signal: LoopSignal,

    // Smithay State
    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub xdg_decoration_state: XdgDecorationState,
    pub shm_state: ShmState,
    pub output_manager_state: OutputManagerState,
    pub seat_state: SeatState<NexWm>,
    pub data_device_state: DataDeviceState,
    pub popups: PopupManager,

    pub seat: Seat<Self>,

    /// Decoración bajo el puntero (para el efecto hover de los botones).
    pub hover: Option<(Window, crate::decoracion::Zona)>,

    /// Despierta al backend para que pinte un fotograma (ver `winit.rs`).
    pub redraw_ping: Option<smithay::reexports::calloop::ping::Ping>,
}

impl NexWm {
    /// Algo visible cambió: pedir un fotograma (se agrupan y se limitan a ~60 Hz).
    pub fn schedule_redraw(&self) {
        if let Some(ping) = &self.redraw_ping {
            ping.ping();
        }
    }

    pub fn new(event_loop: &mut EventLoop<CalloopData>, display: Display<Self>) -> Self {
        let start_time = std::time::Instant::now();

        let dh = display.handle();

        let compositor_state = CompositorState::new::<Self>(&dh);
        let xdg_shell_state = XdgShellState::new::<Self>(&dh);
        let xdg_decoration_state = XdgDecorationState::new::<Self>(&dh);
        let shm_state = ShmState::new::<Self>(&dh, vec![]);
        let output_manager_state = OutputManagerState::new_with_xdg_output::<Self>(&dh);
        let mut seat_state = SeatState::new();
        let data_device_state = DataDeviceState::new::<Self>(&dh);
        let popups = PopupManager::default();

        // A seat is a group of keyboards, pointer and touch devices.
        // A seat typically has a pointer and maintains a keyboard focus and a pointer focus.
        let mut seat: Seat<Self> = seat_state.new_wl_seat(&dh, "winit");

        // Notify clients that we have a keyboard, for the sake of the example we assume that keyboard is always present.
        // You may want to track keyboard hot-plug in real compositor.
        seat.add_keyboard(Default::default(), 200, 25).unwrap();

        // Notify clients that we have a pointer (mouse)
        // Here we assume that there is always pointer plugged in
        seat.add_pointer();

        // A space represents a two-dimensional plane. Windows and Outputs can be mapped onto it.
        //
        // Windows get a position and stacking order through mapping.
        // Outputs become views of a part of the Space and can be rendered via Space::render_output.
        let space = Space::default();

        let socket_name = Self::init_wayland_listener(display, event_loop);

        // Get the loop signal, used to stop the event loop
        let loop_signal = event_loop.get_signal();

        Self {
            start_time,
            display_handle: dh,

            space,
            loop_signal,
            socket_name,

            compositor_state,
            xdg_shell_state,
            xdg_decoration_state,
            shm_state,
            output_manager_state,
            seat_state,
            data_device_state,
            popups,
            seat,
            hover: None,
            redraw_ping: None,
        }
    }

    fn init_wayland_listener(
        display: Display<NexWm>,
        event_loop: &mut EventLoop<CalloopData>,
    ) -> OsString {
        // Creates a new listening socket, automatically choosing the next available `wayland` socket name.
        let listening_socket = ListeningSocketSource::new_auto().unwrap();

        // Get the name of the listening socket.
        // Clients will connect to this socket.
        let socket_name = listening_socket.socket_name().to_os_string();

        let loop_handle = event_loop.handle();

        loop_handle
            .insert_source(listening_socket, move |client_stream, _, state| {
                // Inside the callback, you should insert the client into the display.
                //
                // You may also associate some data with the client when inserting the client.
                state
                    .display_handle
                    .insert_client(client_stream, Arc::new(ClientState::default()))
                    .unwrap();
            })
            .expect("Failed to init the wayland event source.");

        // You also need to add the display itself to the event loop, so that client events will be processed by wayland-server.
        loop_handle
            .insert_source(
                Generic::new(display, Interest::READ, Mode::Level),
                |_, display, state| {
                    // Safety: we don't drop the display
                    unsafe {
                        display.get_mut().dispatch_clients(&mut state.state).unwrap();
                    }
                    Ok(PostAction::Continue)
                },
            )
            .unwrap();

        socket_name
    }

    /// Rectángulo del contenido (cliente) de una ventana en el espacio.
    pub fn contenido(&self, window: &Window) -> Option<Rectangle<i32, Logical>> {
        Some(Rectangle::new(self.space.element_location(window)?, window.geometry().size))
    }

    /// Decoración bajo `pos`, respetando el apilado: si el cliente de una ventana
    /// superior tapa el punto, el punto es de ese cliente.
    pub fn decoracion_bajo(&self, pos: Point<f64, Logical>) -> Option<(Window, Zona)> {
        for window in self.space.elements().rev() {
            let Some(contenido) = self.contenido(window) else { continue };
            if contenido.to_f64().contains(pos) {
                return None;
            }
            if decoracion::tiene_marco(window) {
                if let Some(z) = decoracion::zona(contenido, pos, decoracion::esta_maximizada(window)) {
                    return Some((window.clone(), z));
                }
            }
        }
        None
    }

    /// Maximiza o restaura, recordando dónde estaba la ventana.
    pub fn alternar_maximizar(&mut self, window: &Window) {
        let Some(toplevel) = window.toplevel() else { return };
        let Some(salida) = self.space.outputs().next().and_then(|o| self.space.output_geometry(o)) else { return };
        window.user_data().insert_if_missing(|| RefCell::new(None::<Rectangle<i32, Logical>>));
        let previo = window.user_data().get::<RefCell<Option<Rectangle<i32, Logical>>>>().unwrap();

        if decoracion::esta_maximizada(window) {
            let r = previo.borrow_mut().take().unwrap_or_else(|| {
                Rectangle::new((salida.loc.x + 48, salida.loc.y + 48 + ALTO_TITULO).into(), (640, 420).into())
            });
            toplevel.with_pending_state(|s| {
                s.states.unset(xdg_toplevel::State::Maximized);
                s.size = Some(r.size);
            });
            self.space.map_element(window.clone(), r.loc, true);
        } else {
            *previo.borrow_mut() = self.contenido(window);
            let (b, t) = if decoracion::tiene_marco(window) { (BORDE, ALTO_TITULO) } else { (0, 0) };
            let loc = (salida.loc.x + b, salida.loc.y + b + t);
            let tam = (salida.size.w - 2 * b, salida.size.h - 2 * b - t);
            toplevel.with_pending_state(|s| {
                s.states.set(xdg_toplevel::State::Maximized);
                s.size = Some(tam.into());
            });
            self.space.map_element(window.clone(), loc, true);
        }
        toplevel.send_pending_configure();
        self.schedule_redraw();
    }

    pub fn surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        self.space.element_under(pos).and_then(|(window, location)| {
            window
                .surface_under(pos - location.to_f64(), WindowSurfaceType::ALL)
                .map(|(s, p)| (s, (p + location).to_f64()))
        })
    }
}

#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}
