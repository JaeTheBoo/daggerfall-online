//! The Hour's blows seen as light (src/scenes/superDungeon/sdFx.js `bursts` and `draw`, and the Hour-Hand's beams of
//! sdRemnantRig.js sdBeamDraws): every burst's sparks flown as src/render/gate/gateFx.js's spark shader flies them
//! (sparkAt), and every beam's core, glow and swept band, written as instances of the kill effects' added layer
//! (dfo-render kill_fx.rs, `KillLayers::add`). The landings, their shakes and their lights are dfo-hosts SdFx's.
//!
//! shortcut: dfo-render has no gate spark pass and no sdBeam strip, so the sparks are the kill pass's glows and a
//! beam its streaked sparks (no taper, no run along it, the band faces the eye instead of lying flat); give each its
//! own pass when dfo-render stands them.
//! shortcut: hosts/dungeon/hour_hosts.rs keeps its SdFx private (its shakes and lights), so this reads the same word
//! with a second SdFx and draws only its bursts; take that one's bursts when it hands them out.

use dfo_events::super_dungeon::fight::SdFightState;
use dfo_hosts::halls::remnant_rig::BeamDraw;
use dfo_hosts::halls::sd_fx::{Burst, SdFx, FX_BURST_MS};
use dfo_render::kill_fx::{Shape, KFX_FLOATS, KFX_MAX_INSTANCES};

/// gateFx.js FX_SPARKS, FX_GRAVITY, FX_SPARK_M: a whole burst's sparks, their fall (m/s²) and a spark's size (m).
pub const FX_SPARKS: f64 = 64.0;
pub const FX_GRAVITY: f64 = 14.0;
pub const FX_SPARK_M: f64 = 0.32;
/// sdBeam.js SD_BEAM_W (at the hand, at its end), SD_BEAM_CORE and SD_BEAM_GLOW.
pub const SD_BEAM_W: [f64; 2] = [0.55, 1.6];
pub const SD_BEAM_CORE: [f64; 3] = [1.0, 0.92, 0.62];
pub const SD_BEAM_GLOW: [f64; 3] = [1.0, 0.62, 0.18];

fn fract(x: f64) -> f64 {
    x - x.floor()
}
fn mix(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}
fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// sparkSeed: spark `i`'s two numbers (0..1 each), the shader's own hash.
pub fn spark_seed(i: f64) -> [f64; 2] {
    [fract((i * 12.9898 + 4.1).sin() * 43758.5453), fract((i * 78.233 + 1.7).sin() * 24634.6345)]
}

/// gateFx.js FX_SPARK_VS: spark `i` of burst `b` at its age `b.t` - its place (the dungeon's frame) and its life's
/// share spent (1 gone). It rests on the burst's floor once fallen, and past the floor's edge it falls on.
pub fn spark_at(i: f64, b: &Burst) -> ([f64; 3], f64) {
    let [a, s] = spark_seed(i);
    let (power, t) = (b.kind.power, b.t);
    let bearing = a * std::f64::consts::TAU;
    let out = (3.0 + 7.0 * s) * power;
    let up = (4.0 + 6.0 * fract(a * 7.31 + s)) * power.sqrt();
    let life = (0.55 + 0.45 * fract(s * 5.17 + a)) * (FX_BURST_MS / 1000.0);
    let (g, rest) = (0.5 * FX_GRAVITY, b.floor - b.at[1] + 0.05);
    let mut y = (up * t - g * t * t).max(rest);
    let e = b.edge;
    if e[2] > 0.0 {
        let (ox, oz) = (b.at[0] - e[0], b.at[2] - e[1]);
        let (dx, dz) = (bearing.sin() * out, bearing.cos() * out);
        let (dd, bq, cq) = ((dx * dx + dz * dz).max(1e-6), ox * dx + oz * dz, ox * ox + oz * oz - e[2] * e[2]);
        let tc = if cq >= 0.0 { 0.0 } else { (-bq + (bq * bq - dd * cq).max(0.0).sqrt()) / dd };
        if t > tc {
            y = if up * tc - g * tc * tc > rest { up * t - g * t * t } else { rest - g * (t - tc) * (t - tc) };
        }
    }
    let at = [b.at[0] + bearing.sin() * out * t, b.at[1] + y, b.at[2] + bearing.cos() * out * t];
    (at, (t / life).clamp(0.0, 1.0))
}

/// One kill-pass instance: centre, size, shape, rgb, alpha, streak, seed, progress, heat (KFX_FLOATS).
#[allow(clippy::too_many_arguments)]
fn instance(out: &mut Vec<f32>, at: [f64; 3], size: f64, shape: Shape, c: [f64; 3], a: f64, dir: [f64; 3], heat: f64) {
    if out.len() >= KFX_MAX_INSTANCES * KFX_FLOATS {
        return;
    }
    let v = [at[0], at[1], at[2], size, 0.0, f64::from(shape as u8), c[0], c[1], c[2], a, dir[0], dir[1], dir[2]];
    out.extend(v.iter().map(|&x| x as f32));
    out.extend_from_slice(&[0.0, 0.0, heat as f32]);
}

/// The sparks of `bursts` as added-layer instances: white-hot at the burst, its colour after, the brass's grit darker,
/// bigger and redder, each fading as its life is spent.
pub fn spark_instances(bursts: &[Burst], out: &mut Vec<f32>) {
    for b in bursts {
        let n = (FX_SPARKS * b.kind.share).round().max(1.0) as usize;
        for i in 0..n {
            let (at, spent) = spark_at(i as f64, b);
            if spent >= 1.0 {
                continue;
            }
            let size = FX_SPARK_M * if b.kind.grit { 1.5 } else { 1.0 } * (1.0 - 0.6 * spent);
            let k = smoothstep(0.0, 0.35, spent);
            let hot = [mix(1.0, b.color[0], k), mix(0.95, b.color[1], k), mix(0.85, b.color[2], k)];
            let grit = [mix(hot[0], 0.55, 0.45), mix(hot[1], 0.3, 0.45), mix(hot[2], 0.16, 0.45)];
            let c = if b.kind.grit { grit } else { hot };
            let fade = (1.0 - spent) * (1.0 - spent);
            instance(out, at, size, Shape::Glow, c, fade * 2.0, [0.0; 3], 1.0 - spent);
        }
    }
}

/// The beams as added-layer instances: each a streak from the hand to its end - a hot core in a wide glow - and its
/// band swept over the floor at a third of the law's light.
pub fn beam_instances(beams: &[BeamDraw], out: &mut Vec<f32>) {
    let sub = |a: [f64; 3], b: [f64; 3]| [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    for g in beams.iter().filter(|g| g.alpha > 0.0) {
        let run = sub(g.a, g.b);
        let w = (SD_BEAM_W[0] + SD_BEAM_W[1]) / 2.0;
        instance(out, g.b, w * 0.5, Shape::Spark, SD_BEAM_GLOW, g.alpha * 0.55, run, 0.0);
        instance(out, g.b, w * 0.18, Shape::Spark, SD_BEAM_CORE, g.alpha * 1.4, run, 0.8);
        let lift = |p: [f64; 3]| [p[0], p[1] + 0.05, p[2]];
        instance(out, lift(g.f1), g.w * 0.5, Shape::Spark, SD_BEAM_GLOW, g.alpha * 0.42, sub(g.f0, g.f1), 0.0);
    }
}

/// The hall's halos (render/superDungeon/sdHalo.js) as added-layer glows.
// shortcut: no halo pass in dfo-render; the kill pass's glow stands in for sdHalo's soft disc.
pub fn halo_instances(halos: &[super::hall::Halo], out: &mut Vec<f32>) {
    for h in halos {
        instance(out, h.at, h.size, Shape::Glow, h.color, 1.0, [0.0; 3], 0.0);
    }
}

/// The Hour's sparks and beams, kept while it is shown.
#[derive(Default)]
pub struct SparkFx {
    fx: SdFx,
    t: f64,
}

impl SparkFx {
    /// One frame at the fight's clock `t` (ms), `feet` mine (the dungeon's frame).
    pub fn frame(&mut self, s: &SdFightState, t: f64, feet: [f64; 3]) {
        self.t = t;
        self.fx.frame(Some(s), t, Some(feet), true);
        self.fx.take_shakes();
        self.fx.take_arrived();
    }

    /// This frame's added-layer instances: the bursts standing, then `beams`.
    pub fn instances(&mut self, beams: &[BeamDraw]) -> Vec<f32> {
        let mut out = Vec::new();
        spark_instances(&self.fx.bursts(self.t), &mut out);
        beam_instances(beams, &mut out);
        out
    }

    /// Out of the Hour: forgotten.
    pub fn leave(&mut self) {
        self.fx.leave();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_hosts::halls::sd_fx::{GOLD, STOMP};

    fn burst(t: f64, edge: [f64; 3]) -> Burst {
        Burst { at: [0.0, 1.0, 0.0], at0: 0.0, t, kind: STOMP, color: GOLD, floor: 1.0, edge }
    }

    #[test]
    fn a_spark_flies_out_and_rests_on_its_floor() {
        let (at0, spent0) = spark_at(3.0, &burst(0.0, [0.0; 3]));
        assert_eq!((at0, spent0), ([0.0, 1.05, 0.0], 0.0), "at its origin, on its floor");
        let (at, spent) = spark_at(3.0, &burst(0.5, [0.0; 3]));
        assert!(at[0].hypot(at[2]) > 1.0 && spent > 0.0, "flown out");
        let (late, _) = spark_at(3.0, &burst(2.0, [0.0; 3]));
        assert!((late[1] - 1.05).abs() < 1e-9, "at rest on the floor once fallen");
        let (off, _) = spark_at(3.0, &burst(2.0, [0.0, 0.0, 0.5]));
        assert!(off[1] < 1.0, "past a near edge it falls on");
    }

    #[test]
    fn a_burst_throws_its_share_and_a_beam_three_streaks() {
        let mut out = Vec::new();
        spark_instances(&[burst(0.1, [0.0; 3])], &mut out);
        assert_eq!(out.len() / KFX_FLOATS, (FX_SPARKS * STOMP.share).round() as usize);
        assert_eq!(out[5], Shape::Glow as u8 as f32);
        let mut out = Vec::new();
        let g = BeamDraw { a: [0.0; 3], b: [0.0, 0.0, 9.0], f0: [0.0; 3], f1: [0.0, 0.0, 9.0], w: 2.0, alpha: 1.0 };
        beam_instances(&[g, BeamDraw { alpha: 0.0, ..g }], &mut out);
        assert_eq!(out.len(), 3 * KFX_FLOATS, "an unlit beam draws nothing");
        assert_eq!(out[10..13], [0.0, 0.0, 9.0], "streaked from the hand to its end");
    }
}
