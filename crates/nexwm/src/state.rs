use std::{ffi::OsString, sync::Arc};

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

use smithay::input::pointer::CursorIcon;

use crate::{
    decoracion::{self, Zona},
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

    /// Todas las ventanas en orden de apertura (para la barra) y las minimizadas.
    pub ventanas: Vec<Window>,
    pub minimizadas: Vec<Window>,
    /// Parte de la barra bajo el puntero y texto del reloj.
    pub hover_barra: Option<crate::barra::ZonaBarra>,
    pub reloj: String,

    /// Lanzador abierto (None = cerrado). `super_solo`: Super pulsada sin otra tecla.
    pub lanzador: Option<crate::lanzador::Lanzador>,
    pub super_solo: bool,

    /// Cursor que debe mostrarse y el que pidió el cliente bajo el puntero.
    pub cursor: CursorIcon,
    pub cursor_cliente: CursorIcon,
    /// Imagen de cursor pedida por el cliente (el backend real la dibuja).
    pub estado_cursor: smithay::input::pointer::CursorImageStatus,
    /// Terminal virtual a la que cambiar (Ctrl+Alt+F1…F12, solo en sesión real).
    pub vt_pendiente: Option<i32>,
    /// linux-dmabuf (solo en sesión real, donde hay GPU propia).
    pub dmabuf_state: Option<smithay::wayland::dmabuf::DmabufState>,

    /// Xwayland: gestor de ventanas X11, su protocolo y la ventana que espera el foco
    /// hasta que Xwayland le asocie superficie.
    pub xwm: Option<smithay::xwayland::X11Wm>,
    pub xwayland_shell_state: smithay::wayland::xwayland_shell::XWaylandShellState,
    pub foco_pendiente: Option<Window>,

    /// Menú de diseños abierto y manejador del bucle (para temporizadores puntuales).
    pub menu_disenos: Option<crate::disenos::MenuDisenos>,
    pub handle: smithay::reexports::calloop::LoopHandle<'static, NexWm>,
    /// Último clic en una barra de título (para el doble clic).
    pub ultimo_clic_titulo: Option<(Window, std::time::Instant)>,

    /// Ventana que se está arrastrando y zona de acople bajo el puntero (vista previa).
    pub arrastrando: Option<Window>,
    pub vista_previa: Option<crate::acople::ZonaAcople>,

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

    pub fn new(event_loop: &mut EventLoop<'static, NexWm>, display: Display<Self>) -> Result<Self, Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();

        let dh = display.handle();
        let xwayland_shell_state = smithay::wayland::xwayland_shell::XWaylandShellState::new::<Self>(&dh);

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
        let mut seat: Seat<Self> = seat_state.new_wl_seat(&dh, "seat0");

        // Notify clients that we have a keyboard, for the sake of the example we assume that keyboard is always present.
        // You may want to track keyboard hot-plug in real compositor.
        // Distribución de config.toml; si XKB no la conoce, se cae a la predeterminada.
        let cfg = crate::config::config();
        let xkb = smithay::input::keyboard::XkbConfig {
            layout: &cfg.teclado,
            variant: &cfg.variante,
            ..Default::default()
        };
        if seat.add_keyboard(xkb, 200, 25).is_err() {
            tracing::warn!(teclado = cfg.teclado, "distribución de teclado no válida; uso la predeterminada");
            seat.add_keyboard(Default::default(), 200, 25)?;
        }

        // Notify clients that we have a pointer (mouse)
        // Here we assume that there is always pointer plugged in
        seat.add_pointer();

        // A space represents a two-dimensional plane. Windows and Outputs can be mapped onto it.
        //
        // Windows get a position and stacking order through mapping.
        // Outputs become views of a part of the Space and can be rendered via Space::render_output.
        let space = Space::default();

        let socket_name = Self::init_wayland_listener(display, event_loop)?;

        // Get the loop signal, used to stop the event loop
        let loop_signal = event_loop.get_signal();

        Ok(Self {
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
            ventanas: Vec::new(),
            minimizadas: Vec::new(),
            hover_barra: None,
            reloj: crate::barra::texto_reloj(),
            lanzador: None,
            super_solo: false,
            cursor: CursorIcon::Default,
            cursor_cliente: CursorIcon::Default,
            ultimo_clic_titulo: None,
            menu_disenos: None,
            xwm: None,
            xwayland_shell_state,
            foco_pendiente: None,
            estado_cursor: smithay::input::pointer::CursorImageStatus::default_named(),
            vt_pendiente: None,
            dmabuf_state: None,
            handle: event_loop.handle(),
            arrastrando: None,
            vista_previa: None,
            redraw_ping: None,
        })
    }

    fn init_wayland_listener(
        display: Display<NexWm>,
        event_loop: &mut EventLoop<'static, NexWm>,
    ) -> Result<OsString, Box<dyn std::error::Error>> {
        // Socket Wayland en XDG_RUNTIME_DIR, con el primer nombre libre (wayland-1, wayland-2…).
        let listening_socket = ListeningSocketSource::new_auto().map_err(|e| {
            format!("no se pudo crear el socket Wayland ({e}); ¿existe XDG_RUNTIME_DIR y es tuyo?")
        })?;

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
                    // SAFETY: el Display vive en esta fuente del bucle y no se libera.
                    if let Err(e) = unsafe { display.get_mut().dispatch_clients(state) } {
                        tracing::warn!(%e, "error al atender a los clientes");
                    }
                    Ok(PostAction::Continue)
                },
            )
            .unwrap();

        Ok(socket_name)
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
