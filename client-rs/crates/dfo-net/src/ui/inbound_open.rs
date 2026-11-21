//! The open package's inbound rows: what the player-facing windows the F key and the peer menu open (the social menu,
//! src/ui/socialMenu.js; the profile card, src/ui/profileWindow.js) read from the relay's frames the session already
//! hears, and the presses on them that leave the client.
//!
//! INSPECT1 (src/scenes/world.js `inspectPeer`, `online.onCard`): the card stands at once from what the room knows (the
//! name a chat line said) and asks the peer for their card; an answer from the peer asked fills it.

use std::collections::HashMap;

use dfo_intent::UiAsk;
use dfo_ui_desk::profile::{ProfileState, ProfileView};
use serde_json::{json, Value};

use super::UiRoute;
use crate::relay::Event;

/// decorRoom.js DECOR_LIST_RETRY_MS / DECOR_LIST_RETRY_MAX_MS.
const DECOR_LIST_RETRY_MS: f64 = 2_000.0;
const DECOR_LIST_RETRY_MAX_MS: f64 = 30_000.0;

/// The names the room said and the profile asked for.
#[derive(Debug, Default)]
pub struct OpenBook {
    /// The room the decorator stands in, while it is the player's own house: its block and record (decorTool.js
    /// decorHere), set by the client each frame.
    pub decor_room: Option<(String, u32)>,
    /// The questlines on offer at the notice board, `(id, title)` (questlineOffers.js board), set by the client.
    pub lines: Vec<(String, String)>,
    /// The town's rumour rows (rumorMill.js getNewsOrRumorsForBulletinBoard), set by the client.
    pub rumour: Vec<String>,
    /// The gate's card (world.js noticeGateCard): subject and body, set by the client while the breach stands.
    pub gate_card: Option<(String, String)>,
    /// The seat tab's typed fields (seatTab.js holdingNode's Tithe number and Edict select): a stepper's press not yet
    /// applied (order line, direction), and the values chosen.
    pub seat_step: Option<(usize, i64)>,
    pub seat_tithe: Option<i64>,
    pub seat_edict: Option<String>,
    /// The reader's guild board (`accountBoard.guildRead`).
    pub guild_board: Option<Result<Value, String>>,
    /// A peer's name, by relay id, from the chat lines heard (`peerName`).
    names: HashMap<String, String>,
    /// The profile being asked for, and its card once answered (`_profileAsk`, `onCard`'s `d.card`).
    asked: Option<(String, Option<Value>)>,
    /// A door word a press asked for (`Some(None)`: the door shut), applied by the feed's fill through `set_door`.
    door: Option<Option<String>>,
    /// The town the board stands in: (region, location) names, its map id, its region index and its seat.
    pub town: Option<Town>,
    /// decorRoom.js askDecorList's next ask: (wall ms, its wait).
    decor_retry: Option<(f64, f64)>,
    /// The board's last read (`accountBoard.read`): its data, or its refusal; None while unread.
    pub board: Option<Result<Value, String>>,
    /// The writs' last read (`accountProf.writs`), as the board's.
    pub writs: Option<Result<Value, String>>,
    /// The seat's standings (`accountSeats.standings`), as the board's.
    pub standings: Option<Result<Value, String>>,
    /// The seat's works and stockpile (`accountSeats.forts`) and where the guild gives (`accountSeats.gifts`).
    pub forts: Option<Result<Value, String>>,
    pub gifts: Option<Result<Value, String>>,
    /// The last act's word (noticeWindow.js `word`): whether it went well, and the refusal named.
    pub word: Option<(bool, String)>,
    /// An act answered well: the board is read again (noticeWindow.js act: `deps.book.cached(map)`).
    pub reread: bool,
    /// Each board's seen mark, the newest `at` read (noticeBook.js markSeen), by map id.
    pub seen_at: HashMap<i64, f64>,
    /// The mark the board here had at its first read this visit (noticeWindow.js seenAtOpen); None: not read yet.
    pub seen_open: Option<Option<f64>>,
}

/// The town a board stands in (world.js openNoticeBoard's `town`, `region`, `seatHere(town.mapId)`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Town {
    pub names: (String, String),
    pub map_id: Option<i64>,
    pub region: Option<i64>,
    pub seat: Option<Value>,
}

impl OpenBook {
    /// One relay event: a chat line names its speaker; a card answers the profile asked for.
    pub fn heard(&mut self, ev: &Event) {
        match ev {
            Event::Chat(line) => {
                let id = line.get("id").and_then(Value::as_str);
                let name = line.get("name").and_then(Value::as_str).filter(|n| !n.is_empty());
                if let (Some(id), Some(name)) = (id, name) {
                    self.names.insert(id.to_string(), name.to_string());
                }
            }
            // world.js online.onCard: `if (!d?.card || _profileAsk?.peerId !== id) return;`
            Event::Feature { on: "onCard", args } => {
                let id = args.first().and_then(Value::as_str);
                let card = args.get(1).and_then(|d| d.get("card")).filter(|c| c.is_object());
                if let (Some(id), Some(card), Some((want, got))) = (id, card, self.asked.as_mut()) {
                    if want == id {
                        *got = Some(card.clone());
                    }
                }
            }
            _ => {}
        }
    }

    /// A peer's name as the room said it, else the JS's fallback (`peerName(id) ?? 'another player'`).
    pub fn name_of(&self, peer: &str) -> String {
        self.names.get(peer).cloned().unwrap_or_else(|| "another player".into())
    }

    /// A door word to open (`want_door(Some("broker"))`) or shut (None); the next feed fill sets it.
    pub fn want_door(&mut self, door: Option<&str>) {
        self.door = Some(door.map(str::to_string));
    }

    /// The door word asked since the last call, if any.
    pub fn take_door(&mut self) -> Option<Option<String>> {
        self.door.take()
    }

    /// An account answer this package reads: the board's, the writs' and the standings' reads, and the board's acts.
    pub fn heard_account(&mut self, route: &str, answer: &Value) {
        let ok = answer.get("ok") == Some(&Value::Bool(true));
        let got = || match answer.get("data") {
            Some(d) if ok => Ok(d.clone()),
            _ => Err(answer.get("error").and_then(Value::as_str).unwrap_or("offline").to_string()),
        };
        match route {
            "accountBoard.read" => self.board = Some(got()),
            "accountProf.writs" => self.writs = Some(got()),
            "accountSeats.standings" => self.standings = Some(got()),
            "accountBoard.guildRead" => self.guild_board = Some(got()),
            "accountSeats.forts" => self.forts = Some(got()),
            "accountSeats.gifts" => self.gifts = Some(got()),
            // noticeWindow.js act: the act's word, the board read afresh after one that went well
            r if r.starts_with("accountBoard.") => {
                let why = answer.get("error").and_then(Value::as_str).unwrap_or("offline");
                self.word = Some((ok, if ok { "Done.".into() } else { why.to_string() }));
                self.reread |= ok;
            }
            _ => {}
        }
    }

    /// decorRoom.js askDecorList: while the decorator is shown and its room's list has not come (`r.data.pieces`), the
    /// list is asked again, after DECOR_LIST_RETRY_MS doubling up to DECOR_LIST_RETRY_MAX_MS. The first ask is
    /// AcctBook::shown's. `wall` is the wall clock (ms).
    // shortcut: an ask still in flight (10 s wait) may be asked again; upgrade when the service's answers say which
    // ask they close.
    pub fn decor_again(&mut self, acct: &super::inbound_acct::AcctBook, wall: f64) -> Option<crate::ui::Ask> {
        let have = acct.decor.as_ref().is_some_and(|d| d.get("pieces").is_some_and(Value::is_array));
        let house = acct.house.as_ref().filter(|_| acct.shown_panel() == Some("decor") && !have);
        let Some((m, b)) = house else {
            self.decor_retry = None;
            return None;
        };
        match self.decor_retry {
            None => {
                self.decor_retry = Some((wall + DECOR_LIST_RETRY_MS, DECOR_LIST_RETRY_MS));
                None
            }
            Some((at, wait)) if wall >= at => {
                let next = (2.0 * wait).min(DECOR_LIST_RETRY_MAX_MS);
                self.decor_retry = Some((wall + next, next));
                crate::account_routes::account_decor_list(m, b, &Value::Null, &Value::Null).ok()
            }
            Some(_) => None,
        }
    }

    /// The presses of the peer menu and the profile card. None: not this package's screen.
    pub fn route(&mut self, ask: &UiAsk) -> Option<UiRoute> {
        match (ask.screen.as_str(), ask.verb.as_str()) {
            // egClient.js command: `/breach` opens the start window (askStart), `/breach board` the boards
            ("chat", "Send") => {
                let a = super::args::Args::new(&ask.args);
                let text = a.field("text", 1).unwrap_or_default().trim().to_lowercase();
                let mut words = text.split_whitespace();
                if words.next() == Some("/breach") {
                    match words.next() {
                        None => self.want_door(Some("egstart")),
                        Some("board" | "boards") => self.want_door(Some("egboard")),
                        // the in-Spire words (pick, vote, home, ...) are the breach's own
                        _ => return None,
                    }
                    return Some(UiRoute::Local("egClient.js command: the start window (askStart) or the boards"));
                }
                return None;
            }
            // the start window and the boards shut: the door ends, so the next `/breach` opens it again
            ("egstart", "Close" | "Cancel") | ("egboard", "Close") => {
                self.want_door(None);
                return None;
            }
            // seatTab.js holdingNode: the Tithe's number box and the Edict's select, stepped on the order line
            ("seat", "OrderStep") => {
                let a = super::args::Args::new(&ask.args);
                self.seat_step = a.usize("i", 0).zip(a.i64("dir", 1));
                return Some(UiRoute::Local("seatTab.js holdingNode: a typed field, kept in the draft"));
            }
            // spellMakerWindow.js buy: `bookAct(entity, 'spellMake', a)` -> realmActs.js doAct -> realmHome.js act,
            // the home's `{ t: 'do', k, a }` frame, sent by the driver down realm_session's HomeSession.
            ("spellmaker", "spellMake") => {
                return Some(match spell_make_act(&ask.args) {
                    Some(a) => UiRoute::HomeAct { k: "spellMake", a },
                    None => UiRoute::Refused,
                });
            }
            // packPicker.js pick -> marketTab.js `st.list.good = it`: the piece only fills the List form; the form's
            // own List press is what leaves the client (the market owner's route).
            ("packpick", "Pick") => {
                return Some(if ask.args.first().is_some_and(|a| !a.is_empty()) {
                    UiRoute::Local("marketTab.js List form: the picked piece (st.list.good)")
                } else {
                    UiRoute::Refused
                });
            }
            _ => {}
        }
        let peer = ask.args.first().cloned().unwrap_or_default();
        Some(match (ask.screen.as_str(), ask.verb.as_str()) {
            // world.js inspectPeer: the card asked of the peer (`online.sendCard({ to, ask: true })`)
            ("peermenu", "profile.inspect") if !peer.is_empty() => {
                self.asked = Some((peer.clone(), None));
                UiRoute::RelaySend { send: "send_directed", arg: json!(["card", { "to": peer, "ask": true }]) }
            }
            ("profile", "Close") => {
                self.asked = None;
                UiRoute::Window
            }
            _ => return None,
        })
    }

    /// The profile card asked for, as profileWindow.js `profileView` builds it (the name, the card's level, race,
    /// class, attributes and vitals once it answered).
    pub fn profile(&self) -> Option<(String, ProfileView)> {
        let (peer, card) = self.asked.as_ref()?;
        let name = self.name_of(peer);
        let mut v = ProfileView { name: name.clone(), ..ProfileView::default() };
        v.state = if card.is_some() { ProfileState::Answered } else { ProfileState::Asking };
        if let Some(c) = card {
            let worn = c.get("look");
            let s = |k: &str| worn.and_then(|w| w.get(k)).and_then(Value::as_str).map(str::to_string);
            let level = c.get("level").and_then(Value::as_i64).map(|l| format!("Level {l}"));
            v.line = [level, s("race"), s("class")].into_iter().flatten().collect::<Vec<_>>().join(" ");
            let n = |k: &str, i: usize| c.get(k).and_then(|a| a.get(i)).and_then(Value::as_i64).unwrap_or(0);
            v.attrs = c.get("attrs").filter(|a| a.is_array()).map(|_| std::array::from_fn(|i| n("attrs", i)));
            v.vitals = std::array::from_fn(|i| n("vitals", i));
        }
        Some((peer.clone(), v))
    }
}

/// spellMakerWindow.js buy's act args `{ e, r, l, m, c, f }` (src/net/realm/actKinds.js spellMake) from the
/// spell maker's ask `[rows JSON, r, l, name, icon]`. None when they do not read. `f` is 1: the price factor is the
/// realm's (CLIENT-DECIDES: the client never names a price).
pub fn spell_make_act(args: &[String]) -> Option<Value> {
    let [rows, r, l, m, c] = args else { return None };
    let e: Value = serde_json::from_str(rows).ok()?;
    let n = e.as_array()?.len();
    let r: i64 = r.parse().ok().filter(|v| (0..=4).contains(v))?;
    let l: i64 = l.parse().ok().filter(|v| (0..=4).contains(v))?;
    let c: i64 = c.parse().ok()?;
    if !(1..=3).contains(&n) || m.trim().is_empty() {
        return None;
    }
    // realmActs.js doAct: a money act carries its own id (`i: actIdOf()`, 16 hex), which the home's shape asks
    // (actKinds.js money); without it the home answers `shape` // pkg-panels-open
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).ok()?;
    let i: String = b.iter().map(|x| format!("{x:02x}")).collect();
    Some(json!({ "e": e, "r": r, "l": l, "m": m.trim(), "c": c, "f": 1, "i": i }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_maker_and_picker_presses_route() {
        let mut b = OpenBook::default();
        let args = ["[[1,0,1,1]]", "2", "0", "Bolt", "3"].map(String::from).to_vec();
        let a = spell_make_act(&args).unwrap();
        assert_eq!(a["m"], "Bolt");
        assert!(a["i"].as_str().is_some_and(|i| i.len() == 16 && i.bytes().all(|c| c.is_ascii_hexdigit())));
        let ask = UiAsk { screen: "spellmaker".into(), verb: "spellMake".into(), args };
        assert!(matches!(b.route(&ask), Some(UiRoute::HomeAct { k: "spellMake", .. })));
        let pick = UiAsk { screen: "packpick".into(), verb: "Pick".into(), args: vec!["7".into()] };
        assert!(matches!(b.route(&pick), Some(UiRoute::Local(_))));
    }

    #[test]
    fn an_inspect_asks_the_card_and_its_answer_fills_the_profile() {
        let mut b = OpenBook::default();
        b.heard(&Event::Chat(json!({"id": "p1", "name": "Traveller", "text": "hi"})));
        let ask = UiAsk { screen: "peermenu".into(), verb: "profile.inspect".into(), args: vec!["p1".into()] };
        assert!(matches!(b.route(&ask), Some(UiRoute::RelaySend { send: "send_directed", .. })));
        assert_eq!(b.profile().unwrap().1.state, ProfileState::Asking);
        // another's answer is not drawn
        b.heard(&Event::Feature { on: "onCard", args: vec![json!("p2"), json!({"card": {"level": 3}})] });
        assert_eq!(b.profile().unwrap().1.state, ProfileState::Asking);
        let card = json!({"card": {"level": 12, "look": {"race": "Breton", "class": "Mage"}, "attrs": [1,2,3,4,5,6,7,8], "vitals": [9,10,11]}});
        b.heard(&Event::Feature { on: "onCard", args: vec![json!("p1"), card] });
        let (peer, v) = b.profile().unwrap();
        assert_eq!((peer.as_str(), v.name.as_str(), v.line.as_str()), ("p1", "Traveller", "Level 12 Breton Mage"));
        assert_eq!((v.attrs, v.vitals), (Some([1, 2, 3, 4, 5, 6, 7, 8]), [9, 10, 11]));
    }
}
