//! Reverb as `src/systems/audio.js` sets it, with the impulses of `src/systems/reverbPresets.js`: Unity's
//! AudioReverbZone presets (Cave, Stoneroom, Quarry, or a preset of the caller's own), each an impulse response made
//! from its I3DL2 numbers and played through a convolver hung off the reverb send. Both masters (the effects and the
//! music) feed the send; the wet joins the mix before the limiter.
//!
//! Two ways in, as in the JS: `set_reverb` (one zone, Better Ambience's), and the held zone (`hold`, `zone`, `fade`,
//! `release`) a place takes while it crossfades between two presets. While the zone is held, `set_reverb` answers
//! false and changes nothing.
//!
//! The convolver is uniformly partitioned (FFT blocks of `BLOCK` samples). The blocks cost `BLOCK` samples of delay,
//! which an impulse starting with at least `BLOCK` silent samples (every preset at 44.1 kHz and over) hides exactly;
//! at lower rates the wet comes `latency()` samples late.

use std::collections::HashMap;
use std::sync::Arc;

use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

/// A Unity AudioReverbPreset's I3DL2 numbers: room levels and reflections/reverb levels in millibels, times in
/// seconds, the HF reference in Hz, diffusion and density in percent (unused by the impulse, kept for the table).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReverbPreset {
    pub room: f64,
    pub room_hf: f64,
    pub decay_time: f64,
    pub decay_hf_ratio: f64,
    pub reflections: f64,
    pub reflections_delay: f64,
    pub reverb: f64,
    pub reverb_delay: f64,
    pub hf_reference: f64,
    pub diffusion: f64,
    pub density: f64,
}

pub const CAVE: ReverbPreset = ReverbPreset {
    room: -1000.0,
    room_hf: 0.0,
    decay_time: 2.91,
    decay_hf_ratio: 1.3,
    reflections: -602.0,
    reflections_delay: 0.015,
    reverb: -302.0,
    reverb_delay: 0.022,
    hf_reference: 5000.0,
    diffusion: 100.0,
    density: 100.0,
};
pub const STONEROOM: ReverbPreset = ReverbPreset {
    room: -1000.0,
    room_hf: -300.0,
    decay_time: 2.31,
    decay_hf_ratio: 0.64,
    reflections: -711.0,
    reflections_delay: 0.012,
    reverb: 83.0,
    reverb_delay: 0.017,
    hf_reference: 5000.0,
    diffusion: 100.0,
    density: 100.0,
};
pub const QUARRY: ReverbPreset = ReverbPreset {
    room: -1000.0,
    room_hf: -1000.0,
    decay_time: 1.49,
    decay_hf_ratio: 0.83,
    reflections: -10000.0,
    reflections_delay: 0.061,
    reverb: 500.0,
    reverb_delay: 0.025,
    hf_reference: 5000.0,
    diffusion: 100.0,
    density: 100.0,
};

/// `REVERB_PRESET[name]`.
pub fn reverb_preset(name: &str) -> Option<ReverbPreset> {
    match name {
        "Cave" => Some(CAVE),
        "Stoneroom" => Some(STONEROOM),
        "Quarry" => Some(QUARRY),
        _ => None,
    }
}

/// `mbToGain`: millibels to a linear gain.
pub fn mb_to_gain(mb: f64) -> f64 {
    10f64.powf(mb / 2000.0)
}

/// The JS xorshift noise in [-1, 1), on its int32 arithmetic.
fn noise(seed: u32) -> impl FnMut() -> f64 {
    let mut x = seed as i32;
    move || {
        x ^= x << 13;
        x ^= ((x as u32) >> 17) as i32;
        x ^= x << 5;
        (x as u32) as f64 / 4294967296.0 * 2.0 - 1.0
    }
}

/// `reverbImpulseSamples`: the preset's stereo impulse at `sample_rate`: early-reflection taps, then a noise tail
/// decaying 60 dB over the decay time (its high band over decay time x HF ratio), normalised to the reverb level.
pub fn reverb_impulse_samples(p: &ReverbPreset, sample_rate: f64) -> [Vec<f32>; 2] {
    let length = (((p.reverb_delay + p.decay_time) * sample_rate).ceil() as usize).max(1);
    let mut out = [vec![0f32; length], vec![0f32; length]];
    let room = mb_to_gain(p.room);
    let room_hf = mb_to_gain(p.room_hf);
    let refl = mb_to_gain(p.reflections) * room;
    let tail = mb_to_gain(p.reverb) * room;
    for (ch, o) in out.iter_mut().enumerate() {
        for (k, t) in [0.0, 0.011, 0.019, 0.027, 0.034].into_iter().enumerate() {
            let shift = if ch == 1 { 0.003 } else { 0.0 };
            let i = ((p.reflections_delay + t + shift) * sample_rate).floor() as usize;
            if i < length {
                o[i] = (o[i] as f64 + refl * 0.75f64.powi(k as i32)) as f32;
            }
        }
    }
    let start = (p.reverb_delay * sample_rate).floor() as usize;
    let low_decay = 1000f64.ln() / (p.decay_time * sample_rate);
    let high_decay = 1000f64.ln() / (p.decay_time * p.decay_hf_ratio.max(0.05) * sample_rate);
    let alpha = (-p.hf_reference * std::f64::consts::PI / (sample_rate / 2.0)).exp();
    for (ch, o) in out.iter_mut().enumerate() {
        let mut rnd = noise(0x9e37_79b9u32.wrapping_add(ch as u32 * 7919));
        let mut low = 0.0;
        let mut raw = vec![0f32; length.saturating_sub(start)];
        let mut energy = 0.0;
        for (t, r) in raw.iter_mut().enumerate() {
            let n = rnd();
            low = low * alpha + n * (1.0 - alpha);
            let high = n - low;
            let t = t as f64;
            let v = low * (-low_decay * t).exp() + high * room_hf * (-high_decay * t).exp();
            *r = v as f32;
            energy += v * v;
        }
        let k = if energy > 0.0 { tail / energy.sqrt() } else { 0.0 };
        for (t, &r) in raw.iter().enumerate() {
            o[start + t] = (o[start + t] as f64 + r as f64 * k) as f32;
        }
    }
    out
}

/// The convolver's block (samples): its FFTs are twice this.
pub const BLOCK: usize = 512;

/// A stereo ConvolverNode with `normalize` off: each output channel is its input channel convolved with that channel
/// of the impulse (the Web Audio spec's two-channel response).
pub struct Convolver {
    fwd: Arc<dyn RealToComplex<f32>>,
    inv: Arc<dyn ComplexToReal<f32>>,
    /// Each channel's impulse, a spectrum per block-long partition.
    parts: [Vec<Vec<Complex<f32>>>; 2],
    /// Each channel's last input spectra, newest at `head`.
    history: [Vec<Vec<Complex<f32>>>; 2],
    head: usize,
    /// The last two blocks of input, and how far the newest is filled.
    window: [Vec<f32>; 2],
    fill: usize,
    /// The wet block being played out.
    out: [Vec<f32>; 2],
    latency: usize,
    spectrum: Vec<Complex<f32>>,
    acc: Vec<Complex<f32>>,
    time: Vec<f32>,
}

impl Convolver {
    pub fn new(impulse: &[Vec<f32>; 2]) -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let (fwd, inv) = (planner.plan_fft_forward(2 * BLOCK), planner.plan_fft_inverse(2 * BLOCK));
        // leading silence (up to a block) stands in for the block's delay
        let lead = impulse.iter().map(|c| c.iter().position(|&s| s != 0.0).unwrap_or(c.len())).min().unwrap_or(0);
        let skip = lead.min(BLOCK);
        let len = impulse.iter().map(|c| c.len().saturating_sub(skip)).max().unwrap_or(0);
        let count = len.div_ceil(BLOCK).max(1);
        let bins = BLOCK + 1;
        let mut buf = vec![0f32; 2 * BLOCK];
        let parts = [0, 1].map(|ch| {
            let c = impulse[ch].get(skip..).unwrap_or(&[]);
            (0..count)
                .map(|p| {
                    buf.fill(0.0);
                    let from = (p * BLOCK).min(c.len());
                    let to = ((p + 1) * BLOCK).min(c.len());
                    buf[..to - from].copy_from_slice(&c[from..to]);
                    let mut s = vec![Complex::default(); bins];
                    fwd.process(&mut buf, &mut s).expect("FFT sizes match");
                    s
                })
                .collect()
        });
        Self {
            history: [0, 1].map(|_| vec![vec![Complex::default(); bins]; count]),
            parts,
            head: 0,
            window: [vec![0.0; 2 * BLOCK], vec![0.0; 2 * BLOCK]],
            fill: 0,
            out: [vec![0.0; BLOCK], vec![0.0; BLOCK]],
            latency: BLOCK - skip,
            spectrum: vec![Complex::default(); bins],
            acc: vec![Complex::default(); bins],
            time: vec![0.0; 2 * BLOCK],
            fwd,
            inv,
        }
    }

    /// How many samples late the wet is against the impulse (0 when the impulse opens with a block of silence).
    pub fn latency(&self) -> usize {
        self.latency
    }

    /// One stereo input frame in, one wet frame out.
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let y = (self.out[0][self.fill], self.out[1][self.fill]);
        self.window[0][BLOCK + self.fill] = l;
        self.window[1][BLOCK + self.fill] = r;
        self.fill += 1;
        if self.fill == BLOCK {
            self.fill = 0;
            self.block();
        }
        y
    }

    /// Overlap-save over the last two blocks: the newest input spectrum times each partition, summed.
    fn block(&mut self) {
        let count = self.parts[0].len();
        let scale = 1.0 / (2 * BLOCK) as f32;
        for ch in 0..2 {
            self.time.copy_from_slice(&self.window[ch]);
            self.fwd.process(&mut self.time, &mut self.spectrum).expect("FFT sizes match");
            self.history[ch][self.head].copy_from_slice(&self.spectrum);
            self.acc.fill(Complex::default());
            for p in 0..count {
                let x = &self.history[ch][(self.head + count - p) % count];
                for ((a, &xv), &h) in self.acc.iter_mut().zip(x).zip(&self.parts[ch][p]) {
                    *a += xv * h;
                }
            }
            // the inverse wants real DC and Nyquist bins; they are, up to rounding
            self.acc[0].im = 0.0;
            self.acc[BLOCK].im = 0.0;
            self.inv.process(&mut self.acc, &mut self.time).expect("FFT sizes match");
            for (o, &t) in self.out[ch].iter_mut().zip(&self.time[BLOCK..]) {
                *o = t * scale;
            }
            self.window[ch].copy_within(BLOCK.., 0);
        }
        self.head = (self.head + 1) % count;
    }
}

/// A gain ramped linearly from one value to another between two times (an AudioParam's linear ramp).
#[derive(Debug, Clone, Copy)]
struct Ramp {
    from: f64,
    to: f64,
    t0: f64,
    t1: f64,
}

impl Ramp {
    fn at(v: f64) -> Self {
        Self { from: v, to: v, t0: 0.0, t1: 0.0 }
    }
    fn value(&self, t: f64) -> f64 {
        if t >= self.t1 {
            self.to
        } else if t <= self.t0 {
            self.from
        } else {
            self.from + (self.to - self.from) * (t - self.t0) / (self.t1 - self.t0)
        }
    }
    fn toward(&mut self, now: f64, v: f64, seconds: f64) {
        *self = Self { from: self.value(now), to: v, t0: now, t1: now + seconds };
    }
}

/// One slot of the held zone: its preset, its convolver and its wet gain.
struct Slot {
    preset: Option<String>,
    conv: Option<Convolver>,
    wet: Ramp,
}

impl Slot {
    fn empty() -> Self {
        Self { preset: None, conv: None, wet: Ramp::at(0.0) }
    }
}

struct Zone {
    slots: [Slot; 2],
    live: usize,
}

/// The reverb send and what hangs off it (`setReverb`'s one zone, or the held zone's two slots).
pub struct ReverbBus {
    sample_rate: f64,
    simple: Option<(Convolver, String)>,
    owner: Option<String>,
    zone: Option<Zone>,
    held: HashMap<String, Arc<[Vec<f32>; 2]>>,
}

impl ReverbBus {
    pub fn new(sample_rate: f64) -> Self {
        Self { sample_rate, simple: None, owner: None, zone: None, held: HashMap::new() }
    }

    /// `setReverb`: one of the named presets, or `None` to take the zone off. False while the zone is held, and for
    /// an unknown name (the zone that stood is already off then, as in the JS).
    pub fn set_reverb(&mut self, preset: Option<&str>) -> bool {
        if self.owner.is_some() {
            return false;
        }
        self.simple = None;
        let Some(name) = preset else { return true };
        let Some(p) = reverb_preset(name) else { return false };
        self.simple = Some((Convolver::new(&reverb_impulse_samples(&p, self.sample_rate)), name.to_string()));
        true
    }

    /// `setReverb` with a preset object of the caller's own; it reads back as "custom".
    pub fn set_reverb_custom(&mut self, p: &ReverbPreset) -> bool {
        if self.owner.is_some() {
            return false;
        }
        self.simple = Some((Convolver::new(&reverb_impulse_samples(p, self.sample_rate)), "custom".into()));
        true
    }

    /// `reverbPreset`: the name `set_reverb` stands at.
    pub fn preset(&self) -> Option<&str> {
        self.simple.as_ref().map(|(_, n)| n.as_str())
    }

    /// `holdReverb`: `owner` takes the zone; whatever `set_reverb` stood is taken off.
    pub fn hold(&mut self, owner: &str) -> bool {
        if self.owner.as_deref() == Some(owner) {
            return true;
        }
        self.simple = None;
        self.owner = Some(owner.to_string());
        true
    }

    /// `releaseReverb`: only the holder lets go; the held zone and its impulses go with it.
    pub fn release(&mut self, owner: &str) -> bool {
        if self.owner.as_deref() != Some(owner) {
            return false;
        }
        self.owner = None;
        self.zone = None;
        self.held.clear();
        true
    }

    /// `reverbHeld`.
    pub fn held(&self) -> Option<&str> {
        self.owner.as_deref()
    }

    fn slot(&mut self, name: Option<&str>, gain: f64) -> Slot {
        let Some(name) = name else { return Slot::empty() };
        let Some(p) = reverb_preset(name) else { return Slot::empty() };
        let sr = self.sample_rate;
        let imp = self.held.entry(name.to_string()).or_insert_with(|| Arc::new(reverb_impulse_samples(&p, sr)));
        Slot { preset: Some(name.to_string()), conv: Some(Convolver::new(imp)), wet: Ramp::at(gain) }
    }

    /// `reverbZone`: while held, `live` heard whole and `idle` at nothing, ready to crossfade; a slot already on its
    /// preset is kept (its gain set at once).
    pub fn zone(&mut self, live: Option<&str>, idle: Option<&str>) -> bool {
        if self.owner.is_none() {
            return false;
        }
        let mut was: Vec<Option<Slot>> =
            self.zone.take().map(|z| z.slots.into_iter().map(Some).collect()).unwrap_or_default();
        let mut keep = |bus: &mut Self, name: Option<&str>, gain: f64| {
            let i = was.iter().position(|q| name.is_some() && q.as_ref().is_some_and(|q| q.preset.as_deref() == name));
            match i.and_then(|i| was[i].take()) {
                Some(mut slot) => {
                    slot.wet = Ramp::at(gain);
                    slot
                }
                None => bus.slot(name, gain),
            }
        };
        let a = keep(self, live, 1.0);
        let b = if idle.is_some() && idle != live { keep(self, idle, 0.0) } else { Slot::empty() };
        self.zone = Some(Zone { slots: [a, b], live: 0 });
        true
    }

    /// `reverbFade`: the held zone turned to `preset` over `seconds` at time `now`, the idle slot rising as the live
    /// one falls. False when there is no zone, or it already stands at `preset`.
    pub fn fade(&mut self, preset: &str, seconds: f64, now: f64) -> bool {
        let Some(z) = self.zone.as_ref() else { return false };
        if z.slots[z.live].preset.as_deref() == Some(preset) {
            return false;
        }
        let to = 1 - z.live;
        if z.slots[to].preset.as_deref() != Some(preset) {
            let slot = self.slot(Some(preset), 0.0);
            self.zone.as_mut().unwrap().slots[to] = slot;
        }
        let z = self.zone.as_mut().unwrap();
        if z.slots[to].conv.is_none() {
            return false;
        }
        let s = seconds.max(0.0);
        z.slots[to].wet.toward(now, 1.0, s);
        let live = z.live;
        if z.slots[live].conv.is_some() {
            z.slots[live].wet.toward(now, 0.0, s);
        }
        z.live = to;
        true
    }

    /// `reverbZoneState`: each slot's preset, and which is heard.
    pub fn zone_state(&self) -> Option<([Option<String>; 2], usize)> {
        self.zone.as_ref().map(|z| ([z.slots[0].preset.clone(), z.slots[1].preset.clone()], z.live))
    }

    /// Is anything hung off the send? With nothing, `process` answers silence and costs nothing.
    pub fn active(&self) -> bool {
        self.simple.is_some() || self.zone.is_some()
    }

    /// One frame of the send in, the wet out, at time `t`.
    pub fn process(&mut self, l: f32, r: f32, t: f64) -> (f32, f32) {
        let (mut wl, mut wr) = (0.0, 0.0);
        if let Some((c, _)) = &mut self.simple {
            (wl, wr) = c.process(l, r);
        }
        if let Some(z) = &mut self.zone {
            for s in &mut z.slots {
                if let Some(c) = &mut s.conv {
                    let (a, b) = c.process(l, r);
                    let g = s.wet.value(t) as f32;
                    wl += a * g;
                    wr += b * g;
                }
            }
        }
        (wl, wr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The convolver against a direct convolution, on an impulse with and without leading silence.
    #[test]
    fn convolver_matches_direct_convolution() {
        for lead in [0usize, 700] {
            let mut imp = [vec![0f32; lead + 1500], vec![0f32; lead + 900]];
            for (i, s) in imp[0].iter_mut().enumerate().skip(lead) {
                *s = ((i * 7919) % 101) as f32 / 101.0 - 0.5;
            }
            for (i, s) in imp[1].iter_mut().enumerate().skip(lead) {
                *s = ((i * 104729) % 97) as f32 / 97.0 - 0.5;
            }
            let input: Vec<(f32, f32)> =
                (0..4000).map(|i| (((i * 31) % 17) as f32 / 17.0 - 0.5, ((i * 13) % 23) as f32 / 23.0 - 0.5)).collect();
            let mut c = Convolver::new(&imp);
            let lat = c.latency();
            assert_eq!(lat, BLOCK.saturating_sub(lead));
            let got: Vec<(f32, f32)> = input.iter().map(|&(l, r)| c.process(l, r)).collect();
            for (n, out) in got.iter().enumerate().skip(lat) {
                let m = n - lat;
                let direct = |ch: usize| -> f64 {
                    let h = &imp[ch];
                    h.iter()
                        .take(m + 1)
                        .enumerate()
                        .map(|(k, &hk)| hk as f64 * if ch == 0 { input[m - k].0 } else { input[m - k].1 } as f64)
                        .sum()
                };
                assert!((out.0 as f64 - direct(0)).abs() < 2e-3, "lead {lead} n {n} L");
                assert!((out.1 as f64 - direct(1)).abs() < 2e-3, "lead {lead} n {n} R");
            }
        }
    }

    #[test]
    fn presets_open_with_a_block_of_silence_at_44k() {
        for p in [CAVE, STONEROOM, QUARRY] {
            for sr in [44100.0, 48000.0] {
                assert_eq!(Convolver::new(&reverb_impulse_samples(&p, sr)).latency(), 0);
            }
        }
    }

    #[test]
    fn the_held_zone_shuts_set_reverb_out_and_crossfades() {
        let mut b = ReverbBus::new(8000.0);
        assert!(b.set_reverb(Some("Cave")));
        assert_eq!(b.preset(), Some("Cave"));
        assert!(!b.set_reverb(Some("Nowhere")));
        assert_eq!(b.preset(), None);
        assert!(!b.zone(Some("Cave"), None), "the zone needs a hold");
        assert!(b.hold("hall"));
        assert!(!b.set_reverb(Some("Cave")));
        assert!(b.zone(Some("Stoneroom"), Some("Quarry")));
        assert_eq!(b.zone_state(), Some(([Some("Stoneroom".into()), Some("Quarry".into())], 0)));
        assert!(!b.fade("Stoneroom", 0.4, 0.0));
        assert!(b.fade("Quarry", 0.4, 1.0));
        assert_eq!(b.zone_state().unwrap().1, 1);
        let z = b.zone.as_ref().unwrap();
        assert!((z.slots[1].wet.value(1.2) - 0.5).abs() < 1e-9 && (z.slots[0].wet.value(1.2) - 0.5).abs() < 1e-9);
        assert!(b.fade("Cave", 0.0, 2.0), "a preset neither slot holds takes the idle slot");
        assert_eq!(b.zone_state(), Some(([Some("Cave".into()), Some("Quarry".into())], 0)));
        assert!(!b.release("someone else"));
        assert!(b.release("hall"));
        assert_eq!(b.zone_state(), None);
        assert!(b.set_reverb(Some("Quarry")));
    }

    #[test]
    fn a_click_comes_back_as_the_impulse() {
        let mut b = ReverbBus::new(48000.0);
        b.set_reverb(Some("Stoneroom"));
        let imp = reverb_impulse_samples(&STONEROOM, 48000.0);
        let out: Vec<(f32, f32)> = (0..3000).map(|i| b.process(if i == 0 { 1.0 } else { 0.0 }, 0.0, 0.0)).collect();
        for (i, o) in out.iter().enumerate() {
            assert!((o.0 - imp[0][i]).abs() < 1e-5, "{i}");
            assert!(o.1.abs() < 1e-6);
        }
    }
}
