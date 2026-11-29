//! Backend de desarrollo: NexWM dentro de una ventana (X11 o Wayland anfitrión).
//!
//! Se renderiza **solo cuando hay algo nuevo** (commit de un cliente, entrada,
//! cambio de tamaño) y solo la región dañada. Sin cambios, el bucle duerme.

use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        renderer::{damage::OutputDamageTracker, gles::GlesRenderer},
        winit::{self, WinitEvent, WinitGraphicsBackend},
    },
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::calloop::{
        ping::make_ping,
        timer::{TimeoutAction, Timer},
        EventLoop,
    },
    reexports::winit::{
        dpi::{LogicalSize, PhysicalPosition},
        window::Window as WinitWindow,
    },
    utils::Transform,
};

use crate::{escena::Escena, CalloopData, NexWm};

/// Tope de fotogramas: aunque un cliente haga commit más rápido, no pasamos de ~60 Hz.
const FRAME: Duration = Duration::from_micros(16_667);

pub fn init_winit(
    event_loop: &mut EventLoop<CalloopData>,
    data: &mut CalloopData,
) -> Result<(), Box<dyn std::error::Error>> {
    let display_handle = &mut data.display_handle;
    let state = &mut data.state;

    let (backend, winit) = winit::init_from_attributes::<GlesRenderer>(
        WinitWindow::default_attributes()
            .with_inner_size(LogicalSize::new(1280.0, 800.0))
            .with_title("NexWM")
            .with_visible(true),
    )?;
    {
        let window = backend.window();
        // Ocupar todo el servidor X anfitrión (p. ej. Termux:X11, que no tiene gestor de
        // ventanas que la maximice).
        if std::env::var_os("NEXWM_PANTALLA_COMPLETA").is_some_and(|v| v != "0") {
            if let Some(monitor) = window.current_monitor() {
                let _ = window.request_inner_size(monitor.size());
                window.set_outer_position(PhysicalPosition::new(0, 0));
            }
        }
    }

    let mode = Mode {
        size: backend.window_size(),
        refresh: 60_000,
    };

    let output = Output::new(
        "winit".to_string(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "NexWM".into(),
            model: "Winit".into(),
        },
    );
    let _global = output.create_global::<NexWm>(display_handle);
    output.change_current_state(Some(mode), Some(Transform::Flipped180), None, Some((0, 0).into()));
    output.set_preferred(mode);

    state.space.map_output(&output, (0, 0));

    std::env::set_var("WAYLAND_DISPLAY", &state.socket_name);

    // ---- Fotogramas a demanda.
    // `state.schedule_redraw()` hace ping; aquí se pinta ya o en el siguiente hueco
    // de 16,7 ms (un único temporizador a la vez). Se pinta directamente desde el
    // bucle de calloop: `request_redraw()` de winit en X11 se queda en cola hasta
    // que llega otro evento de X, y los clientes no se verían hasta mover el ratón.
    let mut backend = backend;
    let escena = Escena::new(backend.renderer());
    let pintor = Rc::new(RefCell::new(Pintor {
        backend,
        damage_tracker: OutputDamageTracker::from_output(&output),
        output: output.clone(),
        escena,
        cursor: smithay::input::pointer::CursorIcon::Default,
        animando: false,
        last_frame: Instant::now() - FRAME,
        timer_armed: false,
    }));
    let (ping, ping_source) = make_ping()?;
    state.redraw_ping = Some(ping);
    {
        let pintor = pintor.clone();
        let handle = event_loop.handle();
        event_loop.handle().insert_source(ping_source, move |_, _, data| {
            let mut p = pintor.borrow_mut();
            let elapsed = p.last_frame.elapsed();
            if elapsed >= FRAME {
                p.render(data, false);
            } else if !p.timer_armed {
                p.timer_armed = true;
                let pintor = pintor.clone();
                let _ = handle.insert_source(Timer::from_duration(FRAME - elapsed), move |_, _, data| {
                    let mut p = pintor.borrow_mut();
                    p.timer_armed = false;
                    p.render(data, false);
                    TimeoutAction::Drop
                });
            }
        })?;
    }

    event_loop.handle().insert_source(winit, move |event, _, data| match event {
        WinitEvent::Resized { size, .. } => {
            output.change_current_state(
                Some(Mode {
                    size,
                    refresh: 60_000,
                }),
                None,
                None,
                None,
            );
            data.state.schedule_redraw();
        }
        WinitEvent::Input(event) => data.state.process_input_event(event),
        // winit emite Redraw cuando X11 expone la ventana (p. ej. Termux:X11 vuelve del
        // segundo plano): el servidor perdió los píxeles, hay que repintar todo.
        WinitEvent::Redraw => pintor.borrow_mut().render(data, true),
        WinitEvent::CloseRequested => data.state.loop_signal.stop(),
        _ => (),
    })?;

    Ok(())
}

struct Pintor {
    backend: WinitGraphicsBackend<GlesRenderer>,
    damage_tracker: OutputDamageTracker,
    output: Output,
    escena: Escena,
    cursor: smithay::input::pointer::CursorIcon,
    /// Algún resorte sigue moviéndose: tras este fotograma hace falta otro.
    animando: bool,
    last_frame: Instant,
    timer_armed: bool,
}

impl Pintor {
    /// `completo`: ignorar lo que creemos que conserva el buffer y repintar toda la salida.
    fn render(&mut self, data: &mut CalloopData, completo: bool) {
        self.last_frame = Instant::now();
        let state = &mut data.state;
        // Con la edad del buffer el tracker sabe qué conserva y repinta solo lo nuevo.
        let age = if completo { 0 } else { self.backend.buffer_age().unwrap_or(0) };

        let t0 = Instant::now();
        // El cursor lo dibuja el anfitrión: solo hay que decirle cuál, y solo si cambió.
        if state.cursor != self.cursor {
            self.cursor = state.cursor;
            self.backend.window().set_cursor(self.cursor);
        }
        let damage = {
            let (renderer, mut framebuffer) = self.backend.bind().unwrap();
            let (elementos, animando) = self.escena.construir(renderer, state, t0);
            self.animando = animando;
            self.damage_tracker
                .render_output(
                    renderer,
                    &mut framebuffer,
                    age,
                    &elementos,
                    crate::estilo::tema().bg.to_array(),
                )
                .ok()
                .and_then(|r| r.damage.cloned())
        };
        let t1 = Instant::now();
        let area: i32 = damage.as_ref().map_or(0, |d| d.iter().map(|r| r.size.w * r.size.h).sum());
        // Sin daño no hay intercambio de buffers: nada viaja al servidor X.
        if let Some(damage) = &damage {
            self.backend.submit(Some(damage)).unwrap();
        }
        tracing::debug!(
            age,
            px = area,
            pintar_us = (t1 - t0).as_micros() as u64,
            enviar_us = t1.elapsed().as_micros() as u64,
            "fotograma"
        );

        let output = &self.output;
        state.space.elements().for_each(|window| {
            window.send_frame(output, state.start_time.elapsed(), Some(Duration::ZERO), |_, _| {
                Some(output.clone())
            })
        });

        state.space.refresh();
        state.popups.cleanup();
        if self.animando {
            state.schedule_redraw();
        }
        let _ = data.display_handle.flush_clients();
    }
}
