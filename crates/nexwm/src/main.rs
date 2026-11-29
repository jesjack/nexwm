#![allow(irrefutable_let_patterns)]

mod handlers;

mod acople;
mod barra;
mod animacion;
mod config;
mod decoracion;
mod disenos;
mod escena;
mod estilo;
mod fondo;
mod grabs;
mod input;
mod lanzador;
mod recorte;
mod state;
mod texto;
#[cfg(feature = "tty")]
mod udev;
mod ventanas;
mod winit;

use smithay::reexports::{
    calloop::EventLoop,
    wayland_server::{Display, DisplayHandle},
};
pub use state::NexWm;

pub struct CalloopData {
    state: NexWm,
    display_handle: DisplayHandle,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(env_filter) = tracing_subscriber::EnvFilter::try_from_default_env() {
        tracing_subscriber::fmt().with_env_filter(env_filter).init();
    } else {
        tracing_subscriber::fmt().init();
    }

    // Los programas lanzados no se esperan: que el kernel recoja los procesos terminados.
    // SAFETY: cambiar la disposición de SIGCHLD al arrancar, antes de crear hilos propios.
    unsafe {
        libc::signal(libc::SIGCHLD, libc::SIG_IGN);
    }

    let mut event_loop: EventLoop<'static, CalloopData> = EventLoop::try_new()?;

    let display: Display<NexWm> = Display::new()?;
    let display_handle = display.handle();
    let state = NexWm::new(&mut event_loop, display)?;

    let mut data = CalloopData {
        state,
        display_handle,
    };

    // Backend: anidado si hay una sesión gráfica anfitriona; si no, sesión real.
    let argumentos: Vec<String> = std::env::args().collect();
    let anidado = if argumentos.iter().any(|a| a == "--tty") {
        false
    } else if argumentos.iter().any(|a| a == "--anidado") {
        true
    } else {
        std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some()
    };
    if anidado {
        crate::winit::init_winit(&mut event_loop, &mut data)?;
    } else {
        #[cfg(feature = "tty")]
        crate::udev::init_udev(&mut event_loop, &mut data)?;
        #[cfg(not(feature = "tty"))]
        return Err("compilado sin la feature `tty`: solo puede ejecutarse anidado".into());
    }
    std::env::set_var("WAYLAND_DISPLAY", &data.state.socket_name);
    std::env::set_var("XDG_CURRENT_DESKTOP", "NexWM");
    std::env::set_var("XDG_SESSION_TYPE", "wayland");

    // Reloj de la barra: despierta justo al cambiar de minuto, y nada más.
    event_loop.handle().insert_source(
        smithay::reexports::calloop::timer::Timer::from_duration(barra::hasta_el_proximo_minuto()),
        |_, _, data| {
            data.state.reloj = barra::texto_reloj();
            data.state.schedule_redraw();
            smithay::reexports::calloop::timer::TimeoutAction::ToDuration(barra::hasta_el_proximo_minuto())
        },
    )?;

    let mut args = std::env::args().skip(1).filter(|a| a != "--tty" && a != "--anidado");
    let flag = args.next();
    let arg = args.next();

    match (flag.as_deref(), arg) {
        (Some("-c") | Some("--command"), Some(command)) => lanzador::lanzar(&command),
        // Sin -c: los programas de inicio de config.toml.
        _ => config::config().inicio.iter().for_each(|c| lanzador::lanzar(c)),
    }

    event_loop.run(None, &mut data, move |data| {
        // Enviar a los clientes lo que se haya respondido en esta vuelta del bucle.
        // No basta con hacerlo al renderizar: si no hay nada que pintar, un cliente
        // nuevo se quedaría esperando la respuesta a su primera petición.
        let _ = data.display_handle.flush_clients();
    })?;

    Ok(())
}
