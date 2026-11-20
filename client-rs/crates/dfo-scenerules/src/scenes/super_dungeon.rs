//! The rules of `src/scenes/superDungeon/*.js` the client shows: which copy of an Hour a player enters and its line,
//! the collapse's and the fade's warnings, the hall's named snap, the cast-back's checkpoint and the way out of a
//! telegraphed blow. The fight itself is the server's (dfo-events `super_dungeon`).

pub mod sd_arena_read;
pub mod sd_host;
pub mod sd_remnant;

use dfo_events::gate::law::countdown_text;
use dfo_events::super_dungeon::law::{is_sd_pub_owner, SD_COLLAPSE_MS, SD_PUB_SEATS};
use dfo_worldrules::sd::steps::{Checkpoint, SD_CHECKPOINTS, SD_VOID_Y};
use serde_json::{json, Map, Value};

use crate::js::{jsmath, t, to_int32, truthy};

/// The copy a player enters (src/scenes/superDungeon/sdCopy.js `sdCopyChoice`): a kept copy's owner digest, or the captain whose copy it is.
#[derive(Clone, Debug, PartialEq)]
pub enum SdCopy {
    Owner(String),
    Captain(String),
}

fn owner_shaped(o: &str) -> bool {
    o.len() == 16 && o.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// src/scenes/superDungeon/sdCopy.js `sdCopyChoice`: the kept copy where it is slot `s`'s, mine (`mine`), kept in the party I am in now and
/// owned by a member; else the leader's (alone, mine).
pub fn sd_copy_choice(
    s: f64,
    mine: &str,
    leader: Option<&str>,
    kept: Option<&Value>,
    members: &[String],
    party: Option<&str>,
) -> SdCopy {
    if let Some(k) = kept.filter(|k| truthy(Some(k))) {
        let p = match k.get("p") {
            None | Some(Value::Null) => None,
            Some(v) => Some(v),
        };
        let party_same = match (p, party) {
            (None, None) => true,
            (Some(Value::String(a)), Some(b)) => a == b,
            _ => false,
        };
        if k.get("s").and_then(Value::as_f64) == Some(s)
            && k.get("a").and_then(Value::as_str) == Some(mine)
            && party_same
        {
            if let Some(o) = k.get("o").and_then(Value::as_str) {
                if owner_shaped(o) && members.iter().any(|m| m == o) {
                    return SdCopy::Owner(o.to_string());
                }
            }
        }
    }
    SdCopy::Captain(leader.unwrap_or(mine).to_string())
}

/// src/scenes/superDungeon/sdCopy.js `sdCopyLine`: the line under the Hour's door for a copy's owner and the players in it.
pub fn sd_copy_line(owner: Option<&str>, n: f64) -> Option<String> {
    let owner = owner.filter(|o| !o.is_empty())?;
    if !is_sd_pub_owner(owner) {
        return Some(t("sd.copy.party", "Only your party can enter this Hour.", &json!({})));
    }
    let n = 1f64.max(SD_PUB_SEATS.min(f64::from(to_int32(n))));
    Some(t("sd.copy.shared", "{n} of {max} players are in this shared Hour.", &json!({ "n": n, "max": SD_PUB_SEATS })))
}

/// `SD_REWIND_SEEN` (src/scenes/superDungeon/sdFx.js): how far under the void a fall reads as one, and how near a checkpoint a landing is.
pub const SD_REWIND_FELL: f64 = 1.5;
pub const SD_REWIND_LANDED: f64 = 0.6;

/// src/scenes/superDungeon/sdFx.js `sdCastBackSeen`: the checkpoint a fall from `was_y` landed the player on, or -1.
pub fn sd_cast_back_seen(was_y: f64, x: f64, y: f64, z: f64) -> i32 {
    sd_cast_back_seen_on(was_y, x, y, z, &SD_CHECKPOINTS)
}

/// `sdCastBackSeen` over a course's own checkpoints.
pub fn sd_cast_back_seen_on(was_y: f64, x: f64, y: f64, z: f64, checkpoints: &[Checkpoint]) -> i32 {
    if !(was_y < SD_VOID_Y + SD_REWIND_FELL) {
        return -1;
    }
    for (k, c) in checkpoints.iter().enumerate() {
        if (x - c.x).abs() < SD_REWIND_LANDED
            && (z - c.z).abs() < SD_REWIND_LANDED
            && (y - c.y).abs() < SD_REWIND_LANDED
        {
            return k as i32;
        }
    }
    -1
}

/// `SD_LASH_NAMED` (src/scenes/superDungeon/sdHall.js): how many of the lashed the snap's line names.
pub const SD_LASH_NAMED: usize = 5;

/// src/scenes/superDungeon/sdHall.js `sdHallNamed`: a hall word with its turner (`by`) and the lashed (`lsn`) named; `name_of` answers a
/// peer's name, `me` names me "you". Anything but an object passes through.
pub fn sd_hall_named(w: &Value, name_of: impl Fn(&str) -> Option<String>, me: Option<&str>) -> Value {
    let mut out: Map<String, Value> = match w {
        Value::Object(o) => o.clone(),
        Value::Array(a) => a.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect(),
        _ => return w.clone(),
    };
    let name = |id: &Value| -> Option<String> {
        let id = id.as_str().filter(|s| !s.is_empty())?;
        if Some(id) == me {
            Some(t("sd.hall.you", "you", &json!({})))
        } else {
            name_of(id)
        }
    };
    let by = w.get("id").and_then(name);
    let lsn = w
        .get("ls")
        .and_then(Value::as_array)
        .map(|ls| ls.iter().filter_map(name).filter(|n| !n.is_empty()).map(Value::from).collect::<Vec<_>>());
    if let Some(by) = by.filter(|b| !b.is_empty()) {
        out.insert("by".into(), by.into());
    }
    if let Some(lsn) = lsn {
        out.insert("lsn".into(), Value::Array(lsn));
    }
    Value::Object(out)
}

/// src/scenes/superDungeon/sdHall.js `sdSnapLine`: the snap's line, naming at most `SD_LASH_NAMED` of the lashed, then how many more.
pub fn sd_snap_line(w: &Value) -> String {
    let lsn: Vec<String> =
        w.get("lsn").and_then(Value::as_array).map(|a| a.iter().map(js_string).collect()).unwrap_or_default();
    if lsn.is_empty() {
        return "The Hour snaps back.".into();
    }
    let names = lsn[..lsn.len().min(SD_LASH_NAMED)].join(", ");
    let more = lsn.len().saturating_sub(SD_LASH_NAMED);
    if more > 0 {
        t(
            "sd.hall.snapLashesMore",
            "The Hour snaps back. No help came from {names} and {more, plural, one {# other} other {# others}}.",
            &json!({ "names": names, "more": more }),
        )
    } else {
        t("sd.hall.snapLashes", "The Hour snaps back. No help came from {names}.", &json!({ "names": names }))
    }
}

/// A value as `Array.prototype.join` writes it (null and undefined empty).
fn js_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Array(a) => a.iter().map(js_string).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `SD_COLLAPSE_WARN_MS` (src/scenes/superDungeon/sdHost.js): the collapse's warnings, ms left.
pub const SD_COLLAPSE_WARN_MS: [f64; 3] = [60_000.0, 30_000.0, 10_000.0];
/// `SD_FADE_WARN_MS` (src/scenes/superDungeon/sdHost.js): the fade's warnings, ms left.
pub const SD_FADE_WARN_MS: [f64; 4] = [300_000.0, 60_000.0, 30_000.0, 10_000.0];

/// src/scenes/superDungeon/sdHost.js `sdCollapseDue`: the warning due with `left` ms to the collapse, below the last one `said`, or None.
pub fn sd_collapse_due(left: f64, said: f64) -> Option<f64> {
    if !(left > 0.0) {
        return None;
    }
    let mut due = SD_COLLAPSE_MS;
    for m in SD_COLLAPSE_WARN_MS {
        if left <= m {
            due = m;
        }
    }
    (due < said).then_some(due)
}

/// src/scenes/superDungeon/sdHost.js `sdCollapseLine`: the collapse's warning, the Hour's own (`hour`) or the dungeon's, the `first` naming why.
pub fn sd_collapse_line(left: f64, hour: bool, first: bool) -> String {
    let t = countdown_text(left);
    match (hour, first) {
        (true, true) => format!("The Hour collapses in {t}. The way home opens where the Remnant fell."),
        (true, false) => format!("The Hour collapses in {t}."),
        (false, true) => format!("The Hour is broken. The Abyss Dungeon collapses in {t}."),
        (false, false) => format!("The Abyss Dungeon collapses in {t}."),
    }
}

/// src/scenes/superDungeon/sdHost.js `sdFadeDue`: the fade's warning due with `left` ms, below the last one `said`, or None.
pub fn sd_fade_due(left: f64, said: f64) -> Option<f64> {
    if !(left > 0.0) || left > SD_FADE_WARN_MS[0] {
        return None;
    }
    let mut due = SD_FADE_WARN_MS[0];
    for m in SD_FADE_WARN_MS {
        if left <= m {
            due = m;
        }
    }
    (due < said).then_some(due)
}

/// `SD_PERIL_*` (src/scenes/superDungeon/sdArenaRead.js): the way out's bearings, step, reach and the rim it keeps off.
pub const SD_PERIL_BEARINGS: u32 = 24;
pub const SD_PERIL_STEP_M: f64 = 0.25;
pub const SD_PERIL_REACH_M: f64 = 20.0;
pub const SD_PERIL_RIM_M: f64 = 1.0;
/// The arena's radius (src/net/superDungeon/sdBrain.js `SD_ARENA.r`).
pub const SD_ARENA_R: f64 = 26.0;

/// A way out of a peril: the bearing (x, z) and the metres to safe ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdWayOut {
    pub dir: [f64; 2],
    pub m: f64,
}

/// src/scenes/superDungeon/sdArenaRead.js `sdWayOut`: the nearest safe ground from (fx, fz) along 24 bearings, inside the arena's rim; `inside`
/// answers whether a place is in the peril.
pub fn sd_way_out(inside: impl Fn(f64, f64) -> bool, fx: f64, fz: f64) -> Option<SdWayOut> {
    let r = SD_ARENA_R - SD_PERIL_RIM_M;
    let mut best: Option<SdWayOut> = None;
    for b in 0..SD_PERIL_BEARINGS {
        let a = (f64::from(b) / f64::from(SD_PERIL_BEARINGS)) * std::f64::consts::PI * 2.0;
        let (dx, dz) = (jsmath::sin(a), jsmath::cos(a));
        let mut m = SD_PERIL_STEP_M;
        while m <= SD_PERIL_REACH_M && best.is_none_or(|w| m < w.m) {
            let (x, z) = (fx + dx * m, fz + dz * m);
            if jsmath::hypot2(x, z) > r {
                break;
            }
            if !inside(x, z) {
                best = Some(SdWayOut { dir: [dx, dz], m });
                break;
            }
            m += SD_PERIL_STEP_M;
        }
    }
    best
}

/// A blow's sweep as src/scenes/superDungeon/sdArenaRead.js `handSweepOf` lays it out for the hand's ground.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HandSweep {
    pub ax: f64,
    pub az: f64,
    pub yw: f64,
    pub sw: f64,
    pub len: f64,
    pub w2: f64,
    pub arc: f64,
    pub a0: f64,
    pub a1: f64,
    pub over: bool,
}

/// src/scenes/superDungeon/sdArenaRead.js `handSweepOf`: the Hour-hand's sweep from `t` on, for a blow at (`at`, x, z, yaw `yw`, side `sw`)
/// of shape (`active`, `len`, `width`, `arc`).
#[allow(clippy::too_many_arguments)]
pub fn hand_sweep_of(
    at: f64,
    x: f64,
    z: f64,
    yw: f64,
    sw: Option<f64>,
    active: f64,
    len: f64,
    width: f64,
    arc: f64,
    t: f64,
    over: bool,
) -> HandSweep {
    let t0 = jsmath::max(t, at);
    let t1 = at + active;
    HandSweep {
        ax: x,
        az: z,
        yw,
        sw: sw.unwrap_or(1.0),
        len,
        w2: width / 2.0,
        arc,
        a0: arc * jsmath::max(0.0, (t0 - at) / active),
        a1: arc * jsmath::min(1.0, (t1 - at) / active),
        over,
    }
}

/// src/scenes/superDungeon/sdCopy.js `SD_COPY_KEY`: where the device keeps the copy I last went into.
pub const SD_COPY_KEY: &str = "sd.myCopy";

/// src/scenes/superDungeon/sdCopy.js `sdCopyKeyOf`: one kept copy a lane; the Bay's lane (0) keeps the key it always had.
pub fn sd_copy_key_of(s: f64) -> String {
    let lane = dfo_events::super_dungeon::law::sd_lane_of(s);
    // JS `lane ? .. : ..`: 0 and NaN keep the plain key
    if lane == 0.0 || lane.is_nan() {
        SD_COPY_KEY.to_string()
    } else {
        format!("{SD_COPY_KEY}.{}", crate::js::number_to_string(lane))
    }
}
