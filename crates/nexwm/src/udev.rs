//! Backend de sesión real: NexWM como escritorio propio desde una TTY o un
//! gestor de inicio de sesión (GDM, SDDM, greetd…).
//!
//! libseat abre los dispositivos sin ser root; la GPU principal se usa con
//! DRM/KMS + GBM + EGL (GLES2); libinput da teclado, ratón y táctil.
//!
//! Igual que en el modo anidado, solo se pinta cuando algo cambia, y cada
//! fotograma espera al vblank anterior. El cursor va en el plano de cursor por
//! hardware siempre que la GPU lo permita: moverlo no recompone la pantalla.
//!
//! Alcance de esta primera versión: una GPU y el primer monitor conectado.

use std::{cell::RefCell, rc::Rc, time::Instant};

use smithay::{
    backend::{
        allocator::{
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
            Fourcc,
        },
        drm::{
            compositor::FrameFlags,
            exporter::gbm::GbmFramebufferExporter,
            output::{DrmOutput, DrmOutputManager, DrmOutputRenderElements},
            DrmDevice, DrmDeviceFd, DrmEvent, DrmNode, NodeType,
        },
        egl::{EGLContext, EGLDisplay},
        input::InputEvent,
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        renderer::{
            element::Kind,
            gles::{element::PixelShaderElement, GlesPixelProgram, GlesRenderer, UniformName, UniformType},
            ImportDma, ImportMemWl,
        },
        session::{libseat::LibSeatSession, Event as EventoSesion, Session},
        udev::{all_gpus, primary_gpu, UdevBackend, UdevEvent},
    },
    input::pointer::CursorImageStatus,
    output::{Mode as WlMode, Output, PhysicalProperties, Subpixel},
    reexports::{
        calloop::{ping::make_ping, EventLoop},
        drm::control::{connector, crtc, Device as _, ModeTypeFlags},
        input::Libinput,
        rustix::fs::OFlags,
    },
    utils::{DeviceFd, IsAlive, Logical, Point, Rectangle, Transform},
    wayland::dmabuf::DmabufState,
};

use crate::{
    decoracion::{ElementoNex, ElementoVentana},
    escena::Escena,
    CalloopData,
};

type Asignador = GbmAllocator<DrmDeviceFd>;
type Exportador = GbmFramebufferExporter<DrmDeviceFd>;
type Gestor = DrmOutputManager<Asignador, Exportador, (), DrmDeviceFd>;
type SalidaDrm = DrmOutput<Asignador, Exportador, (), DrmDeviceFd>;

const FORMATOS: &[Fourcc] = &[Fourcc::Argb8888, Fourcc::Abgr8888, Fourcc::Xrgb8888, Fourcc::Xbgr8888];
const TAM_CURSOR: i32 = 24;

struct Tty {
    sesion: LibSeatSession,
    renderer: GlesRenderer,
    escena: Escena,
    gestor: Gestor,
    salida: Option<(Output, SalidaDrm)>,
    programa_cursor: GlesPixelProgram,
    cursor: Option<PixelShaderElement>,
    /// Hay un fotograma en pantalla esperando su vblank.
    esperando_vblank: bool,
    /// Alguien pidió fotograma mientras se esperaba el vblank.
    pendiente: bool,
    animando: bool,
}

impl Tty {
    fn render(&mut self, data: &mut CalloopData) {
        if self.esperando_vblank {
            self.pendiente = true;
            return;
        }
        let Some((output, drm_output)) = self.salida.as_mut() else { return };
        let state = &mut data.state;
        let ahora = Instant::now();
        let (mut elementos, animando) = self.escena.construir(&mut self.renderer, state, ahora);
        self.animando = animando;

        // Cursor: el del cliente si dibuja el suyo; si no, la flecha NexFluid.
        let pos = state.seat.get_pointer().map(|p| p.current_location()).unwrap_or_default();
        let mut capa_cursor: Vec<ElementoNex> = Vec::new();
        match &state.estado_cursor {
            CursorImageStatus::Hidden => {}
            CursorImageStatus::Surface(surface) if surface.alive() => {
                let punto = smithay::wayland::compositor::with_states(surface, |s| {
                    s.data_map
                        .get::<std::sync::Mutex<smithay::input::pointer::CursorImageAttributes>>()
                        .map(|a| a.lock().unwrap().hotspot)
                        .unwrap_or_default()
                });
                let origen = (pos - punto.to_f64()).to_physical_precise_round(1.0);
                let elems = smithay::backend::renderer::element::surface::render_elements_from_surface_tree(
                    &mut self.renderer,
                    surface,
                    origen,
                    1.0,
                    1.0,
                    Kind::Cursor,
                );
                capa_cursor.extend(elems.into_iter().map(|e| ElementoNex::Ventana(ElementoVentana::Superficie(e))));
            }
            _ => {
                let area = Rectangle::<i32, Logical>::new(
                    (pos.x.round() as i32, pos.y.round() as i32).into(),
                    (TAM_CURSOR, TAM_CURSOR).into(),
                );
                let e = self.cursor.get_or_insert_with(|| {
                    PixelShaderElement::new(self.programa_cursor.clone(), area, None, 1.0, cursor_uniformes(), Kind::Cursor)
                });
                e.resize(area, None);
                capa_cursor.push(ElementoNex::Ventana(ElementoVentana::Marco(e.clone())));
            }
        }
        elementos.splice(0..0, capa_cursor);

        match drm_output.render_frame(&mut self.renderer, &elementos, crate::estilo::tema().bg.to_array(), FrameFlags::DEFAULT) {
            Ok(r) if !r.is_empty => match drm_output.queue_frame(()) {
                Ok(()) => self.esperando_vblank = true,
                Err(e) => tracing::warn!(?e, "no se pudo encolar el fotograma"),
            },
            Ok(_) => {}
            Err(e) => tracing::warn!(?e, "error al pintar"),
        }

        let reloj = state.start_time.elapsed();
        state.space.elements().for_each(|w| {
            w.send_frame(output, reloj, Some(std::time::Duration::ZERO), |_, _| Some(output.clone()))
        });
        state.space.refresh();
        state.popups.cleanup();
        let _ = data.display_handle.flush_clients();
    }

    fn vblank(&mut self, data: &mut CalloopData) {
        if let Some((_, drm_output)) = self.salida.as_mut() {
            if let Err(e) = drm_output.frame_submitted() {
                tracing::warn!(?e, "frame_submitted");
            }
        }
        self.esperando_vblank = false;
        if std::mem::take(&mut self.pendiente) || self.animando {
            self.render(data);
        }
    }
}

// ------------------------------------------------------------------ cursor

const SHADER_CURSOR: &str = r#"
precision highp float;
varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;
uniform vec4 u_relleno;
uniform vec4 u_borde;

// Distancia con signo a la flecha (polígono de 7 vértices, Inigo Quilez).
float flecha(vec2 p) {
    vec2 v0 = vec2(1.5, 1.5);
    vec2 v1 = vec2(1.5, 18.0);
    vec2 v2 = vec2(6.0, 14.0);
    vec2 v3 = vec2(9.0, 20.5);
    vec2 v4 = vec2(11.8, 19.3);
    vec2 v5 = vec2(8.9, 13.0);
    vec2 v6 = vec2(14.5, 13.0);
    vec2 v[7];
    v[0] = v0; v[1] = v1; v[2] = v2; v[3] = v3; v[4] = v4; v[5] = v5; v[6] = v6;
    float d = dot(p - v[0], p - v[0]);
    float s = 1.0;
    for (int i = 0; i < 7; i++) {
        int j = i == 0 ? 6 : i - 1;
        vec2 e = v[j] - v[i];
        vec2 w = p - v[i];
        vec2 b = w - e * clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
        d = min(d, dot(b, b));
        bvec3 c = bvec3(p.y >= v[i].y, p.y < v[j].y, e.x * w.y > e.y * w.x);
        if (all(c) || all(not(c))) s *= -1.0;
    }
    return s * sqrt(d);
}

void main() {
    vec2 p = v_coords * size;
    float d = flecha(p);
    float dentro = clamp(0.5 - (d + 1.2), 0.0, 1.0);
    float cobertura = clamp(0.5 - d, 0.0, 1.0);
    gl_FragColor = mix(u_borde, u_relleno, dentro) * cobertura * alpha;
}
"#;

fn cursor_uniformes() -> Vec<smithay::backend::renderer::gles::Uniform<'static>> {
    use crate::estilo::{pm, tema};
    let t = tema();
    // Flecha clara con borde oscuro en temas oscuros, y al revés en los claros.
    let (relleno, borde) = if t.dark { (t.fg, t.bg) } else { (t.surface_raised, t.fg) };
    vec![
        smithay::backend::renderer::gles::Uniform::new("u_relleno", pm(relleno)),
        smithay::backend::renderer::gles::Uniform::new("u_borde", pm(borde)),
    ]
}

// ------------------------------------------------------------------ arranque

/// Primer conector conectado y un CRTC libre para él.
fn buscar_salida(drm: &DrmDevice) -> Option<(connector::Info, crtc::Handle)> {
    let recursos = drm.resource_handles().ok()?;
    for &c in recursos.connectors() {
        let Ok(info) = drm.get_connector(c, false) else { continue };
        if info.state() != connector::State::Connected || info.modes().is_empty() {
            continue;
        }
        for &enc in info.encoders() {
            let Ok(enc_info) = drm.get_encoder(enc) else { continue };
            if let Some(&crtc) = recursos.filter_crtcs(enc_info.possible_crtcs()).first() {
                return Some((info, crtc));
            }
        }
    }
    None
}

pub fn init_udev(event_loop: &mut EventLoop<'static, CalloopData>, data: &mut CalloopData) -> Result<(), Box<dyn std::error::Error>> {
    let (mut sesion, notificador) = LibSeatSession::new().map_err(|e| format!("no se pudo abrir la sesión (¿seatd o logind?): {e}"))?;
    let asiento = sesion.seat();

    // ---- GPU principal
    let ruta = primary_gpu(&asiento)
        .map_err(|e| format!("udev no pudo enumerar las GPU: {e}"))?
        .or_else(|| all_gpus(&asiento).ok()?.into_iter().next())
        .ok_or("no se encontró ninguna GPU")?;
    tracing::info!(gpu = %ruta.display(), "GPU principal");
    let fd = sesion
        .open(&ruta, OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK)
        .map_err(|e| format!("no se pudo abrir {}: {e}", ruta.display()))?;
    let fd = DrmDeviceFd::new(DeviceFd::from(fd));
    let nodo = DrmNode::from_file(&fd).map_err(|e| format!("nodo DRM: {e}"))?;
    let (drm, notificador_drm) = DrmDevice::new(fd.clone(), true).map_err(|e| format!("DRM: {e}"))?;
    let gbm = GbmDevice::new(fd).map_err(|e| format!("GBM: {e}"))?;
    // SAFETY: el GbmDevice vive mientras el EGLDisplay (los dos quedan en Tty).
    let pantalla_egl = unsafe { EGLDisplay::new(gbm.clone()) }.map_err(|e| format!("EGL sobre GBM: {e}"))?;
    let contexto = EGLContext::new(&pantalla_egl).map_err(|e| format!("contexto EGL: {e}"))?;
    // SAFETY: el contexto es nuevo y solo lo usa este renderizador.
    let mut renderer = unsafe { GlesRenderer::new(contexto) }.map_err(|e| format!("GLES: {e}"))?;

    let state = &mut data.state;
    state.shm_state.update_formats(renderer.shm_formats());
    // linux-dmabuf: las apps con GPU (GTK4, Firefox, juegos) comparten búferes sin copias.
    let formatos_dma = renderer.dmabuf_formats();
    let mut dmabuf_state = DmabufState::new();
    let _global = dmabuf_state.create_global::<crate::NexWm>(&data.display_handle, formatos_dma.clone());
    state.dmabuf_state = Some(dmabuf_state);

    let render_node = nodo.node_with_type(NodeType::Render).and_then(Result::ok);
    let asignador = GbmAllocator::new(gbm.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
    let exportador = GbmFramebufferExporter::new(gbm.clone(), render_node);
    let mut gestor: Gestor = DrmOutputManager::new(drm, asignador, exportador, Some(gbm), FORMATOS.iter().copied(), formatos_dma);

    // ---- monitor
    let (conector, crtc) = buscar_salida(gestor.device()).ok_or("no hay ningún monitor conectado")?;
    let modo_drm = conector
        .modes()
        .iter()
        .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
        .copied()
        .unwrap_or(conector.modes()[0]);
    let modo = WlMode::from(modo_drm);
    let nombre = format!("{}-{}", conector.interface().as_str(), conector.interface_id());
    let (mm_w, mm_h) = conector.size().unwrap_or((0, 0));
    let output = Output::new(
        nombre.clone(),
        PhysicalProperties {
            size: (mm_w as i32, mm_h as i32).into(),
            subpixel: Subpixel::Unknown,
            make: "NexWM".into(),
            model: nombre,
        },
    );
    let _global_salida = output.create_global::<crate::NexWm>(&data.display_handle);
    output.change_current_state(Some(modo), Some(Transform::Normal), None, Some((0, 0).into()));
    output.set_preferred(modo);
    state.space.map_output(&output, (0, 0));
    let planos = gestor.device().planes(&crtc).ok();
    let drm_output = gestor
        .initialize_output::<_, ElementoNex>(
            crtc,
            modo_drm,
            &[conector.handle()],
            &output,
            planos,
            &mut renderer,
            &DrmOutputRenderElements::default(),
        )
        .map_err(|e| format!("no se pudo iniciar la salida: {e:?}"))?;
    tracing::info!(modo = ?modo.size, hz = modo.refresh / 1000, "monitor listo");

    // El puntero empieza en el centro.
    if let Some(p) = state.seat.get_pointer() {
        let centro: Point<f64, Logical> = (modo.size.w as f64 / 2.0, modo.size.h as f64 / 2.0).into();
        p.set_location(centro);
    }

    let programa_cursor = renderer
        .compile_custom_pixel_shader(
            SHADER_CURSOR,
            &[UniformName::new("u_relleno", UniformType::_4f), UniformName::new("u_borde", UniformType::_4f)],
        )
        .map_err(|e| format!("shader del cursor: {e:?}"))?;
    let escena = Escena::new(&mut renderer);

    let tty = Rc::new(RefCell::new(Tty {
        sesion: sesion.clone(),
        renderer,
        escena,
        gestor,
        salida: Some((output, drm_output)),
        programa_cursor,
        cursor: None,
        esperando_vblank: false,
        pendiente: false,
        animando: false,
    }));

    // ---- pedir fotograma (ping desde cualquier parte del estado)
    let (ping, fuente_ping) = make_ping()?;
    state.redraw_ping = Some(ping);
    {
        let tty = tty.clone();
        event_loop.handle().insert_source(fuente_ping, move |_, _, data| tty.borrow_mut().render(data))?;
    }

    // ---- vblank
    {
        let tty = tty.clone();
        event_loop.handle().insert_source(notificador_drm, move |evento, _, data| match evento {
            DrmEvent::VBlank(_) => tty.borrow_mut().vblank(data),
            DrmEvent::Error(e) => tracing::error!(?e, "error DRM"),
        })?;
    }

    // ---- entrada
    let mut libinput = Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(sesion.clone().into());
    libinput
        .udev_assign_seat(&asiento)
        .map_err(|_| "libinput no pudo asignar el asiento")?;
    {
        let tty = tty.clone();
        event_loop
            .handle()
            .insert_source(LibinputInputBackend::new(libinput.clone()), move |evento, _, data| {
                if let InputEvent::DeviceAdded { .. } | InputEvent::DeviceRemoved { .. } = evento {
                    return;
                }
                data.state.process_input_event(evento);
                // Atajos que necesitan la sesión: cambiar de terminal virtual.
                if let Some(vt) = data.state.vt_pendiente.take() {
                    if let Err(e) = tty.borrow_mut().sesion.change_vt(vt) {
                        tracing::warn!(?e, vt, "no se pudo cambiar de VT");
                    }
                }
            })?;
    }

    // ---- pausar/reanudar al cambiar de VT
    {
        let tty = tty.clone();
        event_loop.handle().insert_source(notificador, move |evento, _, data| match evento {
            EventoSesion::PauseSession => {
                tracing::info!("sesión en pausa");
                libinput.suspend();
                tty.borrow_mut().gestor.pause();
            }
            EventoSesion::ActivateSession => {
                tracing::info!("sesión activa");
                if libinput.resume().is_err() {
                    tracing::warn!("libinput no se pudo reanudar");
                }
                let mut t = tty.borrow_mut();
                if let Err(e) = t.gestor.activate(false) {
                    tracing::warn!(?e, "no se pudo reactivar DRM");
                }
                t.esperando_vblank = false;
                drop(t);
                data.state.schedule_redraw();
            }
        })?;
    }

    // ---- udev: por ahora solo se registra (hotplug de monitores, pendiente)
    let udev = UdevBackend::new(&asiento).map_err(|e| format!("udev: {e}"))?;
    event_loop.handle().insert_source(udev, |evento, _, _| {
        if let UdevEvent::Changed { .. } = evento {
            tracing::info!("cambio en la GPU (hotplug aún sin soporte)");
        }
    })?;

    data.state.schedule_redraw();
    Ok(())
}
