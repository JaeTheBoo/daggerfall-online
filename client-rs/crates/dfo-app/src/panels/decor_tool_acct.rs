//! decorTool.js online, without its 3D ghost: the decorator's presses that the placement tool owns, answered as the
//! account service's acts (accountDecor.place, accountDecor.move, accountHomes.offerRoom, accountHomes.look).
// shortcut: no ghost and no aim. A piece is placed or moved to the floor a step in front of the player, facing the
// way the player looks (CLIENT-DECIDES); the bar's turns, lifts, pushes and sizes work on the piece last placed or
// chosen. Upgrade when the interior host draws a ghost and casts the eye's ray onto the room's surfaces.

use std::sync::Mutex;

use dfo_net::ui::inbound_acct::AcctBook;
use dfo_tail::decor::catalogue::{decor_room_entries, RoomOffer};
use dfo_tail::decor::law::{
    decor_piece_of, decor_place_of, decor_price, decor_station_name, mint_decor_id, DECOR_STATIONS,
};
use serde_json::{json, Value};

/// decorPlacer.js `DECOR_TURN_STEP`, `DECOR_RAISE_STEP`, `DECOR_NUDGE_STEP`, `DECOR_SCALE_STEP`.
const TURN_STEP: f64 = 15.0;
const RAISE_STEP: f64 = 0.05;
const NUDGE_STEP: f64 = 0.05;
const SCALE_STEP: f64 = 1.1;
/// How far in front of the feet a piece stands (CLIENT-DECIDES).
const AHEAD: f64 = 1.5;
/// homeRent.js `RENT_PRICE_FIRST`: a room's first asking price.
const RENT_PRICE_FIRST: i64 = 50;
/// decorTool.js `DECOR_DEFAULT_LIGHT`.
fn default_light() -> Value {
    json!({ "color": [1, 0.85, 0.6], "range": 6, "intensity": 1 })
}

/// Where the player stands in the room's own frame: the feet and the look's yaw (radians, `lookDir`'s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub at: [f64; 3],
    pub yaw: f64,
}

impl Pose {
    /// The host's eye and forward, through the room's frame (the inverse of interior's `piece_local`), less the eye's
    /// height.
    pub fn of(eye: [f64; 3], forward: [f64; 3], frame: Option<&[f64; 16]>, eye_h: f64) -> Pose {
        let back = |v: [f64; 3]| match frame {
            None => v,
            Some(m) => [0, 1, 2].map(|r| (0..3).map(|c| m[c * 4 + r] * v[c]).sum()),
        };
        let (mut at, f) = (back(eye), back(forward));
        at[1] -= eye_h;
        Pose { at, yaw: f[0].atan2(f[2]) }
    }
    fn ahead(&self) -> [f64; 3] {
        [self.at[0] + AHEAD * self.yaw.sin(), self.at[1], self.at[2] + AHEAD * self.yaw.cos()]
    }
}

/// The tool's own state: the station picked, the rent's price steps, the piece the bar works on.
#[derive(Debug, Default)]
pub struct Tool {
    station: usize,
    rent: Option<(usize, i64)>,
    last: Option<String>,
    seed: u64,
}

static TOOL: Mutex<Option<Tool>> = Mutex::new(None);

/// Each frame: the decorator's tool presses the account book kept, answered.
pub fn step(acct: &mut AcctBook, pose: Option<Pose>) {
    if acct.decor_tool.is_empty() {
        return;
    }
    let cat = super::decor_catalogue::catalogue();
    let mut held = TOOL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tool = held.get_or_insert_with(Tool::default);
    for ask in std::mem::take(&mut acct.decor_tool) {
        tool.press(acct, &ask, pose, cat.as_deref().map_or(&[][..], |c| &c[..]));
    }
}

fn word<'a>(ask: &'a dfo_intent::UiAsk, k: &str) -> &'a str {
    ask.args.iter().find_map(|a| a.trim().strip_prefix(k)).map(str::trim).unwrap_or("")
}

fn wrap_turn(v: f64) -> f64 {
    let w = (v + 180.0).rem_euclid(360.0) - 180.0;
    (w * 10.0).round() / 10.0
}

impl Tool {
    fn rand(&mut self) -> f64 {
        if self.seed == 0 {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos());
            self.seed = (t as u64) | 1;
        }
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 11) as f64 / (1u64 << 53) as f64
    }

    fn pieces(acct: &AcctBook) -> Vec<Value> {
        acct.decor.as_ref().and_then(|d| d.get("pieces")).and_then(Value::as_array).cloned().unwrap_or_default()
    }

    fn at(acct: &AcctBook) -> Option<Value> {
        let (m, b) = acct.house.clone()?;
        let ch = acct.character().map_or(Value::Null, |c| Value::String(c.into()));
        Some(json!({ "mapId": m, "buildingKey": b, "character": ch }))
    }

    pub fn press(&mut self, acct: &mut AcctBook, ask: &dfo_intent::UiAsk, pose: Option<Pose>, cat: &[Value]) {
        let row: Option<usize> = word(ask, "row:").parse().ok();
        match ask.verb.as_str() {
            "Act" => self.act(acct, word(ask, "mode:"), row, word(ask, "act:"), pose, cat),
            "Bar" => self.bar(acct, ask.args.first().map_or("", |a| a.trim())),
            // decorTool.js `beginBrowse` and the hotbar's sockets are the 3D tool's flight; the panel stands open
            _ => acct.said.push("Choose a piece in the list, then press Place.".into()),
        }
    }

    fn act(
        &mut self,
        acct: &mut AcctBook,
        mode: &str,
        row: Option<usize>,
        act: &str,
        pose: Option<Pose>,
        cat: &[Value],
    ) {
        let pieces = Self::pieces(acct);
        let cur = row.and_then(|r| pieces.get(r)).cloned().filter(|_| mode == "Room");
        let need_pose = matches!(act, "Place" | "Move" | "Duplicate" | "Offer");
        let Some(pose) = pose.or(if need_pose { None } else { Some(Pose { at: [0.0; 3], yaw: 0.0 }) }) else {
            acct.said.push("Stand in the room to place a piece.".into());
            return;
        };
        let yaw_deg = wrap_turn(pose.yaw.to_degrees());
        match (mode, act) {
            // decorTool.js `commit`: a catalogue piece at its price
            ("Catalogue", "Place") => {
                let room = RoomOffer::default();
                let Some(e) =
                    row.and_then(|r| decor_room_entries(cat, Some(&room), false, None).get(r).copied().cloned())
                else {
                    return;
                };
                let radius = e.get("radius").and_then(Value::as_f64).unwrap_or(0.5);
                let raw = json!({
                    "id": mint_decor_id(&mut || self.rand()), "model": e.get("model").cloned().unwrap_or(Value::Null),
                    "flat": e.get("flat").cloned().unwrap_or(Value::Null), "pos": pose.ahead(), "rot": [0, yaw_deg, 0],
                    "scale": 1, "paid": decor_price(radius, 1.0) as i64,
                });
                self.place(acct, &raw);
            }
            ("Room", "Duplicate") => {
                let Some(c) = cur else { return };
                let mut raw = c.clone();
                raw["id"] = json!(mint_decor_id(&mut || self.rand()));
                raw["pos"] = json!(pose.ahead());
                for k in ["items", "station", "storage"] {
                    if let Some(o) = raw.as_object_mut() {
                        o.shift_remove(k);
                    }
                }
                self.place(acct, &raw);
            }
            ("Room", "Move") => self.change(acct, cur, |p| p["pos"] = json!(pose.ahead())),
            ("Room", "TurnLeft" | "TurnRight") => {
                let by = if act == "TurnLeft" { -TURN_STEP } else { TURN_STEP };
                self.change(acct, cur, |p| p["rot"][1] = json!(wrap_turn(p["rot"][1].as_f64().unwrap_or(0.0) + by)));
            }
            // decorTool.js togglePiece: lit with the catalogue piece's own light or a warm lamp's; held things or not
            ("Room", "Light") => {
                let own = cur.as_ref().and_then(|c| {
                    let key = dfo_tail::decor::catalogue::decor_key(c);
                    cat.iter()
                        .find(|e| e.get("key").and_then(Value::as_str) == Some(key.as_str()))?
                        .get("light")
                        .cloned()
                });
                let lamp = own.filter(|l| !l.is_null()).unwrap_or_else(default_light);
                self.change(acct, cur, |p| p["light"] = if p["light"].is_null() { lamp } else { Value::Null });
            }
            ("Room", "Storage") => {
                if cur.as_ref().and_then(|c| c.get("items")).and_then(Value::as_array).is_some_and(|l| !l.is_empty()) {
                    return;
                }
                self.change(acct, cur, |p| p["storage"] = json!(!p["storage"].as_bool().unwrap_or(false)));
            }
            ("Room", "StationPick") => {
                self.station = (self.station + 1) % (DECOR_STATIONS.len() + 1);
                let name = DECOR_STATIONS.get(self.station).and_then(|s| decor_station_name(s)).unwrap_or("No station");
                acct.said.push(format!("Station: {name}."));
            }
            // decorTool.js setStation: the craft written on the piece (the service takes the licence)
            ("Room", "Station") => {
                let want = DECOR_STATIONS.get(self.station).map_or(Value::Null, |s| json!(s));
                self.change(acct, cur, |p| {
                    p["station"] = want;
                    p["storage"] = json!(false);
                });
            }
            ("Rent", s) if s.starts_with("RentStep(") => {
                let step: i64 = s.trim_start_matches("RentStep(").trim_end_matches(')').parse().unwrap_or(0);
                let r = row.unwrap_or(0);
                let was = match self.rent {
                    Some((at, p)) if at == r => p,
                    _ => Self::room(acct, r)
                        .and_then(|o| o.get("price").and_then(Value::as_i64))
                        .unwrap_or(RENT_PRICE_FIRST),
                };
                let price = (was + step).max(1);
                self.rent = Some((r, price));
                acct.said.push(format!("{price} gold a day."));
            }
            // decorTool.js rentAct('offer'): the room offered at the price, by where the owner stands in it
            ("Rent", "Offer") => {
                let r = row.unwrap_or(0);
                let room = Self::room(acct, r).and_then(|o| o.get("room").or(o.get("id")).cloned());
                let price = self.rent.filter(|(at, _)| *at == r).map_or(RENT_PRICE_FIRST, |(_, p)| p);
                let anchor = dfo_seats::home_rent::rent_anchor_of_room(pose.at, [0.0; 3]);
                let (Some(mut body), Some(room), Some(anchor)) = (Self::at(acct), room, anchor) else { return };
                body["room"] = room;
                body["anchor"] = json!(anchor);
                body["price"] = json!(price);
                if let Ok(a) = dfo_net::account_routes::account_homes_offer_room(&body) {
                    acct.decor_ask(a);
                }
            }
            // the painter's "The town's own": the house's look cleared
            ("Paint", "PaintOwn") => {
                let Some(mut body) = Self::at(acct) else { return };
                body["look"] = Value::Null;
                if let Ok(a) = dfo_net::account_routes::account_homes_look(&body) {
                    acct.decor_ask(a);
                }
            }
            // shortcut: the own items' set-down, the use list (Access), Rename's box and the painter's style steps are
            // not ported. Upgrade with a text box and decorItems.js decorOwnEntry.
            _ => acct.said.push("That is not ready online yet.".into()),
        }
    }

    fn room(acct: &AcctBook, row: usize) -> Option<Value> {
        acct.rooms.as_ref()?.get("rooms")?.as_array()?.get(row).cloned()
    }

    fn place(&mut self, acct: &mut AcctBook, raw: &Value) {
        let (Some(piece), Some(mut body)) = (decor_piece_of(Some(raw)), Self::at(acct)) else {
            acct.said.push("The piece could not be placed.".into());
            return;
        };
        self.last = piece.get("id").and_then(Value::as_str).map(str::to_string);
        body["piece"] = piece;
        if let Ok(a) = dfo_net::account_routes::account_decor_place(&body) {
            acct.decor_ask(a);
        }
    }

    /// decorTool.js `writeChange`: the piece's whole place written again, through `accountDecor.move`.
    fn change(&mut self, acct: &mut AcctBook, cur: Option<Value>, edit: impl FnOnce(&mut Value)) {
        let Some(mut next) = cur else { return };
        edit(&mut next);
        let (Some(piece), Some(mut body)) = (decor_piece_of(Some(&next)), Self::at(acct)) else {
            acct.said.push("The piece could not be changed.".into());
            return;
        };
        self.last = piece.get("id").and_then(Value::as_str).map(str::to_string);
        body["id"] = piece["id"].clone();
        body["place"] = decor_place_of(Some(&piece)).unwrap_or(Value::Null);
        if let Ok(a) = dfo_net::account_routes::account_decor_move(&body) {
            acct.decor_ask(a);
        }
    }

    /// The bar's turns, lifts, pushes and sizes on the piece last placed or chosen.
    fn bar(&mut self, acct: &mut AcctBook, press: &str) {
        let cur = self.last.as_ref().and_then(|id| Self::pieces(acct).into_iter().find(|p| p["id"] == json!(id)));
        let axis = |p: &mut Value, i: usize, by: f64| {
            let v = p["pos"][i].as_f64().unwrap_or(0.0) + by;
            p["pos"][i] = json!((v * 1000.0).round() / 1000.0);
        };
        match press {
            "TurnLeft" | "TurnRight" => {
                let by = if press == "TurnLeft" { -TURN_STEP } else { TURN_STEP };
                self.change(acct, cur, |p| p["rot"][1] = json!(wrap_turn(p["rot"][1].as_f64().unwrap_or(0.0) + by)));
            }
            "Raise" => self.change(acct, cur, |p| axis(p, 1, RAISE_STEP)),
            "Lower" => self.change(acct, cur, |p| axis(p, 1, -RAISE_STEP)),
            "NudgeLeft" => self.change(acct, cur, |p| axis(p, 0, -NUDGE_STEP)),
            "NudgeRight" => self.change(acct, cur, |p| axis(p, 0, NUDGE_STEP)),
            "NudgeForward" => self.change(acct, cur, |p| axis(p, 2, NUDGE_STEP)),
            "NudgeBack" => self.change(acct, cur, |p| axis(p, 2, -NUDGE_STEP)),
            "Smaller" | "Bigger" => {
                let k = if press == "Bigger" { SCALE_STEP } else { 1.0 / SCALE_STEP };
                self.change(acct, cur, |p| {
                    let s = p["scale"].as_f64().unwrap_or(1.0) * k;
                    p["scale"] = json!((s * 1000.0).round() / 1000.0);
                });
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(verb: &str, args: &[&str]) -> dfo_intent::UiAsk {
        dfo_intent::UiAsk {
            screen: "decor".into(),
            verb: verb.into(),
            args: args.iter().map(|a| a.to_string()).collect(),
        }
    }

    #[test]
    fn a_piece_is_moved_turned_and_lit_through_the_service() {
        let mut acct = AcctBook::default();
        acct.house = Some((json!(1_500_123), json!(77)));
        let id = "abcdefabcdef";
        acct.decor = Some(json!({ "pieces": [{ "id": id, "model": 41000, "flat": null, "pos": [1, 0, 1],
            "rot": [0, 170, 0], "scale": 1, "paid": 40 }] }));
        let pose = Some(Pose { at: [0.0, 0.0, 0.0], yaw: 0.0 });
        let mut t = Tool::default();
        t.press(&mut acct, &ask("Act", &["mode: Room", "row: 0", "act: Move"]), pose, &[]);
        t.press(&mut acct, &ask("Act", &["mode: Room", "row: 0", "act: TurnRight"]), pose, &[]);
        t.press(&mut acct, &ask("Act", &["mode: Room", "row: 0", "act: Light"]), pose, &[]);
        t.press(&mut acct, &ask("Bar", &["Raise"]), pose, &[]);
        let asks = acct.take_asks();
        assert_eq!(asks.len(), 4, "{:?}", acct.said);
        assert!(asks.iter().all(|a| a.route == "accountDecor.move"));
        let place = |i: usize| asks[i].body.as_ref().unwrap()["place"].clone();
        assert_eq!(place(0)["pos"][2].as_f64(), Some(1.5));
        assert_eq!(place(1)["rot"][1].as_f64(), Some(-175.0));
        assert!(place(2)["light"].is_object());
        assert_eq!(place(3)["pos"][1].as_f64(), Some(0.05));
    }

    #[test]
    fn a_duplicate_is_a_new_piece_and_a_room_is_offered_at_its_price() {
        let mut acct = AcctBook::default();
        acct.house = Some((json!(5), json!(7)));
        acct.decor = Some(json!({ "pieces": [{ "id": "abcdefabcdef", "model": 41000, "flat": null, "pos": [1, 0, 1],
            "rot": [0, 0, 0], "scale": 1, "paid": 40 }] }));
        acct.rooms = Some(json!({ "rooms": [{ "room": 2 }] }));
        let pose = Some(Pose { at: [0.0, 0.0, 0.0], yaw: 0.0 });
        let mut t = Tool::default();
        t.press(&mut acct, &ask("Act", &["mode: Room", "row: 0", "act: Duplicate"]), pose, &[]);
        t.press(&mut acct, &ask("Act", &["mode: Rent", "row: 0", "act: RentStep(10)"]), pose, &[]);
        t.press(&mut acct, &ask("Act", &["mode: Rent", "row: 0", "act: Offer"]), pose, &[]);
        let asks = acct.take_asks();
        assert_eq!(asks[0].route, "accountDecor.place");
        assert_ne!(asks[0].body.as_ref().unwrap()["piece"]["id"], json!("abcdefabcdef"));
        assert_eq!(asks.get(1).map(|a| a.route), Some("accountHomes.offerRoom"), "{:?}", acct.said);
        assert_eq!(asks[1].body.as_ref().unwrap()["price"], json!(60));
    }
}
