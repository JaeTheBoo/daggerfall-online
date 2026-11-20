//! The town map key outdoors (`src/scenes/exteriorAutomapToggle.js`): whether the M key opens the town's map, the
//! player's and the party's feet in the town's frame, the streets the travel key's window adds in a town, and the
//! home marks' trader flags. The window itself is [`super::sheet`] or dfo-ui's classic automap, picked by
//! [`super::door::town_map_door`].
//!
//! Left to the caller (dfo-app): the town's building summaries and quest-name stamps (src/world/buildingSummaries.js,
//! the quest machine), switching the Morrowind view to first person, and asking the homes and traders of the town.

use super::nameplates::WORLD_PER_PX;
use super::sheet::{Body, HomeRow};

/// The player's feet in the location's frame: the scene point less the pixel's translation and the location's
/// origin inside that pixel (the Where-is directory's conversion).
pub fn town_local(feet: [f64; 3], translation: [f64; 3], origin: [f64; 3]) -> [f64; 3] {
    [feet[0] - translation[0] - origin[0], feet[1] - translation[1] - origin[1], feet[2] - translation[2] - origin[2]]
}

/// `townPlayer`: the player on the sheet, in layout pixels.
pub fn town_player(local: [f64; 3], yaw: f64) -> (f64, f64, f64) {
    (local[0] / WORLD_PER_PX, local[2] / WORLD_PER_PX, yaw)
}

/// `townParty`: the party's bodies, their feet taken into the town's frame the same way as the player's.
pub fn town_party(mates: &[Body], translation: [f64; 3], origin: [f64; 3]) -> Vec<Body> {
    mates
        .iter()
        .map(|m| {
            let l = town_local([m.x, 0.0, m.y], translation, origin);
            Body { x: l[0], y: l[2], ..m.clone() }
        })
        .collect()
}

/// What the M key does outdoors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TownKey {
    Nothing,
    /// Open the town's map (the caller also asks the town's homes and traders).
    Open,
}

/// `toggleExteriorAutomap`: nothing while a talk overlay stands, in the wild (the pixel carries no built location) or
/// before the window's skin is ready.
pub fn toggle_exterior_automap(overlay_active: bool, in_town: bool, door_ready: bool) -> TownKey {
    if overlay_active || !in_town || !door_ready {
        TownKey::Nothing
    } else {
        TownKey::Open
    }
}

/// `travelTown`: whether the travel key's window holds this town's streets too (then it opens on the world sheet,
/// the streets one tab away). Only outdoors in a town; indoors, in a dungeon or in the wild it is the bay alone.
pub fn travel_town(exterior: bool, in_town: bool) -> bool {
    exterior && in_town
}

/// What the homes service answers for a building (`onlineHomes.homeAt`).
#[derive(Debug, Clone, PartialEq)]
pub struct HomeAt {
    pub own: bool,
    pub vendor: bool,
    pub owner: String,
}

/// `homeAt`'s marks: a trader's waypoint names its house and is a vendor's (never the player's own); a trader's
/// house not mine is inked blue as a vendor's.
pub fn home_at_mark(h: HomeAt, waypoint: bool, vendor_house: bool, waypoint_owner: Option<&str>) -> HomeAt {
    if waypoint {
        let who = if h.owner.is_empty() { waypoint_owner.unwrap_or("a trader") } else { h.owner.as_str() };
        return HomeAt { own: false, vendor: true, owner: format!("Trader waypoint - {who}") };
    }
    if !h.own && vendor_house {
        return HomeAt { vendor: true, ..h };
    }
    h
}

/// A home row for the sheet from a building key and its mark.
pub fn home_row(key: i64, h: &HomeAt, label: String) -> HomeRow {
    HomeRow { key, own: h.own, vendor: h.vendor, label }
}

/// `townHomesVersion`: one number that changes when the homes, the waypoint or the traders' houses change, so the
/// sheet repaints.
pub fn town_homes_version(homes: f64, waypoint: f64, vendor_houses: f64) -> f64 {
    homes + waypoint * 100_000.0 + vendor_houses * 1e10
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_and_the_frame() {
        assert_eq!(toggle_exterior_automap(false, true, true), TownKey::Open);
        assert_eq!(toggle_exterior_automap(true, true, true), TownKey::Nothing);
        assert_eq!(toggle_exterior_automap(false, false, true), TownKey::Nothing);
        assert_eq!(toggle_exterior_automap(false, true, false), TownKey::Nothing);
        assert!(travel_town(true, true) && !travel_town(false, true) && !travel_town(true, false));
        let l = town_local([110.0, 5.0, 220.0], [100.0, 0.0, 200.0], [2.0, 1.0, 4.0]);
        assert_eq!(l, [8.0, 4.0, 16.0]);
        let (x, y, yaw) = town_player(l, 0.5);
        assert!((x * WORLD_PER_PX - 8.0).abs() < 1e-9 && (y * WORLD_PER_PX - 16.0).abs() < 1e-9 && yaw == 0.5);
        let p = town_party(
            &[Body { x: 103.0, y: 210.0, yaw: 1.0, name: "Ana".into() }],
            [100.0, 0.0, 200.0],
            [1.0, 0.0, 2.0],
        );
        assert_eq!((p[0].x, p[0].y, p[0].name.as_str()), (2.0, 8.0, "Ana"));
    }

    #[test]
    fn trader_marks() {
        let mine = HomeAt { own: true, vendor: false, owner: "Me".into() };
        let w = home_at_mark(mine.clone(), true, false, None);
        assert_eq!(w, HomeAt { own: false, vendor: true, owner: "Trader waypoint - Me".into() });
        assert!(!home_at_mark(mine.clone(), false, true, None).vendor, "my own house stays mine");
        let theirs = HomeAt { own: false, vendor: false, owner: "Bo".into() };
        assert!(home_at_mark(theirs, false, true, None).vendor);
        assert_eq!(town_homes_version(3.0, 2.0, 1.0), 3.0 + 200_000.0 + 1e10);
        assert_eq!(home_row(7, &mine, "Home".into()).key, 7);
    }
}
