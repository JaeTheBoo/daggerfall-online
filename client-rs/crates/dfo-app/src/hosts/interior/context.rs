//! The room's own small rules from src/scenes/interiorContext.js (seedInteriorTreasure, treasureSource,
//! attachInteriorDoorSounds, makeInteriorPersonHost) and the static door's first gates from src/scenes/worldModes.js
//! activateStaticDoor (the bash sound, the duel's refusal, the type routing, the lock's refusal in any mode but Steal).
//!
//! CLIENT-DECIDES: none of these settle an outcome online. The treasure's items are the server's (its stock book;
//! [`seed_interior_treasure`] only names the markers that keep a pile and the stock's source for each); the gates
//! answer what the client shows and sends, the lock's open state is read from the caller.

use dfo_audio::clips::sound::{NORMAL_DOOR_CLOSE, NORMAL_DOOR_OPEN, PLAYER_DOOR_BASH};
use dfo_audio::cues::{Clip, Cue, Opts3d};
use dfo_loot::piles::{treasure_hall, DARK_BROTHERHOOD_FACTION_ID, THIEVES_GUILD_FACTION_ID};
use dfo_scene::mesh::DoorType;

/// worldModes.js DUEL_DOOR_TEXT.
pub const DUEL_DOOR_TEXT: &str = "You cannot leave the ring while you duel.";

/// The discovery record's two fields the treasure reads (buildingType, factionId).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Building {
    pub building_type: f64,
    pub faction_id: f64,
    /// The building's quality (the lock's value).
    pub quality: f64,
    /// The ground its model stands on, m2 (worldModes.js houseFootprintM2), and its town's size in blocks
    /// (homeTownBlocks): what a house costs online.
    pub ground: f64,
    pub town_blocks: f64,
}

/// interiorContext.js treasureSource: the stock book's source for the pile at marker `i`.
#[derive(Clone, Debug, PartialEq)]
pub struct TreasureSource {
    pub i: usize,
    pub bt: f64,
    /// `lt`: the location's type, where it is a safe non-negative integer.
    pub lt: Option<i64>,
    /// `f`: the hall's faction, a Thieves Guild's or Dark Brotherhood's only.
    pub f: Option<f64>,
}

/// interiorContext.js treasureSource.
pub fn treasure_source(i: usize, b: Building, location_type: Option<f64>) -> TreasureSource {
    let hall = b.faction_id == THIEVES_GUILD_FACTION_ID || b.faction_id == DARK_BROTHERHOOD_FACTION_ID;
    let lt = location_type.filter(|t| t.fract() == 0.0 && *t >= 0.0 && *t <= 9_007_199_254_740_991.0).map(|t| t as i64);
    TreasureSource { i, bt: b.building_type, lt, f: hall.then_some(b.faction_id) }
}

impl TreasureSource {
    /// The source as the stock reads it (net/realm/stockBook.js: `k`, `i`, `bt`, and `lt` and `f` where known).
    pub fn json(&self) -> String {
        let mut o = format!("{{\"k\":\"treasure\",\"i\":{},\"bt\":{}", self.i, self.bt);
        if let Some(lt) = self.lt {
            o += &format!(",\"lt\":{lt}");
        }
        if let Some(f) = self.f {
            o += &format!(",\"f\":{f}");
        }
        o + "}"
    }
}

/// The host's dropped-loot pool as seedInteriorTreasure reads it.
pub trait TreasurePool {
    /// pool.containerSeeded(key)
    fn seeded(&self, key: &str) -> bool;
    /// The pile already stood under `key` is brought to the source's stock (stockPile(source, had.items)).
    fn restock(&mut self, key: &str, source: &TreasureSource);
    /// pool.seedPile(items, pos, clothing 0, key): a new pile at `pos` stocked from `source`.
    fn seed(&mut self, key: String, pos: [f64; 3], source: TreasureSource);
}

/// interiorContext.js seedInteriorTreasure: a tavern's or a crime guild's hall keeps a pile on each treasure marker,
/// keyed `treasure:<i>`; one the pool holds already is restocked, not minted again. Answers the keys minted.
pub fn seed_interior_treasure(
    markers: &[[f64; 3]],
    building: Option<Building>,
    location_type: Option<f64>,
    pool: &mut dyn TreasurePool,
) -> Vec<String> {
    let Some(b) = building else { return Vec::new() };
    if markers.is_empty() || !treasure_hall(b.building_type, b.faction_id) {
        return Vec::new();
    }
    let mut minted = Vec::new();
    for (i, pos) in markers.iter().enumerate() {
        let key = format!("treasure:{i}");
        let source = treasure_source(i, b, location_type);
        if pool.seeded(&key) {
            pool.restock(&key, &source);
            continue;
        }
        pool.seed(key.clone(), *pos, source);
        minted.push(key);
    }
    minted
}

/// attachInteriorDoorSounds onDoorState: a building's action door opens or shuts at its matrix's origin.
pub fn door_state_cue(matrix: &[f64; 16], opening: bool) -> Cue {
    let clip = if opening { NORMAL_DOOR_OPEN } else { NORMAL_DOOR_CLOSE };
    play3d(clip, matrix)
}

/// attachInteriorDoorSounds onDoorBash.
pub fn door_bash_cue(matrix: &[f64; 16]) -> Cue {
    play3d(PLAYER_DOOR_BASH, matrix)
}

fn play3d(clip: i32, m: &[f64; 16]) -> Cue {
    Cue::Play3d { clip: Clip::Index(clip as u32), pos: [m[12], m[13], m[14]], volume: 1.0, opts: Opts3d::default() }
}

/// makeInteriorPersonHost: a room's person whose activation is live once the room is built. Before then a flip is
/// the flag alone; after it the host is told to stand or unstand the person.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InteriorPerson {
    pub faction_id: f64,
    /// pn.active (undefined reads as not active for the flip, as active for isActive).
    pub active: Option<bool>,
}

/// What the host must do after a flip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Nothing,
    Stand,
    Unstand,
}

impl InteriorPerson {
    /// isActive: `pn.active !== false`.
    pub fn is_active(&self) -> bool {
        self.active != Some(false)
    }

    /// setActive(active), with `built` the room's hooks.built().
    pub fn set_active(&mut self, active: bool, built: bool) -> Standing {
        let was = self.active == Some(true);
        self.active = Some(active);
        if was == active || !built {
            return Standing::Nothing;
        }
        if active {
            Standing::Stand
        } else {
            Standing::Unstand
        }
    }

    /// destroy().
    pub fn destroy(&mut self, built: bool) -> Standing {
        let was = self.active == Some(true);
        self.active = Some(false);
        if was && built {
            Standing::Unstand
        } else {
            Standing::Nothing
        }
    }
}

/// What activateStaticDoor's first gates answer a press (or a swing).
#[derive(Clone, Debug, PartialEq)]
pub enum DoorGate {
    /// Not a door this arm takes (`return false`).
    Pass,
    /// The press is spent on these lines (popup, then mid-screen).
    Refused(Vec<String>),
    /// Into the dungeon (enterDungeonDoor).
    Dungeon,
    /// Steal mode on a locked door: the lockpick host's front door.
    Pick,
    /// The bash roll (doorBash) decides; `opened` the lock's state going in.
    Bash { opened: bool },
    /// On to the greeting and the room.
    Enter,
}

/// The press as the gates read it.
#[derive(Clone, Debug, PartialEq)]
pub struct DoorPress {
    pub kind: DoorType,
    pub is_bash: bool,
    /// host.duelHolds()
    pub duel: bool,
    /// The building's record was found (hit.recordIndex and a building type).
    pub building: bool,
    /// resolveBuildingUnlocked (or a home open to me), after the Open spell's arm.
    pub opened: bool,
    pub steal: bool,
    /// The lock's two lines (lockedExteriorDoorText, lookAtLockText), said on a refusal.
    pub locked_lines: [String; 2],
}

/// worldModes.js activateStaticDoor's gates, in its order. The bash sound comes first, on every door but a dungeon
/// exit, from the player (playOneShot, volume 1).
pub fn static_door_gate(p: &DoorPress, cues: &mut Vec<Cue>) -> DoorGate {
    if p.is_bash && p.kind != DoorType::DungeonExit {
        cues.push(Cue::OneShot { clip: Clip::Index(PLAYER_DOOR_BASH as u32), volume: 1.0, pitch: 1.0 });
    }
    let leaves = matches!(p.kind, DoorType::DungeonEntrance | DoorType::Building);
    if !p.is_bash && leaves && p.duel {
        return DoorGate::Refused(vec![DUEL_DOOR_TEXT.into()]);
    }
    if p.kind == DoorType::DungeonEntrance {
        return DoorGate::Dungeon;
    }
    if p.kind != DoorType::Building {
        return DoorGate::Pass;
    }
    // a door whose building the directory cannot resolve fails open
    if !p.building {
        return DoorGate::Enter;
    }
    if !p.opened && !p.is_bash {
        if !p.steal {
            return DoorGate::Refused(p.locked_lines.to_vec());
        }
        return DoorGate::Pick;
    }
    if p.is_bash {
        return DoorGate::Bash { opened: p.opened };
    }
    DoorGate::Enter
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Pool {
        piles: Vec<(String, [f64; 3], TreasureSource)>,
        restocked: Vec<String>,
    }
    impl TreasurePool for Pool {
        fn seeded(&self, key: &str) -> bool {
            self.piles.iter().any(|p| p.0 == key)
        }
        fn restock(&mut self, key: &str, _: &TreasureSource) {
            self.restocked.push(key.into());
        }
        fn seed(&mut self, key: String, pos: [f64; 3], source: TreasureSource) {
            self.piles.push((key, pos, source));
        }
    }

    #[test]
    fn a_tavern_keeps_a_pile_per_marker_and_a_seeded_one_is_restocked() {
        let mut pool = Pool::default();
        let tavern = Building { building_type: 15.0, faction_id: 0.0, quality: 1.0, ..Default::default() };
        let m = [[1.0, 0.0, 2.0], [3.0, 0.0, 4.0]];
        assert_eq!(seed_interior_treasure(&m, Some(tavern), Some(6.0), &mut pool), ["treasure:0", "treasure:1"]);
        assert_eq!(pool.piles[1].2, TreasureSource { i: 1, bt: 15.0, lt: Some(6), f: None });
        assert!(seed_interior_treasure(&m, Some(tavern), Some(6.0), &mut pool).is_empty());
        assert_eq!(pool.restocked, ["treasure:0", "treasure:1"]);
        let shop = Building { building_type: 1.0, faction_id: 0.0, quality: 1.0, ..Default::default() };
        assert!(seed_interior_treasure(&m, Some(shop), None, &mut Pool::default()).is_empty());
        let guild = Building { building_type: 1.0, faction_id: 42.0, quality: 1.0, ..Default::default() };
        assert_eq!(treasure_source(0, guild, Some(-1.0)), TreasureSource { i: 0, bt: 1.0, lt: None, f: Some(42.0) });
    }

    #[test]
    fn door_sounds_play_at_the_doors_origin() {
        let mut m = [0.0; 16];
        m[12..15].copy_from_slice(&[1.0, 2.0, 3.0]);
        let Cue::Play3d { clip, pos, .. } = door_state_cue(&m, true) else { panic!() };
        assert_eq!((clip, pos), (Clip::Index(94), [1.0, 2.0, 3.0]));
        assert!(matches!(door_bash_cue(&m), Cue::Play3d { clip: Clip::Index(7), .. }));
    }

    #[test]
    fn a_person_stands_only_once_the_room_is_built() {
        let mut p = InteriorPerson::default();
        assert!(p.is_active());
        assert_eq!(p.set_active(true, false), Standing::Nothing);
        assert_eq!(p.set_active(false, true), Standing::Unstand);
        assert_eq!(p.set_active(true, true), Standing::Stand);
        assert_eq!(p.destroy(true), Standing::Unstand);
        assert!(!p.is_active());
    }

    #[test]
    fn the_gates_run_in_the_doors_order() {
        let lines = ["locked".to_string(), "look".to_string()];
        let press = |kind, is_bash, duel, opened, steal| DoorPress {
            kind,
            is_bash,
            duel,
            building: true,
            opened,
            steal,
            locked_lines: lines.clone(),
        };
        let mut cues = Vec::new();
        let g = static_door_gate(&press(DoorType::Building, false, true, true, false), &mut cues);
        assert_eq!(g, DoorGate::Refused(vec![DUEL_DOOR_TEXT.into()]));
        let g = static_door_gate(&press(DoorType::Building, false, false, false, false), &mut cues);
        assert_eq!(g, DoorGate::Refused(lines.to_vec()));
        let g = static_door_gate(&press(DoorType::Building, false, false, false, true), &mut cues);
        assert_eq!(g, DoorGate::Pick);
        assert!(cues.is_empty());
        let g = static_door_gate(&press(DoorType::Building, true, true, false, false), &mut cues);
        assert_eq!((g, cues.len()), (DoorGate::Bash { opened: false }, 1));
        let g = static_door_gate(&press(DoorType::DungeonExit, true, false, false, false), &mut cues);
        assert_eq!((g, cues.len()), (DoorGate::Pass, 1));
        let g = static_door_gate(&press(DoorType::DungeonEntrance, false, false, false, false), &mut cues);
        assert_eq!(g, DoorGate::Dungeon);
    }
}
