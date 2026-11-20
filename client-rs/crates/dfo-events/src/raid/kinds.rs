//! A raid's kind (`src/systems/raidKinds.js`): classic, the assault in waves, the Standard, the exodus - read off the
//! day's own roll, never a new draw. Its plan (waves and the leader), its tunings, the refugees' way, and its words.

use dfo_motor::jsmath::hypot2;

use crate::js::{round, to_int32};

use super::law::{raid_kind_of_tuple, RAID_DEFEND_KILLS_X};
use super::util::fill;

pub use super::law::RAID_KIND_ORDER;

/// A staff event's raid is its own kind.
pub const STAFF_KIND: &str = "staff";

/// What a raid's kind is read off: its key (or region, location and day), start, target and party; a staff event's
/// raid is STAFF_KIND.
#[derive(Clone, Debug, Default)]
pub struct RaidTuple {
    pub key: Option<String>,
    pub region_index: f64,
    pub location_index: f64,
    pub start_day: f64,
    pub start_minute: f64,
    pub attack_amount: f64,
    pub ty: f64,
    pub staff: bool,
}

/// `raidKindOf`.
pub fn raid_kind_of(raid: Option<&RaidTuple>) -> &'static str {
    let Some(r) = raid.filter(|r| !r.staff) else { return STAFF_KIND };
    let key = r.key.clone().unwrap_or_else(|| {
        use crate::js::num_str;
        format!("{}:{}:{}", num_str(r.region_index), num_str(r.location_index), num_str(r.start_day))
    });
    raid_kind_of_tuple(&key, r.start_minute, r.attack_amount, r.ty)
}

// The assault.
/// How many waves come before the leader: four for a target of 21 or more, else three.
pub fn raid_waves_for(tg: f64) -> f64 {
    if tg >= 21.0 {
        4.0
    } else {
        3.0
    }
}
pub const RAID_WAVE_BREATHER_S: f64 = 12.0;
pub const RAID_WAVE_PACK_MIN: f64 = 3.0;
pub const RAID_WAVE_PACK_MAX: f64 = 5.0;
pub const RAID_WAVE_PACK_GAP_S: f64 = 6.0;
pub const RAID_LEADER_TRAITS: f64 = 2.0;
pub const RAID_LEADER_AGAIN_S: f64 = 10.0;
pub const RAID_WAVE_STALL_S: f64 = 120.0;
pub const RAID_SITE_AGAIN_S: f64 = 5.0;
/// Each party's leader's MobileType: the knights' Knight, the bandits' Assassin, the orcs' Orc Warlord.
pub const RAID_LEADER_KINDS: [f64; 3] = [145.0, 139.0, 24.0];
/// `raidLeaderOf`: a party's leader's kind.
pub fn raid_leader_of(ty: f64) -> f64 {
    RAID_LEADER_KINDS[if ty == 0.0 {
        0
    } else if ty == 1.0 {
        1
    } else {
        2
    }]
}
/// `raidLeaderNameOf`: a leader's word by its kind, '' for a kind no party leads with.
pub fn raid_leader_name_of(mobile_type: f64) -> &'static str {
    if mobile_type == 145.0 {
        "Knight-Captain"
    } else if mobile_type == 139.0 {
        "Bandit Chief"
    } else if mobile_type == 24.0 {
        "Orc Warlord"
    } else {
        ""
    }
}
/// `raidLeaderName`: a party's leader's word.
pub fn raid_leader_name(ty: f64) -> &'static str {
    raid_leader_name_of(raid_leader_of(ty))
}

/// The assault's plan: the waves' sizes, each wave's end on the count, and the count the leader stands at.
#[derive(Clone, Debug, PartialEq)]
pub struct WavePlan {
    pub sizes: Vec<f64>,
    pub ends: Vec<f64>,
    pub leader_at: f64,
}
/// `raidWavePlan(tg)`: the target less the leader's one, shared as evenly as it goes, the first the biggest.
pub fn raid_wave_plan(tg: f64) -> WavePlan {
    let tg = f64::from(to_int32(tg));
    let n = (tg - 1.0).max(0.0);
    let w = raid_waves_for(tg);
    let sizes: Vec<f64> =
        (0..w as usize).map(|i| (n / w).floor() + if (i as f64) < n % w { 1.0 } else { 0.0 }).collect();
    let mut s = 0.0;
    let ends = sizes
        .iter()
        .map(|x| {
            s += x;
            s
        })
        .collect();
    WavePlan { sizes, ends, leader_at: n }
}
/// `raidWaveAt`: where a count stands in the plan - the wave (`ends.len()` the leader's) and the deaths it still needs.
pub fn raid_wave_at(plan: &WavePlan, killed: f64) -> (f64, f64) {
    let k = f64::from(to_int32(killed)).max(0.0);
    match plan.ends.iter().position(|&e| k < e) {
        Some(w) => (w as f64, plan.ends[w] - k),
        None => (plan.ends.len() as f64, if k < plan.leader_at + 1.0 { 1.0 } else { 0.0 }),
    }
}

// The Standard.
pub const RAID_BEARER_HEALTH_X: f64 = 8.0;
pub const RAID_BEARER_LEASH_M: f64 = 4.0;
pub const RAID_DEFEND_PACK_MIN: f64 = 3.0;
pub const RAID_DEFEND_PACK_MAX: f64 = 5.0;
pub const RAID_DEFEND_PACK_GAP_S: f64 = 4.0;
pub const RAID_BANNER_KILLS_X: f64 = RAID_DEFEND_KILLS_X;
/// `raidKillsX`: the deaths each count of a raid stands for, its kind as the runtime read it.
pub fn raid_kills_x(kind: Option<&str>) -> f64 {
    if kind == Some("defend") {
        RAID_BANNER_KILLS_X
    } else {
        1.0
    }
}
pub const RAID_DEFEND_FROM_M: f64 = 40.0;
pub const RAID_AIM_TICKS: f64 = 600.0;

// The exodus.
pub const RAID_REFUGEES: f64 = 3.0;
pub const RAID_REFUGEES_HOLD: f64 = 2.0;
pub const RAID_REFUGEE_PACE: f64 = 2.2;
pub const RAID_REFUGEE_WAIT_M: f64 = 5.0;
pub const RAID_REFUGEE_SAFE_M: f64 = 4.0;
pub const RAID_REFUGEE_GAP_M: f64 = 1.5;
pub const RAID_REFUGEE_HEALTH_X: f64 = 4.0;
pub const RAID_ESCORT_PACK_MAX: f64 = 3.0;
pub const RAID_ESCORT_PACK_GAP_S: f64 = 10.0;
pub const RAID_ESCORT_AHEAD_M: f64 = 25.0;

/// `alongWay`: the point `s` metres along a polyline of [x, y, z] points (its end past it), None for no points.
pub fn along_way(pts: &[[f64; 3]], s: f64) -> Option<[f64; 3]> {
    let last = *pts.last()?;
    let mut left = 0f64.max(s);
    if s.is_nan() {
        left = f64::NAN;
    }
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = hypot2(b[0] - a[0], b[2] - a[2]);
        if left <= d && d > 0.0 {
            let k = left / d;
            return Some([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]);
        }
        left -= d;
    }
    Some(last)
}
/// `wayLength`: a way's length (m), level.
pub fn way_length(pts: &[[f64; 3]]) -> f64 {
    pts.windows(2).fold(0.0, |s, w| s + hypot2(w[1][0] - w[0][0], w[1][2] - w[0][2]))
}

// The words.
/// `raidKindName`: a kind's name on the board's row ('' for classic and staff).
pub fn raid_kind_name(kind: &str) -> &'static str {
    match kind {
        "waves" => "Assault",
        "defend" => "Siege of the Standard",
        "escort" => "Exodus",
        _ => "",
    }
}
/// `raidKindAsk`: what a kind asks, said once with the raid's line.
pub fn raid_kind_ask(kind: &str, town: &str) -> String {
    match kind {
        "waves" => "They come in waves. Hold until their leader falls.".into(),
        "defend" => fill("Keep the Standard-Bearer of {town} alive in the square.", &[("town", town.into())]),
        "escort" => fill("Refugees flee to the square of {town}. See them there safely.", &[("town", town.into())]),
        _ => String::new(),
    }
}
pub fn raid_wave_line(n: f64, of: f64, town: &str) -> String {
    fill("Wave {n} of {of} falls on {town}!", &[("n", n.into()), ("of", of.into()), ("town", town.into())])
}
pub fn raid_leader_line(name: &str, town: &str) -> String {
    fill("The {name} leads the last charge on {town}!", &[("name", name.into()), ("town", town.into())])
}
pub fn raid_bearer_fell_line(town: &str) -> String {
    fill("The standard of {town} has fallen! The raiders sack the town.", &[("town", town.into())])
}
pub fn raid_refugee_safe_line(n: f64, of: f64) -> String {
    fill("A refugee reaches the square ({n} of {of} safe).", &[("n", n.into()), ("of", of.into())])
}
pub fn raid_refugee_lost_line() -> String {
    "A refugee has fallen.".into()
}
pub fn raid_held_line(town: &str) -> String {
    fill("{town} is held - its people will not forget it.", &[("town", town.into())])
}

/// An objective as the board reads it: the assault's wave and waves, the Standard's health and fall, the exodus's
/// saved, lost and walkers. Missing fields are None.
#[derive(Clone, Debug, Default)]
pub struct Objective {
    pub wave: Option<f64>,
    pub of: Option<f64>,
    pub fallen: bool,
    pub pct: Option<f64>,
    pub safe: Option<f64>,
    pub lost: Option<f64>,
}
/// `raidObjectiveDetail`: the board's word on a raid's objective, '' for none.
pub fn raid_objective_detail(kind: &str, o: Option<&Objective>) -> String {
    let Some(o) = o else { return String::new() };
    let i = |v: Option<f64>| f64::from(to_int32(v.unwrap_or(f64::NAN)));
    match kind {
        "waves" => {
            let (wave, of) = (o.wave.unwrap_or(f64::NAN), o.of.unwrap_or(f64::NAN));
            if wave >= of {
                "Their leader".into()
            } else {
                fill("Wave {n} of {of}", &[("n", (wave + 1.0).into()), ("of", of.into())])
            }
        }
        "defend" => {
            if o.fallen {
                "Sacked".into()
            } else {
                let pct = 0f64.max(round(o.pct.unwrap_or(100.0)));
                let pct = if o.pct.is_some_and(f64::is_nan) { f64::NAN } else { pct };
                fill("Standard {pct}%", &[("pct", pct.into())])
            }
        }
        "escort" => fill(
            "Refugees: {safe} of {of} safe, {lost} lost",
            &[("safe", i(o.safe).into()), ("lost", i(o.lost).into()), ("of", i(o.of).into())],
        ),
        _ => String::new(),
    }
}
