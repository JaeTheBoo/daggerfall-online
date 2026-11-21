//! The page's door for the skills the server holds (src/systems/practiceDoor.js). While a realm character plays
//! through its home, each use the page tallies of a paced skill is counted in its `practice`; in a room the game
//! server runs, the server counts Running, Swimming, Jumping and Stealth itself. The JS doors (functions the hosts
//! set) are plain fields here, which the host keeps current.

use crate::js::{is_safe_integer, safe_int_v};
use serde_json::{Map, Value};

/// src/net/realm/practicePace.js `PACED`: Climbing, Swimming, Jumping, Running, Stealth.
pub const PACED: [f64; 5] = [18.0, 17.0, 3.0, 21.0, 16.0];
/// `SERVED_COUNTS`: the skills the game server counts in a room it serves.
pub const SERVED_COUNTS: [f64; 4] = [3.0, 16.0, 17.0, 21.0];
/// `FREE_COUNTS`: of those, the motion it counts only in a batch it replays.
pub const FREE_COUNTS: [f64; 3] = [3.0, 17.0, 21.0];
/// The most lessons a save keeps owed.
pub const LESSONS_MAX: usize = 8;

/// The online session as the door reads it: its status, room and layer.
#[derive(Clone, Debug, Default)]
pub struct OnlineRoom {
    pub status: String,
    pub room: String,
    pub layer: f64,
}

/// The door's state: what each host told it.
#[derive(Clone, Debug, Default)]
pub struct PracticeDoor {
    /// A home's session plays the character (`setPracticeHome`).
    pub homed: bool,
    /// The game server runs the room the page stands in (`setPracticeServed`).
    pub served: bool,
    /// The page's motion goes in a batch the game server does not step (`setPracticeFree`).
    pub free: bool,
    /// The home holds every skill slot (src/net/realm/saveOwners.js `skillsAllHeld`).
    pub skills_all_held: bool,
}

impl PracticeDoor {
    /// `practiceRoom()`: `(wr, ly)` the relay room the page stands in, or None. `streams_foes` is src/net/wire.js's test of
    /// the room key.
    pub fn practice_room(
        &self,
        s: Option<&OnlineRoom>,
        streams_foes: &dyn Fn(&str) -> bool,
    ) -> Option<(String, Option<f64>)> {
        let s = s.filter(|_| self.homed)?;
        if s.status != "open" || !streams_foes(&s.room) {
            return None;
        }
        let ly = (is_safe_integer(s.layer) && s.layer > 0.0).then_some(s.layer);
        Some((s.room.clone(), ly))
    }
    /// `sayWhere()`: whether the page says its place to the relay now (only while a home plays the character).
    pub fn say_where(&self) -> bool {
        self.homed
    }
    /// `servedCounts(id)`: the game server counts skill `id` where the page stands.
    pub fn served_counts(&self, id: f64) -> bool {
        self.homed && SERVED_COUNTS.contains(&id) && self.served && !(FREE_COUNTS.contains(&id) && self.free)
    }
    /// `serverCounts(id)`: the home holds every slot and `id` is not one the page practises.
    pub fn server_counts(&self, id: f64) -> bool {
        self.homed && self.skills_all_held && !PACED.contains(&id)
    }
    /// `servedUse(id)`: whether a use goes to the game server (a Stealth check alone).
    pub fn served_use(id: f64) -> bool {
        !FREE_COUNTS.contains(&id)
    }
    /// `notePractice(entity, id, n)`: `n` uses counted in `practice` (the entity's field, made an object if need be).
    pub fn note_practice(&self, practice: &mut Value, id: f64, n: f64) {
        if !self.homed || !(n > 0.0) || !PACED.contains(&id) {
            return;
        }
        if !practice.is_object() {
            *practice = Value::Object(Map::new());
        }
        let key = crate::js::number_to_string(id);
        if let Some(p) = practice.as_object_mut() {
            let had = safe_int_v(p.get(&key)).filter(|&x| x >= 0.0).unwrap_or(0.0);
            p.insert(key, crate::js::number(had + n));
        }
    }
}

/// `practiceSaved(v)` (src/net/realm/practicePace.js `practiceCounts`): the whole counts of the paced skills.
pub fn practice_saved(v: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(o) = v.as_object() {
        for (k, n) in o {
            let s = crate::js::string_to_number(k);
            if PACED.contains(&s) && safe_int_v(Some(n)).is_some_and(|x| x >= 0.0) {
                out.insert(k.clone(), n.clone());
            }
        }
    }
    out
}

/// `lessonsSaved(v)`: a quest's lessons the home has not taken yet, skill slots 0..34, at most [`LESSONS_MAX`].
pub fn lessons_saved(v: &Value) -> Vec<f64> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|k| safe_int_v(Some(k)).filter(|&k| (0.0..35.0).contains(&k)))
                .take(LESSONS_MAX)
                .collect()
        })
        .unwrap_or_default()
}
