//! An online home's placed pieces, for its trader (pkg-winrows-decor): the room's pieces read from the account
//! service (src/scenes/worldModes.js `loadHomeDecor` -> accountClient.js accountDecor.list, POST /v1/homes/decor), and
//! an Activate aimed at a `vendor` piece makes [`HostWord::VendorHome`] (worldModes.js `activateDecor` ->
//! `openHomeVendor`, the vendor `{ map: homeTownOf(b), id }`). Every other piece's press stays unported, and no piece
//! is drawn.
// shortcut: no piece is drawn and no other station, chest or bed is pressed; port the room's decor pool
// (systems/decor/decorRoom.js) when the client draws placed pieces.

use std::collections::HashSet;

use dfo_economy::vendor::VENDOR_STATION;
use serde_json::{json, Value};

use super::feed::{Answer, HostWord};
use super::lock_meet::REACH_M;

/// The screen and verb of the room's list ask (dfo-net win_hosts routes it to accountDecor.list).
pub const SCREEN: &str = "homes";
pub const VERB: &str = "decor";
/// How far off the view's line a piece's point may be (metres): a trader's half width.
const AIM_SLACK_M: f64 = 0.8;

/// One placed piece: its id, its station (None for a plain piece) and its point in the building's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub id: String,
    pub station: Option<String>,
    pub pos: [f64; 3],
}

#[derive(Default)]
pub struct HomeDecor {
    /// The room stood in: (homeTownOf, the building's key), None out of a building.
    room: Option<(u32, u32)>,
    pub pieces: Vec<Piece>,
    /// The player's own homes, as (map, building key), from the homes' `mine` answer (onlineHomes.js `own`).
    mine: HashSet<(u32, u32)>,
    /// The room's owner and whether it is the player's, as the homes book read it on arrival.
    owner: String,
    own_home: bool,
    /// The words made this frame, drained into the rows.
    pub words: Vec<HostWord>,
}

/// The room a relay room key names (worldrules interior_location_key `interior:m<map>.<key>`), with no layout tag.
// shortcut: a layout-tagged key (a layout mod's town) is read with its tag; untag it when the client serves layouts.
pub fn room_of_key(key: &str) -> Option<(u32, u32)> {
    let (m, k) = key.strip_prefix("interior:m")?.split_once('.')?;
    Some((m.parse().ok()?, k.parse().ok()?))
}

impl HomeDecor {
    /// A step into a room (or out, None): its pieces forgotten, and the list asked for a building's room
    /// (`loadHomeDecor`'s ask; the service answers an empty list for a building that is no home).
    /// `home` is the homes book's view of the room (onlineHomes.js `homeAt`): a room that is no home asks nothing.
    pub fn arrive(&mut self, room: Option<(u32, u32)>, home: Option<&Value>) -> Option<dfo_intent::Intent> {
        if room == self.room {
            return None;
        }
        (self.room, self.pieces) = (room, Vec::new());
        self.owner = home.and_then(|h| h["owner"].as_str()).unwrap_or_default().to_string();
        self.own_home = home.is_some_and(|h| h["own"] == true);
        let (m, k) = room?;
        home?;
        Some(super::ask(SCREEN, VERB, &[&m.to_string(), &k.to_string()]))
    }

    /// The service's answers: the room's list stood (`stand`: decorLaw.js decorPieceOf per row), and the homes'
    /// `mine` list kept for `own`.
    pub fn heard(&mut self, answers: &[Answer]) {
        for a in answers.iter().filter(|a| a.screen == SCREEN) {
            let data = a.reply.get("data").unwrap_or(&a.reply);
            if a.verb == "sweepGone" {
                let homes = data["homes"].as_array().into_iter().flatten();
                self.mine = homes.filter_map(|h| Some((u32_of(&h["mapId"])?, u32_of(&h["buildingKey"])?))).collect();
                continue;
            }
            if a.verb != VERB {
                continue;
            }
            let room = (u32_of(&data["mapId"]), u32_of(&data["buildingKey"]));
            if (room.0, room.1) != (self.room.map(|r| r.0), self.room.map(|r| r.1)) {
                continue;
            }
            let rows = data["pieces"].as_array().into_iter().flatten();
            self.pieces = rows.filter_map(|r| piece_of(dfo_tail::decor::law::decor_piece_of(Some(r))?)).collect();
        }
    }

    /// The piece the view aims at within reach: the nearest along the line (lock_meet.rs `aimed`'s rule).
    pub fn aimed(&self, eye: [f64; 3], dir: [f64; 3]) -> Option<&Piece> {
        // a piece's point is its base: the height is let go, only the floor's spread is aimed
        let hit = |p: &&Piece, e, d| super::aim::floor_point(p.pos, e, d, AIM_SLACK_M);
        super::aim::nearest(eye, dir, &self.pieces, REACH_M, hit).map(|(i, _)| &self.pieces[i])
    }

    /// An Activate (`activateDecor`): a trader aimed at opens its stall (`openHomeVendor`). True when a piece took it.
    // CLIENT-DECIDES: the aimed piece is the client's pick; the stall's stock and every buy are the service's.
    pub fn activate(&mut self, eye: [f64; 3], dir: [f64; 3]) -> bool {
        let Some((map, key)) = self.room else { return false };
        let Some(p) = self.aimed(eye, dir) else { return false };
        if p.station.as_deref() != Some(VENDOR_STATION) {
            return false;
        }
        let vendor = json!({ "map": map, "id": p.id }).to_string();
        let own = self.own_home || self.mine.contains(&(map, key));
        // interiorHome.owner, the homes book's: a visitor's stall names its owner, the owner's own names none
        let owner = if own { String::new() } else { self.owner.clone() };
        self.words.push(HostWord::VendorHome { vendor, own, owner });
        true
    }
}

impl HomeDecor {
    /// One Activate, one stall: a stall word the interior host's own decor ray already made for this press (its placed
    /// pieces, hosts/interior press_decor) stands for it, and the aim is not asked again; else `activate` runs.
    pub fn press(&mut self, routed: Vec<HostWord>, eye: [f64; 3], dir: [f64; 3], pressed: bool) {
        match routed.into_iter().next() {
            Some(w) => self.words.push(w),
            None if pressed => _ = self.activate(eye, dir),
            None => {}
        }
    }
}

fn u32_of(v: &Value) -> Option<u32> {
    v.as_f64().filter(|n| n.is_finite() && *n > 0.0).map(|n| n as u32)
}

fn piece_of(p: Value) -> Option<Piece> {
    let pos = p["pos"].as_array()?;
    let at = |i: usize| pos.get(i).and_then(Value::as_f64);
    Some(Piece {
        id: p["id"].as_str()?.to_string(),
        station: p["station"].as_str().map(str::to_owned),
        pos: [at(0)?, at(1)?, at(2)?],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(verb: &str, data: Value) -> Answer {
        Answer {
            screen: SCREEN.into(),
            verb: verb.into(),
            args: Vec::new(),
            reply: json!({ "ok": true, "data": data }),
        }
    }

    fn row(id: &str, station: Option<&str>, pos: [f64; 3]) -> Value {
        json!({ "id": id, "model": 41000, "pos": pos, "rot": [0, 0, 0], "scale": 1, "paid": 10, "station": station })
    }

    fn stood() -> HomeDecor {
        let mut h = HomeDecor::default();
        assert!(h.arrive(Some((7, 300)), Some(&json!({ "owner": "Ana" }))).is_some());
        let pieces = json!([row("dv1", Some("vendor"), [0.0, 0.0, 2.0]), row("dc1", None, [0.0, 0.0, 1.0])]);
        h.heard(&[answer(VERB, json!({ "mapId": 7, "buildingKey": 300, "pieces": pieces }))]);
        h
    }

    #[test]
    fn a_room_asks_its_list_once() {
        let mut h = HomeDecor::default();
        assert!(h.arrive(Some((7, 301)), None).is_none(), "a room that is no home asks nothing");
        let Some(dfo_intent::Intent::Ui(a)) = h.arrive(Some((7, 300)), Some(&json!({}))) else { panic!("no ask") };
        assert_eq!(
            (a.screen.as_str(), a.verb.as_str(), a.args.clone()),
            (SCREEN, VERB, vec!["7".into(), "300".into()])
        );
        assert!(h.arrive(Some((7, 300)), Some(&json!({}))).is_none());
        assert!(h.arrive(None, None).is_none());
        assert_eq!(room_of_key("interior:m7.300"), Some((7, 300)));
        assert_eq!(room_of_key("cell:1"), None);
    }

    #[test]
    fn a_trader_aimed_at_opens_its_stall() {
        let mut h = stood();
        assert_eq!(h.pieces.len(), 2);
        // the plain piece stands nearer on the same line: it takes the press, and opens nothing
        assert!(!h.activate([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
        h.pieces.retain(|p| p.id == "dv1");
        assert!(h.activate([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]));
        let [HostWord::VendorHome { vendor, own, owner }] = &h.words[..] else { panic!("{:?}", h.words) };
        assert_eq!(serde_json::from_str::<Value>(vendor).unwrap(), json!({ "map": 7, "id": "dv1" }));
        assert!(!own);
        assert_eq!(owner, "Ana", "a visitor's stall names its owner");
    }

    #[test]
    fn one_press_gives_one_stall_word() {
        let mut h = stood();
        h.pieces.retain(|p| p.id == "dv1");
        let routed = HostWord::VendorHome { vendor: "{}".into(), own: false, owner: "Ana".into() };
        h.press(vec![routed], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], true);
        assert_eq!(h.words.len(), 1, "the host's word stands for the press");
        h.words.clear();
        h.press(Vec::new(), [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], true);
        assert_eq!(h.words.len(), 1, "with none routed, the aim opens the stall once");
    }

    #[test]
    fn out_of_reach_or_aim_nothing_opens() {
        let mut h = stood();
        assert!(!h.activate([0.0, 0.0, -3.0], [0.0, 0.0, 1.0]));
        assert!(!h.activate([2.0, 0.0, 2.0], [0.0, 0.0, 1.0]));
        assert!(!h.activate([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
        assert!(h.words.is_empty());
    }

    #[test]
    fn my_own_home_s_trader_is_mine_and_another_room_s_list_is_not_stood() {
        let mut h = stood();
        h.heard(&[answer("sweepGone", json!({ "homes": [{ "mapId": 7, "buildingKey": 300 }] }))]);
        h.pieces.retain(|p| p.id == "dv1");
        assert!(h.activate([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
        assert!(matches!(&h.words[..], [HostWord::VendorHome { own: true, .. }]));
        h.heard(&[answer(VERB, json!({ "mapId": 8, "buildingKey": 300, "pieces": [] }))]);
        assert_eq!(h.pieces.len(), 1);
    }
}
