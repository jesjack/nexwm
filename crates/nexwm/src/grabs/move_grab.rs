use crate::NexWm;
use smithay::{
    desktop::Window,
    input::pointer::{
        AxisFrame, ButtonEvent, GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent,
        GesturePinchEndEvent, GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent,
        GestureSwipeUpdateEvent, GrabStartData as PointerGrabStartData, MotionEvent, PointerGrab,
        PointerInnerHandle, RelativeMotionEvent,
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point},
};

pub struct MoveSurfaceGrab {
    pub start_data: PointerGrabStartData<NexWm>,
    pub window: Window,
    pub initial_window_location: Point<i32, Logical>,
}

impl MoveSurfaceGrab {
    pub fn new(start_data: PointerGrabStartData<NexWm>, window: Window, initial_window_location: Point<i32, Logical>) -> Self {
        Self {
            start_data,
            window,
            initial_window_location,
        }
    }
}

/// Distancia mínima antes de desacoplar: un clic en la barra no debe soltar la ventana.
const UMBRAL_DESACOPLE: f64 = 6.0;

impl PointerGrab<NexWm> for MoveSurfaceGrab {
    fn motion(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        _focus: Option<(WlSurface, Point<f64, Logical>)>,
        event: &MotionEvent,
    ) {
        // While the grab is active, no client has pointer focus
        handle.motion(data, None, event);

        let delta = event.location - self.start_data.location;
        if crate::acople::acople(&self.window).zona.is_some()
            && (delta.x.abs() > UMBRAL_DESACOPLE || delta.y.abs() > UMBRAL_DESACOPLE)
        {
            // Ventana acoplada: al arrastrarla recupera su tamaño, pegada al puntero.
            if let Some(loc) = data.desacoplar_al_arrastrar(&self.window, event.location) {
                self.initial_window_location = (loc.to_f64() - delta).to_i32_round();
            }
        }
        let new_location = self.initial_window_location.to_f64() + delta;
        data.space
            .map_element(self.window.clone(), new_location.to_i32_round(), true);
        // X11 necesita saber dónde está (para colocar bien sus menús).
        if let Some(x) = self.window.x11_surface() {
            let _ = x.configure(Some(smithay::utils::Rectangle::new(new_location.to_i32_round(), x.geometry().size)));
        }

        // Vista previa de acople si el puntero toca un borde de la salida.
        data.arrastrando = Some(self.window.clone());
        data.vista_previa = data
            .area_util()
            .and_then(|s| crate::acople::zona_por_borde(s, event.location));
    }

    fn relative_motion(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        focus: Option<(WlSurface, Point<f64, Logical>)>,
        event: &RelativeMotionEvent,
    ) {
        handle.relative_motion(data, focus, event);
    }

    fn button(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &ButtonEvent,
    ) {
        handle.button(data, event);

        // The button is a button code as defined in the
        // Linux kernel's linux/input-event-codes.h header file, e.g. BTN_LEFT.
        const BTN_LEFT: u32 = 0x110;

        if !handle.current_pressed().contains(&BTN_LEFT) {
            // Se suelta: si había vista previa, la ventana se acopla ahí.
            data.arrastrando = None;
            if let Some(zona) = data.vista_previa.take() {
                let window = self.window.clone();
                data.acoplar(&window, Some(zona));
            }
            handle.unset_grab(self, data, event.serial, event.time, true);
        }
    }

    fn axis(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        details: AxisFrame,
    ) {
        handle.axis(data, details)
    }

    fn frame(&mut self, data: &mut NexWm, handle: &mut PointerInnerHandle<'_, NexWm>) {
        handle.frame(data);
    }

    fn gesture_swipe_begin(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &GestureSwipeBeginEvent,
    ) {
        handle.gesture_swipe_begin(data, event)
    }

    fn gesture_swipe_update(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &GestureSwipeUpdateEvent,
    ) {
        handle.gesture_swipe_update(data, event)
    }

    fn gesture_swipe_end(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &GestureSwipeEndEvent,
    ) {
        handle.gesture_swipe_end(data, event)
    }

    fn gesture_pinch_begin(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &GesturePinchBeginEvent,
    ) {
        handle.gesture_pinch_begin(data, event)
    }

    fn gesture_pinch_update(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &GesturePinchUpdateEvent,
    ) {
        handle.gesture_pinch_update(data, event)
    }

    fn gesture_pinch_end(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &GesturePinchEndEvent,
    ) {
        handle.gesture_pinch_end(data, event)
    }

    fn gesture_hold_begin(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &GestureHoldBeginEvent,
    ) {
        handle.gesture_hold_begin(data, event)
    }

    fn gesture_hold_end(
        &mut self,
        data: &mut NexWm,
        handle: &mut PointerInnerHandle<'_, NexWm>,
        event: &GestureHoldEndEvent,
    ) {
        handle.gesture_hold_end(data, event)
    }

    fn start_data(&self) -> &PointerGrabStartData<NexWm> {
        &self.start_data
    }

    fn unset(&mut self, _data: &mut NexWm) {}
}
