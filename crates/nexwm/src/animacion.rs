//! Valores animados con los resortes de NexFluid.
//!
//! El resorte es analítico (`nexfluid_tokens::Spring::step`): el resultado no
//! depende de cuántos fotogramas haya, así que un fotograma lento o perdido no
//! cambia la trayectoria. Un valor asentado no consume nada y no pide fotogramas.

use std::{sync::OnceLock, time::Instant};

use nexfluid_tokens::{motion_family, MotionPreset, Spring, SpringState};

/// Paso máximo: tras una pausa larga (p. ej. la app en segundo plano) se
/// avanza como mucho esto, para no saltar al final de golpe.
const DT_MAX: f32 = 0.1;
/// Por debajo de 1/255 no se distingue ni en opacidad ni (para la escala usada) en posición.
const REPOSO: f32 = 1.0 / 255.0;

/// `NEXWM_SIN_MOVIMIENTO=1`: movimiento reducido, todo es inmediato.
pub fn sin_movimiento() -> bool {
    static V: OnceLock<bool> = OnceLock::new();
    *V.get_or_init(|| std::env::var_os("NEXWM_SIN_MOVIMIENTO").is_some_and(|v| v != "0"))
}

#[derive(Debug, Clone, Copy)]
pub struct Valor {
    estado: SpringState,
    objetivo: f32,
    resorte: Spring,
    /// Distancia al objetivo por debajo de la cual se da por asentado.
    reposo: f32,
    /// `None` = asentado: no hay reloj corriendo.
    ultimo: Option<Instant>,
}

impl Valor {
    pub fn new(preset: MotionPreset, inicial: f32) -> Self {
        Self {
            estado: SpringState {
                value: inicial,
                velocity: 0.0,
            },
            objetivo: inicial,
            resorte: preset.params().spring,
            reposo: REPOSO,
            ultimo: None,
        }
    }

    /// Para valores en píxeles: basta con llegar a un cuarto de píxel.
    pub fn en_pixeles(mut self) -> Self {
        self.reposo = 0.25;
        self
    }

    pub fn valor(&self) -> f32 {
        self.estado.value
    }

    /// Valor limitado a 0..1 (para colores y opacidades; el sobrepaso se usa en formas).
    pub fn unidad(&self) -> f32 {
        self.estado.value.clamp(0.0, 1.0)
    }

    pub fn ir_a(&mut self, objetivo: f32, ahora: Instant) {
        if objetivo == self.objetivo {
            return;
        }
        self.objetivo = objetivo;
        if sin_movimiento() {
            self.estado = SpringState {
                value: objetivo,
                velocity: 0.0,
            };
            self.ultimo = None;
        } else if self.ultimo.is_none() {
            self.ultimo = Some(ahora);
        }
    }

    /// Suma `delta` al valor actual y deja que el resorte lo devuelva a su objetivo
    /// (p. ej. desplazamiento visual tras recolocar una ventana).
    pub fn empujar(&mut self, delta: f32, ahora: Instant) {
        if sin_movimiento() || delta == 0.0 {
            return;
        }
        self.estado.value += delta;
        if self.ultimo.is_none() {
            self.ultimo = Some(ahora);
        }
    }

    /// Coloca el valor (y el objetivo) en `v` sin animar.
    pub fn fijar(&mut self, v: f32) {
        self.objetivo = v;
        self.detener();
    }

    /// Salta al objetivo sin animar.
    pub fn detener(&mut self) {
        self.estado = SpringState {
            value: self.objetivo,
            velocity: 0.0,
        };
        self.ultimo = None;
    }

    /// Avanza hasta `ahora`. Devuelve `true` si sigue en movimiento.
    pub fn avanzar(&mut self, ahora: Instant) -> bool {
        let Some(ultimo) = self.ultimo else { return false };
        let dt = (ahora - ultimo).as_secs_f32().min(DT_MAX);
        self.estado = self.resorte.step(self.estado, self.objetivo, dt);
        if Spring::settled(self.estado, self.objetivo, self.reposo) {
            self.estado = SpringState {
                value: self.objetivo,
                velocity: 0.0,
            };
            self.ultimo = None;
            false
        } else {
            self.ultimo = Some(ahora);
            true
        }
    }
}

/// Estado animado de una ventana.
#[derive(Debug, Clone, Copy)]
pub struct AnimVentana {
    /// 0 → 1 al abrirse (familia `content`: emerge una vez, sin rebote).
    pub aparicion: Valor,
    /// 0 → 1 al recibir el foco (familia `indicator`).
    pub foco: Valor,
    /// Hover de los botones (familia `control`: presión elástica).
    pub hover_cerrar: Valor,
    pub hover_max: Valor,
    pub hover_min: Valor,
    /// Desplazamiento visual (px) que el resorte lleva a 0 al recolocar la ventana
    /// (familia `surface`: viscosa, sin rebote).
    pub dx: Valor,
    pub dy: Valor,
}

impl AnimVentana {
    pub fn new(ahora: Instant) -> Self {
        let mut aparicion = Valor::new(motion_family::CONTENT, 0.0);
        aparicion.ir_a(1.0, ahora);
        Self {
            aparicion,
            foco: Valor::new(motion_family::INDICATOR, 0.0),
            hover_cerrar: Valor::new(motion_family::CONTROL, 0.0),
            hover_max: Valor::new(motion_family::CONTROL, 0.0),
            hover_min: Valor::new(motion_family::CONTROL, 0.0),
            dx: Valor::new(motion_family::SURFACE, 0.0).en_pixeles(),
            dy: Valor::new(motion_family::SURFACE, 0.0).en_pixeles(),
        }
    }

    /// Avanza todo; `true` si algo sigue moviéndose.
    pub fn avanzar(&mut self, ahora: Instant) -> bool {
        // `|` y no `||`: hay que avanzar todos aunque el primero siga activo.
        self.aparicion.avanzar(ahora)
            | self.foco.avanzar(ahora)
            | self.hover_cerrar.avanzar(ahora)
            | self.hover_max.avanzar(ahora)
            | self.hover_min.avanzar(ahora)
            | self.dx.avanzar(ahora)
            | self.dy.avanzar(ahora)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn llega_y_se_detiene() {
        let t0 = Instant::now();
        let mut v = Valor::new(MotionPreset::Calm, 0.0);
        v.ir_a(1.0, t0);
        let mut t = t0;
        let mut activo = true;
        for _ in 0..240 {
            t += Duration::from_millis(16);
            activo = v.avanzar(t);
            if !activo {
                break;
            }
        }
        assert!(!activo, "calm debería asentarse en < 4 s");
        assert_eq!(v.valor(), 1.0);
    }

    #[test]
    fn asentado_no_pide_fotogramas() {
        let mut v = Valor::new(MotionPreset::Flow, 0.5);
        assert!(!v.avanzar(Instant::now()));
    }
}
