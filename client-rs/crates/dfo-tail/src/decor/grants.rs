//! `src/systems/decor/decorGrants.js`'s state: which of a room's pieces the account service says this player may use,
//! made explicit. The service's ask, the shared chest's window and the stranded goods are the host's.

use std::collections::HashSet;

use serde_json::Value;

use super::val::get;

/// What the chest press does (`openOwnChest`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChestOpen {
    /// Online and the grants are not in yet: the chest stays shut ("The chest stays shut."), and `ask` says to ask again.
    Shut { ask: bool },
    /// A shared chest: the service's bin opens.
    Shared,
    /// The save's own window opens.
    Save,
}
/// The line a shut chest says.
pub const DECOR_CHEST_SHUT: &str = "The chest stays shut.";

/// The grants of the room the player stands in.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DecorGrants {
    storage: HashSet<String>,
    station: HashSet<String>,
    shared: HashSet<String>,
    known: bool,
    rest_at: Option<String>,
    asked: u64,
    asking: bool,
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

impl DecorGrants {
    /// `noteDecorGrants` begun: the room's list stands. `has_service` whether a service can be asked (none: no chest is
    /// shared, and the grants are known at once). Answers the ask's number, for [`DecorGrants::heard`].
    pub fn begin(&mut self, has_service: bool) -> u64 {
        let asked = self.asked + 1;
        *self = DecorGrants { asked, asking: has_service, known: !has_service, ..Default::default() };
        asked
    }
    /// The service's answer to ask `ask` (`ok` its `res.ok`, `data` its `res.data`) for the room `map_id:building_key`.
    /// An answer to an earlier ask is dropped.
    pub fn heard(&mut self, ask: u64, ok: bool, data: Option<&Value>, map_id: &str, building_key: &str) {
        if ask != self.asked {
            return;
        }
        self.asking = false;
        if !ok {
            return;
        }
        let storage = strings(get(data, "storage"));
        let bin = strings(get(data, "bin"));
        let used: HashSet<String> = get(data, "use")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|r| get(Some(r), "id").and_then(Value::as_str).map(str::to_string))
            .collect();
        self.shared = storage.iter().filter(|id| used.contains(*id)).cloned().chain(bin).collect();
        self.storage = storage.into_iter().collect();
        self.station = strings(get(data, "station")).into_iter().collect();
        self.known = true;
        self.rest_at = (get(data, "rest") == Some(&Value::Bool(true))).then(|| format!("{map_id}:{building_key}"));
    }
    /// The ask failed (no answer): it is no longer out.
    pub fn failed(&mut self, ask: u64) {
        if ask == self.asked {
            self.asking = false;
        }
    }
    /// `decorMayStorage(id)`.
    pub fn may_storage(&self, id: &str) -> bool {
        self.storage.contains(id)
    }
    /// `decorMayRest(mapId, buildingKey)`.
    pub fn may_rest(&self, map_id: &str, building_key: &str) -> bool {
        self.rest_at.as_deref() == Some(format!("{map_id}:{building_key}").as_str())
    }
    /// `decorMayStation(id)`.
    pub fn may_station(&self, id: &str) -> bool {
        self.station.contains(id)
    }
    /// `decorStationShut(id)`: a hall station the service named shut (until the list arrives, a member still may).
    pub fn station_shut(&self, id: &str) -> bool {
        self.known && !self.station.contains(id)
    }
    /// `decorIsShared(id)`.
    pub fn is_shared(&self, id: &str) -> bool {
        self.shared.contains(id)
    }
    /// `noteDecorShared(id, on)`.
    pub fn note_shared(&mut self, id: &str, on: bool) {
        if on {
            self.shared.insert(id.to_string());
        } else {
            self.shared.remove(id);
        }
    }
    /// Whether the grants are in.
    pub fn known(&self) -> bool {
        self.known
    }
    /// `openOwnChest(id, online, openSave)`: what the owner's own chest does, pressed.
    pub fn open_own_chest(&self, id: &str, online: bool) -> ChestOpen {
        if online && !self.known {
            return ChestOpen::Shut { ask: !self.asking };
        }
        if online && self.shared.contains(id) {
            return ChestOpen::Shared;
        }
        ChestOpen::Save
    }
}
