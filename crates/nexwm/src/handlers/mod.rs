mod compositor;
mod xdg_shell;

use crate::NexWm;

//
// Wl Seat
//

use smithay::input::{Seat, SeatHandler, SeatState};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::Resource;
use smithay::wayland::output::OutputHandler;
use smithay::wayland::selection::data_device::{
    set_data_device_focus, ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler,
};
use smithay::wayland::selection::SelectionHandler;
use smithay::{delegate_data_device, delegate_output, delegate_seat};

impl SeatHandler for NexWm {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<NexWm> {
        &mut self.seat_state
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, image: smithay::input::pointer::CursorImageStatus) {
        use smithay::input::pointer::{CursorIcon, CursorImageStatus};
        // Cursores con nombre se respetan; las imágenes propias del cliente, por ahora, flecha.
        self.estado_cursor = image.clone();
        self.cursor_cliente = match image {
            CursorImageStatus::Named(icono) => icono,
            _ => CursorIcon::Default,
        };
        if self.hover.is_none() && self.hover_barra.is_none() && self.lanzador.is_none() {
            self.cursor = self.cursor_cliente;
            self.schedule_redraw();
        }
    }

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let dh = &self.display_handle;
        let client = focused.and_then(|s| dh.get_client(s.id()).ok());
        set_data_device_focus(dh, seat, client);
    }
}

delegate_seat!(NexWm);

//
// Wl Data Device
//

impl SelectionHandler for NexWm {
    type SelectionUserData = ();
}

impl DataDeviceHandler for NexWm {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data_device_state
    }
}

impl ClientDndGrabHandler for NexWm {}
impl ServerDndGrabHandler for NexWm {}

delegate_data_device!(NexWm);

//
// Wl Output & Xdg Output
//

impl OutputHandler for NexWm {}
delegate_output!(NexWm);

// linux-dmabuf: se acepta el búfer; si no se puede usar, el render lo omite.
impl smithay::wayland::dmabuf::DmabufHandler for NexWm {
    fn dmabuf_state(&mut self) -> &mut smithay::wayland::dmabuf::DmabufState {
        self.dmabuf_state.as_mut().expect("dmabuf sin global")
    }

    fn dmabuf_imported(
        &mut self,
        _global: &smithay::wayland::dmabuf::DmabufGlobal,
        _dmabuf: smithay::backend::allocator::dmabuf::Dmabuf,
        notifier: smithay::wayland::dmabuf::ImportNotifier,
    ) {
        let _ = notifier.successful::<NexWm>();
    }
}
smithay::delegate_dmabuf!(NexWm);
