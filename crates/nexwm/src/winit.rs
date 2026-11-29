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
            element::{utils::RescaleRenderElement, AsRenderElements},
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
    animacion::AnimVentana,
    decoracion::{self, ElementoNex, ElementoVentana, Visual, Zona},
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
    programa_marco: GlesPixelProgram,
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
        let damage = {
            let (renderer, mut framebuffer) = self.backend.bind().unwrap();
            let (elementos, animando) = elementos_de_escena(renderer, &self.programa_marco, state, t0);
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

/// Elementos de la escena de arriba abajo: por cada ventana, su cliente (con
/// popups), su título y su marco; después las ventanas que tiene debajo.
///
/// Avanza también las animaciones; devuelve `true` si alguna sigue en marcha
/// (entonces hay que pedir otro fotograma).
fn elementos_de_escena(
    renderer: &mut GlesRenderer,
    programa: &GlesPixelProgram,
    state: &NexWm,
    ahora: Instant,
) -> (Vec<ElementoNex>, bool) {
    let foco = state.seat.get_keyboard().and_then(|k| k.current_focus());
    let mut salida = Vec::new();
    let mut animando = false;
    for window in state.space.elements().rev() {
        let Some(contenido) = state.contenido(window) else { continue };
        let origen = (contenido.loc - window.geometry().loc).to_physical_precise_round(1.0);

        let mut piezas: Vec<ElementoVentana> = window.render_elements(renderer, origen, Scale::from(1.0), 1.0);
        if piezas.is_empty() {
            // Aún sin búfer: no hay nada que mostrar ni animar todavía.
            continue;
        }

        // ---- animaciones de esta ventana (se crean con su primer fotograma visible)
        window.user_data().insert_if_missing(|| RefCell::new(AnimVentana::new(ahora)));
        let mut anim = window.user_data().get::<RefCell<AnimVentana>>().unwrap().borrow_mut();
        let enfocada = foco.as_ref().is_some_and(|f| window.toplevel().is_some_and(|t| t.wl_surface() == f));
        let hover = state.hover.as_ref().filter(|(w, _)| w == window).map(|(_, z)| *z);
        anim.foco.ir_a(if enfocada { 1.0 } else { 0.0 }, ahora);
        anim.hover_cerrar.ir_a(if hover == Some(Zona::Cerrar) { 1.0 } else { 0.0 }, ahora);
        anim.hover_max.ir_a(if hover == Some(Zona::Maximizar) { 1.0 } else { 0.0 }, ahora);
        animando |= anim.avanzar(ahora);

        let opacidad = anim.aparicion.unidad();
        if opacidad < 1.0 {
            // Las superficies ya se generaron opacas: se regeneran con la opacidad de la aparición.
            piezas = window.render_elements(renderer, origen, Scale::from(1.0), opacidad);
        }
        if decoracion::tiene_marco(window) {
            let visual = Visual {
                foco: anim.foco.valor(),
                hover_cerrar: anim.hover_cerrar.valor(),
                hover_max: anim.hover_max.valor(),
                opacidad,
            };
            decoracion::elementos(renderer, programa, window, contenido, visual, &mut piezas);
        }

        // Aparición: de 92 % a 100 % desde el centro de la ventana.
        let escala = 0.92 + 0.08 * anim.aparicion.valor() as f64;
        if escala < 0.9999 {
            let centro = (contenido.loc + contenido.size.downscale(2).to_point()).to_physical(1);
            salida.extend(
                piezas
                    .into_iter()
                    .map(|e| ElementoNex::Escalado(RescaleRenderElement::from_element(e, centro, escala))),
            );
        } else {
            salida.extend(piezas.into_iter().map(ElementoNex::Ventana));
        }
    }
    (salida, animando)
}
