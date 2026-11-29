//! Lanzador de aplicaciones NexFluid.
//!
//! Membrana que emerge sobre la barra con un campo de búsqueda y la lista de apps
//! (archivos `.desktop` de las rutas XDG). Se abre con la gota de la barra, con
//! Super sola o con Ctrl+Alt+Espacio. Escribir filtra, ↑/↓ mueven la selección
//! (indicador líquido), Enter o clic abre, Esc o clic fuera cierra.
//!
//! Optimización: las apps se leen solo al abrir; cerrado no cuesta nada.

use std::{collections::HashSet, path::PathBuf, time::Instant};

use nexfluid_tokens::{motion_family, Rgba};
use smithay::{
    backend::renderer::{
        element::{memory::MemoryRenderBufferRenderElement, Kind},
        gles::{element::PixelShaderElement, GlesPixelProgram, GlesRenderer, Uniform},
    },
    input::keyboard::Keysym,
    utils::{Logical, Point, Rectangle},
};

use crate::{
    animacion::Valor,
    barra,
    decoracion::{ElementoNex, ElementoVentana},
    estilo::{exponente_esquina, pm, pm_alfa, radio, tema, direccion, SOMBRA, SOMBRA_Y},
    state::NexWm,
    texto::{self, CacheTexto},
};

const ANCHO: i32 = 440;
const ALTO_MAX: i32 = 560;
const PAD: i32 = 12;
const ALTO_CAMPO: i32 = 44;
const ALTO_FILA: i32 = 40;
const TAM: f32 = 14.0;
/// Desplazamiento vertical al emerger (px).
const SUBIDA: f32 = 14.0;

#[derive(Debug, Clone)]
pub struct App {
    pub nombre: String,
    exec: String,
    terminal: bool,
    /// Nombre y ejecutable en minúsculas y sin tildes, para buscar.
    clave: String,
}

/// Minúsculas y sin tildes: «Configuración» encuentra «configuracion».
fn normalizar(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            c => c,
        })
        .collect()
}

fn directorios() -> Vec<PathBuf> {
    let mut v = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match std::env::var_os("XDG_DATA_HOME") {
        Some(d) => v.push(PathBuf::from(d)),
        None => v.extend(home.map(|h| h.join(".local/share"))),
    }
    let sistema = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    v.extend(sistema.split(':').filter(|s| !s.is_empty()).map(PathBuf::from));
    v.into_iter().map(|d| d.join("applications")).collect()
}

/// Lee una entrada `.desktop`; `None` si no se debe mostrar.
fn leer_desktop(contenido: &str, idioma: &str) -> Option<App> {
    let mut en_entrada = false;
    let (mut nombre, mut nombre_local, mut exec) = (None, None, None);
    let mut terminal = false;
    for linea in contenido.lines() {
        let linea = linea.trim();
        if linea.starts_with('[') {
            en_entrada = linea == "[Desktop Entry]";
            continue;
        }
        if !en_entrada {
            continue;
        }
        let Some((k, v)) = linea.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "Type" if v != "Application" => return None,
            "NoDisplay" | "Hidden" if v == "true" => return None,
            "Name" => nombre = Some(v.to_owned()),
            "Exec" => exec = Some(v.to_owned()),
            "Terminal" => terminal = v == "true",
            k if k == format!("Name[{idioma}]") => nombre_local = Some(v.to_owned()),
            _ => {}
        }
    }
    let nombre = nombre_local.or(nombre)?;
    // Quitar los códigos de campo (%f, %U…): el lanzador no pasa archivos.
    let exec: String = exec?
        .split_whitespace()
        .filter(|p| !(p.starts_with('%') && p.len() == 2))
        .collect::<Vec<_>>()
        .join(" ");
    let clave = normalizar(&format!("{nombre} {}", exec.split_whitespace().next().unwrap_or("")));
    Some(App {
        nombre,
        exec,
        terminal,
        clave,
    })
}

/// Todas las apps instaladas, sin duplicados (gana la ruta del usuario) y en orden alfabético.
pub fn cargar_apps() -> Vec<App> {
    let idioma = std::env::var("LANG")
        .ok()
        .and_then(|l| l.split(['_', '.']).next().map(str::to_owned))
        .unwrap_or_else(|| "es".into());
    let mut vistos = HashSet::new();
    let mut apps = Vec::new();
    for dir in directorios() {
        let Ok(entradas) = std::fs::read_dir(&dir) else { continue };
        for e in entradas.flatten() {
            let ruta = e.path();
            if ruta.extension().is_none_or(|x| x != "desktop") {
                continue;
            }
            let id = ruta.file_name().map(|n| n.to_owned());
            if !vistos.insert(id) {
                continue;
            }
            if let Some(app) = std::fs::read_to_string(&ruta).ok().and_then(|c| leer_desktop(&c, &idioma)) {
                apps.push(app);
            }
        }
    }
    apps.sort_by_key(|a| normalizar(&a.nombre));
    apps
}

/// Lanza un comando como cliente de NexWM, desligado del compositor.
///
/// Doble fork: `sh` deja el programa en segundo plano y termina enseguida (se
/// recoge aquí mismo); el programa queda adoptado por init y nunca es un zombi.
/// No se ignora SIGCHLD: esa disposición se hereda y rompe `waitpid` en los
/// hijos (Xwayland no podría compilar el teclado con xkbcomp, por ejemplo).
pub fn lanzar(comando: &str) {
    let mut cmd = std::process::Command::new("sh");
    cmd.arg("-c").arg(format!("{comando} &"));
    // Las apps deben abrirse dentro de NexWM: Wayland nativo, y X11 a través de nuestro
    // Xwayland (nunca en el servidor X anfitrión del modo anidado).
    match crate::xwayland::DISPLAY_X.get() {
        Some(n) => cmd.env("DISPLAY", format!(":{n}")),
        None => cmd.env_remove("DISPLAY"),
    };
    cmd.env("GDK_BACKEND", "wayland")
        .env("QT_QPA_PLATFORM", "wayland")
        .env("SDL_VIDEODRIVER", "wayland")
        .env("MOZ_ENABLE_WAYLAND", "1");
    cmd.stdin(std::process::Stdio::null());
    if let Err(e) = cmd.status() {
        tracing::warn!(%e, comando, "no se pudo lanzar");
    }
}

pub struct Lanzador {
    apps: Vec<App>,
    pub consulta: String,
    /// Índices de `apps` que coinciden, ya ordenados por relevancia.
    filtrados: Vec<usize>,
    pub seleccion: usize,
    desplazamiento: usize,
}

impl Lanzador {
    pub fn new() -> Self {
        let mut l = Self {
            apps: cargar_apps(),
            consulta: String::new(),
            filtrados: Vec::new(),
            seleccion: 0,
            desplazamiento: 0,
        };
        l.filtrar();
        l
    }

    fn filtrar(&mut self) {
        let q = normalizar(self.consulta.trim());
        let mut v: Vec<(u8, usize)> = self
            .apps
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                if q.is_empty() {
                    return Some((0, i));
                }
                // Primero las que empiezan por la búsqueda, luego las que la contienen en una palabra, luego el resto.
                if a.clave.starts_with(&q) {
                    Some((0, i))
                } else if a.clave.split_whitespace().any(|p| p.starts_with(&q)) {
                    Some((1, i))
                } else if a.clave.contains(&q) {
                    Some((2, i))
                } else {
                    None
                }
            })
            .collect();
        v.sort();
        self.filtrados = v.into_iter().map(|(_, i)| i).collect();
        self.seleccion = 0;
        self.desplazamiento = 0;
    }

    pub fn escribir(&mut self, c: char) {
        self.consulta.push(c);
        self.filtrar();
    }

    pub fn borrar(&mut self) {
        self.consulta.pop();
        self.filtrar();
    }

    pub fn mover(&mut self, delta: i32, visibles: usize) {
        if self.filtrados.is_empty() {
            return;
        }
        let n = self.filtrados.len() as i32;
        self.seleccion = (self.seleccion as i32 + delta).rem_euclid(n) as usize;
        self.ajustar_desplazamiento(visibles);
    }

    fn ajustar_desplazamiento(&mut self, visibles: usize) {
        let visibles = visibles.max(1);
        if self.seleccion < self.desplazamiento {
            self.desplazamiento = self.seleccion;
        } else if self.seleccion >= self.desplazamiento + visibles {
            self.desplazamiento = self.seleccion + 1 - visibles;
        }
    }

    pub fn seleccionada(&self) -> Option<&App> {
        self.filtrados.get(self.seleccion).map(|&i| &self.apps[i])
    }

    pub fn abrir_seleccionada(&self) {
        if let Some(app) = self.seleccionada() {
            let cmd = if app.terminal {
                format!("{} -e {}", crate::config::config().terminal, app.exec)
            } else {
                app.exec.clone()
            };
            lanzar(&cmd);
        }
    }
}

// ------------------------------------------------------------------ disposición

pub struct Disposicion {
    pub panel: Rectangle<i32, Logical>,
    pub campo: Rectangle<i32, Logical>,
    /// (índice en `filtrados`, rectángulo de la fila)
    pub filas: Vec<(usize, Rectangle<i32, Logical>)>,
    pub visibles: usize,
}

pub fn disponer(state: &NexWm, l: &Lanzador) -> Option<Disposicion> {
    let util = state.area_util()?;
    let b = barra::disponer(state)?;
    let g = direccion().gap as i32;
    let ancho = ANCHO.min(util.size.w - 2 * g);
    let alto = ALTO_MAX.min(util.size.h - 2 * g);
    let panel = Rectangle::new((b.panel.loc.x, b.panel.loc.y - g - alto).into(), (ancho, alto).into());
    let campo = Rectangle::new(
        (panel.loc.x + PAD, panel.loc.y + PAD).into(),
        (ancho - 2 * PAD, ALTO_CAMPO).into(),
    );
    let y0 = campo.loc.y + ALTO_CAMPO + PAD;
    let visibles = ((panel.loc.y + alto - PAD - y0) / ALTO_FILA).max(1) as usize;
    let filas = (l.desplazamiento..l.filtrados.len().min(l.desplazamiento + visibles))
        .enumerate()
        .map(|(k, i)| {
            (
                i,
                Rectangle::new(
                    (campo.loc.x, y0 + k as i32 * ALTO_FILA).into(),
                    (campo.size.w, ALTO_FILA).into(),
                ),
            )
        })
        .collect();
    Some(Disposicion {
        panel,
        campo,
        filas,
        visibles,
    })
}

// ------------------------------------------------------------------ acciones en el estado

impl NexWm {
    pub fn alternar_lanzador(&mut self) {
        self.lanzador = match self.lanzador.take() {
            Some(_) => None,
            None => Some(Lanzador::new()),
        };
        self.schedule_redraw();
    }

    pub fn cerrar_lanzador(&mut self) {
        if self.lanzador.take().is_some() {
            self.schedule_redraw();
        }
    }

    /// Tecla con el lanzador abierto (se la queda entera: no llega a ningún cliente).
    pub fn tecla_lanzador(&mut self, sym: Keysym) {
        let visibles = self
            .lanzador
            .as_ref()
            .and_then(|l| disponer(self, l))
            .map_or(1, |d| d.visibles);
        let Some(l) = self.lanzador.as_mut() else { return };
        match sym {
            Keysym::Escape => {
                self.cerrar_lanzador();
                return;
            }
            Keysym::Return | Keysym::KP_Enter => {
                l.abrir_seleccionada();
                self.cerrar_lanzador();
                return;
            }
            Keysym::Down | Keysym::Tab => l.mover(1, visibles),
            Keysym::Up | Keysym::ISO_Left_Tab => l.mover(-1, visibles),
            Keysym::BackSpace => l.borrar(),
            s => {
                if let Some(c) = s.key_char().filter(|c| !c.is_control()) {
                    l.escribir(c);
                }
            }
        }
        self.schedule_redraw();
    }

    /// Puntero sobre el lanzador: la fila bajo él pasa a ser la seleccionada.
    /// Devuelve `true` si el punto está dentro del panel.
    pub fn puntero_lanzador(&mut self, p: Point<f64, Logical>) -> bool {
        let Some(d) = self.lanzador.as_ref().and_then(|l| disponer(self, l)) else { return false };
        if let Some((i, _)) = d.filas.iter().find(|(_, r)| r.to_f64().contains(p)) {
            if let Some(l) = self.lanzador.as_mut() {
                l.seleccion = *i;
            }
        }
        d.panel.to_f64().contains(p)
    }

    /// Clic con el lanzador abierto: abre la fila pulsada; fuera del panel, lo cierra.
    pub fn clic_lanzador(&mut self, p: Point<f64, Logical>) {
        let Some(d) = self.lanzador.as_ref().and_then(|l| disponer(self, l)) else { return };
        if !d.panel.to_f64().contains(p) {
            self.cerrar_lanzador();
            return;
        }
        if let Some((i, _)) = d.filas.iter().find(|(_, r)| r.to_f64().contains(p)) {
            if let Some(l) = self.lanzador.as_mut() {
                l.seleccion = *i;
                l.abrir_seleccionada();
            }
            self.cerrar_lanzador();
        }
    }
}

// ------------------------------------------------------------------ pintado

pub struct PintorLanzador {
    programa: GlesPixelProgram,
    panel: Option<PixelShaderElement>,
    ultimo: Option<Vec<Uniform<'static>>>,
    aparicion: Valor,
    sel_y: Valor,
    sel_visible: bool,
    textos: CacheTexto,
    /// Última disposición mostrada, para seguir pintando mientras se desvanece al cerrar.
    fantasma: Option<(Rectangle<i32, Logical>, Rectangle<i32, Logical>)>,
}

impl PintorLanzador {
    /// Usa el programa de la barra (misma membrana, misma gramática visual).
    pub fn new(programa: GlesPixelProgram) -> Self {
        Self {
            programa,
            panel: None,
            ultimo: None,
            aparicion: Valor::new(motion_family::CONTENT, 0.0),
            sel_y: Valor::new(motion_family::INDICATOR, 0.0).en_pixeles(),
            sel_visible: false,
            textos: CacheTexto::default(),
            fantasma: None,
        }
    }

    /// Añade el lanzador encima de todo. `true` si algo se sigue moviendo.
    pub fn elementos(&mut self, renderer: &mut GlesRenderer, state: &NexWm, ahora: Instant, salida: &mut Vec<ElementoNex>) -> bool {
        let abierto = state.lanzador.is_some();
        self.aparicion.ir_a(if abierto { 1.0 } else { 0.0 }, ahora);
        let mut moviendo = self.aparicion.avanzar(ahora);
        let a = self.aparicion.unidad();
        if a < 0.004 {
            self.panel = None;
            self.ultimo = None;
            self.fantasma = None;
            self.sel_visible = false;
            return moviendo;
        }
        let t = tema();
        let subida = ((1.0 - a) * SUBIDA).round() as i32;
        let mut capa: Vec<ElementoVentana> = Vec::new();
        let alto_txt = texto::alto(TAM);
        let mut texto_en = |capa: &mut Vec<ElementoVentana>, s: &str, color: Rgba, x: i32, r: Rectangle<i32, Logical>| {
            if let Some((buf, _)) = self.textos.obtener(s, color, TAM) {
                let pos = (x as f64, (r.loc.y + subida + (r.size.h - alto_txt) / 2) as f64);
                if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(renderer, pos, &buf, Some(a), None, None, Kind::Unspecified) {
                    capa.push(ElementoVentana::Texto(e));
                }
            }
        };

        let (panel, campo, sel) = match state.lanzador.as_ref().and_then(|l| disponer(state, l).map(|d| (l, d))) {
            Some((l, d)) => {
                // Campo de búsqueda: la consulta con un cursor, o el texto de ayuda.
                let (s, color) = if l.consulta.is_empty() {
                    ("Buscar aplicaciones…".to_owned(), t.fg_subtle)
                } else {
                    (format!("{}|", l.consulta), t.fg)
                };
                let s = texto::recortar(&s, TAM, (d.campo.size.w - 2 * PAD) as f32);
                texto_en(&mut capa, &s, color, d.campo.loc.x + PAD, d.campo);
                let mut sel = None;
                for (i, r) in &d.filas {
                    let app = &l.apps[l.filtrados[*i]];
                    let elegida = *i == l.seleccion;
                    if elegida {
                        sel = Some(*r);
                    }
                    let nombre = texto::recortar(&app.nombre, TAM, (r.size.w - 2 * PAD) as f32);
                    texto_en(&mut capa, &nombre, if elegida { t.fg } else { t.fg_muted }, r.loc.x + PAD, *r);
                }
                if d.filas.is_empty() {
                    let r = Rectangle::new((d.campo.loc.x, d.campo.loc.y + ALTO_CAMPO + PAD).into(), (d.campo.size.w, ALTO_FILA).into());
                    texto_en(&mut capa, "Sin resultados", t.fg_subtle, r.loc.x + PAD, r);
                }
                self.fantasma = Some((d.panel, d.campo));
                (d.panel, d.campo, sel)
            }
            None => match self.fantasma {
                // Cerrándose: solo la membrana, desvaneciéndose.
                Some((p, c)) => (p, c, None),
                None => return moviendo,
            },
        };
        self.textos.fin_de_fotograma();

        // Indicador de selección: se desliza entre filas (resorte magnético).
        if let Some(r) = sel {
            if !self.sel_visible {
                self.sel_y.fijar(r.loc.y as f32);
            }
            self.sel_y.ir_a(r.loc.y as f32, ahora);
        }
        self.sel_visible = sel.is_some();
        moviendo |= self.sel_y.avanzar(ahora);

        let panel_v = Rectangle::new((panel.loc.x, panel.loc.y + subida).into(), panel.size);
        let lienzo = Rectangle::<i32, Logical>::new(
            (panel_v.loc.x - SOMBRA, panel_v.loc.y - SOMBRA).into(),
            (panel_v.size.w + 2 * SOMBRA, panel_v.size.h + 2 * SOMBRA + SOMBRA_Y).into(),
        );
        let local = |r: Rectangle<i32, Logical>, dy: i32| {
            [
                (r.loc.x - lienzo.loc.x) as f32,
                (r.loc.y + dy - lienzo.loc.y) as f32,
                r.size.w as f32,
                r.size.h as f32,
            ]
        };
        let ind = match sel {
            Some(r) => [
                (r.loc.x - lienzo.loc.x) as f32,
                self.sel_y.valor() + subida as f32 - lienzo.loc.y as f32,
                r.size.w as f32,
                r.size.h as f32,
            ],
            None => [0.0; 4],
        };
        let uniforms = vec![
            Uniform::new("u_panel", local(panel, subida)),
            Uniform::new("u_radio", radio()),
            Uniform::new("u_exp", exponente_esquina()),
            Uniform::new("u_fondo", pm_alfa(t.surface_raised, a)),
            Uniform::new("u_linea", pm_alfa(t.border, a)),
            Uniform::new("u_trazo", direccion().edge),
            Uniform::new("u_sombra", pm_alfa(t.depth, a)),
            Uniform::new("u_difuso", SOMBRA as f32),
            Uniform::new("u_sombra_y", SOMBRA_Y as f32),
            Uniform::new("u_ind", ind),
            Uniform::new("u_ind_fondo", pm_alfa(t.accent_soft, a)),
            Uniform::new("u_ind_linea", pm_alfa(t.accent, 0.8 * a)),
            // El «hover» de la barra se usa aquí como el campo de búsqueda hundido.
            Uniform::new("u_hov", local(campo, subida)),
            Uniform::new("u_hov_fondo", pm_alfa(t.surface_sunken, a)),
            Uniform::new("u_inicio", [0.0, 0.0, -1.0, 0.0]),
            Uniform::new("u_acento", pm(t.accent)),
        ];
        match &mut self.panel {
            Some(p) => {
                if self.ultimo.as_ref() != Some(&uniforms) {
                    p.resize(lienzo, None);
                    p.update_uniforms(uniforms.clone());
                }
            }
            None => {
                self.panel = Some(PixelShaderElement::new(
                    self.programa.clone(),
                    lienzo,
                    None,
                    1.0,
                    uniforms.clone(),
                    Kind::Unspecified,
                ))
            }
        }
        self.ultimo = Some(uniforms);
        capa.push(ElementoVentana::Marco(self.panel.clone().unwrap()));
        salida.splice(0..0, capa.into_iter().map(ElementoNex::Ventana));
        moviendo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_desktop_y_quita_codigos() {
        let d = "[Desktop Entry]\nType=Application\nName=Terminal\nName[es]=Terminal Foot\nExec=foot %U\nTerminal=false\n";
        let a = leer_desktop(d, "es").unwrap();
        assert_eq!(a.nombre, "Terminal Foot");
        assert_eq!(a.exec, "foot");
        assert!(leer_desktop("[Desktop Entry]\nType=Application\nName=X\nExec=x\nNoDisplay=true\n", "es").is_none());
    }

    #[test]
    fn busca_sin_tildes() {
        assert_eq!(normalizar("Configuración"), "configuracion");
    }
}
