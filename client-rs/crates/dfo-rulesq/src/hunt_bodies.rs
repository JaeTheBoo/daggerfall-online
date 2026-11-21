//! Hunting's bodies where the player is: src/scenes/huntHost.js `createBodyStamps` (a foe the knife skins, stamped at
//! the player's own kill, its stamp gone with its UTC day), `bodiesOf` and `bodiesHere` (the one pool the mode stands -
//! the street's, a dungeon's or a building's), and `huntKind`'s rows (the knife and the search, the search opening the
//! body's loot by its key) and its `answered` (a Trophy Hunter's trophy, once a body).
//!
//! Ported elsewhere and used here: huntPlan, bodyId and BODY_STEEPEST_DEG (dfo-trades `hunt::skin`), hideOfFoe and
//! the hides (dfo-trades `professions::materials`), trophyLine (dfo-trades `hunt::trophies`), utcDayOfMs (dfo-rulesg
//! `node_law`). The trace's act, the knife's checks and the corpse's place are the host's.

use std::collections::{HashMap, HashSet};

use dfo_rulesg::node_law::utc_day_of_ms;
use dfo_trades::hunt::skin::{body_id, HuntPlan};
use dfo_trades::professions::materials::{hide_of_foe, rows};

/// `BODY_LIFT`: a body's node stands this far over its corpse's ground.
pub const BODY_LIFT: f64 = 0.2;
/// `BODY_REACH`: src/player/activate.js CORPSE_ACTIVATION_DISTANCE (150 units).
pub const BODY_REACH: f64 = 150.0 * 0.025;

/// A body's stamp: its key, the foe it was, its hide's tier and key.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyStamp {
    pub key: String,
    pub foe: f64,
    pub tier: f64,
    pub hide: String,
}

/// `createBodyStamps({ nowMs, rand })`: the stamps by entity (the host's own id for a foe's entity).
#[derive(Clone, Debug, Default)]
pub struct BodyStamps {
    stamps: HashMap<u64, BodyStamp>,
}

impl BodyStamps {
    pub fn new() -> Self {
        Self::default()
    }

    /// `stamp(entity)`: the player's own kill of a foe of `mobile_type` - its stamp, or None for a foe no knife skins.
    /// `rand` fills the id's six bytes.
    ///
    /// CLIENT-DECIDES: src/scenes/huntHost.js:84 - a body's key is minted on this page at the player's own kill.
    pub fn stamp(
        &mut self,
        entity: u64,
        mobile_type: f64,
        now_ms: f64,
        rand: &mut dyn FnMut(&mut [u8; 6]),
    ) -> Option<BodyStamp> {
        let hide = hide_of_foe(mobile_type)?;
        let mut b = [0u8; 6];
        rand(&mut b);
        let key = format!("body:{}:{}", dfo_js::num_str(utc_day_of_ms(now_ms)), body_id(b));
        let s = BodyStamp { key, foe: mobile_type, tier: hide.tier, hide: hide.key.clone() };
        self.stamps.insert(entity, s.clone());
        Some(s)
    }

    /// `of(entity)`: its stamp while its UTC day lasts.
    pub fn of(&self, entity: u64, now_ms: f64) -> Option<&BodyStamp> {
        let day = format!("body:{}:", dfo_js::num_str(utc_day_of_ms(now_ms)));
        self.stamps.get(&entity).filter(|s| s.key.starts_with(&day))
    }

    /// `clear()`: a new character.
    pub fn clear(&mut self) {
        self.stamps.clear();
    }
}

/// One foe of a pool as bodiesOf reads it: dead, its corpse, its entity, where its corpse lies, its loot's key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoolFoe {
    pub dead: bool,
    pub corpse: bool,
    pub entity: Option<u64>,
    /// `pool.corpseAt(f)`.
    pub at: Option<[f64; 3]>,
    /// `pool.corpseKeyOf(f)`.
    pub loot_key: Option<String>,
}

/// A stamped body as a loose node.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyNode {
    pub stamp: BodyStamp,
    pub at: Option<[f64; 3]>,
    pub loot_key: Option<String>,
}

/// `bodiesOf(foes, stamps, placeOf, keyOf)`: each dead foe with a corpse and a stamp of today's.
pub fn bodies_of(foes: &[PoolFoe], stamps: &BodyStamps, now_ms: f64) -> Vec<BodyNode> {
    foes.iter()
        .filter(|f| f.dead && f.corpse)
        .filter_map(|f| {
            let s = stamps.of(f.entity?, now_ms)?;
            Some(BodyNode { stamp: s.clone(), at: f.at, loot_key: f.loot_key.clone() })
        })
        .collect()
}

/// The pools a mode may stand.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pools<'a> {
    pub street: Option<&'a [PoolFoe]>,
    pub dungeon: Option<&'a [PoolFoe]>,
    pub interior: Option<&'a [PoolFoe]>,
}

/// `bodiesHere(mode, pools, stamps)`: the bodies of the one pool the mode stands ('dungeon', 'interior', else the
/// street's); none where that pool is not standing.
pub fn bodies_here(mode: &str, pools: Pools, stamps: &BodyStamps, now_ms: f64) -> Vec<BodyNode> {
    let pool = match mode {
        "dungeon" => pools.dungeon,
        "interior" => pools.interior,
        _ => pools.street,
    };
    pool.map_or_else(Vec::new, |p| bodies_of(p, stamps, now_ms))
}

/// One row of the body's menu.
#[derive(Clone, Debug, PartialEq)]
pub struct HuntRow {
    /// 'hide' (the knife) or 'search'.
    pub id: &'static str,
    pub plan: HuntPlan,
    /// The loot's key the search opens (the world opens loot by key).
    pub open: Option<String>,
}

/// `huntKind(...).rows(b, ctx)`: the knife's row (`skin`, the kind's plan) and the search's - none where the world
/// opens loot by key (`open_loot`) and the body has none left. `name` is the foe's name (enemyDisplayName or 'body').
pub fn hunt_rows(b: &BodyNode, skin: HuntPlan, open_loot: bool, name: &str) -> Vec<HuntRow> {
    let skin = HuntRow { id: "hide", plan: skin, open: None };
    if open_loot && b.loot_key.is_none() {
        return vec![skin];
    }
    let search = HuntPlan {
        harvest: "hide",
        verb: format!("Search the {name}"),
        rest: String::new(),
        ready: false,
        loot: Some(true),
        full: None,
        needs_rank: None,
    };
    let open = if open_loot { b.loot_key.clone() } else { None };
    vec![skin, HuntRow { id: "search", plan: search, open }]
}

/// `huntKind`'s memory of the bodies skinned (by key, the foe) and the trophies given.
#[derive(Clone, Debug, Default)]
pub struct HuntAnswers {
    skinned: HashMap<String, f64>,
    mounted: HashSet<String>,
}

impl HuntAnswers {
    pub fn new() -> Self {
        Self::default()
    }

    /// `start`: the knife set to a body (its harvest asks with the foe).
    pub fn started(&mut self, key: &str, foe: f64) {
        self.skinned.insert(key.to_string(), foe);
    }

    /// `answered(d, toast, o)`: the foe whose trophy the host gives (its `trophy(foe, entity, d)`, then trophyLine when
    /// it took), once a body - or None. `has_trophy` is whether the host has a trophy door at all.
    pub fn answered(
        &mut self,
        node: Option<&str>,
        trophy: bool,
        material: Option<&str>,
        has_trophy: bool,
    ) -> Option<f64> {
        let node = node.filter(|n| !n.is_empty())?;
        if !trophy || self.mounted.contains(node) || !has_trophy {
            return None;
        }
        self.mounted.insert(node.to_string());
        let foe = self.skinned.get(node).copied().or_else(|| {
            let m = material?;
            let h = rows().hides.iter().find(|h| h.key == m)?;
            h.hide.as_ref()?.foes.first().map(|&f| f as f64)
        })?;
        (foe.fract() == 0.0 && foe.abs() <= 9_007_199_254_740_991.0).then_some(foe)
    }
}
