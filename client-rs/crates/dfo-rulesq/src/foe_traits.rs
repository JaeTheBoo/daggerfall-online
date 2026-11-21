//! The foe pools' boss traits at the striker's door and on the room's frame: src/scenes/foeTraitsHost.js
//! `strikeTraits` (my blow resisted, its thorns at me, each trait's rule told once at my first blow on one) and
//! `traitsFrame` (the traits' clock, and - on the client that steps the room's foes - a wrath come due).
//!
//! The traits' own rules are dfo-rulesf's (`systems::boss_traits`: bossStrikeAt, the clock, bossTraitsTick, the taught
//! lines). The retold number (src/ui/hitNumbers.js retellHit) is the host's drawing: `Strike::retell`. The rest of the
//! file (traitWire, readTraitWire, traitsAuthority, hostLordTraits) is the room record's wiring over the same rules.

use dfo_items::rri::Rri;
use dfo_rulesf::systems::boss_traits::{
    boss_strike_at, boss_traits_tick, boss_wrath_line, BlowKind, BossClock, BossFoe, Taught,
};
use serde_json::Value;

/// The tag a resisted blow's number is retold with (`bossTraits.tag.resisted`).
pub const RESISTED_TAG: &str = "Resisted";

/// My blow at the striker's door.
#[derive(Clone, Debug, PartialEq)]
pub struct Strike {
    /// What goes on to the foe.
    pub damage: f64,
    /// The number to retell on the foe (its tag RESISTED_TAG), where a trait changed it.
    pub retell: Option<f64>,
    /// Each trait's rule, told at my first blow on one.
    pub lines: Vec<String>,
}

/// `strikeTraits(entity, damage, kind, weapon, element, whole, thorns, say)`: `kind` carries the spell's element.
#[allow(clippy::too_many_arguments)]
pub fn strike_traits(
    e: &BossFoe,
    damage: f64,
    kind: BlowKind,
    weapon: Option<&Value>,
    whole: bool,
    rri: &Rri,
    taught: &mut Taught,
    thorns: &mut dyn FnMut(f64),
) -> Strike {
    let d = boss_strike_at(&e.boss_traits, damage, kind, weapon, whole, rri, thorns);
    // `d !== damage`: a NaN answer is always retold
    let retell = (d != damage || d.is_nan()).then_some(d);
    Strike { damage: d, retell, lines: taught.teach(&e.boss_traits) }
}

/// One foe of the room as the frame reads it.
pub struct FrameFoe<'a> {
    pub dead: bool,
    pub entity: &'a mut BossFoe,
    pub name: &'a str,
}

/// `traitsFrame(foes, authority, dt, say, nameOf)`: the clock ticked (`dt` 0 holds it), and where this client steps
/// the room, each living foe's wrath come due turned. Answers the lines said.
pub fn traits_frame(
    clock: &mut BossClock,
    now_ms: f64,
    foes: &mut [FrameFoe],
    authority: bool,
    dt: f64,
) -> Vec<String> {
    let s = clock.tick(now_ms, dt.is_nan() || dt <= 0.0);
    let mut said = Vec::new();
    if !authority {
        return said;
    }
    for f in foes.iter_mut() {
        if !f.dead && f.entity.boss_wrath_from.is_some() && boss_traits_tick(f.entity, s) {
            said.push(boss_wrath_line(f.name));
        }
    }
    said
}
