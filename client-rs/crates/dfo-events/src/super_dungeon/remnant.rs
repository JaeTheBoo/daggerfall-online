//! The Brass Remnant's numbers, blows and the geometry both ends read, ported from `src/net/superDungeon/sdRemnant.js`:
//! its phases, bodies, the blows' table and their shapes as a Hollow's marks change them, the fight's profile, and
//! where a Stomp's ring, an Hour-Hand's beam and the pillars' shade stand.
//!
//! The fight itself (`newRemnantFight`, `joinRemnant`, `stepRemnant`, the `apply*Hit` judges, `remnantOpen`,
//! `heartsOpen`, `blowsFor`, `shapeStamp`, `remnantStateOf`) is the realm's, run on the server; it is not here.

use dfo_motor::jsmath;
use serde::{Deserialize, Serialize};

use super::brain::{SD_ARENA, SD_FRAY_MAX, SD_PILLAR_H, SD_PILLAR_R, SD_PILLAR_W};
use super::marks::{sd_ending_of, sd_marks_law, valid_sd_marks};
use crate::js::JsMath;

/// A fighter's share of its health: this many seconds of its reference damage, times SD_SHARE_X.
pub const SD_TTK_S: f64 = 420.0;
pub const SD_SHARE_X: f64 = 1.25;
/// It wakes this long after the fight is born; a fight no living fighter has stood in this long is lost.
pub const SD_OPENING_MS: f64 = 8000.0;
pub const SD_LOST_MS: f64 = 30_000.0;
/// The phases' floors (its health over its whole), their names, and the moment a turn takes.
pub const SD_PHASE_AT: [f64; 2] = [0.7, 0.35];
pub const SD_PHASE_NAMES: [&str; 3] = ["The Walking Hour", "The Dragon Break", "The Last Moment"];
pub const SD_BREAK_MS: f64 = 2500.0;
/// The bodies, by the wire's `b`.
pub const SD_BODY_REMNANT: f64 = 0.0;
pub const SD_BODY_GOLD: f64 = 1.0;
pub const SD_BODY_SILVER: f64 = 2.0;
pub const SD_BODY_HOUR: f64 = 3.0;
/// The Remnant's body: radius, height, walk, and how far from the arena's centre it keeps.
pub const SD_REM: (f64, f64, f64, f64) = (2.2, 7.2, 2.6, 19.0);
pub const SD_REM_R: f64 = SD_REM.0;
pub const SD_REM_SPEED: f64 = SD_REM.2;
pub const SD_REM_KEEP: f64 = SD_REM.3;
/// An Echo's body: radius, height, walk.
pub const SD_ECHO: (f64, f64, f64) = (1.7, 5.6, 3.0);
/// Where the Echoes stand up.
pub const SD_ECHO_SPOTS: [[f64; 2]; 2] = [[-9.0, 2.0], [9.0, 2.0]];
/// Where the Remnant stands at the fight's birth.
pub const SD_REM_START: [f64; 2] = [0.0, 8.0];
/// The Echoes' and the Last Moment's wind-ups (a share), and the Last Moment's walk.
pub const SD_FAST: f64 = 0.8;
pub const SD_LAST_SPEED_X: f64 = 1.25;
/// The Echoes must fall within this long of each other.
pub const SD_ECHO_PAIR_MS: f64 = 15_000.0;
/// The pair's Hour-Hand: the first this long after they rise, each after the last began.
pub const SD_ECHO_HAND_FIRST_MS: f64 = 5000.0;
pub const SD_ECHO_HAND_EVERY_MS: f64 = 14_000.0;
/// After a blow cast from afar it walks in this long before it chooses again.
pub const SD_WALK_IN_MS: f64 = 3000.0;
/// The Reset: the first into the Last Moment, each after the last's end; what it takes and what it heals.
pub const SD_RESET_FIRST_MS: f64 = 50_000.0;
pub const SD_RESET_EVERY_MS: f64 = 50_000.0;
pub const SD_RESET_PCT: f64 = 0.7;
pub const SD_RESET_HEAL: f64 = 0.08;
/// The Reset's Hearts: at least and at most.
pub const SD_HEARTS: [f64; 2] = [3.0, 8.0];
/// How many Hearts rise for `n` living fighters.
pub fn heart_count_for(n: f64) -> f64 {
    SD_HEARTS[0].js_max(SD_HEARTS[1].js_min(SD_HEARTS[0] + (n.js_max(0.0) / 2.0).floor()))
}
/// A Heart's body, its ring, the metres a Heart widens it, the gaps, the team's seconds and the least health.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdHeart {
    pub r: f64,
    pub h: f64,
    pub ring: [f64; 2],
    pub per: f64,
    pub gap: f64,
    pub pillar_gap: f64,
    pub team_s: f64,
    pub min: f64,
}
pub const SD_HEART: SdHeart =
    SdHeart { r: 0.9, h: 2.4, ring: [6.0, 20.0], per: 2.0, gap: 6.0, pillar_gap: 3.0, team_s: 3.0, min: 20.0 };
/// The ring `n` Hearts rise on.
pub fn heart_ring_for(n: f64) -> [f64; 2] {
    [SD_HEART.ring[0], SD_HEART.ring[1].js_min(SD_HEART.ring[0] + SD_HEART.per * 0f64.js_max(n - 1.0))]
}
/// src/net/gate/gateBrain.js `dpsRef`: the reference damage a second at a level (held 1..60).
pub fn dps_ref(lv: f64) -> f64 {
    5.0 + 1f64.js_max(60f64.js_min(if lv.is_finite() { lv.floor() } else { 1.0 }))
}
/// A Heart's health for the living's levels and the Hearts' count.
pub fn heart_hp_for(lvs: &[f64], n: f64) -> f64 {
    let team: f64 = lvs.iter().fold(0.0, |s, &lv| s + dps_ref(lv));
    SD_HEART.min.js_min(crate::js::round(team)).js_max(crate::js::round((SD_HEART.team_s * team) / 1f64.js_max(n)))
}
pub const SD_HEARTS_CLOSE_MS: f64 = 500.0;
pub const SD_STUN_MS: f64 = 8000.0;
pub const SD_STUN_HIT_X: f64 = 1.5;
/// The Mantella Pulse: its clock, its first share, its step a Pulse and its ceiling, and its peace after a Reset.
pub const SD_PULSE_EVERY_MS: f64 = 30_000.0;
pub const SD_PULSE_PCT: f64 = 0.12;
pub const SD_PULSE_STEP: f64 = 0.02;
pub const SD_PULSE_MAX: f64 = 0.75;
pub const SD_PULSE_CLEAR_MS: f64 = 4000.0;
fn pulse_step_pct(step: f64, n: f64) -> f64 {
    let n = if n.is_nan() { 0.0 } else { n };
    SD_PULSE_MAX.js_min(SD_PULSE_PCT + step * 0f64.js_max(n.floor()))
}
/// The `n`th Pulse's share (from 0).
pub fn pulse_pct(n: f64) -> f64 {
    pulse_step_pct(SD_PULSE_STEP, n)
}
/// The Hour ends this long after the wake; then every SD_END_EVERY_MS, SD_END_PCT of everyone's health.
pub const SD_ENDS_MS: f64 = 15.0 * 60_000.0;
pub const SD_END_EVERY_MS: f64 = 2000.0;
pub const SD_END_PCT: f64 = 0.99;
/// The arena's four brass pillars in its frame.
pub fn sd_pillars() -> [[f64; 2]; 4] {
    [0.0, 1.0, 2.0, 3.0].map(|k| {
        let a = std::f64::consts::PI / 4.0 + (k * std::f64::consts::PI) / 2.0;
        [jsmath::cos(a) * SD_PILLAR_R, jsmath::sin(a) * SD_PILLAR_R]
    })
}

/// The brass a Gear Volley leaves burning: radius, span, a share and a base a second.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SdPool {
    pub r: f64,
    pub ms: f64,
    pub pct: f64,
    pub base: f64,
}
/// One of the Remnant's blows: its wire id, key and name, its timing, its shape and size, what it takes, where it is
/// laid and how near its chosen must be, its weight in the choice. A field a shape has none of is None.
#[derive(Clone, Debug, PartialEq)]
pub struct SdBlow {
    pub id: f64,
    pub key: &'static str,
    pub name: &'static str,
    pub windup: f64,
    pub active: f64,
    pub recover: f64,
    pub shape: &'static str,
    pub r: Option<f64>,
    pub r1: Option<f64>,
    pub wave: Option<f64>,
    pub width: Option<f64>,
    pub len: Option<f64>,
    pub arc: Option<f64>,
    pub max: Option<f64>,
    pub pct: f64,
    pub base: f64,
    pub ring_pct: Option<f64>,
    pub ring_base: Option<f64>,
    pub aim: &'static str,
    pub range: f64,
    pub w: f64,
    pub pool: Option<SdPool>,
    /// The element a shaped frame carries (None: the table's own entry, or none named).
    pub el: Option<String>,
}
const HAND_LEN: f64 = 34.0;
const fn blow(id: f64, key: &'static str, name: &'static str, t: [f64; 3], shape: &'static str) -> SdBlow {
    SdBlow {
        id,
        key,
        name,
        windup: t[0],
        active: t[1],
        recover: t[2],
        shape,
        r: None,
        r1: None,
        wave: None,
        width: None,
        len: None,
        arc: None,
        max: None,
        pct: 0.0,
        base: 0.0,
        ring_pct: None,
        ring_base: None,
        aim: "all",
        range: 999.0,
        w: 0.0,
        pool: None,
        el: None,
    }
}
/// The blows by their wire id: the Stomp, the Hour-Hand, the Gear Volley, the Pulse, the Reset, the End.
pub fn sd_blow_by_id() -> &'static [SdBlow; 6] {
    static BLOWS: std::sync::OnceLock<[SdBlow; 6]> = std::sync::OnceLock::new();
    BLOWS.get_or_init(|| {
        [
            SdBlow {
                r: Some(7.0),
                r1: Some(22.0),
                wave: Some(10.0),
                width: Some(1.2),
                pct: 0.5,
                base: 14.0,
                ring_pct: Some(0.3),
                ring_base: Some(8.0),
                aim: "self",
                range: 5.0,
                w: 2.0,
                ..blow(0.0, "stomp", "Brass Stomp", [1800.0, 1500.0, 1200.0], "stomp")
            },
            SdBlow {
                len: Some(HAND_LEN),
                width: Some(3.0),
                arc: Some(std::f64::consts::PI),
                pct: 0.45,
                base: 12.0,
                aim: "target",
                range: HAND_LEN - SD_REM_R,
                w: 2.0,
                ..blow(1.0, "hand", "The Hour-Hand", [1600.0, 4000.0, 1000.0], "sweep")
            },
            SdBlow {
                r: Some(3.0),
                max: Some(5.0),
                pct: 0.4,
                base: 10.0,
                aim: "players",
                range: 40.0,
                w: 2.0,
                pool: Some(SdPool { r: 3.0, ms: 6000.0, pct: 0.06, base: 3.0 }),
                ..blow(2.0, "volley", "Gear Volley", [2000.0, 300.0, 900.0], "disc")
            },
            SdBlow { pct: SD_PULSE_PCT, ..blow(3.0, "pulse", "Mantella Pulse", [2500.0, 300.0, 0.0], "all") },
            SdBlow { pct: SD_RESET_PCT, ..blow(4.0, "reset", "The Reset", [8000.0, 600.0, 1800.0], "all") },
            SdBlow { pct: SD_END_PCT, ..blow(5.0, "end", "The Hour Ends", [2000.0, 0.0, 0.0], "all") },
        ]
    })
}
/// The blow named by `key`.
pub fn sd_blow(key: &str) -> &'static SdBlow {
    sd_blow_by_id().iter().find(|b| b.key == key).unwrap_or(&sd_blow_by_id()[0])
}
/// The blow with wire id `a`, or None.
pub fn sd_blow_of(a: f64) -> Option<&'static SdBlow> {
    (a >= 0.0 && a.fract() == 0.0).then(|| sd_blow_by_id().get(a as usize)).flatten()
}
fn chosen(a: &SdBlow) -> bool {
    a.id <= 2.0
}
/// A blow's wind-up for `body` in `phase`: the Echoes' and the Last Moment's faster; the clock's and the Reset never.
pub fn windup_for(a: &SdBlow, phase: f64, body: f64) -> f64 {
    if chosen(a) && (body == SD_BODY_GOLD || body == SD_BODY_SILVER || phase >= 3.0) {
        crate::js::round(a.windup * SD_FAST)
    } else {
        a.windup
    }
}

/// What a Hollow's marks changed on one blow's frame (`sh`): the Stomp's `r`, `r1`, `wave`; the Hand's `arc`,
/// `active`; the Volley's pool `pr`, `pm`; `w` its wind-up; `ps` a Pulse's step; `el` its element.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SdShape {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r1: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wave: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arc: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ps: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub el: Option<String>,
}
/// A blow in flight as its frame says it: which body, its number, its blow, when it lands, where it was cast from and
/// which way, its marks (`tg`), the way a sweep turns, a Pulse's count, its shape.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SdAtk {
    #[serde(default)]
    pub b: f64,
    #[serde(default)]
    pub i: f64,
    #[serde(default)]
    pub a: f64,
    #[serde(default)]
    pub at: f64,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub z: f64,
    #[serde(default)]
    pub yw: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tg: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sw: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sh: Option<SdShape>,
}
impl SdAtk {
    /// The marks a disc blow was laid on, `[x, z]` each (none readable: none).
    pub fn targets(&self) -> Vec<[f64; 2]> {
        let Some(serde_json::Value::Array(list)) = &self.tg else { return Vec::new() };
        list.iter()
            .map(|q| {
                let at = |k: usize| q.get(k).and_then(serde_json::Value::as_f64).unwrap_or(f64::NAN);
                [at(0), at(1)]
            })
            .collect()
    }
}
/// A blow as its frame says it: the table's numbers with what its Hollow's marks changed, the table's own where nothing
/// did. None for a blow the table does not know.
pub fn blow_shape(atk: &SdAtk) -> Option<SdBlow> {
    let a = sd_blow_of(atk.a)?;
    let Some(sh) = &atk.sh else { return Some(a.clone()) };
    let pick = |v: Option<f64>, d: Option<f64>| v.or(d);
    Some(SdBlow {
        r: pick(sh.r, a.r),
        r1: pick(sh.r1, a.r1),
        wave: pick(sh.wave, a.wave),
        arc: pick(sh.arc, a.arc),
        active: sh.active.unwrap_or(a.active),
        el: sh.el.clone(),
        pool: a.pool.map(|p| SdPool { r: sh.pr.unwrap_or(p.r), ms: sh.pm.unwrap_or(p.ms), ..p }),
        ..a.clone()
    })
}
/// A shape-bearing frame's numbers, else blow `a`'s own.
fn sized(atk: &SdAtk, a: &SdBlow) -> SdBlow {
    if atk.sh.is_some() {
        blow_shape(atk).unwrap_or_else(|| a.clone())
    } else {
        a.clone()
    }
}
/// A blow's wind-up as its frame says it (`sh.w`), else the law's.
pub fn atk_windup(atk: Option<&SdAtk>, a: &SdBlow, phase: f64, body: f64) -> f64 {
    atk.and_then(|t| t.sh.as_ref()).and_then(|s| s.w).unwrap_or_else(|| windup_for(a, phase, body))
}
/// A Pulse's share as its frame says it (`sh.ps` its step), else pulse_pct's.
pub fn pulse_pct_of(atk: Option<&SdAtk>) -> f64 {
    match atk.and_then(|t| t.sh.as_ref().and_then(|s| s.ps).map(|ps| (ps, t.n))) {
        Some((ps, n)) => pulse_step_pct(ps, n.unwrap_or(f64::NAN)),
        None => pulse_pct(atk.and_then(|t| t.n).unwrap_or(0.0)),
    }
}

/// The Stomp's numbers under a profile.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SdStompSize {
    pub r: f64,
    pub r1: f64,
    pub wave: f64,
}
/// The Hand's numbers under a profile.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SdHandSize {
    pub arc: f64,
    pub active: f64,
}
/// The Volley's pool under a profile.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SdPoolSize {
    pub r: f64,
    pub ms: f64,
}
/// The fight's profile: the numbers the relay runs it by as its marks set them.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SdFightProfile {
    pub mk: Option<Vec<String>>,
    pub el: Option<&'static str>,
    #[serde(rename = "hpX")]
    pub hp_x: f64,
    #[serde(rename = "windX")]
    pub wind_x: f64,
    #[serde(rename = "heartX")]
    pub heart_x: f64,
    pub ends_ms: f64,
    pub pulse_ms: f64,
    pub pulse_step: f64,
    pub reset_ms: f64,
    pub reset_first_ms: f64,
    pub pair_ms: f64,
    pub pair_hand_ms: f64,
    pub rem_speed: f64,
    pub echo_speed: f64,
    pub volley_max: f64,
    pub fray: f64,
    pub stomp: SdStompSize,
    pub hand: SdHandSize,
    pub pool: SdPoolSize,
}
/// The fight's profile for a set of marks (none, or not a valid set: the table's own).
pub fn sd_fight_profile(mk: Option<&[&str]>) -> SdFightProfile {
    let mk = mk.filter(|m| valid_sd_marks(m));
    let law = mk.map(sd_marks_law).unwrap_or_default();
    let x = |v: Option<f64>| v.unwrap_or(1.0);
    let stomp = sd_blow("stomp");
    let hand = sd_blow("hand");
    let volley = sd_blow("volley");
    let pool = volley.pool.unwrap_or(SdPool { r: 0.0, ms: 0.0, pct: 0.0, base: 0.0 });
    SdFightProfile {
        mk: mk.map(|m| m.iter().map(|s| s.to_string()).collect()),
        el: mk.and_then(sd_ending_of).map(|e| e.el),
        hp_x: x(law.hp_x),
        wind_x: x(law.wind_x),
        heart_x: x(law.heart_x),
        ends_ms: law.ends_ms.unwrap_or(SD_ENDS_MS),
        pulse_ms: law.pulse_ms.unwrap_or(SD_PULSE_EVERY_MS),
        pulse_step: law.pulse_step.unwrap_or(SD_PULSE_STEP),
        reset_ms: law.reset_ms.unwrap_or(SD_RESET_EVERY_MS),
        reset_first_ms: law.reset_ms.unwrap_or(SD_RESET_FIRST_MS),
        pair_ms: law.pair_ms.unwrap_or(SD_ECHO_PAIR_MS),
        pair_hand_ms: law.pair_hand_ms.unwrap_or(SD_ECHO_HAND_EVERY_MS),
        rem_speed: SD_REM_SPEED * x(law.rem_speed_x),
        echo_speed: SD_ECHO.2 * x(law.echo_speed_x),
        volley_max: law.volley_max.unwrap_or(volley.max.unwrap_or(0.0)),
        fray: law.fray.unwrap_or(SD_FRAY_MAX),
        stomp: SdStompSize {
            r: law.stomp_r.or(stomp.r).unwrap_or(0.0),
            r1: law.stomp_r1.or(stomp.r1).unwrap_or(0.0),
            wave: law.stomp_wave.or(stomp.wave).unwrap_or(0.0),
        },
        hand: SdHandSize {
            arc: law.hand_arc.or(hand.arc).unwrap_or(0.0),
            active: law.hand_active.unwrap_or(hand.active),
        },
        pool: SdPoolSize { r: pool.r * x(law.pool_r_x), ms: crate::js::round(pool.ms * x(law.pool_ms_x)) },
    }
}

/// src/net/gate/gateBrain.js `wrapYaw`: an angle into [-pi, pi).
pub fn wrap_yaw(a: f64) -> f64 {
    let two = 2.0 * std::f64::consts::PI;
    let mut x = (a + std::f64::consts::PI) % two;
    if x < 0.0 {
        x += two;
    }
    x - std::f64::consts::PI
}
/// A point of the realm's frame in the arena's.
pub fn arena_of(x: f64, z: f64) -> [f64; 2] {
    [x - SD_ARENA.x, z - SD_ARENA.z]
}
/// Whether a point of the arena's frame stands on it (`pad` past its rim).
pub fn in_arena(x: f64, z: f64, pad: f64) -> bool {
    x.is_finite() && z.is_finite() && x * x + z * z <= (SD_ARENA.r + pad) * (SD_ARENA.r + pad)
}
/// How far past its rim a pose still stands in the fight.
pub const SD_ARENA_SLACK: f64 = 1.5;
/// How long a fighter's last pose speaks for its body in the fight.
pub const SD_POSE_FRESH_MS: f64 = 25_000.0;
/// A point kept within `r` of the arena's centre.
pub fn keep_in_arena(x: f64, z: f64, r: f64) -> [f64; 2] {
    let d = (x * x + z * z).sqrt();
    if d <= r {
        [x, z]
    } else {
        [(x / d) * r, (z / d) * r]
    }
}
/// The Stomp's ring: how far out its front stands at `now` (None outside its roll).
pub fn stomp_ring_at(atk: &SdAtk, now: f64) -> Option<f64> {
    let a = sized(atk, sd_blow("stomp"));
    let k = now - atk.at;
    if !(k >= 0.0 && k <= a.active) {
        return None;
    }
    Some(num(a.r1).js_min(num(a.r) + (num(a.wave) * k) / 1000.0))
}
fn num(v: Option<f64>) -> f64 {
    v.unwrap_or(f64::NAN)
}
/// The Stomp's ring: its front's centre at `now`, held to its roll.
pub fn stomp_front_at(atk: &SdAtk, now: f64) -> f64 {
    let a = sized(atk, sd_blow("stomp"));
    num(a.r1).js_min(num(a.r) + (num(a.wave) * a.active.js_min(0f64.js_max(now - atk.at))) / 1000.0)
}
/// Whether the Stomp's ring passed a body `d` metres from its centre between `t0` and `t1` (`was` outside its front
/// at `t0`; None: where it stands at `t0`).
pub fn ring_passed(atk: &SdAtk, d: f64, t0: f64, t1: f64, was: Option<bool>) -> bool {
    let was = was.unwrap_or_else(|| d > stomp_front_at(atk, t0));
    let a = sized(atk, sd_blow("stomp"));
    let (hi, lo) = (t1.js_min(atk.at + a.active), t0.js_max(atk.at));
    if hi.is_nan() || lo.is_nan() || hi < lo {
        return false;
    }
    was && d <= stomp_front_at(atk, t1)
}
/// The Hour-Hand's beam at `now`: its bearing (None outside its sweep).
pub fn hand_angle_at(atk: &SdAtk, now: f64) -> Option<f64> {
    let a = sized(atk, sd_blow("hand"));
    let arc = num(a.arc);
    let k = (now - atk.at) / a.active;
    if !(0.0..=1.0).contains(&k) {
        return None;
    }
    Some(wrap_yaw(atk.yw + atk.sw.unwrap_or(1.0) * (-arc / 2.0 + arc * k)))
}
/// Whether the Hour-Hand swept over a body at (x, z) between `t0` and `t1`.
pub fn hand_swept(atk: &SdAtk, x: f64, z: f64, t0: f64, t1: f64) -> bool {
    let a = sized(atk, sd_blow("hand"));
    let (arc, width) = (num(a.arc), num(a.width));
    let d = jsmath::hypot2(x - atk.x, z - atk.z);
    if d > num(a.len) {
        return false;
    }
    let k0 = 0f64.js_max((t0 - atk.at) / a.active);
    let k1 = 1f64.js_min((t1 - atk.at) / a.active);
    if k1.is_nan() || k0.is_nan() || k1 < k0 {
        return false;
    }
    // shortcut: Rust's asin, not V8's fdlibm one; it only feeds a comparison, so a last-bit difference is harmless.
    let half = if d > width / 2.0 { (width / 2.0 / d).asin() } else { std::f64::consts::PI };
    let u = atk.sw.unwrap_or(1.0) * wrap_yaw(jsmath::atan2(x - atk.x, z - atk.z) - atk.yw) + arc / 2.0;
    u + half >= arc * k0 && u - half <= arc * k1
}
/// How high feet stand to be on or over a pillar's top: no pillar shades a body there.
pub const SD_PILLAR_OVER_Y: f64 = SD_PILLAR_H - 0.5;
/// Whether a pillar stands between (ox, oz) and (x, z).
pub fn behind_pillar(ox: f64, oz: f64, x: f64, z: f64) -> bool {
    let w = SD_PILLAR_W / 2.0;
    let (dx, dz) = (x - ox, z - oz);
    'pillars: for [px, pz] in sd_pillars() {
        let (mut t0, mut t1) = (0f64, 1f64);
        for (o, d, p) in [(ox, dx, px), (oz, dz, pz)] {
            if d.abs() < 1e-9 {
                if o < p - w || o > p + w {
                    continue 'pillars;
                }
            } else {
                let a = (p - w - o) / d;
                let b = (p + w - o) / d;
                t0 = t0.js_max(a.js_min(b));
                t1 = t1.js_min(a.js_max(b));
                if t0 > t1 {
                    continue 'pillars;
                }
            }
        }
        if t0 < 1.0 {
            return true;
        }
    }
    false
}
