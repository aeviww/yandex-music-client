use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Lock-free post-EQ bands, bass onset and sustained musical dynamics.
#[derive(Default)]
pub(crate) struct Meter {
    bands: AtomicU32,
    hit: AtomicU32,
    climax: AtomicU32,
}

#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub bands: [f32; 4],
    pub hit: u32,
    pub climax: f32,
}

impl Meter {
    pub fn sample(&self) -> Sample {
        Sample {
            bands: self.bands.load(Relaxed).to_le_bytes().map(unit),
            hit: self.hit.load(Relaxed),
            climax: f32::from_bits(self.climax.load(Relaxed)),
        }
    }

    fn publish(&self, bands: [f32; 4], onset: f32, climax: f32) {
        self.bands
            .store(u32::from_le_bytes(bands.map(byte)), Relaxed);
        self.climax.store(climax.to_bits(), Relaxed);
        if onset > 0. {
            // The serial distinguishes successive hits of identical strength.
            let series = (self.hit.load(Relaxed) & !0xff).wrapping_add(0x100);
            self.hit.store(series | u32::from(byte(onset)), Relaxed);
        }
    }

    pub fn reset_levels(&self) {
        self.bands.store(0, Relaxed);
        self.climax.store(0, Relaxed);
    }
}

fn unit(v: u8) -> f32 {
    v as f32 / 255.
}

fn byte(v: f32) -> u8 {
    (v.clamp(0., 1.) * 255.).round() as u8
}

/// Runs on the existing FFT hop clock, not the UI clock: low-band spectral
/// flux catches drum attacks even between frames. A slower floor rejects
/// sustained bass and lets quiet tracks keep their dynamics.
#[derive(Default)]
pub(crate) struct Detector {
    previous: [f32; 7],
    floor: f32,
    refractory: f32,
    climax: Climax,
}

impl Detector {
    pub fn update(&mut self, amplitudes: [f32; 32], dt: f32, meter: &Meter) {
        let peak = |band: &[f32]| band.iter().copied().fold(0., f32::max);
        let low = peak(&amplitudes[..7]);
        let mid = peak(&amplitudes[7..21]);
        let high = peak(&amplitudes[21..]);
        let flux: f32 = amplitudes[..7]
            .iter()
            .zip(self.previous)
            .map(|(now, before)| (now - before).max(0.))
            .sum::<f32>()
            / 7.;
        let novelty = (low - self.floor).max(0.);
        self.refractory = (self.refractory - dt).max(0.);
        let onset = if self.refractory == 0.
            && low > 0.045
            && novelty > 0.014 + self.floor * 0.24
            && flux > 0.0045 + self.floor * 0.055
        {
            self.refractory = 0.30;
            (0.20 + 0.28 * novelty / (self.floor + 0.075) + 1.4 * flux).min(0.65)
        } else {
            0.
        };
        self.previous.copy_from_slice(&amplitudes[..7]);
        self.floor = slew(self.floor, low, dt, 0.22, 0.55);

        // A soft knee keeps both quiet songs and already-hot masters expressive.
        let response = |x: f32, knee: f32| {
            let x = (x - 0.001).max(0.);
            (1.22 * x / (x + knee)).min(1.)
        };
        let bands = [
            response(low, 0.20),
            response(mid, 0.15),
            response(high, 0.075),
            response(low.max(mid * 0.88).max(high * 0.70), 0.26),
        ];
        // Band peaks alone miss a denser arrangement at similar peak volume.
        let fullness =
            amplitudes.iter().map(|&x| response(x, 0.045)).sum::<f32>() / amplitudes.len() as f32;
        let climax = self
            .climax
            .update([bands[0], bands[1], bands[2]], fullness, dt);
        meter.publish(bands, onset, climax);
    }
}

/// A section-level swell, deliberately independent of the kick/onset detector.
/// It compares a sustained, broad spectrum with the last few seconds of this
/// track, instead of treating every loud sample or beat as a climax.
#[derive(Default)]
struct Climax {
    envelope: [f32; 3],
    fullness: f32,
    baseline: f32,
    history: f32,
    build: f32,
    lull: f32,
    cooldown: f32,
    active: bool,
}

impl Climax {
    fn intensity(bands: [f32; 3], fullness: f32) -> f32 {
        let [bass, mids, air] = bands;
        0.26 * bass + 0.30 * mids + 0.18 * air + 0.26 * fullness
    }

    fn update(&mut self, bands: [f32; 3], fullness: f32, dt: f32) -> f32 {
        for (envelope, level) in self.envelope.iter_mut().zip(bands) {
            *envelope = slew(*envelope, level, dt, 0.24, 0.70);
        }
        self.fullness = slew(self.fullness, fullness, dt, 0.24, 0.70);
        let energy = Self::intensity(self.envelope, self.fullness);
        let instant = Self::intensity(bands, fullness);

        // A loud intro must establish its normal level, not start a peak.
        // Silent lead-ins do not count as a reference.
        if self.history < 3.2 {
            if instant > 0.035 {
                if self.history == 0. {
                    self.baseline = instant;
                }
                self.baseline = slew(self.baseline, energy, dt, 0.65, 1.8);
                self.history += dt;
            }
            return 0.;
        }

        let reference = self.baseline.max(0.025);
        let contrast = energy - reference;
        let rise = 0.055 + reference * 0.20;
        let breadth = self.envelope.iter().filter(|&&v| v > 0.12).count() >= 2;

        if self.active {
            // Hold across individual beats, then let the wave settle when the
            // arrangement genuinely thins out. The pre-rise baseline is kept
            // until the section ends, so its sustained energy cannot retrigger.
            if contrast < rise * 0.45 || !breadth {
                self.lull += dt;
            } else {
                self.lull = (self.lull - dt * 2.).max(0.);
            }
            if self.lull >= 0.85 {
                self.active = false;
                self.build = 0.;
                self.lull = 0.;
                self.cooldown = 2.5;
                return 0.;
            }
            return (0.35 + (contrast - rise * 0.45).max(0.) * 3.0).clamp(0.35, 1.);
        }

        self.cooldown = (self.cooldown - dt).max(0.);
        let building = self.cooldown == 0.
            && breadth
            && energy > 0.15
            && contrast > rise
            && instant > reference + rise * 0.65;
        if building {
            self.build += dt;
            if self.build >= 0.75 {
                self.active = true;
            }
        } else {
            // A short hit cannot charge a full section; however a small gap
            // between notes does not immediately throw the build away.
            self.build = (self.build - 1.3 * dt).max(0.);
        }

        // Adapt across phrases rather than on every transient. Freeze the
        // rising reference while we assess a possible new section.
        if self.build == 0. {
            self.baseline = slew(self.baseline, energy, dt, 11., 4.5);
        }
        if self.active {
            (0.35 + (contrast - rise * 0.45).max(0.) * 3.0).clamp(0.35, 1.)
        } else {
            0.
        }
    }
}
pub(crate) fn slew(value: f32, target: f32, dt: f32, attack: f32, release: f32) -> f32 {
    let time = if target > value { attack } else { release };
    target + (value - target) * (-dt / time).exp()
}

const REST: [f32; 3] = [3.; 3];

pub(crate) struct Motion {
    pub phase: f32,
    /// Bass body, impact, mids and air.
    pub sound: [f32; 4],
    pub climax: f32,
    pub rings: [f32; 3],
    pub weights: [f32; 3],
    impulse: f32,
    ring: usize,
    hit: u32,
    audible: bool,
    serial: u64,
    time: Option<f64>,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            phase: 0.,
            sound: [0.; 4],
            climax: 0.,
            rings: REST,
            weights: [0.; 3],
            impulse: 0.,
            ring: 0,
            hit: 0,
            audible: false,
            serial: 0,
            time: None,
        }
    }
}

impl Motion {
    pub fn dt(&mut self, now: f64) -> f32 {
        let elapsed = self.time.replace(now).map_or(0., |prev| now - prev);
        if elapsed > 0.25 {
            // The surface was hidden or blocked. Never draw old hits as new ones.
            self.reset();
        }
        elapsed.clamp(0., 0.12) as f32
    }
    pub fn reset(&mut self) {
        self.sound = [0.; 4];
        self.climax = 0.;
        self.rings = REST;
        self.weights = [0.; 3];
        self.audible = false;
        self.impulse = 0.;
    }

    pub fn ripple(&mut self, strength: f32) {
        self.rings[self.ring] = 0.;
        self.weights[self.ring] = strength;
        self.ring = (self.ring + 1) % self.rings.len();
        self.impulse = self.impulse.max(strength);
    }

    pub fn update(&mut self, dt: f32, sample: Sample, audible: bool, serial: u64) {
        if dt == 0. && self.audible == audible && self.serial == serial {
            return;
        }
        let [bass, mids, air, level] = if audible { sample.bands } else { [0.; 4] };
        let next_track = self.serial != serial;
        let entering = audible && (!self.audible || next_track);
        if next_track {
            self.climax = 0.;
        }
        self.audible = audible;
        self.serial = serial;
        self.rings = self.rings.map(|age| (age + dt).min(REST[0]));
        self.impulse *= (-dt / 0.32).exp();
        if sample.hit != self.hit {
            self.hit = sample.hit;
            if audible && !entering {
                self.ripple(unit(sample.hit as u8));
            }
        }
        self.sound[1] = slew(self.sound[1], self.impulse, dt, 0.13, 0.38);
        self.sound[0] = slew(self.sound[0], bass * 0.72 + level * 0.28, dt, 0.14, 0.44);
        self.sound[2] = slew(self.sound[2], mids, dt, 0.16, 0.40);
        self.sound[3] = slew(self.sound[3], air, dt, 0.14, 0.33);
        // Swell the whole scene over seconds, not in sync with individual kicks.
        let climax = if audible && !next_track {
            sample.climax
        } else {
            0.
        };
        self.climax = slew(self.climax, climax, dt, 0.72, 1.35);
        let [body, impact, mids, _] = self.sound;
        if audible || body > 0.008 || impact > 0.008 || self.climax > 0.008 {
            let drift = if audible { 0.17 } else { 0. };
            self.phase +=
                dt * (drift + body * 0.45 + impact * 0.48 + mids * 0.24 + self.climax * 0.30);
        }
    }

    pub fn moving(&self) -> bool {
        self.climax > 0.008
            || self.sound.iter().any(|&v| v > 0.008)
            || self.rings.iter().any(|&age| age < 1.3)
    }
}
