//! The faithful's rite at the omen: where its circle stands, who works it, when it holds, and the kill tag the game
//! server names its faithful by. Ports `src/net/gate/gateRite.js`; the relay's own folds (`foldRiteKill`,
//! `riteWordUnderServer`, `riteOfKillTag`, `riteNear`) are not ported.

use std::collections::BTreeMap;

use dfo_motor::jsmath;

use super::law::{
    gate_hash, gate_roll, gate_spot_local, gate_times, gate_yaw, is_gate_day, GATE_COLLAPSE_MS, GATE_SALT, PIXEL_M,
};

pub const RITE_MIN_M: f64 = 90.0;
pub const RITE_MAX_M: f64 = 180.0;
pub const RITE_OFF_APPROACH_DEG: f64 = 50.0;
pub const RITE_REACH_M: f64 = 60.0;
pub const RITE_UNITS_PER_M: f64 = 40.0;
pub const RITE_FAITHFUL_MIN: u32 = 6;
pub const RITE_FAITHFUL_MAX: u32 = 8;
/// The robed careers of Dagon's Faithful: Mage, Battlemage, Healer, Nightblade.
pub const RITE_CAREERS: [f64; 4] = [128.0, 130.0, 132.0, 133.0];
/// The Summoner is a Sorcerer.
pub const RITE_SUMMONER_CAREER: f64 = 131.0;
pub const RITE_SUMMONER_HEALTH: f64 = 3.0;
pub const RITE_HELPERS_MAX: f64 = 64.0;
pub const RITE_WORD_MS: f64 = 5000.0;
/// The rite at the omen, said after the omen's own line.
pub const RITE_OMEN_LINE: &str = "The faithful work their rite nearby. Kill their Summoner before the breach opens.";
pub const RITE_GRACE_MS: f64 = 2000.0;

fn unit(v: u32) -> f64 {
    f64::from(v) / 4_294_967_296.0
}

/// `riteOffset`: the circle's offset from the gate in the gate's frame, metres.
pub fn rite_offset(day: f64) -> [f64; 2] {
    let a = unit(gate_roll(day, 16.0)) * (90.0 - RITE_OFF_APPROACH_DEG) * (std::f64::consts::PI / 180.0);
    let d = RITE_MIN_M + unit(gate_roll(day, 10.0)) * (RITE_MAX_M - RITE_MIN_M);
    let [sx, sz] = gate_spot_local(day);
    let yaw = gate_yaw(day);
    let (c, s) = (jsmath::cos(yaw), jsmath::sin(yaw));
    let (ux, uz) = (PIXEL_M / 2.0 - sx, PIXEL_M / 2.0 - sz);
    let across = if c * ux - s * uz >= 0.0 { 1.0 } else { -1.0 };
    let through = if s * ux + c * uz >= 0.0 { 1.0 } else { -1.0 };
    [across * d * jsmath::cos(a), through * d * jsmath::sin(a)]
}
/// `riteLocalOf`: the circle, [east, north] metres from the gate pixel's south-west corner.
pub fn rite_local_of(day: f64) -> [f64; 2] {
    let [sx, sz] = gate_spot_local(day);
    let [lx, lz] = rite_offset(day);
    let yaw = gate_yaw(day);
    let (c, s) = (jsmath::cos(yaw), jsmath::sin(yaw));
    [sx + c * lx + s * lz, sz - s * lx + c * lz]
}
/// `riteNativeOf`: the circle in native world units for the gate's pixel. BAY-OWN: `499 - py` is the Bay map's flip, as
/// the JS has it.
pub fn rite_native_of(day: f64, px: f64, py: f64) -> [f64; 2] {
    let [e, n] = rite_local_of(day);
    [
        px * PIXEL_M * RITE_UNITS_PER_M + e * RITE_UNITS_PER_M,
        (499.0 - py) * PIXEL_M * RITE_UNITS_PER_M + n * RITE_UNITS_PER_M,
    ]
}
/// `riteWindow`: from the omen until the breach opens.
pub fn rite_window(day: f64) -> (f64, f64) {
    let t = gate_times(day);
    (t.omen_at, t.open_at)
}
/// `riteHolds`.
pub fn rite_holds(day: f64, now: f64) -> bool {
    let (from, to) = rite_window(day);
    now >= from && now < to
}
/// `riteHeard`: a word believed this long past the opening.
pub fn rite_heard(day: f64, now: f64) -> bool {
    let (from, to) = rite_window(day);
    now >= from && now < to + RITE_GRACE_MS
}
/// `riteStands`: the circle stands from the omen until its breach collapses.
pub fn rite_stands(day: f64, now: f64, fell_at: Option<f64>) -> bool {
    let t = gate_times(day);
    let end = t.wrath_at.min(fell_at.filter(|f| f.is_finite()).unwrap_or(f64::INFINITY)) + GATE_COLLAPSE_MS;
    is_gate_day(day) && now >= t.omen_at && now < end
}
/// One of the day's faithful.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Faithful {
    pub career: f64,
    pub summoner: bool,
}
/// `riteFaithfulOf`: the Summoner first, then the faithful.
pub fn rite_faithful_of(day: f64) -> Vec<Faithful> {
    let n = RITE_FAITHFUL_MIN + gate_roll(day, 17.0) % (RITE_FAITHFUL_MAX - RITE_FAITHFUL_MIN + 1);
    let mut out = vec![Faithful { career: RITE_SUMMONER_CAREER, summoner: true }];
    for i in 0..n {
        let k = gate_hash(&[GATE_SALT, day, 18.0, f64::from(i)]) as usize % RITE_CAREERS.len();
        out.push(Faithful { career: RITE_CAREERS[k], summoner: false });
    }
    out
}
/// `riteRosterFell`: has every one of the day's faithful fallen? `slain` career to deaths seen.
pub fn rite_roster_fell(day: f64, slain: Option<&BTreeMap<String, f64>>, fell: bool) -> bool {
    let Some(slain) = slain else { return false };
    if !fell {
        return false;
    }
    let mut want: Vec<(f64, f64)> = Vec::new();
    for m in rite_faithful_of(day).into_iter().filter(|m| !m.summoner) {
        match want.iter_mut().find(|(c, _)| *c == m.career) {
            Some(w) => w.1 += 1.0,
            None => want.push((m.career, 1.0)),
        }
    }
    want.iter().all(|(career, n)| {
        slain.get(&crate::js::num_str(*career)).is_some_and(|&v| crate::js::is_safe_integer(v) && v >= *n)
    })
}
/// `cageStands`: the Broker stands at the circle from the omen until the Wrath's midnight.
pub fn cage_stands(day: f64, now: f64) -> bool {
    let t = gate_times(day);
    is_gate_day(day) && now >= t.omen_at && now < t.wrath_at
}
/// `riteKillTag`: `rt.<day>.<px>.<py>`. BAY-OWN: the tag carries the Bay map's pixel, as the JS does.
pub fn rite_kill_tag(day: f64, px: f64, py: f64) -> String {
    format!("rt.{}.{}.{}", crate::js::num_str(day), crate::js::num_str(px), crate::js::num_str(py))
}
