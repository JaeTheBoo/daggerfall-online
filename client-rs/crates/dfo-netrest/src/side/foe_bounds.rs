//! `src/net/foeBounds.js`: the most health a foe record can legally stand with - its builders' chain at the worst
//! every multiplier allows - and whether a record is provably impossible. The relay and the page read it alike.

use serde_json::{json, Value};

use crate::js::{is_integer, jsmath::max, round};
use crate::peer::util::get;

/// src/net/foeBounds.js `FOE_BOUND`'s multipliers, each from its home.
pub mod bound {
    /// A class foe's base health.
    pub const CLASS_BASE: f64 = 10.0;
    /// A class foe's health a level.
    pub const CLASS_HP_PER_LEVEL: f64 = 30.0;
    /// An elite's.
    pub const ELITE: f64 = 5.0;
    /// A Super Dungeon foe's.
    pub const SUPER_FOE: f64 = 4.0;
    /// A champion's.
    pub const CHAMPION: f64 = 2.0;
    /// A champion trait's health, by the wire's index.
    pub const CHAMPION_TRAITS: [f64; 5] = [1.0, 1.5, 1.0, 1.0, 1.0];
    /// The least level a champion stands at.
    pub const CHAMPION_MIN_LEVEL: f64 = 3.0;
    /// A revenant's health a rank.
    pub const REVENANT_PER_RANK: f64 = 0.4;
    /// A revenant's top rank.
    pub const REVENANT_RANK_MAX: f64 = 5.0;
    /// A festering revenant's health.
    pub const FESTER_HEALTH: f64 = 0.1;
    /// The most wrath.
    pub const WRATH_MAX: f64 = 3.0;
    /// The dread's health.
    pub const DREAD: f64 = 1.5;
    /// The open zone's.
    pub const WILD: f64 = 4.0;
    /// The open zone's heart ring.
    pub const WILD_RING_TOP: f64 = 2.0;
    /// A wild giant's.
    pub const GIANT: f64 = 10.0;
    /// The giant's type.
    pub const GIANT_TYPE: f64 = 16.0;
    /// The zone watch's scale.
    pub const ZONE_WATCH: f64 = 10.0;
    /// A Rite's summoner.
    pub const RITE: f64 = 3.0;
    /// A fallen star's coven.
    pub const STAR: f64 = 2.0;
    /// The City Watch's type.
    pub const WATCH: f64 = 146.0;
}

/// src/net/foeBounds.js `FOE_HERO_HEALTH_MAX`: 1.04^20 x 1.005^35, the hero's worst health factor (pinned: `**` is V8's pow).
pub const FOE_HERO_HEALTH_MAX: f64 = 2.609_029_246_525_337_5;

/// src/net/foeBounds.js `FOE_BOUND_ROWS`: each monster's `[max health, level, share level]` at its most, by type.
pub const FOE_BOUND_ROWS: [(i32, [f64; 3]); 42] = [
    (0, [35.0, 1.0, 1.0]),
    (1, [20.0, 2.0, 2.0]),
    (2, [40.0, 3.0, 3.0]),
    (3, [26.0, 3.0, 3.0]),
    (4, [110.0, 4.0, 4.0]),
    (5, [80.0, 4.0, 4.0]),
    (6, [50.0, 4.0, 4.0]),
    (7, [70.0, 6.0, 6.0]),
    (8, [65.0, 5.0, 5.0]),
    (9, [66.0, 9.0, 9.0]),
    (10, [50.0, 6.0, 6.0]),
    (11, [50.0, 7.0, 7.0]),
    (12, [100.0, 9.0, 9.0]),
    (13, [85.0, 8.0, 8.0]),
    (14, [120.0, 11.0, 11.0]),
    (15, [66.0, 9.0, 9.0]),
    (16, [200.0, 10.0, 10.0]),
    (17, [125.0, 10.0, 10.0]),
    (18, [66.0, 11.0, 11.0]),
    (19, [190.0, 15.0, 15.0]),
    (20, [74.0, 12.0, 12.0]),
    (21, [110.0, 15.0, 15.0]),
    (22, [100.0, 14.0, 14.0]),
    (23, [90.0, 15.0, 15.0]),
    (24, [150.0, 19.0, 19.0]),
    (25, [160.0, 17.0, 17.0]),
    (26, [138.0, 17.0, 17.0]),
    (27, [146.0, 18.0, 18.0]),
    (28, [154.0, 19.0, 19.0]),
    (29, [146.0, 19.0, 19.0]),
    (30, [200.0, 20.0, 20.0]),
    (31, [285.0, 21.0, 21.0]),
    (32, [200.0, 20.0, 20.0]),
    (33, [210.0, 21.0, 21.0]),
    (34, [146.0, 18.0, 18.0]),
    (35, [130.0, 21.0, 16.0]),
    (36, [155.0, 21.0, 16.0]),
    (37, [300.0, 16.0, 16.0]),
    (38, [130.0, 21.0, 21.0]),
    (40, [250.0, 21.0, 16.0]),
    (41, [90.0, 16.0, 16.0]),
    (42, [74.0, 16.0, 16.0]),
];

/// src/systems/skillSoftcap.js `DUNGEON_SHARE`'s largest (a Desecrated Temple's, a Coven's ...).
const DUNGEON_SHARE_MAX: f64 = 1.0;
/// src/systems/skillSoftcap.js `wildernessShare(true)` and `placeVeteran(wildernessThreat(true))`: the night's.
const WILD_NIGHT_SHARE: f64 = 0.44;
const WILD_NIGHT_PLACE: f64 = (7.0 - 4.0) / (18.0 - 4.0);
/// src/systems/skillSoftcap.js `FOE_SHARE_FLOOR`, `FOE_SHARE_SPAN`.
const FOE_SHARE_FLOOR: f64 = 4.0;
const FOE_SHARE_SPAN: f64 = 8.0;

fn row(t: f64) -> Option<[f64; 3]> {
    FOE_BOUND_ROWS.iter().find(|(k, _)| f64::from(*k) == t).map(|(_, r)| *r)
}
fn is_class(t: f64) -> bool {
    (128.0..=146.0).contains(&t)
}
fn clamp01(x: f64) -> f64 {
    max(0.0, crate::js::jsmath::min(1.0, x))
}
/// One builder's stage: its multiplier, rounded once, never under 1.
fn stage(v: f64, m: f64) -> f64 {
    max(1.0, round(v * m))
}

/// src/systems/skillSoftcap.js `progressionScaling`'s `healthMult` at its worst for this foe (a veteran with every climb, the
/// hero at its top), the place's worst handed in; 1 where it scales nothing.
fn worst_progression(t: f64, d_share: f64, place: f64) -> f64 {
    let f_share =
        if is_class(t) { 1.0 } else { clamp01((row(t).map_or(0.0, |r| r[2]) - FOE_SHARE_FLOOR) / FOE_SHARE_SPAN) };
    let share = clamp01(d_share) * clamp01(f_share);
    let vet = max(clamp01(f_share) * clamp01(place), share);
    let over = share;
    // ENEMY_SCALING: veteran health 1.0, overcap health 1.4; the edge at MAX_SAFE_INTEGER reads a whole overcap
    (1.0 + vet + 1.4 * over) * FOE_HERO_HEALTH_MAX
}

fn revenant_stages(v: f64) -> f64 {
    use bound::*;
    stage(stage(stage(v, 1.0 + REVENANT_PER_RANK * REVENANT_RANK_MAX), 1.0 + FESTER_HEALTH * WRATH_MAX), DREAD)
}

fn int_field(r: &Value, k: &str) -> Option<f64> {
    get(Some(r), k).and_then(Value::as_f64).filter(|x| is_integer(*x))
}

fn base_of(r: &Value, t: f64) -> Option<f64> {
    if is_class(t) {
        return int_field(r, "l").filter(|l| *l >= 0.0).map(|l| bound::CLASS_BASE + l * bound::CLASS_HP_PER_LEVEL);
    }
    row(t).map(|r| r[0])
}

fn street_bound(r: &Value, t: f64, base: f64, wild: bool, camp: bool) -> f64 {
    use bound::*;
    let elite = get(Some(r), "z").and_then(Value::as_f64) == Some(1.0);
    let mut v = base;
    if elite {
        v = stage(v, ELITE);
    }
    v = stage(v, worst_progression(t, WILD_NIGHT_SHARE, WILD_NIGHT_PLACE));
    if let Some(cp) = int_field(r, "cp").filter(|_| !elite) {
        let trait_h = if cp >= 0.0 { CHAMPION_TRAITS.get(cp as usize).copied().unwrap_or(1.0) } else { 1.0 };
        v = stage(v, CHAMPION * trait_h);
    }
    if get(Some(r), "nm").and_then(Value::as_str).is_some_and(|n| !n.is_empty()) {
        v = revenant_stages(v);
    }
    if wild {
        v = stage(v, WILD * WILD_RING_TOP);
    }
    if int_field(r, "gg").is_some() && t == GIANT_TYPE {
        v = stage(v, GIANT);
    }
    if camp {
        v = stage(v, if is_class(t) { RITE.max(STAR) } else { STAR });
    }
    if t == WATCH {
        max(v, if wild { stage(base, ZONE_WATCH) } else { base })
    } else {
        v
    }
}

fn dungeon_bound(t: f64, base: f64, wild: bool) -> f64 {
    use bound::*;
    let v = stage(stage(stage(base, SUPER_FOE), CHAMPION * 1.5), worst_progression(t, DUNGEON_SHARE_MAX, 1.0));
    if wild {
        stage(v, WILD * WILD_RING_TOP)
    } else {
        v
    }
}

/// A foe's lane (src/net/foeBounds.js's `lane`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    /// A cell's or a building's pool.
    Street,
    /// A dungeon's host or own lane.
    Dungeon,
    /// The larger of the two (a world room's own lane).
    Any,
}

/// src/net/foeBounds.js `foeHealthBound`: the most health record `r` can legally stand with in `lane` (`wild`: the open zone
/// may be about it; `camp`: it stands in a camp), or None where it is unverified.
pub fn foe_health_bound(r: &Value, lane: Lane, wild: bool, camp: bool) -> Option<f64> {
    let t = int_field(r, "t")?;
    let base = base_of(r, t)?;
    Some(match lane {
        Lane::Dungeon => dungeon_bound(t, base, wild),
        Lane::Any => max(street_bound(r, t, base, wild, camp), dungeon_bound(t, base, wild)),
        Lane::Street => street_bound(r, t, base, wild, camp),
    })
}

/// src/net/foeBounds.js `foeStatsRefusal`: None when record `r` stands; else `{ t, k, mx }` - what it claimed against what
/// it may (a mark no builder gives its kind answers mx 0).
pub fn foe_stats_refusal(r: &Value, lane: Lane, wild: bool, camp: bool) -> Option<Value> {
    let t = int_field(r, "t")?;
    let level = if is_class(t) { get(Some(r), "l").and_then(Value::as_f64) } else { row(t).map(|x| x[1]) };
    let claimed = || {
        // `r.k ?? r.h ?? 0`, as the record holds it
        let k = get(Some(r), "k").filter(|v| !v.is_null()).or_else(|| get(Some(r), "h").filter(|v| !v.is_null()));
        k.cloned().unwrap_or(json!(0))
    };
    let elite = get(Some(r), "z").and_then(Value::as_f64) == Some(1.0);
    let cp = int_field(r, "cp").is_some();
    if t == bound::WATCH && (elite || cp) {
        return Some(json!({ "t": t, "k": claimed(), "mx": 0 }));
    }
    if cp && level.is_some_and(|l| is_integer(l) && l < bound::CHAMPION_MIN_LEVEL) {
        return Some(json!({ "t": t, "k": claimed(), "mx": 0 }));
    }
    let mx = foe_health_bound(r, lane, wild, camp)?;
    let fin = |k: &str| get(Some(r), k).and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(0.0);
    let k = max(fin("k"), fin("h"));
    (k > mx).then(|| json!({ "t": t, "k": k, "mx": mx }))
}
