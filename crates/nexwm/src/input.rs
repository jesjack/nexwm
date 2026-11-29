use smithay::{
    backend::input::{
        AbsolutePositionEvent, Axis, AxisSource, ButtonState, Event, InputBackend, InputEvent, KeyState,
        KeyboardKeyEvent, PointerAxisEvent, PointerButtonEvent, PointerMotionEvent,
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
    utils::{Logical, Point, Serial},
};

use smithay::input::pointer::CursorIcon;

use crate::{
    grabs::resize_grab::ResizeEdge,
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
                let mut alternar_lanzador = false;
                let accion = self.seat.get_keyboard().unwrap().input::<Atajo, _>(
                    self,
                    event.key_code(),
                    event.state(),
                    serial,
                    time,
                    |st, m, tecla| {
                        let sym = tecla.modified_sym();
                        let es_super = matches!(sym, Keysym::Super_L | Keysym::Super_R);
                        // Super sola (pulsar y soltar sin otra tecla) abre el lanzador.
                        if es_super {
                            if pulsada {
                                st.super_solo = true;
                            } else if std::mem::take(&mut st.super_solo) {
                                alternar_lanzador = true;
                            }
                            return FilterResult::Forward;
                        }
                        if pulsada {
                            st.super_solo = false;
                        }
                        if pulsada && m.ctrl && m.alt && sym == Keysym::space {
                            return FilterResult::Intercept(Atajo::Lanzador);
                        }
                        // Salida de emergencia y cambio de terminal virtual.
                        if pulsada && m.ctrl && m.alt && sym == Keysym::BackSpace {
                            return FilterResult::Intercept(Atajo::Salir);
                        }
                        if pulsada && (0x1008FE01..=0x1008FE0C).contains(&sym.raw()) {
                            return FilterResult::Intercept(Atajo::Vt((sym.raw() - 0x1008FE00) as i32));
                        }
                        // Con el lanzador abierto, el teclado es suyo.
                        if st.lanzador.is_some() {
                            return FilterResult::Intercept(if pulsada { Atajo::TeclaLanzador(sym) } else { Atajo::Nada });
                        }
                        // Acople: Super + flechas, o Ctrl + Alt + flechas (teclados sin Super).
                        if pulsada && (m.logo || (m.ctrl && m.alt)) {
                            let f = match sym {
                                Keysym::Left => Some(Flecha::Izq),
                                Keysym::Right => Some(Flecha::Der),
                                Keysym::Up => Some(Flecha::Arriba),
                                Keysym::Down => Some(Flecha::Abajo),
                                _ => None,
                            };
                            if let Some(f) = f {
                                return FilterResult::Intercept(Atajo::Acople(f));
                            }
                        }
                        FilterResult::Forward
                    },
                );
                match accion {
                    Some(Atajo::Acople(f)) => self.acople_teclado(f),
                    Some(Atajo::Lanzador) => self.alternar_lanzador(),
                    Some(Atajo::TeclaLanzador(sym)) => self.tecla_lanzador(sym),
                    Some(Atajo::Salir) => self.loop_signal.stop(),
                    Some(Atajo::Vt(n)) => self.vt_pendiente = Some(n),
                    Some(Atajo::Nada) | None => {}
                }
                if alternar_lanzador {
                    self.alternar_lanzador();
                }
            }
            InputEvent::PointerMotion { event, .. } => {
                // Ratón real (libinput): desplazamiento relativo, limitado a la salida.
                let pointer = self.seat.get_pointer().unwrap();
                let Some(salida) = self.salida() else { return };
                let mut pos = pointer.current_location() + event.delta();
                pos.x = pos.x.clamp(salida.loc.x as f64, (salida.loc.x + salida.size.w - 1) as f64);
                pos.y = pos.y.clamp(salida.loc.y as f64, (salida.loc.y + salida.size.h - 1) as f64);
                self.puntero_movido(pos, event.time_msec());
            }
            InputEvent::PointerMotionAbsolute { event, .. } => {
                let output = self.space.outputs().next().unwrap();
                let output_geo = self.space.output_geometry(output).unwrap();
                let pos = event.position_transformed(output_geo.size) + output_geo.loc.to_f64();
                self.puntero_movido(pos, event.time_msec());
            }
            InputEvent::PointerButton { event, .. } => {
                let pointer = self.seat.get_pointer().unwrap();
                let keyboard = self.seat.get_keyboard().unwrap();

                let serial = SERIAL_COUNTER.next_serial();

                let button = event.button_code();

                let button_state = event.state();

                let libre = ButtonState::Pressed == button_state && !pointer.is_grabbed();
                if libre && self.menu_disenos.is_some() && self.clic_menu_disenos(pointer.current_location()) {
                    return;
                }
                if libre && self.lanzador.is_some() {
                    // Con el lanzador abierto, el clic es suyo (fuera del panel lo cierra).
                    self.clic_lanzador(pointer.current_location());
                    return;
                }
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

fn cursor_de_borde(b: ResizeEdge) -> CursorIcon {
    match b {
        ResizeEdge::TOP_LEFT => CursorIcon::NwResize,
        ResizeEdge::TOP_RIGHT => CursorIcon::NeResize,
        ResizeEdge::BOTTOM_LEFT => CursorIcon::SwResize,
        ResizeEdge::BOTTOM_RIGHT => CursorIcon::SeResize,
        ResizeEdge::TOP => CursorIcon::NResize,
        ResizeEdge::BOTTOM => CursorIcon::SResize,
        ResizeEdge::LEFT => CursorIcon::WResize,
        _ => CursorIcon::EResize,
    }
}

impl NexWm {
    /// El puntero llegó a `pos` (absoluta o acumulada desde un ratón relativo).
    fn puntero_movido(&mut self, pos: Point<f64, Logical>, time: u32) {
        let serial = SERIAL_COUNTER.next_serial();

        let pointer = self.seat.get_pointer().unwrap();

        // El lanzador está encima de todo; luego la barra, las decoraciones y los clientes.
        if self.lanzador.is_some() && !pointer.is_grabbed() && self.puntero_lanzador(pos) {
            pointer.motion(self, None, &MotionEvent { location: pos, serial, time });
            pointer.frame(self);
            return;
        }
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
        if self.menu_disenos.is_some() && self.puntero_menu_disenos(pos) {
            pointer.motion(self, None, &MotionEvent { location: pos, serial, time });
            pointer.frame(self);
            return;
        }
        if self.hover.as_ref().map(|(w, z)| (w, *z)) != deco.as_ref().map(|(w, z)| (w, *z)) {
            // Entrar en «maximizar» programa el menú de diseños.
            if let Some((w, Zona::Maximizar)) = &deco {
                let w = w.clone();
                self.programar_menu_disenos(&w);
            }
            self.hover = deco;
        }
        if !pointer.is_grabbed() {
            self.cursor = match (&self.hover, en_barra, under.is_some()) {
                (Some((_, Zona::Borde(b))), _, _) => cursor_de_borde(*b),
                (_, _, true) => self.cursor_cliente,
                _ => CursorIcon::Default,
            };
        }

        pointer.motion(
            self,
            under,
            &MotionEvent {
                location: pos,
                serial,
                time,
            },
        );
        pointer.frame(self);
    }
}

/// Lo que un atajo de teclado pide hacer.
enum Atajo {
    Acople(Flecha),
    Lanzador,
    TeclaLanzador(Keysym),
    Salir,
    Vt(i32),
    Nada,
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
                // Doble clic en la barra: maximizar o restaurar.
                let ahora = std::time::Instant::now();
                let doble = self
                    .ultimo_clic_titulo
                    .take()
                    .is_some_and(|(w, t)| &w == window && ahora - t < std::time::Duration::from_millis(400));
                if doble {
                    self.alternar_maximizar(window);
                    return;
                }
                self.ultimo_clic_titulo = Some((window.clone(), ahora));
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
            ZonaBarra::Inicio => self.alternar_lanzador(),
            ZonaBarra::Reloj | ZonaBarra::Fondo => {}
        }
    }
}
