//! The arrow's pure rules (`src/combat/arrowFlight.js`): which shafts stick, where a shaft entered the ground, how far a
//! stuck shaft is set back, a piercing technique shaft's bodies and blow sequence, and whether a shaft lodges in the foe
//! it struck. The flight itself (ArrowFlight.update) steps on the spell missile's law (`src/systems/spellcast.js`
//! missileReach, missileHitsCapsule, sweepFrom) and the cover law, which are not ported here.

/// `ARROW_MODEL_ID`: the shaft's mesh.
pub const ARROW_MODEL_ID: u32 = 99800;
/// `ARROW_LODGE_CHANCE`: the share of the player's real shafts that lodge in the foe they strike.
pub const ARROW_LODGE_CHANCE: f64 = 0.5;
/// `STUCK_ARROW_OWNER`: the loot pool's mark on a stuck shaft's pile.
pub const STUCK_ARROW_OWNER: &str = "stuckArrow";
/// `STUCK_ARROWS_MAX`: the most stuck shafts a pool holds.
pub const STUCK_ARROWS_MAX: usize = 40;
/// `STUCK_ARROW_LIFT`: the shaft stands this far above its pile's base.
pub const STUCK_ARROW_LIFT: f64 = 0.3;
/// `STUCK_ARROW_EMBED`: the share of the shaft's length inside what it struck.
pub const STUCK_ARROW_EMBED: f64 = 0.25;
/// `STUCK_ARROW_LABEL`: the plaque word.
pub const STUCK_ARROW_LABEL: &str = "Arrow";

/// What `stickable` reads of a shaft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ShaftKind {
    /// The player's own shaft.
    pub from_player: bool,
    /// A peer's drawn echo.
    pub visual: bool,
    /// A conjured arrow.
    pub summoned: bool,
    /// A gun's round (orbArchiveFor answers an archive).
    pub gun_round: bool,
}

/// `stickable`: the shaft stays where it struck - the player's real arrow, never on a bout's sand (`tally_open`).
pub fn stickable(m: ShaftKind, tally_open: bool) -> bool {
    m.from_player && !m.visual && !m.summoned && !m.gun_round && !tally_open
}

/// `groundEntry`: where a step from `a` to `b` crossed the ground `height_at(x, z)`.
pub fn ground_entry(a: [f64; 3], b: [f64; 3], height_at: &dyn Fn(f64, f64) -> f64) -> [f64; 3] {
    let da = a[1] - height_at(a[0], a[2]);
    let db = b[1] - height_at(b[0], b[2]);
    let t = if da > 0.0 && da - db > 0.0 { dfo_motor::jsmath::min(1.0, da / (da - db)) } else { 0.0 };
    let x = a[0] + (b[0] - a[0]) * t;
    let z = a[2] + (b[2] - a[2]) * t;
    [x, height_at(x, z), z]
}

/// `stuckArrowSetBack`: how far back from the struck point the shaft's origin is drawn, from its mesh's sphere
/// `[cx, cy, cz, r]` (None or r not over 0: 0).
pub fn stuck_arrow_set_back(bounds: Option<[f64; 4]>) -> f64 {
    match bounds {
        Some(b) if b[3] > 0.0 => b[2] + b[3] - STUCK_ARROW_EMBED * 2.0 * b[3],
        _ => 0.0,
    }
}

/// A technique's shaft as the pierce and sequence laws read it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TechniqueShaft {
    /// How many bodies it may strike (`pierce`); 0 for none.
    pub pierce: f64,
    /// The bodies it struck, by the caller's ids.
    pub struck: Vec<u64>,
    /// The blow sequence its first body took.
    pub seq: Option<f64>,
}

/// `techniquePierces`: a piercing technique shaft notes `body` and flies on while it has bodies left; answers whether
/// it flies on. None (no technique) never does.
pub fn technique_pierces(t: Option<&mut TechniqueShaft>, body: u64) -> bool {
    let Some(t) = t else { return false };
    if t.pierce.is_nan() || t.pierce <= 1.0 {
        return false;
    }
    t.struck.push(body);
    (t.struck.len() as f64) < t.pierce
}

/// ECMAScript ToInt32.
fn to_int32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    let m = x.trunc() % 4294967296.0;
    let m = if m < 0.0 { m + 4294967296.0 } else { m };
    (m as u64 as u32) as i32
}

/// `shaftSequence`: the sequence a piercing shaft is struck under for this body, `q` the one the lane just took.
pub fn shaft_sequence(t: Option<&mut TechniqueShaft>, q: f64) -> f64 {
    let Some(t) = t else { return q };
    let back = f64::from(to_int32(q - 1.0) & 0x7fffffff);
    let seq = if !t.struck.is_empty() && t.seq == Some(back) { back } else { q };
    t.seq = Some(seq);
    seq
}

/// `lodgeShaft`'s decision: a shaft that struck a foe with a pack lodges there `ARROW_LODGE_CHANCE` of the time,
/// never a gun's round or a conjured one. The roll is drawn only when the rest allow it, as the JS draws it.
pub fn lodges(foe_has_items: bool, m: ShaftKind, rolls: &mut dyn FnMut() -> f64) -> bool {
    foe_has_items && !m.gun_round && !m.summoned && rolls() < ARROW_LODGE_CHANCE
}
