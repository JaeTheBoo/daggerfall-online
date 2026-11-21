//! The seat at the relay's Hold'em table (src/scenes/worldModes.js openCardGame, cardSit, cardRemoteFrame,
//! cardPress, cardStand, paintCardGame): my chair asked of the room's relay, its frames laid on dfo-arena's
//! [`RemoteCardTable`], the table panel's model made each frame, and the panel's presses said back as words.
//!
//! The client decides nothing of the game: every word goes to the relay, which deals and answers with the table.

use dfo_arena::card::hud::{card_hud_model, event_line, holdem_refusal, HudIn, HudModel, HudOnline};
use dfo_arena::card::remote::RemoteCardTable;
use dfo_arena::card::session::{buy_in_range, Stakes};
use serde_json::{json, Value};

/// worldModes.js CARD_SIT_AGAIN_MS: a sit the gate or a `busy` kept is said again after this.
const SIT_AGAIN_MS: f64 = 1500.0;
/// CARD_LOOK_AGAIN_MS: a table's whole asked again after this.
const LOOK_AGAIN_MS: f64 = 2000.0;
/// FRIENDLY_CHIPS_BB: a friendly game's chips, in big blinds.
const FRIENDLY_CHIPS_BB: i64 = 100;
/// The log's last lines kept (`g.log.slice(-12)`).
const LOG_KEPT: usize = 12;

/// One seat at the relay's table.
pub struct Seated {
    pub table: i64,
    chair: i64,
    chairs: i64,
    stakes: Stakes,
    remote: Option<RemoteCardTable>,
    welcomes: u64,
    sit_at: f64,
    look_at: f64,
    log: Vec<String>,
    /// `buyin`, `playing` or `over`.
    phase: String,
    why: Option<String>,
    painted_at: f64,
}

/// Where the seated player looks from (cardSeat's eye, yaw and pitch), and the body's eye when it sat: a body that
/// moves from there stands him up (worldModes.js: whatever would move the body stands it up first).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeatView {
    pub eye: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub body: [f32; 3],
}

/// The card table host: the seat, the words due to the relay, and the stands it kept.
#[derive(Default)]
pub struct CardTable {
    pub seat: Option<Seated>,
    /// The seat's view while seated (the client's camera stands there).
    pub view: Option<SeatView>,
    /// Words for the room's table (`host.cardOnline.send`), said in order by the driver.
    pub out: Vec<Value>,
    /// Lines for the player (`say`).
    pub said: Vec<String>,
    /// cardStandsDue: tables whose stand did not go yet.
    stands_due: Vec<i64>,
}

impl CardTable {
    /// openCardGame online: a seat at the relay's table `table`, chair `chair` of `chairs`, at the tavern's stakes;
    /// the sit said at once. `my_id` the relay's id for me, `welcomes` its welcome count now.
    pub fn sit(
        &mut self,
        (table, chair, chairs): (i64, i64, i64),
        stakes: Stakes,
        my_id: &str,
        welcomes: u64,
        now: f64,
    ) {
        self.stand();
        self.stands_due.retain(|t| *t != table);
        let mut s = Seated {
            table,
            chair,
            chairs,
            stakes,
            remote: Some(RemoteCardTable::new(Some(my_id.to_string()), chair)),
            welcomes,
            sit_at: 0.0,
            look_at: 0.0,
            log: Vec::new(),
            phase: "playing".into(),
            why: None,
            painted_at: now,
        };
        self.out.push(sit_word(&mut s, now));
        self.said.push("You take a seat at the card table.".into());
        self.seat = Some(s);
    }

    /// standFromCardTable / cardStand: up from the table; the stand said (again each frame until it goes).
    pub fn stand(&mut self) {
        self.view = None;
        if let Some(s) = self.seat.take() {
            if s.remote.is_some() {
                self.stands_due.push(s.table);
            }
        }
    }

    /// cardStandsFrame and cardRemoteFrame: the stands due, then the seat's frame - `frames` the relay's Hold'em
    /// frames since the last (online.onHoldem), `welcomes` its welcome count, `now` the local clock (ms).
    pub fn frame(&mut self, frames: &[Value], welcomes: u64, now: f64) {
        for t in self.stands_due.drain(..) {
            self.out.push(json!({ "op": "stand", "table": t }));
        }
        let Some(g) = self.seat.as_mut() else { return };
        let Some(r) = g.remote.as_mut() else { return };
        for f in frames {
            // a cash-out is the stakes service's (cardOnlineFrame); another table's frame is a watcher's
            if f.get("cashout").is_some() || f.get("table").and_then(Value::as_i64) != Some(g.table) {
                continue;
            }
            r.ingest(f);
        }
        if welcomes != g.welcomes {
            g.welcomes = welcomes;
            r.resit();
            g.sit_at = now;
        }
        if !r.confirmed && r.lost.is_none() && now >= g.sit_at {
            let w = sit_word(g, now);
            self.out.push(w);
        }
        let Some(r) = g.remote.as_mut() else { return };
        if r.need_look && now >= g.look_at {
            g.look_at = now + LOOK_AGAIN_MS;
            self.out.push(json!({ "op": "look", "table": g.table }));
            r.need_look = false;
        }
        let events = r.drain();
        let names: Vec<String> = r
            .state
            .as_ref()
            .and_then(|s| s["seats"].as_array())
            .map(|a| a.iter().map(|x| x["name"].as_str().unwrap_or_default().to_string()).collect())
            .unwrap_or_default();
        let you = r.lost.as_ref().map_or(r.player_seat(), |l| l.chair);
        for e in &events {
            let line = event_line(e, &names, you);
            if !line.is_empty() {
                g.log.push(line);
            }
        }
        let cut = g.log.len().saturating_sub(LOG_KEPT);
        g.log.drain(..cut);
        if let Some(lost) = r.lost.take() {
            if lost.why == "refused" {
                let error = r.error.clone().unwrap_or_default();
                let why = holdem_refusal(&error).unwrap_or("Another player took that chair.");
                self.said.push(why.into());
                (self.seat, self.view) = (None, None); // the relay never sat me: nothing to stand from
                return;
            }
            if let Some(w) = holdem_refusal(&lost.why).filter(|_| lost.why == "other game") {
                self.said.push(w.into());
            }
            (g.phase, g.why, g.remote) = ("over".into(), Some(lost.why), None);
        }
    }

    /// cardPress at the relay's table: stand, or an act said to it. Iliac Hand, the King's Gambit, the house's packs
    /// and the regulars' game are not offered here (`iliac`, `gambit` and `regulars` off in the model).
    pub fn press(&mut self, id: &str, value: Option<i64>) {
        if id == "stand" {
            self.stand();
            return;
        }
        let Some(g) = self.seat.as_mut().filter(|g| g.remote.is_some()) else { return };
        if matches!(id, "fold" | "check" | "call" | "raise") {
            let action = if id == "raise" {
                json!({ "type": "raise", "to": value.unwrap_or(0) })
            } else {
                json!({ "type": id })
            };
            self.out.push(json!({ "op": "act", "table": g.table, "action": action }));
        }
    }

    /// paintCardGame: the panel's model now, None while not seated.
    pub fn model(&mut self, now: f64) -> Option<HudModel> {
        let g = self.seat.as_mut()?;
        g.painted_at = now;
        let r = g.remote.as_ref();
        let online = r.map(|r| HudOnline {
            waiting: r.seated() < 2 && r.state.as_ref().is_none_or(|s| s["hand"].is_null()),
            clock: (r.clock_left(now) / 1000.0).ceil(),
            error: r.error.clone(),
            regulars: Some(false),
            gold: false,
        });
        Some(card_hud_model(&HudIn {
            phase: g.phase.clone(),
            view: r.and_then(RemoteCardTable::view),
            legal: r.and_then(RemoteCardTable::legal),
            buy_in: buy_in_range((FRIENDLY_CHIPS_BB * g.stakes.bb) as f64, g.stakes.bb),
            stakes: g.stakes,
            friendly: true,
            log: g.log.clone(),
            why: g.why.clone(),
            online,
            ..HudIn::default()
        }))
    }
}

/// sitAtCardTable: a press on the room's table `i` - the nearest free seat to the body, the view moved to it, and
/// the relay's table asked for that chair. Offline, or at the gold table, the player is told why not.
// shortcut: another player's chair is not kept from the pick (`host.seatedPeers`, the wire's seat pose) and the seated
// body is not said on the wire (`modes.seatPose`); upgrade when the relay's peers carry their seat.
pub fn sit_at(
    ct: &mut CardTable,
    tables: &[crate::hosts::interior::tables::RoomTable],
    i: usize,
    body: [f32; 3],
    quality: f64,
    online: Option<&mut crate::online::OnlineWorld>,
    now: f64,
) {
    let Some(t) = tables.get(i) else { return };
    if t.gold {
        ct.said.push(GOLD_BARRED.into());
        return;
    }
    let Some(r) = online.and_then(|o| o.driver.relay.as_ref()).filter(|r| r.ok("holdem")) else {
        ct.said.push(NOT_DEALING.into());
        return;
    };
    let seats = &t.seats;
    let pick = dfo_scene::cards::tables::nearest_free_seat(seats, f64::from(body[0]), f64::from(body[2]), &[]);
    let Some(k) = pick else {
        ct.said.push("Every seat at this table is taken.".into());
        return;
    };
    let st = seats[k];
    let stakes = dfo_arena::card::session::stakes_for(quality);
    ct.sit((i as i64, k as i64, seats.len() as i64), stakes, &r.id, r.welcomes, now);
    let eye = st.eye.map(|v| v as f32);
    ct.view = Some(SeatView { eye, yaw: st.yaw as f32, pitch: st.pitch as f32, body });
}

/// CARD_GOLD_BARRED.realm, and the friendly game's absence offline.
const GOLD_BARRED: &str =
    "This table plays for gold, and only a realm character may stake at it. The green table plays for chips.";
const NOT_DEALING: &str = "Nobody is dealing at this table right now.";

/// The frame's turn online: the room's Hold'em frames in, the words out on the table's gate (`sendHoldem`), the lines
/// said. A stand the gate kept is said again next frame (cardStandsDue); any other word kept is dropped, as the JS's
/// (a sit is said again by its own wait).
pub fn tick(
    ct: &mut CardTable,
    world: &mut dfo_net::intent::NetWorld,
    driver: &mut crate::online::driver::Driver,
    now: f64,
) {
    let frames = world.take_holdem();
    let Some(relay) = driver.relay.as_mut() else { return };
    let welcomes = relay.welcomes;
    ct.frame(&frames, welcomes, now);
    let out = std::mem::take(&mut ct.out);
    for w in out {
        if !relay.send_table("holdem", &w, now) && w["op"] == "stand" {
            if let Some(t) = w["table"].as_i64() {
                ct.stands_due.push(t);
            }
        }
    }
    for line in ct.said.drain(..) {
        world.notice(&line);
    }
}

/// cardSit: my sit, said; the next said no sooner than SIT_AGAIN_MS.
fn sit_word(g: &mut Seated, now: f64) -> Value {
    g.sit_at = now + SIT_AGAIN_MS;
    json!({ "op": "sit", "table": g.table, "chair": g.chair, "chairs": g.chairs, "bb": g.stakes.bb })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seated() -> CardTable {
        let mut c = CardTable::default();
        c.sit((0, 2, 6), Stakes { sb: 1, bb: 2 }, "me", 1, 0.0);
        c
    }

    #[test]
    fn a_sit_is_said_and_said_again_while_pending() {
        let mut c = seated();
        assert_eq!(c.out[0]["op"], "sit");
        assert_eq!(c.out[0]["chair"], 2);
        c.out.clear();
        c.frame(&[], 1, 100.0);
        assert!(c.out.is_empty(), "not again before its wait");
        c.frame(&[], 1, 2000.0);
        assert_eq!(c.out.len(), 1);
        c.frame(&[], 2, 2001.0);
        assert_eq!(c.out.len(), 2, "a new socket sits again at once");
    }

    #[test]
    fn a_press_is_a_word_and_a_stand_goes_until_said() {
        let mut c = seated();
        c.out.clear();
        c.press("raise", Some(8));
        assert_eq!(c.out[0], json!({ "op": "act", "table": 0, "action": { "type": "raise", "to": 8 } }));
        c.press("stand", None);
        assert!(c.seat.is_none());
        c.frame(&[], 1, 0.0);
        assert_eq!(c.out.last().unwrap()["op"], "stand");
        assert!(c.model(0.0).is_none());
    }

    #[test]
    fn the_panel_reads_the_seat() {
        let mut c = seated();
        let m = c.model(0.0).expect("seated");
        assert!(m.title.contains("1/2"), "{}", m.title);
    }
}
