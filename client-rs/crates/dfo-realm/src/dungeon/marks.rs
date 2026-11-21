//! A foe's marks and levels (`src/systems/dungeon/foeMarks.js`): the levels a page's word may stand a foe or an ally at,
//! the ally's team, and the order the marks go on. The marks themselves (an elite's promotion, a champion's trait, the
//! wilds' scaling, a revenant's stamp) are other modules': they come in through [`FoeMarker`].
//!
//! CLIENT-DECIDES: on a page-hosted foe the elite's trait draw (`eliteTraits(entity, e.eliteSeed)`, src/systems/dungeon/foeMarks.js:27)
//! and the champion's trait are this machine's; the game server's foes arrive marked.

use crate::js::round;

/// `NAMED_FOE_LEVELS_BELOW`.
pub const NAMED_FOE_LEVELS_BELOW: f64 = 2.0;
// shortcut: private copy of src/world/spawnedDungeons.js:ELITE_HEALTH_SCALE and ELITE_DAMAGE_SCALE, dedupe at merge.
/// `ELITE_HEALTH_SCALE`.
pub const ELITE_HEALTH_SCALE: f64 = 2.0;
/// `ELITE_DAMAGE_SCALE`.
pub const ELITE_DAMAGE_SCALE: f64 = 2.0;

/// `namedFoeLevelOf(named, askers)`: the named level held between two under the asker's and the asker's own.
pub fn named_foe_level_of(named: f64, askers: f64) -> f64 {
    let t = named.trunc();
    let n = if t == 0.0 || t.is_nan() { askers } else { t };
    1f64.max(askers.min((askers - NAMED_FOE_LEVELS_BELOW).max(n)))
}

/// `allyLevelOf(named, askers)`: the maker's level where it is lower, never higher.
pub fn ally_level_of(named: Option<f64>, askers: f64) -> f64 {
    match named {
        Some(n) if crate::js::is_integer(n) && n >= 1.0 => n.min(askers),
        _ => askers,
    }
}

/// The parts of a foe the marks write.
#[derive(Clone, Debug, PartialEq)]
pub struct FoeStats {
    /// The JS record's `maxHealth`.
    pub max_health: f64,
    /// The JS record's `health`.
    pub health: f64,
    /// The JS record's `healthMult`.
    pub health_mult: Option<f64>,
    /// The JS record's `damageScale`.
    pub damage_scale: Option<f64>,
    /// The JS record's `elite`.
    pub elite: bool,
    /// The JS record's `team`.
    pub team: Option<String>,
    /// The JS record's `mobileTeam`.
    pub mobile_team: Option<String>,
}

/// `wearAllyTeam(entity)`: both of its own teams turn, never its kind's row.
pub fn wear_ally_team(entity: &mut FoeStats) {
    entity.team = Some("PlayerAlly".into());
    entity.mobile_team = Some("PlayerAlly".into());
}

/// The other modules' marks (src/systems/eliteFoes.js, src/systems/bossTraits.js, src/systems/champions.js, src/characters/enemy/enemyEntity.js, src/world/superDungeon/sdDungeon.js, src/systems/revenant/revenantSheet.js).
pub trait FoeMarker {
    fn entity(&mut self) -> &mut FoeStats;
    /// `promoteEliteFoe(entity, { eliteDungeon, superDungeon, checkLevel: false })`: whether it took.
    fn promote_elite_foe(&mut self, elite_dungeon: bool, super_dungeon: bool) -> bool;
    /// `eliteTraits(entity, seed)`.
    fn elite_traits(&mut self, seed: f64);
    /// `scaleSuperFoe(entity)`.
    fn scale_super_foe(&mut self);
    /// `applyChampion(entity, champion)`.
    fn apply_champion(&mut self, champion: Option<f64>);
}

/// A layout record's marks (`e`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DungeonMarks {
    /// The JS record's `eliteFoe`.
    pub elite_foe: bool,
    /// The JS record's `eliteSeed`.
    pub elite_seed: f64,
    /// The JS record's `champion`.
    pub champion: Option<f64>,
    /// The JS record's `elite`.
    pub elite: bool,
    /// The JS record's `superTier`.
    pub super_tier: bool,
}

/// `wearDungeonMarks(entity, e)`: an elite with its trait, a Super dungeon's scale, an Elite dungeon's doubling, then
/// the champion's trait.
pub fn wear_dungeon_marks(m: &mut dyn FoeMarker, e: &DungeonMarks) {
    if e.elite_foe && m.promote_elite_foe(e.elite, e.super_tier) {
        if e.elite {
            m.entity().elite = true;
        }
        m.elite_traits(e.elite_seed);
        return;
    }
    if e.super_tier {
        m.scale_super_foe();
        m.apply_champion(e.champion);
        return;
    }
    if !e.elite {
        m.apply_champion(e.champion);
        return;
    }
    let ent = m.entity();
    ent.max_health = 1f64.max(round(ent.max_health * ELITE_HEALTH_SCALE));
    ent.health = ent.max_health;
    ent.health_mult = Some(ent.health_mult.unwrap_or(1.0) * ELITE_HEALTH_SCALE);
    ent.damage_scale = Some(ELITE_DAMAGE_SCALE);
    ent.elite = true;
    m.apply_champion(e.champion);
}
