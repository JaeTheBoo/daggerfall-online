//! Port of src/world/worldOfDaggerfall/wodSpawner.js: World of Daggerfall's spawn markers (LocationEnemySpawner.cs) as
//! a state machine over the player's distance. `tick` is one Unity frame for a marker (Start on the first, Update on
//! each) and answers what to stand, never how. The rolls are Unity's Random.Range, in the C#'s order (its int form
//! excludes its maximum: the thief arm's Barbarian and the warrior arm's Healer never stand).
//!
//! The client shows, the server decides: online the foe, the loot pile and the captive come from the server's spawn.
//! The client keeps this machine for what it stands offline and for the marker's display (which markers are spent).

use super::objects::{enemy_id, spawn_type, Spawner};

/// Update's radius (LocationEnemySpawner.cs:91).
pub const WOD_SPAWN_RADIUS: f64 = 100.0;
/// Start's and OnLoad's.
pub const WOD_STAND_DOWN_RADIUS: f64 = 300.0;
/// CreateFoeGameObjects' gender roll: male under 0.55.
pub const FOE_MALE_CHANCE: f64 = 0.55;
/// CreateLootContainer's loot table key: dungeon type 3's.
pub const WOD_LOOT_LOCATION_INDEX: u32 = 3;
/// SpawnLoot's AlignBillboardToGround: the pile's sprite height and the ray's reach.
pub const WOD_LOOT_ALIGN_SIZE_Y: f64 = 1.0;
pub const WOD_LOOT_ALIGN_DISTANCE: f64 = 2.0;

/// The mobile types the arms stand (src/characters/mobile/mobileTypes.js).
pub mod mobile {
    pub const GRIZZLY_BEAR: i64 = 4;
    pub const MAGE: i64 = 128;
    pub const SORCERER: i64 = 131;
    pub const HEALER: i64 = 132;
    pub const ROGUE: i64 = 136;
    pub const THIEF: i64 = 138;
    pub const ASSASSIN: i64 = 139;
    pub const RANGER: i64 = 142;
    pub const BARBARIAN: i64 = 143;
    pub const WARRIOR: i64 = 144;
    pub const KNIGHT: i64 = 145;
}

const THIEF_ARMS: [i64; 3] = [mobile::THIEF, mobile::ROGUE, mobile::BARBARIAN];
const WARRIOR_ARMS: [i64; 6] =
    [mobile::WARRIOR, mobile::SORCERER, mobile::RANGER, mobile::MAGE, mobile::KNIGHT, mobile::HEALER];

/// Unity's Random.Range(int, int) (src/systems/unleveledLoot.js rangeInt): `min` inclusive, `max` exclusive.
pub fn range_int(min: i64, max: i64, rolls: &mut dyn FnMut() -> f64) -> i64 {
    if max <= min {
        min
    } else {
        min + (rolls() * (max - min) as f64).floor() as i64
    }
}

/// A foe's gender.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
}

/// createFoeGender: one draw off the stream.
pub fn create_foe_gender(rolls: &mut dyn FnMut() -> f64) -> Gender {
    if rolls() < FOE_MALE_CHANCE {
        Gender::Male
    } else {
        Gender::Female
    }
}

/// What a marker stands.
#[derive(Clone, Debug, PartialEq)]
pub enum SpawnAction {
    Foe {
        mobile_type: i64,
        hostile: bool,
        allied: bool,
        gender: Gender,
        yaw_deg: i64,
    },
    /// A dropped-loot pile at a treasure record (0..46).
    Loot {
        record: i64,
    },
    Billboard {
        archive: i64,
        record: i64,
    },
}

/// WodSpawner: one marker's state.
#[derive(Clone, Debug, PartialEq)]
pub struct WodSpawner {
    pub spec: Spawner,
    pub spawn_finished: bool,
    pub active: bool,
    pub started: bool,
}

impl WodSpawner {
    pub fn new(spec: Spawner) -> Self {
        WodSpawner { spec, spawn_finished: false, active: true, started: false }
    }

    /// onLoad: within 300 of the loaded player the marker deactivates (an inactive one hears it too).
    pub fn on_load(&mut self, dist: f64) {
        if dist <= WOD_STAND_DOWN_RADIUS {
            self.active = false;
        }
    }

    /// tick: one frame at `dist` from the player; None, or the one thing to stand.
    pub fn tick(&mut self, dist: f64, rolls: &mut dyn FnMut() -> f64) -> Option<SpawnAction> {
        if !self.active {
            return None;
        }
        if !self.started {
            self.started = true;
            if dist <= WOD_STAND_DOWN_RADIUS {
                self.active = false;
                return None;
            }
        }
        // a NaN distance is no nearness, as the JS's own test reads
        if dist.is_nan() || dist > WOD_SPAWN_RADIUS {
            return None;
        }
        let e = self.spec.enemy_id;
        match self.spec.spawn_type {
            spawn_type::QUEST => self.quest(rolls),
            spawn_type::ENEMY if e == enemy_id::BANDITS => self.thieves(rolls, true),
            spawn_type::ENEMY if e == enemy_id::BEARS => self.bears(rolls),
            spawn_type::ENEMY if e == enemy_id::WARRIORS => self.warriors(rolls),
            // the good bear and warrior arms are commented out in the C#: the marker stays active, doing nothing
            spawn_type::GOOD if e == enemy_id::BANDITS => self.thieves(rolls, false),
            spawn_type::LOOT => self.loot(rolls),
            _ => None,
        }
    }

    fn foe(mobile_type: i64, hostile: bool, rolls: &mut dyn FnMut() -> f64) -> SpawnAction {
        let gender = create_foe_gender(rolls);
        let yaw_deg = range_int(0, 180, rolls);
        SpawnAction::Foe { mobile_type, hostile, allied: !hostile, gender, yaw_deg }
    }

    /// The common tail of an arm: a foe on `spawn_true >= at`, then spent.
    fn arm(
        &mut self,
        mobile_type: i64,
        hostile: bool,
        spawn_true: i64,
        at: i64,
        rolls: &mut dyn FnMut() -> f64,
    ) -> Option<SpawnAction> {
        let out = (!self.spawn_finished && spawn_true >= at).then(|| Self::foe(mobile_type, hostile, rolls));
        self.spawn_finished = true;
        self.active = false;
        out
    }

    fn thieves(&mut self, rolls: &mut dyn FnMut() -> f64, hostile: bool) -> Option<SpawnAction> {
        let enemy_type = range_int(1, 3, rolls);
        let spawn_true = range_int(1, 100, rolls);
        self.arm(THIEF_ARMS[(enemy_type - 1) as usize], hostile, spawn_true, 50, rolls)
    }

    fn bears(&mut self, rolls: &mut dyn FnMut() -> f64) -> Option<SpawnAction> {
        let spawn_true = range_int(1, 100, rolls);
        self.arm(mobile::GRIZZLY_BEAR, true, spawn_true, 40, rolls)
    }

    fn warriors(&mut self, rolls: &mut dyn FnMut() -> f64) -> Option<SpawnAction> {
        let enemy_type = range_int(1, 6, rolls);
        let spawn_true = range_int(1, 100, rolls);
        self.arm(WARRIOR_ARMS[(enemy_type - 1) as usize], true, spawn_true, 50, rolls)
    }

    fn loot(&mut self, rolls: &mut dyn FnMut() -> f64) -> Option<SpawnAction> {
        let spawn_true = range_int(1, 100, rolls);
        let out = (spawn_true <= 50).then(|| SpawnAction::Loot { record: range_int(0, 47, rolls) });
        self.active = false;
        out
    }

    /// SpawnQuest, questID 0 "Captured Person": the captive at 1..10, a merchant at 20..29, a prisoner at 30..39.
    fn quest(&mut self, rolls: &mut dyn FnMut() -> f64) -> Option<SpawnAction> {
        let spawn_true = range_int(1, 40, rolls);
        let mut out = None;
        if self.spec.quest_id == 0 {
            if spawn_true < 11 {
                out = Some(SpawnAction::Billboard { archive: 357, record: 6 });
            }
            if spawn_true > 19 && spawn_true < 30 {
                out = Some(SpawnAction::Billboard { archive: 182, record: 0 });
            }
            if spawn_true > 29 && spawn_true < 40 {
                out = Some(SpawnAction::Billboard { archive: 184, record: 31 });
            }
        }
        self.active = false;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(v: &[f64]) -> impl FnMut() -> f64 + '_ {
        let mut i = 0;
        move || {
            i += 1;
            v[i - 1]
        }
    }

    #[test]
    fn a_marker_born_near_stands_down() {
        let mut s = WodSpawner::new(Spawner { spawn_type: spawn_type::LOOT, enemy_id: 0, quest_id: 0 });
        assert_eq!(s.tick(50.0, &mut || 0.0), None);
        assert!(!s.active);
    }

    #[test]
    fn arms_roll_in_the_c_sharps_order() {
        let mut s =
            WodSpawner::new(Spawner { spawn_type: spawn_type::ENEMY, enemy_id: enemy_id::BANDITS, quest_id: 0 });
        assert_eq!(s.tick(400.0, &mut || 0.0), None);
        let r = [0.99, 0.6, 0.2, 0.5];
        let got = s.tick(80.0, &mut seq(&r));
        let want = SpawnAction::Foe {
            mobile_type: mobile::ROGUE,
            hostile: true,
            allied: false,
            gender: Gender::Male,
            yaw_deg: 90,
        };
        assert_eq!(got, Some(want));
        assert_eq!(s.tick(80.0, &mut || 0.0), None, "spent");
        let mut g = WodSpawner::new(Spawner { spawn_type: spawn_type::GOOD, enemy_id: enemy_id::BEARS, quest_id: 0 });
        g.tick(400.0, &mut || 0.0);
        assert_eq!(g.tick(10.0, &mut || 0.0), None);
        assert!(g.active, "the good bear arm does nothing and stays");
        let mut q = WodSpawner::new(Spawner { spawn_type: spawn_type::QUEST, enemy_id: 0, quest_id: 0 });
        q.tick(400.0, &mut || 0.0);
        assert_eq!(q.tick(10.0, &mut || 0.6), Some(SpawnAction::Billboard { archive: 182, record: 0 }));
        let mut l = WodSpawner::new(Spawner { spawn_type: spawn_type::LOOT, enemy_id: 0, quest_id: 0 });
        l.tick(400.0, &mut || 0.0);
        assert_eq!(l.tick(10.0, &mut seq(&[0.0, 0.999])), Some(SpawnAction::Loot { record: 46 }));
    }
}
