//! The siege's and the Royal Tourney's law as the client reads it, ported from `src/net/siege/siegeRef.js`: the
//! rooms, vitality, reach, the weapons' tops and the arms a pack carries, the waves, the field and works a pass
//! carries, the relay's own fighters' walk, the Honours rule and the ring.
//!
//! The referee itself (`refereeBlow`, `refereeCast`, `refereeStep`, `refereeWorkBlow`, `siegeRise`, `battleStep`,
//! `newBattle`, `newFighter`, the guards' and rebels' brain, the ground, the places kept and every `royal*` move) runs
//! on the relay; it is not here.

use serde::Serialize;
use serde_json::Value;

use crate::js::{is_safe_integer, JsMath};

/// A room key's `<a>:<b>` tail: `0|[1-9]\d{0,max_a-1}` then `0|[1-9]\d{0,max_b-1}`.
fn two_numbers(rest: &str, max_a: usize, max_b: usize) -> Option<(f64, f64)> {
    let ok = |d: &str, max: usize| {
        let b = d.as_bytes();
        !b.is_empty() && b.len() <= max && b.iter().all(u8::is_ascii_digit) && (b[0] != b'0' || b.len() == 1)
    };
    let (a, b) = rest.split_once(':')?;
    (ok(a, max_a) && ok(b, max_b)).then(|| (a.parse().unwrap_or(f64::NAN), b.parse().unwrap_or(f64::NAN)))
}
/// A siege's room: `siege:<seat key>:<seat week>`.
pub fn siege_room_key(key: f64, week: f64) -> String {
    format!("siege:{}:{}", crate::js::num_str(key), crate::js::num_str(week))
}
/// A siege room's seat and week, or None.
pub fn siege_of_room(k: &str) -> Option<(f64, f64)> {
    two_numbers(k.strip_prefix("siege:")?, 10, 6)
}
pub fn is_siege_room(k: &str) -> bool {
    siege_of_room(k).is_some()
}
/// A Royal Tourney's room.
pub fn royal_room_key(key: f64, week: f64) -> String {
    format!("royal:{}:{}", crate::js::num_str(key), crate::js::num_str(week))
}
pub fn is_royal_room(k: &str) -> bool {
    k.strip_prefix("royal:").and_then(|r| two_numbers(r, 10, 6)).is_some()
}
/// A room the referee keeps: a siege's, or a Royal Tourney's.
pub fn is_battle_room(k: &str) -> bool {
    is_siege_room(k) || is_royal_room(k)
}
/// A battle room's kind, seat and week.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BattleRoom {
    pub kind: &'static str,
    pub key: f64,
    pub week: f64,
}
pub fn battle_of_room(k: &str) -> Option<BattleRoom> {
    if let Some((key, week)) = siege_of_room(k) {
        return Some(BattleRoom { kind: "siege", key, week });
    }
    let (key, week) = two_numbers(k.strip_prefix("royal:")?, 10, 6)?;
    Some(BattleRoom { kind: "royal", key, week })
}

/// Vitality: 300 + 2 x the Renown level, the level held 1..50.
pub const SIEGE_VITALITY: (f64, f64, f64) = (300.0, 2.0, 50.0);
pub fn siege_vitality(lv: f64) -> f64 {
    let lv = if lv.is_nan() || lv == 0.0 { 1.0 } else { lv.trunc() };
    SIEGE_VITALITY.0 + SIEGE_VITALITY.1 * 1f64.js_max(SIEGE_VITALITY.2.js_min(lv))
}
/// World units a metre in a siege's room.
pub const SIEGE_UNITS_PER_M: f64 = 40.0;
/// Reach: melee, a shaft's, a spell's, and a pose's lag, metres.
pub const SIEGE_REACH_MELEE: f64 = 2.5;
pub const SIEGE_REACH_SHAFT: f64 = 60.0;
pub const SIEGE_REACH_SPELL: f64 = 60.0;
pub const SIEGE_REACH_SLACK: f64 = 3.0;
/// The kinds of blow on the wire.
pub const SIEGE_HIT_MELEE: f64 = 0.0;
pub const SIEGE_HIT_SHAFT: f64 = 1.0;
pub const SIEGE_HIT_SPELL: f64 = 2.0;
/// Blows a second a striker.
pub const SIEGE_BLOWS_HZ: f64 = 4.0;
/// Casts: in a window, each one's damage, a heal's.
pub const SIEGE_CASTS: (f64, f64, f64, f64) = (3.0, 5000.0, 60.0, 40.0);
/// The most of a target's whole one blow or cast takes.
pub const PVP_HIT_SHARE: f64 = 0.34;
/// The most one blow or cast may take from a target of whole `max`: at least 1.
pub fn pvp_hit_max(max: f64) -> f64 {
    let m = if max.is_nan() { 0.0 } else { max };
    1f64.js_max((m * PVP_HIT_SHARE).floor())
}
/// Casts at a player, harmful or healing, at most this many in this window.
pub const PVP_CASTS: (f64, f64) = (19.0, 10_000.0);
/// The fastest a fighter may move, and a step's slack, metres.
pub const SIEGE_SPEED: (f64, f64) = (18.0, 0.5);
/// The waves a fallen fighter rises on, by tier, and its shelter after.
pub const SIEGE_WAVE_PALACE_MS: f64 = 20000.0;
pub const SIEGE_WAVE_CROWN_MS: f64 = 30000.0;
pub const SIEGE_PROTECT_MS: f64 = 3000.0;
/// The most fighters a siege's room keeps.
pub const SIEGE_FIGHTERS_MAX: f64 = 48.0;

/// DFU's weapon templates by name.
pub const SIEGE_WEAPONS: [(&str, f64); 18] = [
    ("Dagger", 113.0),
    ("Tanto", 114.0),
    ("Staff", 115.0),
    ("Shortsword", 116.0),
    ("Wakazashi", 117.0),
    ("Broadsword", 118.0),
    ("Saber", 119.0),
    ("Longsword", 120.0),
    ("Katana", 121.0),
    ("Claymore", 122.0),
    ("Dai_Katana", 123.0),
    ("Mace", 124.0),
    ("Flail", 125.0),
    ("Warhammer", 126.0),
    ("Battle_Axe", 127.0),
    ("War_Axe", 128.0),
    ("Short_Bow", 129.0),
    ("Long_Bow", 130.0),
];
/// A held weapon's kind against armour: hand-to-hand unarmed, the four blunt, every other edged.
pub fn pvp_blow_kind(w: f64) -> &'static str {
    if w == -1.0 {
        "unarmed"
    } else if [115.0, 124.0, 125.0, 126.0].contains(&w) {
        "blunt"
    } else {
        "edged"
    }
}
/// A weapon's most by template, the bows one past DFU's.
pub const SIEGE_WEAPON_MAX: [(f64, f64); 18] = [
    (113.0, 6.0),
    (114.0, 8.0),
    (115.0, 8.0),
    (116.0, 8.0),
    (117.0, 10.0),
    (118.0, 12.0),
    (119.0, 12.0),
    (120.0, 16.0),
    (121.0, 16.0),
    (122.0, 18.0),
    (123.0, 21.0),
    (124.0, 12.0),
    (125.0, 14.0),
    (126.0, 18.0),
    (127.0, 12.0),
    (128.0, 16.0),
    (129.0, 17.0),
    (130.0, 19.0),
];
/// The Thunderlock's and the Dwarven Pistolet's templates and spans.
pub const SIEGE_THUNDERLOCK: (f64, f64) = (560.0, 26.0);
pub const SIEGE_PISTOLET: (f64, f64) = (562.0, 15.0);
/// A material's modifier, Iron to Daedric.
pub const SIEGE_MATERIAL_MOD: [f64; 10] = [-1.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 6.0];
/// Hand-to-hand's most at the skill's top.
pub const SIEGE_FIST_MAX: f64 = 21.0;
/// The attacker's bonuses at the game's caps: strength, swing, proficiency, racial.
pub const SIEGE_BONUS: [f64; 4] = [10.0, 4.0, 11.0, 10.0];
pub const SIEGE_BONUS_MAX: f64 = 10.0 + 4.0 + 11.0 + 10.0;
/// A critical's most.
pub const SIEGE_CRIT_MAX: f64 = 2.0;

/// A weapon's reach: its top plus its material's modifier. None for a template neither table names.
pub fn arms_top(w: f64, m: f64) -> Option<f64> {
    let top = if w == SIEGE_THUNDERLOCK.0 {
        SIEGE_THUNDERLOCK.1
    } else if w == SIEGE_PISTOLET.0 {
        SIEGE_PISTOLET.1
    } else {
        SIEGE_WEAPON_MAX.iter().find(|(t, _)| *t == w)?.1
    };
    let modi = if crate::js::is_integer(m) && m >= 0.0 && (m as usize) < SIEGE_MATERIAL_MOD.len() {
        SIEGE_MATERIAL_MOD[m as usize]
    } else {
        0.0
    };
    Some(top + modi)
}
/// The most reach a weapon has: a Daedric Thunderlock's.
pub const ARMS_TOP_MAX: f64 = 26.0 + 6.0;
/// A signed arms claim's shape: `[reach, bow]`.
pub fn arms_ok(wa: &Value) -> bool {
    let Some(a) = wa.as_array().filter(|a| a.len() == 2) else { return false };
    let reach = a[0].as_f64().filter(|&r| crate::js::is_integer(r) && (0.0..=ARMS_TOP_MAX).contains(&r));
    reach.is_some() && matches!(a[1].as_f64(), Some(b) if b == 0.0 || b == 1.0)
}
/// The most one blow may deal with weapon `w` (None or -1 hand-to-hand) of material `m`, never past the striker's
/// signed arms `wa`.
pub fn siege_blow_max(w: Option<f64>, m: f64, wa: &Value) -> f64 {
    let w = match w {
        None => return (SIEGE_FIST_MAX + SIEGE_BONUS_MAX) * SIEGE_CRIT_MAX,
        Some(-1.0) => return (SIEGE_FIST_MAX + SIEGE_BONUS_MAX) * SIEGE_CRIT_MAX,
        Some(w) => w,
    };
    let Some(reach) = arms_top(w, m) else { return 0.0 };
    let capped = if arms_ok(wa) { reach.js_min(wa[0].as_f64().unwrap_or(f64::NAN)) } else { reach };
    0f64.js_max(capped + SIEGE_BONUS_MAX) * SIEGE_CRIT_MAX
}
/// Whether a template is a bow (its blow a shaft's): the two bows, the Thunderlock, the Pistolet.
pub fn siege_is_bow(w: f64) -> bool {
    w == 129.0 || w == 130.0 || w == SIEGE_THUNDERLOCK.0 || w == SIEGE_PISTOLET.0
}
/// A character's arms off its pack: the most reach any lawful weapon there has, and 1 where a lawful bow is among
/// them. `lawful` is the item law's word on one piece.
pub fn arms_of(items: &Value, lawful: impl Fn(&Value) -> bool) -> [f64; 2] {
    let (mut reach, mut bow) = (0f64, 0f64);
    for it in items.as_array().into_iter().flatten() {
        if it.get("group").and_then(Value::as_str) != Some("Weapons") {
            continue;
        }
        let t = it.get("templateIndex").and_then(Value::as_f64).unwrap_or(f64::NAN);
        let m = match it.get("material") {
            None | Some(Value::Null) => 0.0,
            Some(v) => v.as_f64().unwrap_or(f64::NAN),
        };
        let Some(r) = arms_top(t, m) else { continue };
        if !lawful(it) {
            continue;
        }
        reach = reach.js_max(r.js_max(0.0));
        if siege_is_bow(t) {
            bow = 1.0;
        }
    }
    [reach, bow]
}
/// The look's two slots a weapon is wielded from.
pub const SIEGE_HAND_SLOTS: [f64; 2] = [19.0, 21.0];
/// The weapon a striker holds off its look: `(template, material)` where a hand holds it, hand-to-hand always.
pub fn siege_held(look: &Value, w: Option<f64>, m: f64) -> Option<(f64, f64)> {
    let w = match w {
        None => return Some((-1.0, 0.0)),
        Some(-1.0) => return Some((-1.0, 0.0)),
        Some(w) => w,
    };
    let items = look.get("items").and_then(Value::as_array)?;
    items
        .iter()
        .any(|i| {
            let slot = i.get("equipSlot").and_then(Value::as_f64);
            let mat = match i.get("material") {
                None | Some(Value::Null) => Some(0.0),
                Some(v) => v.as_f64(),
            };
            i.get("group").and_then(Value::as_str) == Some("Weapons")
                && slot.is_some_and(|s| SIEGE_HAND_SLOTS.contains(&s))
                && i.get("templateIndex").and_then(Value::as_f64) == Some(w)
                && mat == Some(m)
        })
        .then_some((w, m))
}

/// The next wave after `now`: every `wave_ms` from the epoch.
pub fn siege_next_wave(now: f64, wave_ms: f64) -> f64 {
    ((now / wave_ms).floor() + 1.0) * wave_ms
}
/// A banner: stand within `radius_m` with no living enemy there `raise_s` seconds to raise it; it falls back
/// `decay_per_s` a second.
pub const SIEGE_BANNER: (f64, f64, f64) = (8.0, 20.0, 1.0);
/// The Throne: the banners that open it and the seconds held that take it, by tier.
pub fn siege_throne(tier: &str) -> (f64, f64) {
    if tier == "crown" {
        (3.0, 180.0)
    } else {
        (2.0, 120.0)
    }
}
/// How long a battle runs, ms, by tier or kind.
pub fn siege_length_ms(kind: &str) -> Option<f64> {
    Some(match kind {
        "palace" => 30.0 * 60_000.0,
        "crown" => 45.0 * 60_000.0,
        "tourney" => 20.0 * 60_000.0,
        "revolt" => 2.0 * 3600.0 * 1000.0,
        _ => return None,
    })
}
pub const SIEGE_FORFEIT_MS: f64 = 10.0 * 60_000.0;
pub const SIEGE_SPECTATORS_MAX: f64 = 60.0;
pub const SIEGE_TICK_MS: f64 = 1000.0;
/// A battlefield's banner points, in order.
pub const SIEGE_BANNER_NAMES: [&str; 4] = ["Gate", "Market", "Temple", "Palace"];
pub fn siege_banner_count(tier: &str) -> usize {
    if tier == "crown" {
        4
    } else {
        3
    }
}
pub const SIEGE_SIDES: [&str; 2] = ["attack", "defend"];

/// A battle's field: the banners' points, the Throne's, the two camps', room units; or a Tourney's ring.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SiegeField {
    Siege { banners: Vec<[f64; 2]>, throne: [f64; 2], camps: Camps },
    Royal { ring: [f64; 2] },
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Camps {
    pub attack: [f64; 2],
    pub defend: [f64; 2],
}
fn point(p: &Value) -> Option<[f64; 2]> {
    let a = p.as_array().filter(|a| a.len() == 2)?;
    let x = a[0].as_f64().filter(|v| v.is_finite() && v.abs() <= 1e9)?;
    let z = a[1].as_f64().filter(|v| v.is_finite() && v.abs() <= 1e9)?;
    Some([x, z])
}
/// The field a pass carries (`sf`), or None.
pub fn field_of(sf: &Value, tier: &str, kind: &str) -> Option<SiegeField> {
    let list = sf.as_array()?;
    if kind == "royal" {
        return (list.len() == 1).then(|| point(&list[0])).flatten().map(|ring| SiegeField::Royal { ring });
    }
    let n = siege_banner_count(tier);
    if list.len() != n + 3 {
        return None;
    }
    let pts: Vec<[f64; 2]> = list.iter().map(point).collect::<Option<_>>()?;
    Some(SiegeField::Siege {
        banners: pts[..n].to_vec(),
        throne: pts[n],
        camps: Camps { attack: pts[n + 1], defend: pts[n + 2] },
    })
}

/// The Gatehouse: its vitality, the share a tier adds, the share of a blow it takes, its body.
pub const SIEGE_GATEHOUSE: (f64, f64, f64, f64) = (20000.0, 0.5, 0.1, 3.0);
/// A Ram: vitality, a stroke's damage and time, its crew and their reach, a Siegewright's share, its body.
pub const SIEGE_RAM: (f64, f64, f64, f64, f64, f64, f64) = (3000.0, 500.0, 10000.0, 2.0, 3.0, 0.5, 2.0);
/// The Walls: the defenders' wave this much faster a tier, never under the least.
pub const SIEGE_WALLS: (f64, f64) = (3000.0, 5000.0);
pub const SIEGE_WORK_TIER_MAX: f64 = 3.0;
pub const SIEGE_RAMS_MAX: f64 = 999.0;
/// The works a blow may name as its target: the Gatehouse and the Ram.
pub const SIEGE_WORK_GATE: &str = "gh";
pub const SIEGE_WORK_RAM: &str = "rm";

/// The works a pass carries.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SiegeWorks {
    pub walls: f64,
    pub gate: f64,
    pub rams: f64,
    pub siegewright: f64,
    pub barracks: f64,
}
fn tier_ok(t: Option<f64>) -> bool {
    t.is_some_and(|t| is_safe_integer(t) && (0.0..=SIEGE_WORK_TIER_MAX).contains(&t))
}
/// The works a pass carries (`sx`: walls, gatehouse, rams, siegewright, barracks), or None for a bad one. Absent, a
/// crown's own Gatehouse at tier 0.
pub fn works_of(sx: &Value, tier: &str, kind: &str) -> Option<SiegeWorks> {
    let none = SiegeWorks { walls: 0.0, gate: -1.0, rams: 0.0, siegewright: 0.0, barracks: 0.0 };
    if kind != "siege" {
        return sx.is_null().then_some(none);
    }
    if sx.is_null() {
        return Some(SiegeWorks { gate: if tier == "crown" { 0.0 } else { -1.0 }, ..none });
    }
    let a = sx.as_array().filter(|a| a.len() == 5)?;
    let n = |i: usize| a[i].as_f64();
    let (walls, gate, rams, sw, barracks) = (n(0), n(1), n(2), n(3), n(4));
    let ok = tier_ok(walls)
        && (gate == Some(-1.0) || tier_ok(gate))
        && rams.is_some_and(|r| is_safe_integer(r) && (0.0..=SIEGE_RAMS_MAX).contains(&r))
        && matches!(sw, Some(s) if s == 0.0 || s == 1.0)
        && tier_ok(barracks);
    if !ok {
        return None;
    }
    let (walls, gate, rams, sw, barracks) = (walls?, gate?, rams?, sw?, barracks?);
    if (tier == "crown" && gate < 0.0) || (gate < 0.0 && rams > 0.0) {
        return None;
    }
    Some(SiegeWorks { walls, gate, rams, siegewright: sw, barracks })
}
/// The Gatehouse's vitality at tier `t`.
pub fn siege_gate_vitality(t: f64) -> f64 {
    let t = if t.is_nan() { 0.0 } else { t };
    crate::js::round(SIEGE_GATEHOUSE.0 * (1.0 + SIEGE_GATEHOUSE.1 * 0f64.js_max(SIEGE_WORK_TIER_MAX.js_min(t))))
}
/// A Ram's vitality: a Siegewright's +50%.
pub fn siege_ram_vitality(siegewright: bool) -> f64 {
    crate::js::round(SIEGE_RAM.0 * if siegewright { 1.0 + SIEGE_RAM.5 } else { 1.0 })
}
/// The wave a side rises on: the tier's, a defender's quicker by the Walls.
pub fn siege_wave_ms(tier: &str, walls: f64, side: &str) -> f64 {
    let base = if tier == "crown" { SIEGE_WAVE_CROWN_MS } else { SIEGE_WAVE_PALACE_MS };
    if side != "defend" {
        return base;
    }
    let walls = if walls.is_nan() { 0.0 } else { walls };
    SIEGE_WALLS.1.js_max(base - SIEGE_WALLS.0 * 0f64.js_max(SIEGE_WORK_TIER_MAX.js_min(walls)))
}

/// One of the relay's own fighters' kind: its wire code, side, Renown, pace and blow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiegeNpcKind {
    pub key: &'static str,
    pub code: f64,
    pub side: &'static str,
    pub lv: f64,
    pub speed: f64,
    pub strike_m: f64,
    pub land_m: f64,
    pub windup_ms: f64,
    pub every_ms: f64,
    pub damage: f64,
    pub aggro_m: f64,
    pub leash_m: f64,
}
pub const SIEGE_NPC: [SiegeNpcKind; 3] = [
    SiegeNpcKind {
        key: "guard",
        code: 1.0,
        side: "defend",
        lv: 30.0,
        speed: 5.0,
        strike_m: 2.0,
        land_m: 3.5,
        windup_ms: 1000.0,
        every_ms: 2000.0,
        damage: 20.0,
        aggro_m: 12.0,
        leash_m: 24.0,
    },
    SiegeNpcKind {
        key: "rebel",
        code: 2.0,
        side: "attack",
        lv: 20.0,
        speed: 4.5,
        strike_m: 2.0,
        land_m: 3.5,
        windup_ms: 1000.0,
        every_ms: 2000.0,
        damage: 14.0,
        aggro_m: 16.0,
        leash_m: 30.0,
    },
    SiegeNpcKind {
        key: "captain",
        code: 3.0,
        side: "attack",
        lv: 50.0,
        speed: 4.0,
        strike_m: 2.0,
        land_m: 3.5,
        windup_ms: 1000.0,
        every_ms: 2000.0,
        damage: 28.0,
        aggro_m: 16.0,
        leash_m: 30.0,
    },
];
pub fn siege_npc(kind: &str) -> Option<&'static SiegeNpcKind> {
    SIEGE_NPC.iter().find(|k| k.key == kind)
}
/// The kinds by their wire code (0 none).
pub const SIEGE_NPC_KINDS: [&str; 4] = ["", "guard", "rebel", "captain"];
/// The Barracks' guards by tier.
pub const SIEGE_BARRACKS_GUARDS: [f64; 4] = [0.0, 2.0, 4.0, 6.0];
/// The revolt: the Captain's Renown, his rebels, the window, their ring.
pub const SIEGE_REVOLT: (f64, f64, f64, f64) = (50.0, 12.0, 2.0 * 3600.0 * 1000.0, 4.0);
pub const SIEGE_NPC_MAX: f64 = 13.0;
/// Their ids on the wire: `n` and a number under SIEGE_NPC_MAX.
pub fn is_siege_npc_id(id: &str) -> bool {
    let Some(d) = id.strip_prefix('n') else { return false };
    let b = d.as_bytes();
    let shape = match b.len() {
        1 => b[0].is_ascii_digit(),
        2 => (b'1'..=b'9').contains(&b[0]) && b[1].is_ascii_digit(),
        _ => false,
    };
    shape && d.parse::<f64>().is_ok_and(|n| n < SIEGE_NPC_MAX)
}
pub const SIEGE_NPC_RETARGET_MS: f64 = 3000.0;
pub const SIEGE_NPC_STOP_M: f64 = 1.5;
/// Where one of the relay's fighters stands at `now`: its walk from (x, z) at `at` toward (tx, tz), at its kind's
/// pace, room units.
pub fn siege_npc_at(kind: &str, x: f64, z: f64, tx: f64, tz: f64, at: f64, now: f64) -> [f64; 2] {
    let len = dfo_motor::jsmath::hypot2(tx - x, tz - z);
    if len < 1e-6 {
        return [x, z];
    }
    let from = if at == 0.0 || at.is_nan() { now } else { at };
    let speed = siege_npc(kind).map_or(0.0, |k| k.speed);
    let along = len.js_min((0f64.js_max(now - from) / 1000.0) * speed * SIEGE_UNITS_PER_M);
    [x + ((tx - x) / len) * along, z + ((tz - z) / len) * along]
}
/// Honours: a fighter who stood half the battle or felled a foe; a revolt earns none.
pub fn honoured(stood: f64, felled: f64, kind: &str, at: f64, start_ms: f64) -> bool {
    kind != "revolt" && (felled > 0.0 || stood * 1000.0 >= (at.js_max(start_ms) - start_ms) / 2.0)
}
/// The room's door opens this long before the battle is joined.
pub const SIEGE_OPENS_MS: f64 = 10.0 * 60_000.0;
/// A side's places, by tier, and how long a fighter gone keeps its own.
pub const SIEGE_PLACES: (f64, f64) = (10.0, 20.0);
pub const SIEGE_PLACE_KEPT_MS: f64 = 5.0 * 60_000.0;
/// The ring: radius, countdown, a bout's longest, an ask's life, a fighter's absence, the slack, the marks.
pub const ROYAL_RING: (f64, f64, f64, f64, f64, f64, f64) =
    (12.0, 3000.0, 5.0 * 60_000.0, 30_000.0, 10_000.0, 4.0, 4.0);
pub const ROYAL_PAIR_DAY_MAX: f64 = 3.0;
pub const ROYAL_LADDER_SHOWN: f64 = 10.0;
pub const ROYAL_RC_KEEP: f64 = 20.0;
