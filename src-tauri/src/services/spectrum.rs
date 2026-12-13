//! Análisis del audio para el visualizador (RF-VIS). Lógica pura y probada, sin dependencias:
//! FFT radix-2 propia (1024 puntos, unos microsegundos por cuadro), ventana de Hann, bandas
//! logarítmicas de 40 Hz a 16 kHz, ganancia automática (F1-2: el audio capturado ronda −45 dBFS)
//! y suavizado. La interfaz solo dibuja los niveles (0–255) que salen de aquí.

pub const SAMPLE_RATE: f32 = 48_000.0;
pub const FFT_SIZE: usize = 1024;
pub const MIN_BANDS: usize = 8;
pub const MAX_BANDS: usize = 64;

const LOW_HZ: f32 = 40.0;
const HIGH_HZ: f32 = 16_000.0;
/// Por debajo de esto no hay sonido (el flujo de captura entrega ceros en pausa).
const SILENCE_DB: f32 = -90.0;
/// Rango visible bajo la referencia de la ganancia automática.
const RANGE_DB: f32 = 40.0;
/// La referencia no baja de aquí: con volumen bajo la animación es sutil, no amplificada.
const REF_FLOOR_DB: f32 = -40.0;
/// Velocidad a la que la referencia baja tras un pico.
const REF_DECAY_DB_PER_S: f32 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    pub bands: usize,
    /// 1.0 = 100 %.
    pub sensitivity: f32,
    /// 0 = sin suavizado; 0.95 = muy lento al caer.
    pub smoothing: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub bands: Vec<u8>,
    /// Silencio y todo a cero: no hace falta enviar más cuadros hasta que vuelva el sonido.
    pub silent: bool,
}

/// FFT compleja en el sitio (radix-2, iterativa). `re.len()` debe ser potencia de dos.
pub fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    debug_assert!(n.is_power_of_two() && im.len() == n);
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let angle = -2.0 * std::f32::consts::PI / len as f32;
        let (w_im, w_re) = angle.sin_cos();
        for start in (0..n).step_by(len) {
            let (mut c_re, mut c_im) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let a = start + k;
                let b = a + len / 2;
                let t_re = re[b] * c_re - im[b] * c_im;
                let t_im = re[b] * c_im + im[b] * c_re;
                re[b] = re[a] - t_re;
                im[b] = im[a] - t_im;
                re[a] += t_re;
                im[a] += t_im;
                let next = c_re * w_re - c_im * w_im;
                c_im = c_re * w_im + c_im * w_re;
                c_re = next;
            }
        }
        len <<= 1;
    }
}

/// Límites (en índices de la FFT) de `bands` bandas logarítmicas; cada banda tiene al menos un índice.
fn band_edges(bands: usize) -> Vec<(usize, usize)> {
    let bin = |f: f32| ((f / SAMPLE_RATE) * FFT_SIZE as f32).round() as usize;
    let mut out = Vec::with_capacity(bands);
    let mut lo = bin(LOW_HZ).max(1);
    for b in 1..=bands {
        let f = LOW_HZ * (HIGH_HZ / LOW_HZ).powf(b as f32 / bands as f32);
        let hi = bin(f).max(lo + 1).min(FFT_SIZE / 2);
        out.push((lo, hi.max(lo + 1)));
        lo = hi.min(FFT_SIZE / 2 - 1);
    }
    out
}

pub struct Analyzer {
    ring: Vec<f32>,
    pos: usize,
    hann: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
    edges: Vec<(usize, usize)>,
    levels: Vec<f32>,
    ref_db: f32,
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer {
    pub fn new() -> Self {
        let hann = (0..FFT_SIZE)
            .map(|i| {
                0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE as f32 - 1.0)).cos()
            })
            .collect();
        Self {
            ring: vec![0.0; FFT_SIZE],
            pos: 0,
            hann,
            re: vec![0.0; FFT_SIZE],
            im: vec![0.0; FFT_SIZE],
            edges: Vec::new(),
            levels: Vec::new(),
            ref_db: REF_FLOOR_DB,
        }
    }

    /// Muestras intercaladas estéreo (L, R, L, R…) en coma flotante.
    pub fn push_stereo(&mut self, data: &[f32]) {
        for pair in data.as_chunks::<2>().0 {
            let m = 0.5 * (pair[0] + pair[1]);
            self.ring[self.pos] = if m.is_finite() { m } else { 0.0 };
            self.pos = (self.pos + 1) % FFT_SIZE;
        }
    }

    /// Cuadro de espectro con los últimos `FFT_SIZE` valores. `dt`: segundos desde el anterior.
    pub fn spectrum_frame(&mut self, p: &Params, dt: f32) -> Frame {
        let bands = p.bands.clamp(MIN_BANDS, MAX_BANDS);
        if self.edges.len() != bands {
            self.edges = band_edges(bands);
        }
        for i in 0..FFT_SIZE {
            self.re[i] = self.ring[(self.pos + i) % FFT_SIZE] * self.hann[i];
            self.im[i] = 0.0;
        }
        fft(&mut self.re, &mut self.im);
        // Un seno a fondo de escala con ventana de Hann da |X| = N/4 → 0 dB.
        let full = (FFT_SIZE as f32 / 4.0).powi(2);
        let db: Vec<f32> = self
            .edges
            .iter()
            .map(|&(lo, hi)| {
                let power = (lo..hi)
                    .map(|k| self.re[k] * self.re[k] + self.im[k] * self.im[k])
                    .fold(0.0f32, f32::max);
                10.0 * (power / full).max(1e-12).log10()
            })
            .collect();
        self.finish(db, p, dt)
    }

    /// Cuadro a partir del pico de la sesión de audio (0–1), sin capturar audio (Windows 10).
    pub fn level_frame(&mut self, peak: f32, p: &Params, dt: f32) -> Frame {
        let bands = p.bands.clamp(MIN_BANDS, MAX_BANDS);
        let db = 20.0 * peak.clamp(0.0, 1.0).max(1e-6).log10();
        self.finish(vec![db; bands], p, dt)
    }

    fn finish(&mut self, db: Vec<f32>, p: &Params, dt: f32) -> Frame {
        let loudest = db.iter().copied().fold(f32::MIN, f32::max);
        let silent = loudest < SILENCE_DB;
        // Ganancia automática: la referencia sigue al pico y baja despacio, nunca por debajo del suelo.
        self.ref_db = if loudest > self.ref_db {
            loudest
        } else {
            (self.ref_db - REF_DECAY_DB_PER_S * dt).max(REF_FLOOR_DB)
        };
        let base = self.ref_db - RANGE_DB;
        let sensitivity = p.sensitivity.clamp(0.1, 4.0);
        // El suavizado está pensado para 60 cuadros/s; se ajusta al intervalo real.
        let keep = p.smoothing.clamp(0.0, 0.95).powf((dt * 60.0).max(0.0));
        self.levels.resize(db.len(), 0.0);
        for (level, d) in self.levels.iter_mut().zip(&db) {
            let target = if silent {
                0.0
            } else {
                ((d - base) / RANGE_DB * sensitivity).clamp(0.0, 1.0)
            };
            *level = if target > *level {
                *level + (target - *level) * 0.7
            } else {
                *level * keep + target * (1.0 - keep)
            };
        }
        let bands: Vec<u8> = self
            .levels
            .iter()
            .map(|l| (l * 255.0).round() as u8)
            .collect();
        Frame {
            silent: silent && bands.iter().all(|&b| b == 0),
            bands,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: Params = Params {
        bands: 32,
        sensitivity: 1.0,
        smoothing: 0.5,
    };
    const DT: f32 = 1.0 / 60.0;

    fn sine(freq: f32, amp: f32, frames: usize) -> Vec<f32> {
        (0..frames)
            .flat_map(|i| {
                let v = amp * (2.0 * std::f32::consts::PI * freq * i as f32 / SAMPLE_RATE).sin();
                [v, v]
            })
            .collect()
    }

    fn band_of(freq: f32, bands: usize) -> usize {
        let k = ((freq / SAMPLE_RATE) * FFT_SIZE as f32).round() as usize;
        band_edges(bands)
            .iter()
            .position(|&(lo, hi)| (lo..hi).contains(&k))
            .unwrap()
    }

    #[test]
    fn fft_matches_naive_dft() {
        let n = 64;
        let input: Vec<f32> = (0..n).map(|i| ((i * 7 % 13) as f32 - 6.0) / 6.0).collect();
        let (mut re, mut im) = (input.clone(), vec![0.0; n]);
        fft(&mut re, &mut im);
        for k in 0..n {
            let (mut sr, mut si) = (0.0f64, 0.0f64);
            for (t, x) in input.iter().enumerate() {
                let a = -2.0 * std::f64::consts::PI * (k * t) as f64 / n as f64;
                sr += *x as f64 * a.cos();
                si += *x as f64 * a.sin();
            }
            assert!((re[k] as f64 - sr).abs() < 1e-3, "re[{k}]");
            assert!((im[k] as f64 - si).abs() < 1e-3, "im[{k}]");
        }
    }

    #[test]
    fn bands_cover_the_range_without_gaps() {
        for bands in [MIN_BANDS, 32, MAX_BANDS] {
            let edges = band_edges(bands);
            assert_eq!(edges.len(), bands);
            assert!(edges.iter().all(|&(lo, hi)| hi > lo && hi <= FFT_SIZE / 2));
            assert!(edges.windows(2).all(|w| w[1].0 >= w[0].0));
        }
    }

    #[test]
    fn a_tone_lights_its_own_band() {
        let mut a = Analyzer::new();
        a.push_stereo(&sine(1_000.0, 0.5, FFT_SIZE));
        let mut f = a.spectrum_frame(&P, DT);
        for _ in 0..5 {
            f = a.spectrum_frame(&P, DT);
        }
        let hot = band_of(1_000.0, 32);
        let max = f.bands.iter().copied().max().unwrap();
        assert_eq!(f.bands[hot], max);
        assert!(max > 200);
        assert!(f.bands[0] < max / 2, "graves apagados: {:?}", f.bands);
        assert!(!f.silent);
    }

    #[test]
    fn silence_decays_to_a_silent_frame() {
        let mut a = Analyzer::new();
        a.push_stereo(&sine(440.0, 0.5, FFT_SIZE));
        a.spectrum_frame(&P, DT);
        a.push_stereo(&vec![0.0; FFT_SIZE * 2]);
        let mut frames = 0;
        while !a.spectrum_frame(&P, DT).silent {
            frames += 1;
            assert!(frames < 120, "no llega al silencio");
        }
    }

    #[test]
    fn quiet_audio_stays_subtle_and_sensitivity_scales() {
        let run = |amp: f32, sensitivity: f32| {
            let mut a = Analyzer::new();
            a.push_stereo(&sine(1_000.0, amp, FFT_SIZE));
            let p = Params { sensitivity, ..P };
            (0..10).map(|_| a.spectrum_frame(&p, DT)).last().unwrap()
        };
        let hot = band_of(1_000.0, 32);
        let loud = run(0.5, 1.0).bands[hot];
        // −76 dBFS: por debajo del suelo de la ganancia automática.
        let quiet = run(0.000_16, 1.0).bands[hot];
        assert!(quiet < loud / 2, "quiet {quiet} loud {loud}");
        assert!(run(0.000_16, 2.0).bands[hot] > quiet);
    }

    #[test]
    fn level_frames_follow_the_peak() {
        let mut a = Analyzer::new();
        let up = (0..5).map(|_| a.level_frame(0.5, &P, DT)).last().unwrap();
        assert_eq!(up.bands.len(), 32);
        assert!(up.bands.iter().all(|&b| b == up.bands[0] && b > 200));
        let mut frames = 0;
        while !a.level_frame(0.0, &P, DT).silent {
            frames += 1;
            assert!(frames < 120);
        }
    }

    #[test]
    fn band_count_is_clamped_and_can_change() {
        let mut a = Analyzer::new();
        a.push_stereo(&sine(500.0, 0.3, FFT_SIZE));
        assert_eq!(
            a.spectrum_frame(&Params { bands: 2, ..P }, DT).bands.len(),
            MIN_BANDS
        );
        assert_eq!(
            a.spectrum_frame(&Params { bands: 500, ..P }, DT)
                .bands
                .len(),
            MAX_BANDS
        );
        assert_eq!(a.spectrum_frame(&P, DT).bands.len(), 32);
    }
}
