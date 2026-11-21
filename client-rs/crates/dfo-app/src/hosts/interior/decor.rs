//! worldModes.js activateDecor and openHomeVendor: a placed piece pressed in a room. A trader opens its stall
//! (vendorHost.js openHomeVendorWindow, through the window hosts' VendorHome word); a hearth or a bed is used
//! (decorUse.js useDecorPiece); a music box, a station or a storage piece is its owner's.
//! CLIENT-DECIDES: none; the account service stocks and sells a trader's pieces and keeps a chest's.

use dfo_economy::vendor::{VENDOR_COLD_LINE, VENDOR_STATION};
use dfo_sysa::music_box::MUSIC_STATION;
use dfo_tail::decor::usage::{use_decor_piece, DecorUse};
use serde_json::{json, Value};

/// The room a piece stands in, as activateDecor reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Room {
    /// The town's map id of the building (homeTownOf), 0 for none.
    pub map_id: u32,
    /// The online home the room is (interiorHome), its `own` read for the character playing.
    pub home: Option<Value>,
    /// decorOwnerHere: the room's pieces are this character's.
    pub owner_here: bool,
}

/// What a press on a placed piece does.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// openHomeVendor's window: the VendorHome word (vendor `{ map, id }` as JSON, own, owner).
    Vendor { vendor: String, own: bool, owner: String },
    /// A line said in the HUD (the trader's cold line, whose a piece is).
    Say(String),
    /// A hearth's or a bed's own use.
    Use(DecorUse),
    /// A music box played (openMusicBox), by the piece's id.
    Music(String),
    /// A station's maker (useDecorStation), by its station word.
    Station(String),
    /// A storage piece opened: the owner's own (true) or a chest shared with this character.
    Chest { id: String, own: bool },
    /// Furniture: nothing.
    None,
}

/// homeBelongsLine.
fn belongs_line(home: &Value) -> String {
    let who = home["hall"]["name"].as_str().or(home["owner"].as_str()).unwrap_or_default();
    format!("This belongs to {who}.")
}

/// openHomeVendor: the trader's window for anyone in an online home, its cold line elsewhere.
pub fn open_home_vendor(piece: &Value, id: &str, room: &Room) -> Act {
    let map = if room.home.is_some() { room.map_id } else { 0 };
    let pid = piece["id"].as_str().unwrap_or(id);
    let Some(home) = room.home.as_ref().filter(|_| map > 0 && !pid.is_empty()) else {
        return Act::Say(VENDOR_COLD_LINE.into());
    };
    Act::Vendor {
        vendor: json!({ "map": map, "id": pid }).to_string(),
        own: home["own"] == true,
        owner: home["owner"].as_str().unwrap_or_default().into(),
    }
}

/// activateDecor: what a press on the placed piece `piece` (`id` its key) does.
// shortcut: a guild hall's board and chest, a seat hall, a caravan visit and a piece's shared grants are not fed to
// the client, so those rungs are never met; a shared chest is never offered.
pub fn activate_decor(piece: &Value, id: &str, room: &Room) -> Act {
    let station = piece["station"].as_str();
    if station == Some(VENDOR_STATION) {
        return open_home_vendor(piece, id, room);
    }
    let classic = |v: Option<&Value>| v.and_then(Value::as_f64).unwrap_or(f64::NAN);
    // the cooking station's Stores page is not in the client: a hearth or a bed is used as the room's own are
    if let Some(u) = use_decor_piece(Some(piece), &classic, &mut || false) {
        return Act::Use(u);
    }
    let pid = piece["id"].as_str().unwrap_or(id).to_string();
    if station == Some(MUSIC_STATION) {
        return Act::Music(pid);
    }
    if let Some(s) = station {
        if !room.owner_here && !room.home.as_ref().is_some_and(|h| h["mine"] == true) {
            return room.home.as_ref().map_or(Act::None, |h| Act::Say(belongs_line(h)));
        }
        return Act::Station(s.into());
    }
    if piece["storage"] != true {
        return Act::None;
    }
    if !room.owner_here {
        return room.home.as_ref().map_or(Act::None, |h| Act::Say(belongs_line(h)));
    }
    Act::Chest { id: pid, own: true }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trader_opens_its_stall_in_a_home_and_says_its_cold_line_elsewhere() {
        let trader = json!({ "id": "p1", "station": "vendor" });
        let home = json!({ "owner": "Ana", "own": false });
        let room = Room { map_id: 1_500_123, home: Some(home), owner_here: false };
        assert_eq!(
            activate_decor(&trader, "k", &room),
            Act::Vendor { vendor: r#"{"map":1500123,"id":"p1"}"#.into(), own: false, owner: "Ana".into() }
        );
        assert_eq!(activate_decor(&trader, "k", &Room::default()), Act::Say(VENDOR_COLD_LINE.into()));
    }

    #[test]
    fn a_strangers_chest_and_station_are_theirs_and_mine_open() {
        let room = Room { map_id: 9, home: Some(json!({ "owner": "Ana" })), owner_here: false };
        let chest = json!({ "id": "c", "storage": true });
        assert_eq!(activate_decor(&chest, "c", &room), Act::Say("This belongs to Ana.".into()));
        let mine = Room { owner_here: true, ..room.clone() };
        assert_eq!(activate_decor(&chest, "c", &mine), Act::Chest { id: "c".into(), own: true });
        let bench = json!({ "id": "s", "station": "alchemy" });
        assert_eq!(activate_decor(&bench, "s", &mine), Act::Station("alchemy".into()));
        assert_eq!(activate_decor(&json!({ "id": "m", "station": "music" }), "m", &room), Act::Music("m".into()));
        assert_eq!(activate_decor(&json!({ "id": "t" }), "t", &room), Act::None);
    }
}
