//! The Sky-Ketch's online link on this screen (src/scenes/ketch/ketchClient.js): the ride up (`board`'s checks, the
//! crew's ship and its room `kt:<voyage>.<owner>`), the room's words folded by dfo-events' [`KetchLink`], the ways
//! the room walks me out (its socket's terminal close, a ship never heard, the voyage's end), and the voyage as the
//! deck host reads it (hosts/combat/fight.rs `FightFeed::ketch`). The relay decides; this only asks and shows.

use dfo_events::ketch::law::{ketch_boards, ketch_room_key, ketch_theatre_of, ketch_voyage_at, ketch_voyage_of};
use dfo_events::ketch::link::KetchLink;
use dfo_events::ketch::words::{ketch_city, ketch_refusal, kt_station_word, kt_word, KT_REFUSE_WORDS};
use dfo_hosts::ketch::client::{ketch_ship_choice, ketch_ship_kept, ketch_ship_unheard, text, Kept, ShipAsk};
use dfo_hosts::ketch::deck::{Cells, DeckState, WardenView};
use serde_json::Value;

/// After the step aboard, how long a terminal close is still the door's, not mine (ketchClient.js aboardFrame).
const DOOR_CLOSE_MS: f64 = 1500.0;

fn refuse(key: &str) -> String {
    KT_REFUSE_WORDS.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| v).to_string()
}

/// What `board`'s checks read: the relay's link, me, my party and the ship kept this voyage.
pub struct BoardAsk<'a> {
    /// The relay's socket is open, and its welcome said it keeps a crew's ship (`ktOk`) and a station's past the Bay.
    pub open: bool,
    pub kt_ok: bool,
    pub theatres_ok: bool,
    /// My account (`account.me()`), my health above nothing, my party's leader and id.
    pub me: Option<&'a str>,
    pub alive: bool,
    pub leader: Option<&'a str>,
    pub party: Option<&'a str>,
    pub kept: Option<&'a Kept>,
}

/// The ship a ride up joins: its voyage, its owner's digest and its room.
#[derive(Clone, Debug, PartialEq)]
pub struct Ship {
    pub n: f64,
    pub owner: String,
    pub room: String,
}

/// ketchClient.js `board`'s checks, in its order, for station `theatre` at `now` (relay ms): the ship to ride up to,
/// or the line said instead (None: refused without a word, as a dead player is). `owner_of` is instanceOwnerOf.
pub fn board_check(
    theatre: f64,
    now: f64,
    a: &BoardAsk,
    owner_of: impl Fn(&str) -> Option<String>,
) -> Result<Ship, Option<String>> {
    let v = ketch_voyage_at(now, theatre);
    if !a.open {
        return Err(Some(refuse("offline")));
    }
    if !a.kt_ok || (theatre != 0.0 && !a.theatres_ok) {
        return Err(Some(text::OLDER.into()));
    }
    if v.phase != Some("docked") || !ketch_boards(v.n, now) {
        return Err(Some(if v.phase == Some("departing") {
            refuse("closed")
        } else {
            kt_station_word("away", theatre)
        }));
    }
    let Some(mine) = a.me else { return Err(Some(text::SIGN_IN.into())) };
    if !a.alive {
        return Err(None);
    }
    let owner = match ketch_ship_choice(v.n, mine, a.leader, a.kept, a.party) {
        ShipAsk::Owner(o) => Some(o),
        ShipAsk::Captain(c) => owner_of(&c),
    };
    let room = owner.as_deref().and_then(|o| ketch_room_key(v.n, o));
    match (owner, room) {
        (Some(owner), Some(room)) => Ok(Ship { n: v.n, owner, room }),
        _ => Err(Some(refuse("busy"))),
    }
}

/// KT_CLIENT_TEXT.awayAt: the Bay's own line, or a station's city's.
fn away_at(theatre: f64) -> String {
    text::away_at((theatre != 0.0).then(|| ketch_city(theatre)))
}

/// The relay's socket as the aboard frame reads it.
pub struct Socket<'a> {
    pub open: bool,
    pub terminal: bool,
    pub error: Option<&'a str>,
}

/// The ship I stand on, and when I stepped aboard (wall ms).
#[derive(Clone, Debug)]
struct Aboard {
    ship: Ship,
    at: f64,
}

/// The Ketch's client half on this screen: the link to my ship's room, and the ship kept this voyage.
#[derive(Default)]
pub struct KetchClient {
    link: KetchLink,
    aboard: Option<Aboard>,
    kept: Option<Kept>,
    /// The room's receipts (`rcpt`) heard, waiting for the account service.
    pub receipts: Vec<Value>,
}

impl KetchClient {
    /// The ship kept this voyage (`keptShip`: this run's).
    pub fn kept(&self) -> Option<&Kept> {
        self.kept.as_ref()
    }

    /// The ship I stand on, if any.
    pub fn ship(&self) -> Option<&Ship> {
        self.aboard.as_ref().map(|a| &a.ship)
    }

    /// The ride up landed (`enterKetch` stood me on her at wall ms `at`): a fresh link, as `frame`'s step aboard.
    pub fn boarded(&mut self, ship: Ship, at: f64) {
        self.link.leave();
        self.aboard = Some(Aboard { ship, at });
    }

    /// Down from the ship: the link let go (`offShip`).
    pub fn left(&mut self) {
        self.aboard = None;
        self.link.leave();
    }

    /// A word from my ship's room (net/online.js onKetch), heard at `now` (relay ms): a receipt kept, the count's
    /// fall of me walks me down, else folded while aboard. Lines go to `say`; true when the room walked me down.
    // shortcut: the fall lies down first for a crewmate's Resurrect (lieDown, `rez`) in the JS; here the count's fall
    // walks me down at once. Upgrade with the deck's death save once the made level stands the player.
    pub fn word(
        &mut self,
        w: &Value,
        now: f64,
        me: Option<&str>,
        party: Option<&str>,
        say: &mut dyn FnMut(String),
    ) -> bool {
        match w.get("k").and_then(Value::as_str) {
            Some("rcpt") => {
                self.receipts.extend(w.get("r").cloned());
                return false;
            }
            Some("bd") => return self.aboard.is_some(),
            _ => {}
        }
        let Some(a) = &self.aboard else { return false };
        if let Some(k) = ketch_ship_kept(w, me, Some((a.ship.n, a.ship.owner.as_str())), party) {
            self.kept = Some(k);
        }
        self.link.word(w, now, say);
        false
    }

    /// One frame aboard (ketchClient.js aboardFrame's ways out) at `now` (relay ms) and `wall` (ms): the line to walk
    /// me down with, or None to stay.
    pub fn frame(&mut self, now: f64, wall: f64, sock: &Socket) -> Option<String> {
        let a = self.aboard.as_ref()?;
        let theatre = ketch_theatre_of(a.ship.n);
        if sock.terminal && !sock.open && wall - a.at > DOOR_CLOSE_MS {
            if sock.error.is_some_and(|e| ketch_refusal(e) == refuse("crew")) {
                self.kept = None;
            }
            return Some(sock.error.map_or_else(|| away_at(theatre), ketch_refusal));
        }
        let n = self.link.state().get("n").and_then(Value::as_f64);
        if ketch_ship_unheard(n, wall - a.at) {
            return Some(refuse("busy"));
        }
        (now >= ketch_voyage_of(a.ship.n).end_at).then(|| away_at(theatre))
    }

    /// The voyage as the deck host reads it while I stand aboard (None: not aboard; Some(None): the Watch, nothing
    /// heard yet).
    pub fn deck(&self) -> Option<Option<DeckState>> {
        self.aboard.as_ref().map(|_| deck_state(self.link.state()))
    }

    /// The step down's line (`kt:down`): her own station's fields.
    pub fn lowered(&self) -> String {
        kt_station_word("lowered", self.ship().map_or(0.0, |s| ketch_theatre_of(s.n)))
    }

    /// The line said on the way up.
    pub fn boarding() -> &'static str {
        kt_word("boarding")
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn ints(v: &Value) -> Vec<i64> {
    v.as_array().map_or(Vec::new(), |a| a.iter().map(|x| x.as_f64().unwrap_or(0.0) as i64).collect())
}
fn rows<const N: usize>(v: &Value, missing: f64) -> Vec<[f64; N]> {
    v.as_array()
        .map_or(Vec::new(), |a| a.iter().map(|r| std::array::from_fn(|i| r.get(i).map_or(missing, f))).collect())
}

/// The link's state (ketchLink.js `state()`) as the deck host reads it: null `cl`/`ws` stay None; the empty ship
/// (`n` -1, nothing heard) is the Watch.
fn deck_state(v: &Value) -> Option<DeckState> {
    if v.get("n").and_then(Value::as_f64).is_none_or(|n| n < 0.0) {
        return None;
    }
    let (cl, ws) = (&v["cl"], &v["ws"]);
    Some(DeckState {
        sg: f(&v["sg"]) as i64,
        cl: (!cl.is_null()).then(|| Cells {
            cr: ints(&cl["cr"]),
            br: ints(&cl["br"]),
            sk: ints(&cl["sk"]),
            lo: rows(&cl["lo"], 0.0),
            bk: f(&cl["bk"]),
            nd: f(&cl["nd"]),
        }),
        ws: (!ws.is_null()).then(|| WardenView {
            ph: f(&ws["ph"]) as i64,
            sec: rows(&ws["sec"], 0.0),
            rs: ints(&ws["rs"]),
            ward: ws["ward"].as_bool().unwrap_or(false),
            fk: (!ws["fk"].is_null()).then(|| rows(&ws["fk"]["c"], 1.0)),
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The first voyage of the Bay's lane docked at a moment it boards.
    fn docked() -> (f64, f64) {
        let mut t = 0.0;
        loop {
            let v = ketch_voyage_at(t, 0.0);
            if v.phase == Some("docked") && ketch_boards(v.n, t) {
                return (t, v.n);
            }
            t += 60_000.0;
        }
    }

    fn ask<'a>(me: Option<&'a str>) -> BoardAsk<'a> {
        BoardAsk { open: true, kt_ok: true, theatres_ok: false, me, alive: true, leader: None, party: None, kept: None }
    }

    fn digest(a: &str) -> Option<String> {
        Some(format!("{:0>16}", a.len()))
    }

    #[test]
    fn a_docked_ship_takes_me_up_to_my_own_room() {
        let (t, n) = docked();
        let s = board_check(0.0, t, &ask(Some("acct-one")), digest).expect("boards");
        assert_eq!(s.n, n);
        assert_eq!(s.room, ketch_room_key(n, &s.owner).unwrap());
        assert!(s.room.starts_with("kt:"));
    }

    #[test]
    fn the_checks_refuse_in_the_js_order() {
        let (t, _) = docked();
        let off = BoardAsk { open: false, ..ask(None) };
        assert_eq!(board_check(0.0, t, &off, digest), Err(Some(refuse("offline"))));
        let old = BoardAsk { kt_ok: false, ..ask(None) };
        assert_eq!(board_check(0.0, t, &old, digest), Err(Some(text::OLDER.into())));
        // a station past the Bay on a relay that keeps none
        assert_eq!(board_check(3.0, t, &ask(None), digest), Err(Some(text::OLDER.into())));
        assert_eq!(board_check(0.0, t, &ask(None), digest), Err(Some(text::SIGN_IN.into())));
        let dead = BoardAsk { alive: false, ..ask(Some("acct-one")) };
        assert_eq!(board_check(0.0, t, &dead, digest), Err(None));
        assert_eq!(board_check(0.0, t, &ask(Some("acct-one")), |_| None), Err(Some(refuse("busy"))));
    }

    #[test]
    fn away_she_is_not_boarded() {
        let mut t = 0.0;
        while ketch_voyage_at(t, 0.0).phase != Some("away") {
            t += 60_000.0;
        }
        assert_eq!(board_check(0.0, t, &ask(Some("a")), digest), Err(Some(kt_station_word("away", 0.0))));
    }

    #[test]
    fn a_led_party_rides_up_to_its_leaders_ship() {
        let (t, _) = docked();
        let a = BoardAsk { leader: Some("lead-acct"), ..ask(Some("me-acct")) };
        let s = board_check(0.0, t, &a, |c| (c == "lead-acct").then(|| "ab".repeat(8))).unwrap();
        assert_eq!(s.owner, "ab".repeat(8));
    }

    #[test]
    fn aboard_the_rooms_words_set_the_deck_and_a_silent_ship_walks_me_down() {
        let (t, n) = docked();
        let mut k = KetchClient::default();
        assert_eq!(k.deck(), None, "not aboard: no deck");
        let ship = board_check(0.0, t, &ask(Some("acct-one")), digest).unwrap();
        k.boarded(ship.clone(), 1000.0);
        assert_eq!(k.deck(), Some(None), "aboard, nothing heard: the Watch");
        let sock = Socket { open: true, terminal: false, error: None };
        assert_eq!(k.frame(t, 2000.0, &sock), None);
        let st = json!({ "k": "st", "n": n, "sg": 1, "cr": [["acct-one", "Me"]] });
        let mut said = Vec::new();
        assert!(!k.word(&st, t, Some("acct-one"), None, &mut |s| said.push(s)));
        assert!(k.deck().flatten().is_some(), "the ship's state reaches the deck: {:?}", k.link.state());
        assert_eq!(k.kept().map(|kp| kp.o.clone()), Some(ship.owner.clone()), "the crew's ship kept");
        // a refusal at the door after the step aboard
        let shut = Socket { open: false, terminal: true, error: Some("full-not-a-word") };
        assert_eq!(k.frame(t, 4000.0, &shut).as_deref(), Some("full-not-a-word"));
        // never heard past the door's time
        let mut quiet = KetchClient::default();
        quiet.boarded(ship, 0.0);
        assert_eq!(quiet.frame(t, 30_000.0, &sock), Some(refuse("busy")));
        // the voyage's end
        assert_eq!(k.frame(ketch_voyage_of(n).end_at, 4000.0, &sock), Some(away_at(0.0)));
    }

    #[test]
    fn a_receipt_is_kept_and_the_count_walks_me_down_only_aboard() {
        let mut k = KetchClient::default();
        let mut no = |_: String| {};
        assert!(!k.word(&json!({ "k": "rcpt", "r": { "id": 1 } }), 0.0, None, None, &mut no));
        assert_eq!(k.receipts.len(), 1);
        assert!(!k.word(&json!({ "k": "bd" }), 0.0, None, None, &mut no));
        k.boarded(Ship { n: 1.0, owner: "0".repeat(16), room: "kt:x".into() }, 0.0);
        assert!(k.word(&json!({ "k": "bd" }), 0.0, None, None, &mut no));
    }
}
