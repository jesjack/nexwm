//! Resorte amortiguado resuelto de forma analítica (puerto de `stepSpring` de @nexfluid/core).
//!
//! La solución cerrada no depende del framerate: avanzar 1/60 s dos veces da lo
//! mismo que 1/30 s una vez. Así el compositor puede saltarse fotogramas (o
//! dormir) sin que la animación cambie, y no necesita paso fijo.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpringState {
    pub value: f32,
    pub velocity: f32,
}

const CRITICAL_EPSILON: f32 = 1e-4;

impl Spring {
    pub fn natural_frequency(&self) -> f32 {
        f32::sqrt(self.stiffness / self.mass)
    }
    pub fn damping_ratio(&self) -> f32 {
        self.damping / (2.0 * f32::sqrt(self.stiffness * self.mass))
    }

    /// Avanza `dt` segundos hacia `target`. Puro.
    pub fn step(&self, s: SpringState, target: f32, dt: f32) -> SpringState {
        if dt <= 0.0 {
            return s;
        }
        let w0 = self.natural_frequency();
        let zeta = self.damping_ratio();
        let x0 = s.value - target;
        let v0 = s.velocity;
        let (x, v);
        if (zeta - 1.0).abs() < CRITICAL_EPSILON {
            let b = v0 + w0 * x0;
            let e = f32::exp(-w0 * dt);
            x = (x0 + b * dt) * e;
            v = (v0 - w0 * b * dt) * e;
        } else if zeta < 1.0 {
            let wd = w0 * f32::sqrt(1.0 - zeta * zeta);
            let e = f32::exp(-zeta * w0 * dt);
            let (sn, c) = (wd * dt).sin_cos();
            x = e * (x0 * c + ((v0 + zeta * w0 * x0) / wd) * sn);
            v = e * (v0 * c - ((w0 * w0 * x0 + zeta * w0 * v0) / wd) * sn);
        } else {
            let root = f32::sqrt(zeta * zeta - 1.0);
            let r1 = -w0 * (zeta - root);
            let r2 = -w0 * (zeta + root);
            let c2 = (v0 - r1 * x0) / (r2 - r1);
            let c1 = x0 - c2;
            let (e1, e2) = (f32::exp(r1 * dt), f32::exp(r2 * dt));
            x = c1 * e1 + c2 * e2;
            v = r1 * c1 * e1 + r2 * c2 * e2;
        }
        SpringState { value: target + x, velocity: v }
    }

    /// ¿Ya llegó? Cuando es `true` el compositor deja de pedir fotogramas.
    pub fn settled(s: SpringState, target: f32, epsilon: f32) -> bool {
        (s.value - target).abs() < epsilon && s.velocity.abs() < epsilon
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MotionPreset;

    #[test]
    fn independiente_del_framerate() {
        let p = MotionPreset::Flow.params().spring;
        let s0 = SpringState::default();
        let a = p.step(p.step(s0, 1.0, 1.0 / 60.0), 1.0, 1.0 / 60.0);
        let b = p.step(s0, 1.0, 1.0 / 30.0);
        assert!((a.value - b.value).abs() < 1e-5);
    }

    #[test]
    fn viscous_no_rebota() {
        let p = MotionPreset::Viscous.params().spring;
        let mut s = SpringState::default();
        for _ in 0..600 {
            s = p.step(s, 1.0, 1.0 / 240.0);
            assert!(s.value <= 1.0 + 1e-4, "sobrepaso {}", s.value);
        }
    }

    #[test]
    fn se_asienta() {
        let p = MotionPreset::Elastic.params().spring;
        let s = p.step(SpringState::default(), 1.0, 3.0);
        assert!(Spring::settled(s, 1.0, 1e-3));
    }
}
