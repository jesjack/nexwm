use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, AxisSource, ButtonState, Event, InputBackend, InputEvent, KeyState,
        KeyboardKeyEvent, PointerAxisEvent, PointerButtonEvent,
    },
    input::{
        keyboard::{FilterResult, Keysym},
        pointer::{AxisFrame, ButtonEvent, MotionEvent},
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::SERIAL_COUNTER,
};

use smithay::{
    desktop::Window,
    input::pointer::{Focus, GrabStartData as PointerGrabStartData},
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    utils::Serial,
};

use crate::{
    acople::Flecha,
    decoracion::Zona,
    grabs::{MoveSurfaceGrab, ResizeSurfaceGrab},
    state::NexWm,
};

impl NexWm {
    pub fn process_input_event<I: InputBackend>(&mut self, event: InputEvent<I>) {
        // Mover o enfocar ventanas cambia la imagen; el cursor lo pinta el anfitrión.
        self.schedule_redraw();
        match event {
            InputEvent::Keyboard { event, .. } => {
                let serial = SERIAL_COUNTER.next_serial();
                let time = Event::time_msec(&event);

                let pulsada = event.state() == KeyState::Pressed;
                // Atajos de acople: Super + flechas, o Ctrl + Alt + flechas (teclados sin Super).
                let accion = self.seat.get_keyboard().unwrap().input::<Flecha, _>(
                    self,
                    event.key_code(),
                    event.state(),
                    serial,
                    time,
                    |_, m, tecla| {
                        if pulsada && (m.logo || (m.ctrl && m.alt)) {
                            let f = match tecla.modified_sym() {
                                Keysym::Left => Some(Flecha::Izq),
                                Keysym::Right => Some(Flecha::Der),
                                Keysym::Up => Some(Flecha::Arriba),
                                Keysym::Down => Some(Flecha::Abajo),
                                _ => None,
                            };
                            if let Some(f) = f {
                                return FilterResult::Intercept(f);
                            }
                        }
                        FilterResult::Forward
                    },
                );
                if let Some(f) = accion {
                    self.acople_teclado(f);
                }
            }
            InputEvent::PointerMotion { .. } => {}
            InputEvent::PointerMotionAbsolute { event, .. } => {
                let output = self.space.outputs().next().unwrap();

                let output_geo = self.space.output_geometry(output).unwrap();

                let pos = event.position_transformed(output_geo.size) + output_geo.loc.to_f64();

                let serial = SERIAL_COUNTER.next_serial();

                let pointer = self.seat.get_pointer().unwrap();

                // La barra está encima de todo; después, las decoraciones; después, los clientes.
                let en_barra = if pointer.is_grabbed() {
                    None
                } else {
                    crate::barra::disponer(self).and_then(|d| crate::barra::zona(&d, pos))
                };
                if self.hover_barra != en_barra {
                    self.hover_barra = en_barra;
                }
                let deco = if pointer.is_grabbed() || en_barra.is_some() { None } else { self.decoracion_bajo(pos) };
                let under = if deco.is_some() || en_barra.is_some() { None } else { self.surface_under(pos) };
                if self.hover.as_ref().map(|(w, z)| (w, *z)) != deco.as_ref().map(|(w, z)| (w, *z)) {
                    self.hover = deco;
                }

                pointer.motion(
                    self,
                    under,
                    &MotionEvent {
                        location: pos,
                        serial,
                        time: event.time_msec(),
                    },
                );
                pointer.frame(self);
            }
            InputEvent::PointerButton { event, .. } => {
                let pointer = self.seat.get_pointer().unwrap();
                let keyboard = self.seat.get_keyboard().unwrap();

                let serial = SERIAL_COUNTER.next_serial();

                let button = event.button_code();

                let button_state = event.state();

                let libre = ButtonState::Pressed == button_state && !pointer.is_grabbed();
                let en_barra = libre
                    .then(|| crate::barra::disponer(self).map(|d| (crate::barra::zona(&d, pointer.current_location()), d)))
                    .flatten();
                let deco = (libre && en_barra.as_ref().is_none_or(|(z, _)| z.is_none()))
                    .then(|| self.decoracion_bajo(pointer.current_location()))
                    .flatten();
                if let Some((Some(z), d)) = en_barra {
                    self.accion_barra(z, &d);
                } else if let Some((window, zona)) = deco {
                    self.space.raise_element(&window, true);
                    keyboard.set_focus(self, Some(window.toplevel().unwrap().wl_surface().clone()), serial);
                    self.space.elements().for_each(|w| {
                        w.toplevel().unwrap().send_pending_configure();
                    });
                    self.accion_decoracion(&window, zona, button, serial);
                } else if ButtonState::Pressed == button_state && !pointer.is_grabbed() {
                    if let Some((window, _loc)) = self
                        .space
                        .element_under(pointer.current_location())
                        .map(|(w, l)| (w.clone(), l))
                    {
                        self.space.raise_element(&window, true);
                        keyboard.set_focus(
                            self,
                            Some(window.toplevel().unwrap().wl_surface().clone()),
                            serial,
                        );
                        self.space.elements().for_each(|window| {
                            window.toplevel().unwrap().send_pending_configure();
                        });
                    } else {
                        self.space.elements().for_each(|window| {
                            window.set_activated(false);
                            window.toplevel().unwrap().send_pending_configure();
                        });
                        keyboard.set_focus(self, Option::<WlSurface>::None, serial);
                    }
                };

                pointer.button(
                    self,
                    &ButtonEvent {
                        button,
                        state: button_state,
                        serial,
                        time: event.time_msec(),
                    },
                );
                pointer.frame(self);
            }
            InputEvent::PointerAxis { event, .. } => {
                let source = event.source();

                let horizontal_amount = event
                    .amount(Axis::Horizontal)
                    .unwrap_or_else(|| event.amount_v120(Axis::Horizontal).unwrap_or(0.0) * 15.0 / 120.);
                let vertical_amount = event
                    .amount(Axis::Vertical)
                    .unwrap_or_else(|| event.amount_v120(Axis::Vertical).unwrap_or(0.0) * 15.0 / 120.);
                let horizontal_amount_discrete = event.amount_v120(Axis::Horizontal);
                let vertical_amount_discrete = event.amount_v120(Axis::Vertical);

                let mut frame = AxisFrame::new(event.time_msec()).source(source);
                if horizontal_amount != 0.0 {
                    frame = frame.value(Axis::Horizontal, horizontal_amount);
                    if let Some(discrete) = horizontal_amount_discrete {
                        frame = frame.v120(Axis::Horizontal, discrete as i32);
                    }
                }
                if vertical_amount != 0.0 {
                    frame = frame.value(Axis::Vertical, vertical_amount);
                    if let Some(discrete) = vertical_amount_discrete {
                        frame = frame.v120(Axis::Vertical, discrete as i32);
                    }
                }

                if source == AxisSource::Finger {
                    if event.amount(Axis::Horizontal) == Some(0.0) {
                        frame = frame.stop(Axis::Horizontal);
                    }
                    if event.amount(Axis::Vertical) == Some(0.0) {
                        frame = frame.stop(Axis::Vertical);
                    }
                }

                let pointer = self.seat.get_pointer().unwrap();
                pointer.axis(self, frame);
                pointer.frame(self);
            }
            _ => {}
        }
    }
}

impl NexWm {
    /// Pulsación sobre una decoración: mover, redimensionar, cerrar o maximizar.
    fn accion_decoracion(&mut self, window: &Window, zona: Zona, button: u32, serial: Serial) {
        let pointer = self.seat.get_pointer().unwrap();
        let start_data = PointerGrabStartData {
            focus: None,
            button,
            location: pointer.current_location(),
        };
        match zona {
            Zona::Cerrar => window.toplevel().unwrap().send_close(),
            Zona::Maximizar => self.alternar_maximizar(window),
            Zona::Minimizar => self.minimizar(window),
            Zona::Titulo => {
                if let Some(initial_window_location) = self.space.element_location(window) {
                    let grab = MoveSurfaceGrab::new(start_data, window.clone(), initial_window_location);
                    pointer.set_grab(self, grab, serial, Focus::Clear);
                }
            }
            Zona::Borde(edges) => {
                if let Some(rect) = self.contenido(window) {
                    let toplevel = window.toplevel().unwrap();
                    toplevel.with_pending_state(|s| s.states.set(xdg_toplevel::State::Resizing));
                    toplevel.send_pending_configure();
                    let grab = ResizeSurfaceGrab::start(start_data, window.clone(), edges, rect);
                    pointer.set_grab(self, grab, serial, Focus::Clear);
                }
            }
        }
    }
}

impl NexWm {
    fn accion_barra(&mut self, zona: crate::barra::ZonaBarra, d: &crate::barra::Disposicion) {
        use crate::barra::ZonaBarra;
        match zona {
            ZonaBarra::Tarea(i) => {
                if let Some(t) = d.tareas.get(i) {
                    let w = t.window.clone();
                    self.alternar_desde_barra(&w);
                }
            }
            // Hasta que exista el lanzador, la gota abre una terminal.
            ZonaBarra::Inicio => {
                let _ = std::process::Command::new("foot").spawn();
            }
            ZonaBarra::Reloj | ZonaBarra::Fondo => {}
        }
    }
}
