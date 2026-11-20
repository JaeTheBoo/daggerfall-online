//! What the page reads of a star, ported from `src/systems/starfall/starfallClient.js`: the star's clock phase, where
//! the coven and the master's circle stand, the word the player says at a star, the tracker's reading, the map's
//! cards and the Timers window's rows. A ledger is the cell's `st` word (JSON), read for its `p`, `w`, `lt` and `b`.

use serde::Serialize;
use serde_json::Value;

use super::coven::{coven_witches, star_master_of, Coven};
use super::law::{
    star_roll, star_times, P_BREATH, P_FALLEN, P_GATHER, P_HELD, P_LOST, P_MASTER, P_WAVE, STAR_LIGHT, STAR_LOW_LIGHT,
    STAR_WAVES,
};
use super::night::heart_star;
use super::words::*;
use crate::js::{num_str, to_int32, JsMath};
use dfo_motor::jsmath::{atan2, cos, sin};

/// A word is said from this near; the tracker stands this near; the ground shakes this near.
pub const STAR_SAY_M: f64 = 55.0;
pub const STAR_HUD_M: f64 = 400.0;
pub const STAR_SHAKE_M: f64 = 300.0;
/// The coven's ring about the heart: its nearest and its farthest.
pub const STAR_STAND_R: [f64; 2] = [14.0, 20.0];
pub const STAR_STAND_ROLLS: f64 = 1000.0;
pub const STAR_RESAY_MS: f64 = 1000.0;
/// The next star's town is named this long before it falls.
pub const STAR_WARN_MS: f64 = 10.0 * 60_000.0;
pub const STAR_CIRCLE_R: f64 = 6.0;

/// Where in its life the clock has star `(n, k)` at `t`: 'none', 'omen', 'streak', 'fallen', 'after' or 'gone'.
pub fn star_clock_phase(n: f64, k: f64, t: f64) -> &'static str {
    let tt = star_times(n, k);
    if !(t >= tt.omen_at) {
        "none"
    } else if t < tt.streak_at {
        "omen"
    } else if t < tt.fall_at {
        "streak"
    } else if t < tt.end_at {
        "fallen"
    } else if t < tt.gone_at {
        "after"
    } else {
        "gone"
    }
}

/// Where the coven stands: `count` places `[dx, dz, yaw]` on a ring about the heart, each facing the star.
pub fn star_stand_places(n: f64, k: f64, w: f64, count: f64) -> Vec<[f64; 3]> {
    let tau = 2.0 * std::f64::consts::PI;
    let a0 = (f64::from(star_roll(n, k, 700.0 + w)) / 4_294_967_296.0) * tau;
    let mut out = Vec::new();
    let mut i = 0.0;
    while i < count {
        let jitter = (f64::from(star_roll(n, k, STAR_STAND_ROLLS + w * 32.0 + i) % 1000) / 1000.0 - 0.5) * 0.5;
        let a = a0 + (i / count.max(1.0)) * tau + jitter;
        let r = STAR_STAND_R[0]
            + (f64::from(star_roll(n, k, STAR_STAND_ROLLS + 200.0 + w * 32.0 + i) % 1000) / 1000.0)
                * (STAR_STAND_R[1] - STAR_STAND_R[0]);
        let (dx, dz) = (sin(a) * r, cos(a) * r);
        out.push([dx, dz, atan2(-dx, -dz)]);
        i += 1.0;
    }
    out
}
/// The circle's places about the master, `[dx, dz]`.
pub fn star_circle_places(count: f64) -> Vec<[f64; 2]> {
    let n = if count > 0.0 { count.min(1e6).trunc() as usize } else { 0 };
    (0..n)
        .map(|i| {
            let a = (i as f64 / count.max(1.0)) * 2.0 * std::f64::consts::PI;
            [sin(a) * STAR_CIRCLE_R, cos(a) * STAR_CIRCLE_R]
        })
        .collect()
}

/// This player's own record of a star: whether it struck, owns, the wave it counts, the deaths it saw, the wave seen
/// cleared, its foes' blows on the star, the master's fall.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mine {
    pub struck: bool,
    pub own: bool,
    pub kw: f64,
    pub kn: f64,
    pub wc: f64,
    pub hb: f64,
    pub mf: bool,
}
/// The word this player says at a star (`net/wire.js validStarIn`'s shape).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct StarWord {
    pub n: f64,
    pub k: f64,
    pub px: f64,
    pub py: f64,
    pub lv: f64,
    pub s: f64,
    pub o: f64,
    pub kw: f64,
    pub kn: f64,
    pub wc: f64,
    pub hb: f64,
    pub mf: f64,
}
fn clamp_i(x: f64, lo: f64, hi: f64) -> f64 {
    f64::from(to_int32(x)).clamp(lo, hi)
}
/// `starWordOf`: star `(n, k, px, py)`, `mine`, at `level`.
pub fn star_word_of(n: f64, k: f64, px: f64, py: f64, mine: &Mine, level: f64) -> StarWord {
    let kw = clamp_i(mine.kw, 0.0, STAR_WAVES);
    StarWord {
        n,
        k,
        px,
        py,
        lv: clamp_i(level, 1.0, 60.0),
        s: f64::from(u8::from(mine.struck)),
        o: f64::from(u8::from(mine.own)),
        kw,
        kn: if kw != 0.0 { clamp_i(mine.kn, 0.0, 99.0) } else { 0.0 },
        wc: clamp_i(mine.wc, 0.0, STAR_WAVES),
        hb: clamp_i(mine.hb, 0.0, 9999.0),
        mf: f64::from(u8::from(mine.mf)),
    }
}
/// A word's fields as a key, to say it again at once when it changes.
pub fn star_word_key(w: &StarWord) -> String {
    [w.s, w.o, w.kw, w.kn, w.wc, w.hb, w.mf].map(num_str).join(".")
}

fn led_num(led: Option<&Value>, k: &str) -> Option<f64> {
    led.and_then(|l| l.get(k)).and_then(Value::as_f64)
}
fn js_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) => "null".into(),
        Some(v) => v.to_string(),
        None => "undefined".into(),
    }
}
/// The ledger's phase as the tracker says it: the master by its name.
pub fn star_phase_line(led: Option<&Value>, master_name: &str) -> String {
    let Some(l) = led.filter(|l| !l.is_null()) else { return CARD_WAITS.into() };
    match led_num(Some(l), "p") {
        Some(p) if p == P_FALLEN => CARD_WAITS.into(),
        Some(p) if p == P_GATHER => CARD_GATHERS.into(),
        Some(p) if p == P_WAVE => card_wave(&js_str(l.get("w")), &num_str(STAR_WAVES)),
        Some(p) if p == P_BREATH => CARD_BREATH.into(),
        Some(p) if p == P_MASTER => master_name.into(),
        Some(p) if p == P_HELD => CARD_HELD.into(),
        _ => CARD_LOST.into(),
    }
}
/// "m:ss" for `ms`, never under 0:00.
pub fn clock_text(ms: f64) -> String {
    let s = if ms.is_nan() { f64::NAN } else { (ms / 1000.0).ceil().max(0.0) };
    format!("{}:{:0>2}", num_str((s / 60.0).floor()), num_str(s % 60.0))
}

/// A star's site as the page found it.
#[derive(Debug, Clone, PartialEq)]
pub struct StarSiteRef<'a> {
    pub n: f64,
    pub k: f64,
    pub px: f64,
    pub py: f64,
    pub coven: &'a Coven,
    pub near: String,
}

/// The tracker's reading of a star a player stands near.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tracker {
    pub title: &'static str,
    pub near: String,
    pub coven: String,
    pub phase: String,
    pub light: f64,
    pub low: bool,
    pub left: String,
    pub heart: bool,
    pub held: bool,
}
/// `starTrackerModel`: `led` the cell's `st` (or None), `t` relay ms, `held` the hub's word that it held.
pub fn star_tracker_model(site: &StarSiteRef, led: Option<&Value>, t: f64, master_name: &str, held: bool) -> Tracker {
    let led = led.filter(|l| !l.is_null());
    let heart = heart_star(site.n, site.k);
    let tt = star_times(site.n, site.k);
    let p = led_num(led, "p");
    let over = if held || p == Some(P_HELD) {
        Some(P_HELD)
    } else if p == Some(P_LOST) {
        Some(P_LOST)
    } else {
        None
    };
    let lt = match led {
        Some(l) => l.get("lt").and_then(Value::as_f64).unwrap_or(f64::NAN),
        None => STAR_LIGHT,
    };
    let phase = match over {
        Some(x) if x == P_HELD => CARD_HELD.into(),
        Some(_) => CARD_LOST.into(),
        None => star_phase_line(led, master_name),
    };
    let light = if over == Some(P_LOST) { 0.0 } else { 0f64.js_max(1f64.js_min(lt / STAR_LIGHT)) };
    Tracker {
        title: card_name(heart),
        near: card_near(&site.near),
        coven: coven_witches(site.coven),
        phase,
        light,
        low: over.is_none() && lt <= STAR_LOW_LIGHT,
        left: if over.is_some() { String::new() } else { card_left(&clock_text(tt.end_at - t)) },
        heart,
        held: over == Some(P_HELD),
    }
}

/// A held star's key: `night.star@px,py`.
pub fn star_held_key(n: f64, s: f64, px: f64, py: f64) -> String {
    format!("{}.{}@{},{}", num_str(n), num_str(s), num_str(px), num_str(py))
}

/// A map card's tip: its title and lines.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tip {
    pub title: &'static str,
    pub lines: Vec<String>,
}
/// A map card.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MapMark {
    pub key: String,
    pub px: f64,
    pub py: f64,
    pub label: String,
    pub tip: Tip,
}
/// The map's cards: one for each of the night's stars from its omen until it is gone. `held(key)` the hub's word
/// (`{ top, c }`), `led(key)` the cell's ledger, `local_time(ms)` the player's own clock.
pub fn star_map_marks(
    sites: &[StarSiteRef],
    t: f64,
    held: &dyn Fn(&str) -> Option<Value>,
    led: &dyn Fn(&str) -> Option<Value>,
    local_time: &dyn Fn(f64) -> String,
) -> Vec<MapMark> {
    let mut out = Vec::new();
    for s in sites {
        let phase = star_clock_phase(s.n, s.k, t);
        if phase == "none" || phase == "gone" {
            continue;
        }
        let key = star_held_key(s.n, s.k, s.px, s.py);
        let (h, l) = (held(&key), led(&key));
        let title = card_name(heart_star(s.n, s.k));
        let state = if let Some(h) = &h {
            card_held_by(h.get("top").unwrap_or(&Value::Null), h.get("c").and_then(Value::as_f64).unwrap_or(0.0))
        } else if led_num(l.as_ref(), "p") == Some(P_LOST) || phase == "after" {
            CARD_LOST.into()
        } else if phase == "omen" {
            card_falls(&local_time(star_times(s.n, s.k).fall_at))
        } else if phase == "streak" {
            CARD_FALLING.into()
        } else {
            let name = match &l {
                Some(l) => {
                    star_master_of(l.get("b").and_then(Value::as_f64).unwrap_or(f64::NAN), s.k, Some(s.coven)).name
                }
                None => String::new(),
            };
            star_phase_line(l.as_ref(), &name)
        };
        out.push(MapMark {
            key,
            px: s.px,
            py: s.py,
            label: format!("{title}, {}", s.near),
            tip: Tip { title, lines: vec![card_near(&s.near), coven_witches(s.coven), state] },
        });
    }
    out
}

/// A row of the Timers window.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TimerRow {
    pub id: String,
    pub kind: &'static str,
    pub title: &'static str,
    #[serde(rename = "where")]
    pub where_: Option<String>,
    pub detail: String,
    pub live: bool,
    pub at: f64,
    pub until: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub px: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub py: Option<f64>,
}
/// The Timers window's rows: each star fallen and undecided, live to its deadline; every star within STAR_WARN_MS of
/// its fall, coming with its town; and the soonest not yet warned, coming without one. `decided(key)` the host's word
/// that a star is held or lost.
pub fn star_timer_rows(sites: &[StarSiteRef], t: f64, decided: &dyn Fn(&str) -> bool) -> Vec<TimerRow> {
    let mut rows = Vec::new();
    let coming = |s: &StarSiteRef, at: f64, heart: bool, warned: bool| TimerRow {
        id: format!("star:{}.{}", num_str(s.n), num_str(s.k)),
        kind: "star",
        title: card_comes(heart),
        where_: warned.then(|| card_near(&s.near)),
        detail: card_rite(&coven_witches(s.coven)),
        live: false,
        at,
        until: None,
        px: warned.then_some(s.px),
        py: warned.then_some(s.py),
    };
    let mut next: Option<(&StarSiteRef, f64, bool, bool)> = None;
    for s in sites {
        let tt = star_times(s.n, s.k);
        let heart = heart_star(s.n, s.k);
        if tt.fall_at <= t && t < tt.end_at && !decided(&star_held_key(s.n, s.k, s.px, s.py)) {
            rows.push(TimerRow {
                id: format!("star:{}.{}", num_str(s.n), num_str(s.k)),
                kind: "star",
                title: card_name(heart),
                where_: Some(card_near(&s.near)),
                detail: CARD_TAKES.into(),
                live: true,
                at: tt.end_at,
                until: Some(tt.end_at),
                px: Some(s.px),
                py: Some(s.py),
            });
        } else if tt.fall_at > t {
            let warned = tt.fall_at - STAR_WARN_MS <= t;
            if warned {
                rows.push(coming(s, tt.fall_at, heart, true));
            }
            if next.is_none_or(|n| tt.fall_at < n.1) {
                next = Some((s, tt.fall_at, warned, heart));
            }
        }
    }
    if let Some((s, at, warned, heart)) = next {
        if !warned {
            rows.push(coming(s, at, heart, false));
        }
    }
    rows.sort_by(|a, b| {
        use std::cmp::Ordering::*;
        match (a.live, b.live) {
            (true, false) => Less,
            (false, true) => Greater,
            (true, true) => Equal,
            (false, false) => a.at.partial_cmp(&b.at).unwrap_or(Equal),
        }
    });
    rows
}

/// The region's line for a held star the hub said: its town where this screen found the night's stars.
pub fn star_held_line(site: Option<&StarSiteRef>, top: &Value, c: f64) -> Option<String> {
    site.map(|s| region_held(&s.near, top, c))
}
