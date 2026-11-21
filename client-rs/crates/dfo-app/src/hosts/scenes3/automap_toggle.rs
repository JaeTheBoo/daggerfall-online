//! The town key outdoors (src/scenes/exteriorAutomapToggle.js `createExteriorAutomapToggle`): M opens the town's map
//! only where the player's pixel carries a built town, and the travel key's window holds the town's streets there too.
//! Either asks the town's homes and its traders again. The gates are dfo-ui-world `town::here`.
//!
//! Seam: the town map's window (the plan, its buildings, its marks) is not stood in the app; the host answers whether
//! it opens and sends the asks.

use dfo_ui_world::town::here::{toggle_exterior_automap, travel_town, TownKey};

use super::{ask, HostOut};

/// The town the player stands in: its map id and its region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TownHere {
    pub map_id: i64,
    pub region: i64,
}

fn ask_marks(t: TownHere, out: &mut HostOut) {
    out.intents.push(ask("homes", "ensure", vec![t.map_id.to_string()]));
    out.intents.push(ask("homes", "traders", vec![t.region.to_string()]));
}

/// `toggleExteriorAutomap`: whether the town's map opens; `door_ready` the window's skin.
pub fn town_key(overlay_active: bool, here: Option<TownHere>, door_ready: bool, out: &mut HostOut) -> TownKey {
    let k = toggle_exterior_automap(overlay_active, here.is_some(), door_ready);
    if let (TownKey::Open, Some(t)) = (k, here) {
        ask_marks(t, out);
    }
    k
}

/// `travelTown`: whether the travel window holds this town's streets (it opens on the world sheet).
pub fn travel_key(exterior: bool, here: Option<TownHere>, out: &mut HostOut) -> bool {
    let on = travel_town(exterior, here.is_some());
    if let (true, Some(t)) = (on, here) {
        ask_marks(t, out);
    }
    on
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_town_key_opens_only_in_a_town_and_asks_its_marks() {
        let mut out = HostOut::default();
        assert_eq!(town_key(false, None, true, &mut out), TownKey::Nothing);
        assert!(out.intents.is_empty());
        let t = Some(TownHere { map_id: 7, region: 17 });
        assert_eq!(town_key(true, t, true, &mut out), TownKey::Nothing, "a talk overlay stands");
        assert_eq!(town_key(false, t, true, &mut out), TownKey::Open);
        assert_eq!(out.intents.len(), 2);
        assert!(!travel_key(false, t, &mut out), "indoors the bay alone");
    }
}
