//! The telegraphed blows' shapes and the tell law: src/ai/blowShapes.js and src/ai/tells.js.
//!
//! The client draws a foe's wind-up on the ground and predicts poise, stagger and the punish window with these.
//! CLIENT-DECIDES: the page-hosted foe rolls its guard, wind-up length and cooldown here (`roll`), see the report.

use crate::shared::jsmath;
use std::f64::consts::PI;

/// A blow shape's numbers (src/ai/blowShapes.js `BLOW`): metres, seconds and the multiplier on the foe's own blow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    pub windup: f64,
    pub len: f64,
    pub half_w: f64,
    pub r: f64,
    pub r_in: f64,
    pub r_out: f64,
    pub half_arc: f64,
    pub ahead: f64,
    pub mult: f64,
    pub cross: f64,
    pub from: f64,
    pub to: f64,
    pub range: f64,
    pub arc: f64,
    pub speed: f64,
}

const Z: Shape = Shape {
    windup: 0.0,
    len: 0.0,
    half_w: 0.0,
    r: 0.0,
    r_in: 0.0,
    r_out: 0.0,
    half_arc: 0.0,
    ahead: 0.0,
    mult: 0.0,
    cross: 0.0,
    from: 0.0,
    to: 0.0,
    range: 0.0,
    arc: 0.0,
    speed: 0.0,
};

/// Every shape's name, in `BLOW`'s order.
pub const SHAPES: [&str; 8] = ["lunge", "sweep", "slam", "ring", "charge", "leap", "aimed", "pyre"];

/// `BLOW[kind]`, or `None` for a name that is no shape.
pub fn blow(kind: &str) -> Option<Shape> {
    Some(match kind {
        "lunge" => Shape { windup: 0.7, len: 4.5, half_w: 0.6, mult: 1.5, ..Z },
        "sweep" => Shape { windup: 0.8, r: 3.2, half_arc: (65.0 * PI) / 180.0, mult: 1.25, ..Z },
        "slam" => Shape { windup: 0.9, r: 2.0, ahead: 1.0, mult: 1.75, ..Z },
        "ring" => Shape { windup: 1.0, r_in: 1.6, r_out: 4.0, mult: 1.5, ..Z },
        "charge" => Shape { windup: 0.9, len: 9.0, half_w: 0.8, mult: 1.5, cross: 0.45, from: 5.0, to: 12.0, ..Z },
        "leap" => Shape { windup: 1.0, r: 1.8, mult: 1.6, from: 3.0, range: 9.0, arc: 0.35, ..Z },
        "aimed" => Shape { windup: 0.6, half_w: 0.25, mult: 1.4, speed: 1.3, ..Z },
        "pyre" => Shape { windup: 1.2, r: 2.2, mult: 1.0, range: 12.0, ..Z },
        _ => return None,
    })
}

pub const TELL_NOW: f64 = 0.2;
pub const TELL_NEAR_M: f64 = 6.0;
pub const TELL_NEAR_FLOOR: f64 = 0.6;
pub const TELL_IRON_EXTRA: f64 = 0.2;
pub const TELL_FEINT_FADE: f64 = 0.15;

const BEAST: &[&str] = &["lunge"];
const BRUTE: &[&str] = &["slam", "sweep"];
const BLADE: &[&str] = &["sweep", "lunge"];
/// MobileTypes.None.
const NONE: i64 = 65535;

/// `BLOW_FAMILY`'s rows and the class rule: the family's own shapes and its name.
fn family_shapes(mobile_type: i64) -> (&'static [&'static str], Option<&'static str>) {
    match mobile_type {
        4 | 5 | 6 | 9 | 14 | 20 | 34 | 40 => (BEAST, Some("beast")),
        16 | 24 | 27 | 31 | 36 | 37 | 22 | 41 => (BRUTE, Some("brute")),
        8 | 7 | 12 | 15 | 19 | 28 | 30 | 25 | 26 | 29 | 42 => (BLADE, Some("blade")),
        // JS `&` on an Int32: a class or the watch, never a caster (Mage 128, Sorcerer 131, Healer 132).
        t if (t as i32) & 128 != 0 && t != NONE => {
            if matches!(t, 128 | 131 | 132) {
                (&[], None)
            } else {
                (BLADE, Some("blade"))
            }
        }
        _ => (&[], None),
    }
}

/// `blowFamily(mobileType)`: 'beast', 'brute', 'blade' or `None`.
pub fn blow_family(mobile_type: i64) -> Option<&'static str> {
    family_shapes(mobile_type).1
}

/// A revenant's stand edge (`revenant.edge`); a field the JS reads as absent is `None`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edge {
    pub poise: Option<f64>,
    pub iron: Option<f64>,
    pub feint: Option<f64>,
    pub track: Option<f64>,
    pub wind: Option<(f64, f64)>,
}

/// A revenant's phase two (`revenant.p2`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhaseTwo {
    pub iron: Option<f64>,
    pub windup: Option<f64>,
    pub chain_max: Option<f64>,
    pub cooldown: Option<f64>,
}

/// `entity.revenant`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Revenant {
    pub rank: Option<f64>,
    pub edge: Edge,
    pub p2: PhaseTwo,
}

/// The parts of a foe entity the tell law reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TellFoe {
    /// `eliteFoe === true`.
    pub elite_foe: bool,
    /// `elite === true` (an Elite Dungeon's).
    pub elite: bool,
    /// `champion` when truthy; `"stalwart"` names the Stalwart one.
    pub champion: Option<String>,
    pub revenant: Option<Revenant>,
    pub max_health: f64,
    pub health_mult: f64,
}

/// `isElite(ent)`.
pub fn is_elite(ent: Option<&TellFoe>) -> bool {
    ent.is_some_and(|e| e.elite_foe || e.elite)
}

/// `wholeSet(ent)`: an elite, a champion or a revenant throws its family's whole set.
pub fn whole_set(ent: Option<&TellFoe>) -> bool {
    is_elite(ent) || ent.is_some_and(|e| e.champion.is_some() || e.revenant.is_some())
}

/// `extraShapesOf(mobileType)`.
pub fn extra_shapes_of(mobile_type: i64) -> Vec<&'static str> {
    let mut out = Vec::new();
    if matches!(mobile_type, 16 | 36 | 37 | 31) {
        out.push("ring");
    }
    if matches!(mobile_type, 4 | 5 | 14 | 8 | 24) {
        out.push("charge");
    }
    if matches!(mobile_type, 6 | 9 | 5 | 28) {
        out.push("leap");
    }
    out
}

/// `blowShapesOf(mobileType, entity)`.
pub fn blow_shapes_of(mobile_type: i64, ent: Option<&TellFoe>) -> Vec<&'static str> {
    let base = family_shapes(mobile_type).0;
    let mut out: Vec<&'static str> = base.to_vec();
    if base.is_empty() || !whole_set(ent) {
        return out;
    }
    for k in extra_shapes_of(mobile_type) {
        if blow(k).is_some() && !base.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// A blow on the ground: its shape, origin (only x and z are read) and facing yaw (`atan2(dx, dz)`); `ahead` is the
/// leap's, the aimed shot's and the pyre's distance to its point.
#[derive(Clone, Debug, PartialEq)]
pub struct GroundBlow {
    pub kind: String,
    pub origin: [f64; 3],
    pub yaw: f64,
    pub ahead: Option<f64>,
}

/// `inBlow(b, px, pz)`: is the point inside the blow's shape at its landing?
pub fn in_blow(b: &GroundBlow, px: f64, pz: f64) -> bool {
    let fx = jsmath::sin(b.yaw);
    let fz = jsmath::cos(b.yaw);
    let rx = px - b.origin[0];
    let rz = pz - b.origin[2];
    let along = rx * fx + rz * fz;
    let across = -rx * fz + rz * fx;
    let ahead = b.ahead.unwrap_or(0.0);
    let Some(p) = blow(&b.kind) else { return false };
    match b.kind.as_str() {
        "lunge" | "charge" => along >= -0.3 && along <= p.len && across.abs() <= p.half_w,
        "sweep" => {
            let d = jsmath::hypot2(rx, rz);
            if d > p.r {
                return false;
            }
            if d < 0.5 {
                return true;
            }
            crate::shared::acos(jsmath::max(-1.0, jsmath::min(1.0, along / d))) <= p.half_arc
        }
        "slam" => jsmath::hypot2(along - p.ahead, across) <= p.r,
        "ring" => {
            let d = jsmath::hypot2(rx, rz);
            d >= p.r_in && d <= p.r_out
        }
        "leap" | "pyre" => jsmath::hypot2(along - ahead, across) <= p.r,
        "aimed" => along >= -0.3 && along <= ahead && across.abs() <= p.half_w,
        _ => false,
    }
}

// ---- src/ai/tells.js -------------------------------------------------------------------------------------------------

pub const WEIGHT_MEDIUM: f64 = 200.0;
pub const WEIGHT_HEAVY: f64 = 700.0;
pub const WEIGHT_MASSIVE: f64 = 1500.0;
pub const POISE_FLOOR_MASSIVE: f64 = 60.0;
pub const POISE_ELITE: f64 = 1.5;
pub const POISE_ELITE_DUNGEON: f64 = 1.25;
pub const POISE_CHAMPION: f64 = 1.25;
pub const POISE_STALWART: f64 = 1.5;
pub const POISE_REVENANT_RANK: f64 = 0.1;
pub const K_BLUNT: f64 = 1.5;
pub const K_AXE: f64 = 1.25;
pub const K_LONG_BLADE: f64 = 1.0;
pub const K_SHORT_BLADE: f64 = 0.7;
pub const K_HANDS: f64 = 0.6;
pub const K_CLAWS: f64 = 1.0;
pub const K_TWO_HANDED: f64 = 1.15;
pub const K_ARROW: f64 = 0.5;
pub const K_SPELL: f64 = 0.75;
pub const K_PEER: f64 = 1.0;
pub const POISE_BACK: f64 = 1.5;
pub const BACK_DEG: f64 = 110.0;
pub const POISE_WEAK: f64 = 2.0;
pub const STAGGER_KNOCK: f64 = 1.5;
pub const STAGGER_TAKEN: f64 = 1.25;
pub const STAGGER_IMMUNE: f64 = 3.0;
pub const GLINT_PULSE: f64 = 0.9;
pub const GLINT_PULSE_S: f64 = 0.15;
pub const GLINT_STEADY: f64 = 0.2;
pub const GLINT_REDUCED: f64 = 0.45;
pub const RELEASE_LEAD: f64 = 0.25;
pub const IRON_SHAPES: [&str; 2] = ["slam", "ring"];
pub const IRON_ELITE: f64 = 1.0 / 3.0;
pub const PUNISH_IRON: f64 = 0.3;
pub const PUNISH_TAKEN: f64 = 1.3;
pub const TELL_LATE: f64 = 0.25;
pub const PERFECT_WINDOW: f64 = 1.5;
pub const WINDUP_VARY: (f64, f64) = (0.9, 1.25);
pub const WINDUP_ELITE: f64 = 0.9;
pub const WINDUP_RANK: f64 = 0.03;
pub const TELL_MIN_WINDUP: f64 = 0.55;
pub const TRACKERS: [&str; 2] = ["lunge", "charge"];
pub const TRACK_RATE: f64 = 120.0;
pub const TRACK_SHARE: f64 = 0.5;
pub const FEINT_CHANCE: f64 = 1.0 / 5.0;
pub const FEINT_AT: f64 = 0.55;
pub const FEINT_GAP: f64 = 3.0;
pub const CHAIN_CHANCE: f64 = 0.35;
pub const CHAIN_WINDUP: f64 = 0.5;
pub const CHAIN_FLOOR: f64 = 0.45;
pub const CHAIN_GAP: f64 = 0.15;
pub const COOLDOWN_ORDINARY: (f64, f64) = (8.0, 15.0);
pub const COOLDOWN_CHAMPION: (f64, f64) = (7.0, 13.0);
pub const COOLDOWN_ELITE: (f64, f64) = (6.0, 11.0);
pub const COOLDOWN_RANK: f64 = 0.08;
pub const AIMED_SHARE: f64 = 1.0 / 3.0;

/// `weightClass(weight)`: 'light', 'medium', 'heavy' or 'massive'.
pub fn weight_class(weight: f64) -> &'static str {
    let w = if weight.is_finite() { weight } else { 0.0 };
    if w >= WEIGHT_MASSIVE {
        "massive"
    } else if w >= WEIGHT_HEAVY {
        "heavy"
    } else if w >= WEIGHT_MEDIUM {
        "medium"
    } else {
        "light"
    }
}

fn poise_w(class: &str) -> f64 {
    match class {
        "massive" => 0.5,
        "heavy" => 0.4,
        "medium" => 0.3,
        _ => 0.2,
    }
}

/// `TELL.STAGGER_S[weightClass(weight)]`: `staggerSeconds`.
pub fn stagger_seconds(weight: f64) -> f64 {
    match weight_class(weight) {
        "massive" => 0.8,
        "heavy" => 1.0,
        "medium" => 1.2,
        _ => 1.4,
    }
}

/// JS truthiness of a number (`|| 1`, `> 0` reads differ: this is `||`).
fn or1(v: f64) -> f64 {
    if v == 0.0 || v.is_nan() {
        1.0
    } else {
        v
    }
}

/// `kindHealth(entity)`: the kind's own maximum health under every special multiplier.
pub fn kind_health(ent: Option<&TellFoe>) -> f64 {
    let (mh, hm) = ent.map_or((0.0, f64::NAN), |e| (e.max_health, e.health_mult));
    let m = if hm.is_finite() && hm > 0.0 { hm } else { 1.0 };
    jsmath::max(1.0, or1(mh) / m)
}

/// `revenant.rank | 0`.
fn rank_i32(ent: &TellFoe) -> f64 {
    ent.revenant.as_ref().and_then(|r| r.rank).map_or(0.0, |r| crate::shared::to_i32(r) as f64)
}

/// `poiseSpecial(entity)`.
pub fn poise_special(ent: Option<&TellFoe>) -> f64 {
    let Some(e) = ent else { return 1.0 };
    let mut s = 1.0;
    if e.elite_foe {
        s *= POISE_ELITE;
    } else if e.elite {
        s *= POISE_ELITE_DUNGEON;
    }
    if let Some(c) = &e.champion {
        s *= if c == "stalwart" { POISE_STALWART } else { POISE_CHAMPION };
    }
    let rank = rank_i32(e);
    if rank > 0.0 {
        s *= 1.0 + POISE_REVENANT_RANK * rank;
    }
    if let Some(edge) = e.revenant.as_ref().and_then(|r| r.edge.poise) {
        if edge > 0.0 {
            s *= edge;
        }
    }
    s
}

/// `poiseOf(entity, weight)`.
pub fn poise_of(ent: Option<&TellFoe>, weight: f64) -> f64 {
    let c = weight_class(weight);
    let base = kind_health(ent) * poise_w(c);
    (if c == "massive" { jsmath::max(base, POISE_FLOOR_MASSIVE) } else { base }) * poise_special(ent)
}

/// A blow's door for `blowK`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlowKind {
    Melee,
    Arrow,
    Spell,
    /// Anything else (a fall, a poison's tick): weighs nothing.
    Other,
}

/// The striking weapon as `blowK` reads it: its skill (`weaponSkillUsed`, dfo-items) and whether it is held in both
/// hands (`getItemHands(weapon) === Both`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlowWeapon {
    pub skill: Option<i64>,
    pub both: bool,
}

/// `blowK(...)`: a blow's weight by its kind and weapon.
pub fn blow_k(kind: BlowKind, weapon: Option<BlowWeapon>, claws: bool, round: bool, peer: bool) -> f64 {
    match kind {
        BlowKind::Spell => return if round { 0.0 } else { K_SPELL },
        _ if peer => return K_PEER,
        BlowKind::Arrow => return K_ARROW,
        BlowKind::Other => return 0.0,
        BlowKind::Melee => {}
    }
    let Some(w) = weapon else { return if claws { K_CLAWS } else { K_HANDS } };
    let k = match w.skill {
        Some(32) => K_BLUNT,
        Some(31) => K_AXE,
        Some(29) => K_LONG_BLADE,
        Some(28) => K_SHORT_BLADE,
        Some(30) => return K_HANDS,
        Some(33) => return K_ARROW,
        _ => K_LONG_BLADE,
    };
    if w.both {
        k * K_TWO_HANDED
    } else {
        k
    }
}

/// `behind(origin, yaw, from)`: is `from` more than BACK_DEG off the facing at `origin`?
pub fn behind(origin: Option<[f64; 3]>, yaw: f64, from: Option<[f64; 3]>) -> bool {
    let (Some(o), Some(f)) = (origin, from) else { return false };
    if !yaw.is_finite() {
        return false;
    }
    let vx = f[0] - o[0];
    let vz = f[2] - o[2];
    let l = jsmath::hypot2(vx, vz);
    if l < 1e-6 {
        return false;
    }
    let dot = (vx / l) * jsmath::sin(yaw) + (vz / l) * jsmath::cos(yaw);
    dot < jsmath::cos((BACK_DEG * PI) / 180.0)
}

/// `blowWeight(damage, k, { back, weak })`.
pub fn blow_weight(damage: f64, k: f64, back: bool, weak: bool) -> f64 {
    if !(damage > 0.0) || !(k > 0.0) {
        return 0.0;
    }
    damage * k * (if back { POISE_BACK } else { 1.0 }) * (if weak { POISE_WEAK } else { 1.0 })
}

/// `glintStrength(sinceStart, toLand, reduced)`.
pub fn glint_strength(since_start: f64, to_land: f64, reduced: bool) -> f64 {
    if !(since_start >= 0.0) || !(to_land >= 0.0) {
        return 0.0;
    }
    if reduced {
        return GLINT_REDUCED;
    }
    let mut k = GLINT_STEADY;
    if since_start < GLINT_PULSE_S {
        k = jsmath::max(k, GLINT_PULSE - (GLINT_PULSE - GLINT_STEADY) * (since_start / GLINT_PULSE_S));
    }
    if to_land < TELL_NOW {
        k = jsmath::max(k, GLINT_STEADY + (1.0 - GLINT_STEADY) * (1.0 - to_land / TELL_NOW));
    }
    k
}

/// `x > 0 ? x : 0` for an optional number.
fn pos(v: Option<f64>) -> f64 {
    v.filter(|x| *x > 0.0).unwrap_or(0.0)
}

/// `blowGuard(kind, weight, ent, roll)`: 'iron' or 'poise'. `roll` in [0, 1); the JS draws `Math.random()` when it
/// is null, so a caller with no roll passes its own draw.
pub fn blow_guard(kind: &str, weight: f64, ent: Option<&TellFoe>, roll: f64) -> &'static str {
    let cls = weight_class(weight);
    if IRON_SHAPES.contains(&kind) && (cls == "heavy" || cls == "massive") {
        return "iron";
    }
    let rev = ent.and_then(|e| e.revenant.as_ref());
    let share = jsmath::max(
        jsmath::max(if is_elite(ent) { IRON_ELITE } else { 0.0 }, pos(rev.and_then(|r| r.edge.iron))),
        pos(rev.and_then(|r| r.p2.iron)),
    );
    if share > 0.0 && roll < share {
        "iron"
    } else {
        "poise"
    }
}

/// `punishSeconds(kind, guard, perfect)`.
pub fn punish_seconds(kind: &str, guard: &str, perfect: bool) -> f64 {
    let base = match kind {
        "sweep" => 0.8,
        "slam" | "leap" => 1.2,
        "charge" => 1.4,
        _ => 1.0, // lunge, ring and a shape with no row
    };
    (base + if guard == "iron" { PUNISH_IRON } else { 0.0 }) * (if perfect { PERFECT_WINDOW } else { 1.0 })
}

/// `revenantRank(ent)`.
pub fn revenant_rank(ent: Option<&TellFoe>) -> f64 {
    ent.and_then(|e| e.revenant.as_ref()).and_then(|r| r.rank).filter(|r| r.is_finite()).unwrap_or(0.0)
}

/// `higherTier(ent)`.
pub fn higher_tier(ent: Option<&TellFoe>) -> bool {
    is_elite(ent) || ent.is_some_and(|e| e.champion.is_some()) || revenant_rank(ent) >= 2.0
}

/// `windupSeconds(base, ent, { guard, roll, floor })`; `roll` `None` is a chain's (no draw).
pub fn windup_seconds(base: f64, ent: Option<&TellFoe>, guard: &str, roll: Option<f64>, floor: f64) -> f64 {
    let rev = ent.and_then(|e| e.revenant.as_ref());
    let (lo, hi) = rev.and_then(|r| r.edge.wind).unwrap_or(WINDUP_VARY);
    let mut w = base * roll.map_or(1.0, |r| lo + (hi - lo) * r);
    if is_elite(ent) {
        w *= WINDUP_ELITE;
    }
    let rank = revenant_rank(ent);
    if rank > 0.0 {
        w *= 1.0 - WINDUP_RANK * rank;
    }
    if let Some(p) = rev.and_then(|r| r.p2.windup).filter(|p| *p > 0.0) {
        w *= p;
    }
    if guard == "iron" {
        w += TELL_IRON_EXTRA;
    }
    jsmath::max(floor, w)
}

/// `feints(family, ent, sinceFeint)`.
pub fn feints(family: Option<&str>, ent: Option<&TellFoe>, since_feint: f64) -> bool {
    family == Some("blade") && higher_tier(ent) && since_feint >= FEINT_GAP
}

/// `feintChance(ent)`.
pub fn feint_chance(ent: Option<&TellFoe>) -> f64 {
    ent.and_then(|e| e.revenant.as_ref()).and_then(|r| r.edge.feint).unwrap_or(FEINT_CHANCE)
}

/// `trackShare(ent)`.
pub fn track_share(ent: Option<&TellFoe>) -> f64 {
    ent.and_then(|e| e.revenant.as_ref()).and_then(|r| r.edge.track).unwrap_or(TRACK_SHARE)
}

/// `chainMax(ent)`.
pub fn chain_max(ent: Option<&TellFoe>) -> f64 {
    ent.and_then(|e| e.revenant.as_ref()).and_then(|r| r.p2.chain_max).filter(|c| *c > 0.0).unwrap_or(1.0)
}

/// `chains(family, ent, shapes)`.
pub fn chains(family: Option<&str>, ent: Option<&TellFoe>, shapes: &[&str]) -> bool {
    if shapes.len() < 2 {
        return false;
    }
    (family == Some("brute") && higher_tier(ent)) || is_elite(ent) || revenant_rank(ent) >= 3.0
}

/// `chainShape(prev, shapes)`.
pub fn chain_shape<'a>(prev: &str, shapes: &[&'a str]) -> Option<&'a str> {
    let want = match prev {
        "sweep" => Some("lunge"),
        "lunge" | "slam" => Some("sweep"),
        "ring" => Some("slam"),
        _ => None,
    };
    if let Some(w) = want {
        if let Some(s) = shapes.iter().find(|s| **s == w) {
            return Some(s);
        }
    }
    shapes.iter().find(|k| **k != prev).copied()
}

/// `trackYaw(yaw, want, dt)`.
pub fn track_yaw(yaw: f64, want: f64, dt: f64) -> f64 {
    let mut d = want - yaw;
    d = jsmath::atan2(jsmath::sin(d), jsmath::cos(d));
    let max = ((TRACK_RATE * PI) / 180.0) * jsmath::max(0.0, dt);
    yaw + jsmath::max(-max, jsmath::min(max, d))
}

/// `blowCooldown(ent, roll)`.
pub fn blow_cooldown(ent: Option<&TellFoe>, roll: f64) -> f64 {
    let (lo, hi) = if is_elite(ent) {
        COOLDOWN_ELITE
    } else if ent.is_some_and(|e| e.champion.is_some()) {
        COOLDOWN_CHAMPION
    } else {
        COOLDOWN_ORDINARY
    };
    let rank = revenant_rank(ent);
    let p2 = ent.and_then(|e| e.revenant.as_ref()).and_then(|r| r.p2.cooldown).filter(|c| *c > 0.0);
    (lo + (hi - lo) * roll) * (if rank > 0.0 { 1.0 - COOLDOWN_RANK * rank } else { 1.0 }) * p2.unwrap_or(1.0)
}
