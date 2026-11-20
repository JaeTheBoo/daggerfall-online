//! A breach lord's fall (src/scenes/eliteGates/egLordFall.js): the gate's own fall grown to the lord's size. Its death cry
//! and burst at the kill, the court's white flash, the thud and the column of embers as the body meets the floor, its
//! ember's glow fading over the fall, and its corpse left where it fell. The fight (src/scenes/eliteGates/egFight.js) hands it each fallen
//! lord as it draws it; the app draws the bursts with the gate's spark pass and the corpses with the fight's flats.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

use super::gate_court::{
    ember_color, BossCue, COLUMN_BURSTS, COLUMN_STEP_MS, CORPSE_SCALE, CUE_FALL, CUE_THUD, FALL_BURST_UP,
    FALL_CRY_LATE_MS, FALL_FLASH_K, FALL_FLASH_MS, FALL_FLASH_RANGE, FALL_FLASH_Y, FALL_GLOW_K, FALL_MS, FALL_NEWS_MS,
    FALL_SHAKE, FALL_SINK_M, GLOW_RANGE_LANDING, GLOW_UP_SHARE, THUD_AT_MS, WARDEN_SCALE, WHITE,
};
use dfo_events::elite::law::{EG_BANDS, EG_LORDS};
use dfo_events::elite::lords::EG_BOSS_KEYS;
use dfo_events::gate::brain::BOSS_H;
use dfo_mobiles::unit::FLY_ANIM_SPEED;
use dfo_render::PointLight;
use std::collections::HashMap;

/// EG_FALL_PER: the gate's fall grown to a lord drawn at `drawn`.
pub fn eg_fall_per(drawn: f64) -> f64 {
    (if drawn > 0.0 { drawn } else { WARDEN_SCALE }) / WARDEN_SCALE
}
/// How far a lord drawn at `drawn` sinks (m), its body's height (m) and its corpse's scale.
pub fn eg_fall_sink_m(drawn: f64) -> f64 {
    FALL_SINK_M * eg_fall_per(drawn)
}
pub fn eg_fall_tall_m(drawn: f64) -> f64 {
    BOSS_H * eg_fall_per(drawn)
}
pub fn eg_corpse_scale(drawn: f64) -> f64 {
    CORPSE_SCALE * eg_fall_per(drawn)
}
/// An instant of the same lord's fall moved by less than this is the same fall, re-anchored.
pub const EG_FALL_SAME_MS: f64 = FALL_MS;

/// egFallAloft: the share of a flyer's hover still under it `since` ms into its fall.
pub fn eg_fall_aloft(since: f64) -> f64 {
    let k = (since.max(0.0) / THUD_AT_MS).min(1.0);
    1.0 - k * k
}

/// What a fallen lord is doing: its hurt frame (or its wings' beat, looped), how far it has sunk, its hover's share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallAct {
    pub gone: bool,
    pub frame: u32,
    pub looped: bool,
    pub sink: f64,
    pub aloft: f64,
}

/// egLordFallAct: `since` ms into its fall, a lord drawn at `drawn`, `winged` beating its wings through it.
pub fn eg_lord_fall_act(since: f64, drawn: f64, winged: bool) -> FallAct {
    if since >= FALL_MS {
        return FallAct { gone: true, frame: 0, looped: false, sink: 0.0, aloft: 0.0 };
    }
    let s = since.max(0.0);
    let k = (s / THUD_AT_MS).min(1.0);
    let sink =
        if s > THUD_AT_MS { eg_fall_sink_m(drawn) * ((s - THUD_AT_MS) / (FALL_MS - THUD_AT_MS)).min(1.0) } else { 0.0 };
    let frame = if winged { ((s / 1000.0) * FLY_ANIM_SPEED).floor() } else { (k * 5.0).floor().clamp(0.0, 4.0) };
    FallAct { gone: false, frame: frame as u32, looped: winged, sink, aloft: eg_fall_aloft(s) }
}

/// EG_FALL_ASPECT: a lord's element's aspect.
pub fn eg_fall_aspect(el: &str) -> Option<&'static str> {
    match el {
        "fire" => Some("burning"),
        "frost" => Some("rime"),
        "shock" => Some("storm"),
        "poison" => Some("venom"),
        _ => None,
    }
}
/// egLordEl: a lord's element (a Twin's its own clan's, a champion none).
pub fn eg_lord_el(key: &str, pt: i32) -> Option<&'static str> {
    if key == "twins" {
        return Some(if pt == 1 { "frost" } else { "fire" });
    }
    EG_LORDS.iter().find(|l| l.key == key).and_then(|l| l.el)
}
/// egLordEmber: the ember a lord falls in, its element's aspect's, else its band's.
pub fn eg_lord_ember(key: &str, pt: i32, band: usize) -> [f64; 3] {
    let aspect = eg_lord_el(key, pt).and_then(eg_fall_aspect).or_else(|| EG_BANDS.get(band).map(|b| b.aspect));
    ember_color(aspect)
}
/// egFallCry: the gate's death cry in the lord's own voice (its mobile's bark, which the app's basics give).
pub fn eg_fall_cry(bark: Option<u32>) -> BossCue {
    BossCue { clip: bark.unwrap_or(CUE_FALL.clip), ..CUE_FALL }
}

/// A burst for the gate's spark pass: where, from when (the fight's clock), its kind, its colour and its floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FallBurst {
    pub at: [f64; 3],
    pub at0: f64,
    pub dagon: bool,
    pub color: [f64; 3],
    pub floor: f64,
}
/// src/render/gate/gateFx.js FX_BURST_MS and FX_BURSTS_MAX: a burst's life and the slots kept.
pub const FX_BURST_MS: f64 = 1100.0;
pub const FX_BURSTS_MAX: usize = 16;

/// A fallen lord as the fight sees it: its number and kind, its twin's part, when it fell, where (the dungeon's
/// frame, held from the frame it was first seen), its look (drawn scale, hover, mobile and bark).
#[derive(Clone, Copy, Debug)]
pub struct FallenLord {
    pub i: u32,
    pub k: usize,
    pub pt: i32,
    pub fell_at: f64,
    pub feet: [f64; 3],
    pub drawn: f64,
    pub hover: f64,
    pub bark: Option<u32>,
}

struct Fallen {
    at: f64,
    feet: [f64; 3],
    hover: f64,
    tall: f64,
    drawn: f64,
    ember: [f64; 3],
    thud: bool,
    column: u32,
    flash_at: Option<f64>,
    frame: u64,
}

/// What a frame of a fallen lord asks: the cues to play (and where), the camera's shake, the lights, and whether
/// its corpse lies (at its feet, `corpse_scale` its mobile's corpse grown, casting no shadow when grown past 1).
#[derive(Default, Debug)]
pub struct FallFrame {
    pub cues: Vec<(BossCue, [f64; 3])>,
    pub shake: f64,
    pub lights: Vec<PointLight>,
    pub corpse: Option<([f64; 3], f64, bool)>,
}

/// createEgLordFall: the fight's fallen lords, their beats, bursts, lights and corpses.
#[derive(Default)]
pub struct LordFalls {
    lords: HashMap<u32, Fallen>,
    bursts: Vec<FallBurst>,
    frame_no: u64,
}

impl LordFalls {
    fn add_burst(&mut self, b: FallBurst) {
        if self.bursts.len() < FX_BURSTS_MAX {
            self.bursts.push(b);
        } else if let Some(o) = self.bursts.iter_mut().min_by(|a, c| a.at0.total_cmp(&c.at0)) {
            *o = b;
        }
    }

    /// see: fallen lord `b` at `t`; `motion` the player's shake setting, `band` the breach's band.
    pub fn see(&mut self, b: &FallenLord, t: f64, motion: f64, band: usize, out: &mut FallFrame) {
        if !(b.fell_at > 0.0) || t - b.fell_at < 0.0 {
            return;
        }
        let since = t - b.fell_at;
        if let Some(l) = self.lords.get_mut(&b.i) {
            if l.at != b.fell_at {
                if (b.fell_at - l.at).abs() < EG_FALL_SAME_MS {
                    let d = b.fell_at - l.at;
                    l.at = b.fell_at;
                    if let Some(f) = l.flash_at.as_mut() {
                        *f += d;
                    }
                } else {
                    self.lords.remove(&b.i);
                }
            }
        }
        if !self.lords.contains_key(&b.i) {
            let key = EG_BOSS_KEYS.get(b.k).copied().unwrap_or("");
            let mut l = Fallen {
                at: b.fell_at,
                feet: b.feet,
                hover: b.hover.max(0.0),
                tall: eg_fall_tall_m(b.drawn),
                drawn: b.drawn,
                ember: eg_lord_ember(key, b.pt, band),
                thud: false,
                column: 0,
                flash_at: None,
                frame: 0,
            };
            if since < FALL_CRY_LATE_MS {
                let f = l.feet;
                let chest = [f[0], f[1] + l.hover + l.tall * FALL_BURST_UP, f[2]];
                out.cues.push((eg_fall_cry(b.bark), chest));
                self.add_burst(FallBurst { at: chest, at0: l.at, dagon: true, color: l.ember, floor: f[1] });
                l.flash_at = Some(l.at);
                if motion > 0.0 {
                    out.shake = FALL_SHAKE * motion;
                }
            }
            self.lords.insert(b.i, l);
        }
        let mut bursts = Vec::new();
        let l = self.lords.get_mut(&b.i).expect("just stood");
        l.frame = self.frame_no;
        let (f, s) = (l.feet, t - l.at);
        if !l.thud && s >= THUD_AT_MS {
            l.thud = true;
            if s < THUD_AT_MS + FALL_NEWS_MS {
                out.cues.push((CUE_THUD, [f[0], f[1] + 1.0, f[2]]));
            }
        }
        while l.column < COLUMN_BURSTS && s >= THUD_AT_MS + l.column as f64 * COLUMN_STEP_MS {
            let at0 = l.at + THUD_AT_MS + l.column as f64 * COLUMN_STEP_MS;
            if t < at0 + FALL_NEWS_MS {
                bursts.push(FallBurst { at: [f[0], f[1] + 0.1, f[2]], at0, dagon: false, color: l.ember, floor: f[1] });
            }
            l.column += 1;
        }
        if s < FALL_MS {
            let k = FALL_GLOW_K * (1.0 - s / FALL_MS);
            let y = f[1] + l.hover * eg_fall_aloft(s) + l.tall * GLOW_UP_SHARE;
            out.lights.push(PointLight {
                pos: [f[0] as f32, y as f32, f[2] as f32],
                range: GLOW_RANGE_LANDING as f32,
                color: l.ember.map(|c| (c * k) as f32),
            });
        }
        if let Some(fa) = l.flash_at.filter(|&fa| t >= fa && t - fa < FALL_FLASH_MS) {
            let k = FALL_FLASH_K * (1.0 - (t - fa) / FALL_FLASH_MS);
            out.lights.push(PointLight {
                pos: [f[0] as f32, (f[1] + FALL_FLASH_Y) as f32, f[2] as f32],
                range: FALL_FLASH_RANGE as f32,
                color: WHITE.map(|c| (c * k) as f32),
            });
        }
        if s >= FALL_MS {
            out.corpse = Some((f, eg_corpse_scale(l.drawn), l.drawn > 1.0));
        }
        for b in bursts {
            self.add_burst(b);
        }
    }

    /// Once a frame, after the bodies: a lord no longer fallen here has its body put away.
    pub fn sweep(&mut self) {
        let n = self.frame_no;
        self.lords.retain(|_, l| l.frame == n);
        self.frame_no += 1;
    }

    /// The bursts standing at `t`, each with its age (s), as the spark pass takes them.
    pub fn bursts(&self, t: f64) -> Vec<(FallBurst, f64)> {
        self.bursts
            .iter()
            .map(|b| (*b, (t - b.at0) / 1000.0))
            .filter(|(_, a)| *a >= 0.0 && *a < FX_BURST_MS / 1000.0)
            .collect()
    }

    /// A new hall, or out of the breach.
    pub fn leave(&mut self) {
        self.lords.clear();
        self.bursts.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Pinned from a Node run of src/scenes/eliteGates/egLordFall.js.
    #[test]
    fn act_and_sizes_match_the_js() {
        assert_eq!(
            eg_lord_fall_act(-5.0, 3.0, false),
            FallAct { gone: false, frame: 0, looped: false, sink: 0.0, aloft: 1.0 }
        );
        let a = eg_lord_fall_act(800.0, 6.0, false);
        assert_eq!((a.frame, a.sink), (2, 0.0));
        assert!((a.aloft - 0.7155555555555555).abs() < 1e-12);
        let w = eg_lord_fall_act(2000.0, 6.0, true);
        assert_eq!((w.frame, w.looped, w.aloft), (20, true, 0.0));
        assert!((w.sink - 1.6666666666666667).abs() < 1e-12);
        assert!(eg_lord_fall_act(2400.0, 3.0, false).gone);
        assert!((eg_fall_aloft(700.0) - 0.7822222222222222).abs() < 1e-12);
        assert_eq!(eg_fall_per(0.0), 1.0);
        assert_eq!(eg_fall_sink_m(4.5), 2.25);
        assert!((eg_fall_tall_m(4.5) - 8.399999999999999).abs() < 1e-12);
        assert_eq!(eg_corpse_scale(6.0), 6.0);
        assert_eq!(eg_lord_ember("twins", 1, 0), [0.34, 0.6, 0.95]);
        assert_eq!(eg_lord_ember("", 0, 2), [0.34, 0.6, 0.95]);
        assert_eq!(eg_lord_ember("nope", 0, 9), [0.9, 0.32, 0.1]);
        assert_eq!(eg_fall_cry(None), CUE_FALL);
    }

    #[test]
    fn a_fall_cries_thuds_glows_and_lies() {
        let mut f = LordFalls::default();
        let lord = FallenLord {
            i: 1,
            k: 0,
            pt: 0,
            fell_at: 1000.0,
            feet: [1.0, 0.0, 2.0],
            drawn: 3.0,
            hover: 0.0,
            bark: Some(208),
        };
        let mut out = FallFrame::default();
        f.see(&lord, 1100.0, 1.0, 0, &mut out);
        assert_eq!(out.cues.len(), 1);
        assert_eq!(out.shake, FALL_SHAKE);
        assert_eq!(out.lights.len(), 2);
        assert_eq!(f.bursts(1100.0).len(), 1);
        f.sweep();
        let mut out = FallFrame::default();
        f.see(&lord, 2600.0, 1.0, 0, &mut out);
        assert_eq!(out.cues[0].0, CUE_THUD);
        // the kill's burst has burnt out; the column's first stands
        assert_eq!(f.bursts(2600.0).len(), 1);
        f.sweep();
        let mut out = FallFrame::default();
        f.see(&lord, 3500.0, 1.0, 0, &mut out);
        assert_eq!(out.corpse, Some(([1.0, 0.0, 2.0], 3.0, true)));
        f.sweep();
        f.sweep();
        // a lord seen late says nothing
        let mut out = FallFrame::default();
        f.see(&FallenLord { fell_at: 1.0, ..lord }, 5000.0, 1.0, 0, &mut out);
        assert!(out.cues.is_empty() && out.shake == 0.0);
    }
}
