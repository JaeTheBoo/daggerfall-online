//! PersistentFactionData's relation half (`src/systems/faction/factionRelations.js`): the ally, enemy and parent
//! questions and the four mutators the regions' power walk changes them by, over a faction dictionary kept in the JS
//! Map's order. TAMRIEL-WIDE: a pair with a province's region (62..70) in it is read off `PROVINCE_BORDERS`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// `src/formats/factionFile.js FACTION_TYPES.Province`.
pub const FACTION_PROVINCE: i64 = 7;
/// `src/formats/factionFile.js FACTION_TYPES.Group`.
pub const FACTION_GROUP: i64 = 2;
/// `src/formats/factionFile.js FACTION_TYPES.Subgroup`.
pub const FACTION_SUBGROUP: i64 = 3;
/// `src/formats/factionFile.js FACTION_TYPES.WitchesCoven`.
pub const FACTION_WITCHES_COVEN: i64 = 8;
/// `src/formats/factionFile.js FACTION_TYPES.None`.
pub const FACTION_NONE: i64 = -1;
/// `src/formats/factionFile.js FACTION_FLAGS.RulerImmune`.
pub const RULER_IMMUNE: i64 = 0x10;

/// One faction record as the store keeps it; fields the walk does not read ride in `rest`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Faction {
    /// Its id.
    pub id: i64,
    /// Its power (1..100).
    pub power: f64,
    /// Its region, -1 for none.
    pub region: i64,
    /// `FACTION_TYPES`.
    #[serde(rename = "type")]
    pub faction_type: i64,
    /// Its parent, 0 for none.
    pub parent: i64,
    /// Its ruler's power bonus.
    pub ruler_power_bonus: f64,
    /// Its ruler's name seed.
    pub ruler_name_seed: f64,
    /// `FactionFile.Flags`.
    pub flags: i64,
    /// Ally slots.
    pub ally1: i64,
    /// See `ally1`.
    pub ally2: i64,
    /// See `ally1`.
    pub ally3: i64,
    /// Enemy slots.
    pub enemy1: i64,
    /// See `enemy1`.
    pub enemy2: i64,
    /// See `enemy1`.
    pub enemy3: i64,
    /// Its children's ids.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<i64>>,
    /// Every other field, kept.
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl Faction {
    fn allies(&self) -> [i64; 3] {
        [self.ally1, self.ally2, self.ally3]
    }

    fn enemies(&self) -> [i64; 3] {
        [self.enemy1, self.enemy2, self.enemy3]
    }
}

/// The faction dictionary, in the JS Map's insertion order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FactionDict {
    /// The records, in order.
    pub list: Vec<Faction>,
}

impl FactionDict {
    /// `new Map(list.map((f) => [f.id, f]))`: a repeated id keeps its first place and its last record.
    pub fn from_list(list: Vec<Faction>) -> Self {
        let mut d = FactionDict { list: Vec::with_capacity(list.len()) };
        for f in list {
            match d.get_mut(f.id) {
                Some(had) => *had = f,
                None => d.list.push(f),
            }
        }
        d
    }

    /// The record an id names.
    pub fn get(&self, id: i64) -> Option<&Faction> {
        self.list.iter().find(|f| f.id == id)
    }

    /// The record an id names, to change.
    pub fn get_mut(&mut self, id: i64) -> Option<&mut Faction> {
        self.list.iter_mut().find(|f| f.id == id)
    }

    /// `src/systems/faction/factionRep.js changePower`: power changed and clamped to 1..100.
    pub fn change_power(&mut self, id: i64, amount: f64) -> bool {
        let Some(f) = self.get_mut(id) else { return false };
        f.power = (f.power + amount).clamp(1.0, 100.0);
        true
    }

    /// `src/systems/faction/factionRep.js getFlag`.
    pub fn flag(&self, id: i64, flag: i64) -> bool {
        self.get(id).is_some_and(|f| (f.flags & flag) > 0)
    }
}

/// `src/systems/faction/factionRelations.js BORDERS_PER_REGION`.
pub const BORDERS_PER_REGION: usize = 11;
/// `src/systems/faction/factionRelations.js BORDER_REGIONS`: eleven neighbours per Bay region, zero-padded.
#[rustfmt::skip]
pub const BORDER_REGIONS: [i64; 682] = [
    44, 45, 47, 21, 56, 48, 49, 2, 55, 12, 57,
    1, 49, 55, 12, 54, 53, 52, 50, 23, 10, 0,
    22, 40, 39, 17, 38, 37, 10, 0, 0, 0, 0,
    6, 37, 36, 35, 34, 24, 51, 23, 2, 0, 0,
    1, 55, 2, 0, 0, 0, 0, 0, 0, 0, 0,
    24, 53, 58, 51, 0, 0, 0, 0, 0, 0, 0,
    39, 6, 38, 36, 35, 34, 27, 24, 58, 0, 0,
    20, 59, 19, 43, 61, 0, 0, 0, 0, 0, 0,
    18, 59, 60, 33, 61, 0, 0, 0, 0, 0, 0,
    18, 59, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    47, 1, 56, 48, 62, 0, 0, 0, 0, 0, 0,
    43, 42, 40, 6, 0, 0, 0, 0, 0, 0, 0,
    2, 50, 52, 51, 10, 0, 0, 0, 0, 0, 0,
    16, 58, 17, 27, 34, 10, 53, 51, 0, 0, 0,
    17, 34, 24, 0, 0, 0, 0, 0, 0, 0, 0,
    60, 19, 61, 41, 0, 0, 0, 0, 0, 0, 0,
    10, 35, 17, 27, 24, 0, 0, 0, 0, 0, 0,
    10, 36, 17, 34, 0, 0, 0, 0, 0, 0, 0,
    10, 37, 38, 17, 35, 0, 0, 0, 0, 0, 0,
    10, 6, 38, 36, 0, 0, 0, 0, 0, 0, 0,
    37, 6, 17, 36, 0, 0, 0, 0, 0, 0, 0,
    41, 40, 6, 17, 0, 0, 0, 0, 0, 0, 0,
    22, 42, 41, 39, 6, 0, 0, 0, 0, 0, 0,
    33, 61, 42, 40, 39, 0, 0, 0, 0, 0, 0,
    22, 43, 61, 41, 40, 0, 0, 0, 0, 0, 0,
    18, 61, 42, 22, 0, 0, 0, 0, 0, 0, 0,
    45, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    44, 46, 47, 1, 0, 0, 0, 0, 0, 0, 0,
    45, 47, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    46, 45, 1, 21, 0, 0, 0, 0, 0, 0, 0,
    21, 56, 1, 49, 62, 0, 0, 0, 0, 0, 0,
    48, 1, 2, 62, 0, 0, 0, 0, 0, 0, 0,
    2, 52, 23, 0, 0, 0, 0, 0, 0, 0, 0,
    10, 23, 52, 53, 16, 24, 0, 0, 0, 0, 0,
    23, 50, 2, 53, 51, 0, 0, 0, 0, 0, 0,
    51, 52, 2, 16, 58, 24, 0, 0, 0, 0, 0,
    2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 12, 2, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 21, 48, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    24, 17, 16, 53, 0, 0, 0, 0, 0, 0, 0,
    18, 19, 60, 20, 0, 0, 0, 0, 0, 0, 0,
    33, 19, 59, 0, 0, 0, 0, 0, 0, 0, 0,
    18, 19, 33, 41, 42, 43, 0, 0, 0, 0, 0,
    21, 48, 49, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
/// `src/systems/faction/factionRelations.js PROVINCE_BORDERS`: the pairs whose land meets past the Bay.
pub const PROVINCE_BORDERS: [(i64, i64); 23] = [
    (62, 63),
    (62, 64),
    (63, 64),
    (63, 70),
    (64, 65),
    (64, 70),
    (65, 69),
    (65, 70),
    (67, 68),
    (67, 70),
    (68, 70),
    (69, 70),
    (16, 62),
    (32, 62),
    (38, 62),
    (40, 62),
    (0, 63),
    (1, 63),
    (11, 63),
    (16, 63),
    (43, 63),
    (52, 63),
    (57, 63),
];

/// `src/systems/faction/factionRelations.js provinceRegionsBorder`.
pub fn province_regions_border(a: i64, b: i64) -> bool {
    PROVINCE_BORDERS.iter().any(|p| *p == (a, b) || *p == (b, a))
}

/// `src/formats/mapsTables.js isProvinceRegion`: a province's region past the Bay (62..70).
pub fn is_province_region(r: i64) -> bool {
    dfo_travel::world::region_of_theatre(r - 61) == r
}

/// `src/systems/faction/factionRelations.js getNumberOfCommonAlliesAndEnemies`, empty slots counted as DFU counts them.
pub fn common_allies_and_enemies(d: &FactionDict, id1: i64, id2: i64) -> i64 {
    let (Some(f1), Some(f2)) = (d.get(id1), d.get(id2)) else { return 0 };
    let mut count = 0;
    for i in 0..3 {
        for j in 0..3 {
            count += i64::from(f1.allies()[i] == f2.allies()[j]) + i64::from(f1.enemies()[i] == f2.enemies()[j]);
        }
    }
    count
}

/// `src/systems/faction/factionRelations.js isFaction2AnAllyOfFaction1`.
pub fn is_ally(d: &FactionDict, id1: i64, id2: i64) -> bool {
    d.get(id2).is_some() && d.get(id1).is_some_and(|f| f.allies().contains(&id2))
}

/// `src/systems/faction/factionRelations.js isFaction2AnEnemyOfFaction1`.
pub fn is_enemy(d: &FactionDict, id1: i64, id2: i64) -> bool {
    d.get(id2).is_some() && d.get(id1).is_some_and(|f| f.enemies().contains(&id2))
}

/// `src/systems/faction/factionRelations.js getFaction2RelationToFaction1`: 0 same, 1 ancestor, 3 descendant, 2 shared ancestor, -1 none.
pub fn relation(d: &FactionDict, id1: i64, id2: i64) -> i64 {
    let (Some(mut f1), Some(start2)) = (d.get(id1), d.get(id2)) else { return -1 };
    if id1 == id2 {
        return 0;
    }
    while f1.parent != 0 {
        if f1.parent == id2 {
            return 1;
        }
        let Some(next) = d.get(f1.parent) else { break };
        f1 = next;
    }
    let mut f2 = start2;
    while f2.parent != 0 {
        if f2.parent == id1 {
            return 3;
        }
        let Some(next) = d.get(f2.parent) else { break };
        f2 = next;
    }
    if f1.id != id1 && f2.id != id2 && f1.id == f2.id {
        2
    } else {
        -1
    }
}

/// `src/systems/faction/factionRelations.js isFaction2RelatedToFaction1`.
pub fn is_related(d: &FactionDict, id1: i64, id2: i64) -> bool {
    if relation(d, id1, id2) > -1 || is_ally(d, id1, id2) || is_enemy(d, id1, id2) {
        return true;
    }
    match d.get(id1) {
        Some(f) if f.parent != 0 => is_related(d, f.parent, id2),
        _ => false,
    }
}

/// C#'s copy-and-write-back of two records: with one id twice, the second copy's write wins.
fn mutate_pair(d: &mut FactionDict, id1: i64, id2: i64, f: impl FnOnce(&mut Faction, &mut Faction)) -> bool {
    let (Some(a), Some(b)) = (d.get(id1).cloned(), d.get(id2).cloned()) else { return false };
    let (mut c1, mut c2) = (a, b);
    f(&mut c1, &mut c2);
    *d.get_mut(id1).expect("checked") = c1;
    *d.get_mut(id2).expect("checked") = c2;
    true
}

fn set_slot(slots: [&mut i64; 3], at: i64, v: i64) {
    if let Some(s) = usize::try_from(at).ok().and_then(|i| slots.into_iter().nth(i)) {
        *s = v;
    }
}

fn first_empty(slots: [&mut i64; 3], v: i64) {
    for s in slots {
        if *s == 0 {
            *s = v;
            return;
        }
    }
}

fn clear(slots: [&mut i64; 3], v: i64) {
    for s in slots {
        if *s == v {
            *s = 0;
        }
    }
}

/// `src/systems/faction/factionRelations.js startFactionAllies`: faction 1's slot set at `at`, faction 2's first empty one.
pub fn start_faction_allies(d: &mut FactionDict, id1: i64, at: i64, id2: i64) -> bool {
    mutate_pair(d, id1, id2, |c1, c2| {
        set_slot([&mut c1.ally1, &mut c1.ally2, &mut c1.ally3], at, id2);
        first_empty([&mut c2.ally1, &mut c2.ally2, &mut c2.ally3], id1);
    })
}

/// `src/systems/faction/factionRelations.js endFactionAllies`.
pub fn end_faction_allies(d: &mut FactionDict, id1: i64, id2: i64) -> bool {
    mutate_pair(d, id1, id2, |c1, c2| {
        clear([&mut c1.ally1, &mut c1.ally2, &mut c1.ally3], id2);
        clear([&mut c2.ally1, &mut c2.ally2, &mut c2.ally3], id1);
    })
}

/// `src/systems/faction/factionRelations.js startFactionEnemies`.
pub fn start_faction_enemies(d: &mut FactionDict, id1: i64, at: i64, id2: i64) -> bool {
    mutate_pair(d, id1, id2, |c1, c2| {
        set_slot([&mut c1.enemy1, &mut c1.enemy2, &mut c1.enemy3], at, id2);
        first_empty([&mut c2.enemy1, &mut c2.enemy2, &mut c2.enemy3], id1);
    })
}

/// `src/systems/faction/factionRelations.js endFactionEnemies`.
pub fn end_faction_enemies(d: &mut FactionDict, id1: i64, id2: i64) -> bool {
    mutate_pair(d, id1, id2, |c1, c2| {
        clear([&mut c1.enemy1, &mut c1.enemy2, &mut c1.enemy3], id2);
        clear([&mut c2.enemy1, &mut c2.enemy2, &mut c2.enemy3], id1);
    })
}

/// `src/systems/faction/factionRelations.js isEnemyStatePermanentUntilWarOver`: are the two regions neighbours.
pub fn is_enemy_state_permanent_until_war_over(f1: &Faction, f2: &Faction) -> bool {
    if f1.region == -1 || f2.region == -1 {
        return false;
    }
    if is_province_region(f1.region) || is_province_region(f2.region) {
        return f1.faction_type == FACTION_PROVINCE
            && f2.faction_type == FACTION_PROVINCE
            && province_regions_border(f1.region, f2.region);
    }
    // BAY-OWN: DFU's border table is the Bay's 62 rows; a row past it reads nothing, as the JS's undefined does.
    (0..BORDERS_PER_REGION).any(|i| {
        usize::try_from(f1.region)
            .ok()
            .and_then(|r| BORDER_REGIONS.get(BORDERS_PER_REGION * r + i))
            .is_some_and(|b| *b == f2.region)
    })
}

/// `src/systems/faction/factionRelations.js isFaction2APotentialWarEnemyOfFaction1`.
pub fn is_potential_war_enemy(d: &FactionDict, id1: i64, id2: i64) -> bool {
    let (Some(f1), Some(f2)) = (d.get(id1), d.get(id2)) else { return false };
    f1.region != -1
        && f1.faction_type == FACTION_PROVINCE
        && f2.region != -1
        && f2.faction_type == FACTION_PROVINCE
        && is_enemy(d, id1, id2)
        && is_enemy_state_permanent_until_war_over(f1, f2)
}

/// `src/systems/faction/factionRelations.js setNewRulerData`: the ruler's power bonus and name seed off classic's random stream.
pub fn set_new_ruler_data(d: &mut FactionDict, id: i64, rng: &mut dfo_sheet::dfrandom::DfRandom) -> bool {
    let Some(f) = d.get_mut(id) else { return false };
    let r = dfo_sheet::dfrandom::new_ruler_draws(rng);
    f.ruler_power_bonus = r.power_bonus;
    f.ruler_name_seed = f64::from(r.name_seed);
    true
}
