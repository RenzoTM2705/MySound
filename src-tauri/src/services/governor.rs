//! Límite de cuadros del visualizador según energía y carga (TRD §6.2, D-33). Puro: los datos los
//! lee `platform::power` y el tiempo llega como argumento.

use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Power {
    /// Enchufado (o sin batería).
    Ac,
    Battery,
    /// Ahorro de batería / de energía de Windows activado.
    Saver,
}

/// Con batería.
pub const BATTERY_FPS: u32 = 30;
/// Con ahorro de energía: igual que "reducir movimiento" (casi estático).
pub const SAVER_FPS: u32 = 8;
/// Con el equipo saturado.
pub const BUSY_FPS: u32 = 15;

/// Uso total por encima del cual el equipo cuenta como saturado…
const BUSY_ABOVE: f32 = 0.85;
/// …y por debajo del cual se recupera (histéresis: no oscilar en el límite).
const CALM_BELOW: f32 = 0.70;
/// Tiempo seguido por encima (o por debajo) para cambiar de estado.
const HOLD: Duration = Duration::from_secs(10);

/// Detecta carga elevada sostenida a partir de muestras de uso total (0–1).
#[derive(Debug, Default)]
pub struct LoadTracker {
    busy: bool,
    /// Desde cuándo las muestras apuntan al estado contrario al actual.
    crossing: Option<Instant>,
}

impl LoadTracker {
    /// Añade una muestra y devuelve si el equipo está saturado.
    pub fn sample(&mut self, usage: f32, now: Instant) -> bool {
        let towards_other = if self.busy {
            usage < CALM_BELOW
        } else {
            usage > BUSY_ABOVE
        };
        if !towards_other {
            self.crossing = None;
        } else {
            let since = *self.crossing.get_or_insert(now);
            if now.duration_since(since) >= HOLD {
                self.busy = !self.busy;
                self.crossing = None;
            }
        }
        self.busy
    }

    pub fn busy(&self) -> bool {
        self.busy
    }
}

/// Cuadros por segundo efectivos: lo pedido, recortado por energía y carga.
pub fn fps_cap(requested: u32, power: Power, busy: bool) -> u32 {
    let mut fps = requested;
    match power {
        Power::Ac => {}
        Power::Battery => fps = fps.min(BATTERY_FPS),
        Power::Saver => fps = fps.min(SAVER_FPS),
    }
    if busy {
        fps = fps.min(BUSY_FPS);
    }
    fps.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_and_load_lower_the_rate() {
        assert_eq!(fps_cap(60, Power::Ac, false), 60);
        assert_eq!(fps_cap(60, Power::Battery, false), 30);
        assert_eq!(fps_cap(20, Power::Battery, false), 20);
        assert_eq!(fps_cap(60, Power::Saver, false), 8);
        assert_eq!(fps_cap(60, Power::Ac, true), 15);
        assert_eq!(fps_cap(60, Power::Saver, true), 8);
        assert_eq!(fps_cap(0, Power::Ac, false), 1);
    }

    #[test]
    fn load_needs_ten_seconds_each_way() {
        let t0 = Instant::now();
        let s = |n: u64| t0 + Duration::from_secs(n);
        let mut load = LoadTracker::default();
        assert!(!load.sample(0.95, s(0)));
        assert!(!load.sample(0.95, s(9)));
        // Un respiro reinicia la cuenta.
        assert!(!load.sample(0.80, s(10)));
        assert!(!load.sample(0.95, s(11)));
        assert!(load.sample(0.95, s(21)));
        // Entre 70 y 85 % sigue saturado (histéresis).
        assert!(load.sample(0.75, s(40)));
        assert!(load.sample(0.50, s(41)));
        assert!(load.sample(0.50, s(50)));
        assert!(!load.sample(0.50, s(51)));
        assert!(!load.busy());
    }
}
