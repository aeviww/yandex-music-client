use super::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
pub const HZ: [u32; 10] = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
#[derive(Default)]
pub struct Meter {
    pub attenuation: AtomicU32,
    /// Fade times of the ducking, 0 stands for the defaults.
    pub attack_ms: AtomicU32,
    pub release_ms: AtomicU32,
    pub bands: [AtomicU32; 4],
    pub quiet_ms: AtomicU32,
    pub spectrum: [AtomicU32; 32],
    pub(crate) wave: crate::wave::signal::Meter,
    pub eq: std::sync::Mutex<[i8; 10]>,
}
// Hann-windowed FFT on actual post-EQ audio, one mono frame per sample time.
const FFT: usize = 2048;
struct Spectrum {
    samples: [f32; FFT],
    re: [f32; FFT],
    im: [f32; FFT],
    window: [f32; FFT],
    twiddle: [(f32, f32); FFT / 2],
    len: usize,
    channel_sum: f32,
    wave: crate::wave::signal::Detector,
}
impl Spectrum {
    fn new() -> Self {
        Self {
            samples: [0.; FFT],
            re: [0.; FFT],
            im: [0.; FFT],
            window: std::array::from_fn(|i| {
                0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / (FFT - 1) as f32).cos()
            }),
            twiddle: std::array::from_fn(|i| {
                let (s, c) = (-std::f32::consts::TAU * i as f32 / FFT as f32).sin_cos();
                (c, s)
            }),
            len: 0,
            channel_sum: 0.,
            wave: Default::default(),
        }
    }
    fn push(&mut self, sample: f32, channel: usize, channels: usize, rate: u32, meter: &Meter) {
        self.channel_sum += sample;
        if channel + 1 != channels {
            return;
        }
        self.samples[self.len] = self.channel_sum / channels as f32;
        self.channel_sum = 0.;
        self.len += 1;
        if self.len != FFT {
            return;
        }
        for i in 0..FFT {
            let j = i.reverse_bits() >> (usize::BITS - FFT.trailing_zeros());
            self.re[j] = self.samples[i] * self.window[i];
            self.im[j] = 0.;
        }
        let mut span = 2;
        while span <= FFT {
            let half = span / 2;
            for base in (0..FFT).step_by(span) {
                for i in 0..half {
                    let (c, s) = self.twiddle[i * FFT / span];
                    let (a, b) = (base + i, base + i + half);
                    let (r, v) = (
                        self.re[b] * c - self.im[b] * s,
                        self.re[b] * s + self.im[b] * c,
                    );
                    self.re[b] = self.re[a] - r;
                    self.im[b] = self.im[a] - v;
                    self.re[a] += r;
                    self.im[a] += v;
                }
            }
            span *= 2;
        }
        let max_hz = 16000_f32.min(rate as f32 / 2.);
        let bin = |f: f32| {
            (40. * (max_hz / 40.).powf(f) * FFT as f32 / rate as f32)
                .clamp(1., (FFT / 2 - 1) as f32)
        };
        let magnitude = |i: usize| (self.re[i].hypot(self.im[i]) * 4. / FFT as f32).max(1e-8);
        let mut amplitudes = [0.; 32];
        for (i, target) in meter.spectrum.iter().enumerate() {
            let lo = bin(i as f32 / 32.);
            let hi = bin((i + 1) as f32 / 32.);
            let mid = (lo + hi) * 0.5;
            let mut amplitude = 0.;
            if lo.ceil() <= hi.floor() {
                for j in lo.ceil() as usize..=hi.floor() as usize {
                    amplitude = f32::max(amplitude, magnitude(j));
                }
            } else {
                amplitude = egui::lerp(
                    magnitude(mid.floor() as usize)..=magnitude(mid.ceil() as usize),
                    mid.fract(),
                );
            }
            amplitudes[i] = amplitude;
            let db = 20. * amplitude.max(1e-8).log10();
            target.store(((db + 66.) / 56.).clamp(0., 1.).to_bits(), Relaxed);
        }
        self.wave.update(amplitudes, (FFT / 2) as f32 / rate as f32, &meter.wave);
        self.samples.copy_within(FFT / 2..FFT, 0);
        self.len = FFT / 2;
    }
}
#[derive(Clone, Copy, Default)]
struct Filter {
    b: [f32; 5],
    z: [f32; 2],
}
impl Filter {
    fn tune(&mut self, hz: u32, rate: u32, gain: i8) {
        if gain == 0 || hz * 2 >= rate {
            *self = Self::default();
            return;
        }
        let w = std::f32::consts::TAU * hz as f32 / rate as f32;
        let alpha = w.sin() / 2.2;
        let a = 10f32.powf(gain as f32 / 40.);
        let norm = 1. / (1. + alpha / a);
        self.b = [
            1. + alpha * a,
            -2. * w.cos(),
            1. - alpha * a,
            2. * w.cos(),
            alpha / a - 1.,
        ]
        .map(|n| n * norm);
    }
    fn process(&mut self, x: f32) -> f32 {
        let [b0, b1, b2, a1, a2] = self.b;
        if b0 == 0. {
            return x;
        }
        let y = x * b0 + self.z[0];
        self.z = [x * b1 + y * a1 + self.z[1], x * b2 + y * a2];
        y
    }
}
pub struct Audio<S> {
    attenuation: f32,
    inner: S,
    meter: Arc<Meter>,
    filters: Vec<[Filter; 10]>,
    gains: [i8; 10],
    n: usize,
    low: f32,
    mid: f32,
    sums: [f32; 4],
    spectrum: Spectrum,
    last_samples: Vec<f32>,
    seek_from: Vec<f32>,
    seek_frames: usize,
    seek_length: usize,
    quiet_samples: u64,
}
impl<S: Source<Item = i16>> Audio<S> {
    pub fn new(inner: S, meter: Arc<Meter>) -> Self {
        Self {
            attenuation: f32::from_bits(meter.attenuation.load(Relaxed)),
            filters: vec![[Filter::default(); 10]; inner.channels() as usize],
            last_samples: vec![0.; inner.channels() as usize],
            seek_from: vec![0.; inner.channels() as usize],
            seek_length: (inner.sample_rate() as usize * 12 / 1000).max(1),
            seek_frames: 0,
            quiet_samples: 0,
            inner,
            meter,
            gains: [0; 10],
            n: 0,
            low: 0.,
            mid: 0.,
            sums: [0.; 4],
            spectrum: Spectrum::new(),
        }
    }
    pub fn fade_in(mut self) -> Self {
        self.seek_from.fill(0.);
        self.seek_frames = self.seek_length;
        self
    }
}
impl<S: Source<Item = i16>> Iterator for Audio<S> {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        let mut x = self.inner.next()? as f32 / 32768.;
        if self.n % 1024 == 0 {
            if let Ok(g) = self.meter.eq.try_lock() {
                if *g != self.gains {
                    self.gains = *g;
                    for ch in &mut self.filters {
                        for (i, f) in ch.iter_mut().enumerate() {
                            f.tune(HZ[i], self.inner.sample_rate(), g[i]);
                        }
                    }
                }
            }
        }
        let c = self.n % self.filters.len();
        if self.gains != [0; 10] {
            for f in &mut self.filters[c] {
                x = f.process(x);
            }
        }
        // Keep each channel continuous across a discontinuous seek. A short
        // smoothstep removes the click without changing timeline or pitch.
        x = x.clamp(-1., 32767. / 32768.);
        if self.seek_frames > 0 {
            let t = 1. - self.seek_frames as f32 / self.seek_length as f32;
            let mix = t * t * (3. - 2. * t);
            x = self.seek_from[c] * (1. - mix) + x * mix;
            if c + 1 == self.filters.len() {
                self.seek_frames -= 1;
            }
        }
        self.last_samples[c] = x;
        if x.abs() < 0.004 {
            self.quiet_samples = self.quiet_samples.saturating_add(1);
        } else {
            self.quiet_samples = 0;
            self.meter.quiet_ms.store(0, Relaxed);
        }
        if self.n % 1024 == 0 {
            let samples_per_second = self.inner.sample_rate() as u64 * self.inner.channels() as u64;
            self.meter.quiet_ms.store(
                (self.quiet_samples.saturating_mul(1000) / samples_per_second.max(1)).min(u32::MAX as u64) as u32,
                Relaxed,
            );
        }
        self.spectrum.push(
            x,
            c,
            self.filters.len(),
            self.inner.sample_rate(),
            &self.meter,
        );
        self.low += 0.012 * (x - self.low);
        self.mid += 0.16 * (x - self.mid);
        for (sum, s) in self
            .sums
            .iter_mut()
            .zip([self.low, self.mid - self.low, x - self.mid, x])
        {
            *sum += s * s
        }
        self.n += 1;
        if self.n % 1024 == 0 {
            for (i, sum) in self.sums.iter_mut().enumerate() {
                self.meter.bands[i].store(((*sum / 1024.).sqrt() * 4.).min(1.).to_bits(), Relaxed);
                *sum = 0.;
            }
        }
        // Smooth both edges after silence detection and EQ, once per frame.
        if c == 0 {
            let target = f32::from_bits(self.meter.attenuation.load(Relaxed));
            if self.attenuation != target {
                let (time, default) = if target > self.attenuation {
                    (&self.meter.attack_ms, 45)
                } else {
                    (&self.meter.release_ms, 250)
                };
                let ms = match time.load(Relaxed) {
                    0 => default,
                    ms => ms,
                };
                let delta = 1000. / (self.inner.sample_rate() as f32 * ms as f32);
                self.attenuation += (target - self.attenuation).clamp(-delta, delta);
            }
        }
        Some((x * (1. - self.attenuation) * 32768.) as i16)
    }
}
impl<S: Source<Item = i16>> Source for Audio<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }
    fn channels(&self) -> u16 {
        self.inner.channels()
    }
    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        self.inner.try_seek(pos)?;
        self.seek_from.copy_from_slice(&self.last_samples);
        self.seek_frames = self.seek_length;
        self.spectrum.len = 0;
        self.spectrum.channel_sum = 0.;
        self.spectrum.wave = Default::default();
        self.meter.wave.reset_levels();
        self.n = 0;
        self.quiet_samples = 0;
        self.meter.quiet_ms.store(0, Relaxed);
        self.low = 0.;
        self.mid = 0.;
        self.sums = [0.; 4];
        for c in &mut self.filters {
            for f in c {
                f.z = [0.; 2]
            }
        }
        Ok(())
    }
}

#[test]
fn ducking_fades_both_channels_and_restores_the_original_level() {
    let meter = Arc::new(Meter::default());
    let signal = rodio::buffer::SamplesBuffer::new(2, 48000, vec![12000i16; 48000]);
    let mut audio = Audio::new(signal, meter.clone());
    meter.attenuation.store(0.75f32.to_bits(), Relaxed);
    let first = audio.next().unwrap();
    assert_eq!(audio.next(), Some(first));
    assert!((11000..12000).contains(&first));
    assert_eq!(audio.nth(4800), Some(3000));
    meter.attenuation.store(0, Relaxed);
    assert_eq!(audio.nth(24000), Some(12000));
}
