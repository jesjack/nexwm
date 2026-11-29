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
        renderer::{
            damage::OutputDamageTracker,
            element::AsRenderElements,
            gles::{GlesPixelProgram, GlesRenderer},
        },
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
    utils::{Scale, Transform},
};

use crate::{
    decoracion::{self, ElementoNex},
    CalloopData, NexWm,
};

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
    let programa_marco = decoracion::compilar(backend.renderer());
    let pintor = Rc::new(RefCell::new(Pintor {
        backend,
        damage_tracker: OutputDamageTracker::from_output(&output),
        output: output.clone(),
        programa_marco,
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
    programa_marco: GlesPixelProgram,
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
        let damage = {
            let (renderer, mut framebuffer) = self.backend.bind().unwrap();
            let elementos = elementos_de_escena(renderer, &self.programa_marco, state);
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
        let _ = data.display_handle.flush_clients();
    }
}

/// Elementos de la escena de arriba abajo: por cada ventana, su cliente (con
/// popups), su título y su marco; después las ventanas que tiene debajo.
fn elementos_de_escena(renderer: &mut GlesRenderer, programa: &GlesPixelProgram, state: &NexWm) -> Vec<ElementoNex> {
    let foco = state.seat.get_keyboard().and_then(|k| k.current_focus());
    let mut salida = Vec::new();
    for window in state.space.elements().rev() {
        let Some(contenido) = state.contenido(window) else { continue };
        let origen = (contenido.loc - window.geometry().loc).to_physical_precise_round(1.0);
        salida.extend(window.render_elements::<ElementoNex>(renderer, origen, Scale::from(1.0), 1.0));
        if decoracion::tiene_marco(window) {
            let enfocada = foco.as_ref().is_some_and(|f| window.toplevel().is_some_and(|t| t.wl_surface() == f));
            let hover = state.hover.as_ref().filter(|(w, _)| w == window).map(|(_, z)| *z);
            decoracion::elementos(renderer, programa, window, contenido, enfocada, hover, &mut salida);
        }
    }
    salida
}
