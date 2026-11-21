//! The new panes' fields, read from the records the sessions hold as the JS windows read them: the classic bank's
//! labels off the character's own record (src/ui/bankWindow.js `labels`), the guild window's Ranks page off the guild's
//! view (src/ui/guild/guildRanksPage.js), the transport window's rows off the pack (src/player/mountRig.js), a house's door off
//! the town's homes answer (src/ui/homeTransferWindow.js), and the staff message box (src/net/staffMessages.js) as the world's
//! OK box.
//!
//! The potion maker, the teleport popup, the skin card, the tutorials pane and the wait page read nothing the wire
//! carries (their sources are named in the net8 report under NOT ON THE WIRE).

use dfo_economy::bank::{gold_region, validate_region};
use dfo_events::dragon::mount::has_dragon;
use dfo_items::Item;
use dfo_powers::staff::messages::{MsgOut, StaffMessage, StaffMessages};
use dfo_society::guild_law::{default_powers, GUILD_POWERS, GUILD_POWERS_EDITABLE, GUILD_RANKS_MIN, GUILD_RANK_NAMES};
use dfo_travel::clock::{date_from_classic_minutes, date_string};
use dfo_ui_cards::transport::Owned;
use dfo_ui_panes::cards::guild_ranks::RanksView;
use dfo_ui_panes::cards::home_transfer::Offer;
use dfo_ui_panes::classic::bank::BankView;
use serde_json::Value;

use crate::account::jsops::js_string;
use crate::account_routes as ar;
use crate::account_routes::Ask;
use crate::js::{number, truthy};

/// src/systems/worldTick.js `ownTimeLeftShort(until)` with the character's own clock at `own` (minutes): the time left in its
/// biggest whole unit, `now` when it has come, None for a moment that is not a number.
pub fn own_time_left_short(until: f64, own: f64) -> Option<String> {
    if !until.is_finite() {
        return None;
    }
    let left = (until - own).ceil();
    if left <= 0.0 {
        return Some("now".into());
    }
    let n = |v: f64, unit: &str| format!("{} {unit}{}", dfo_js::num_str(v), if v == 1.0 { "" } else { "s" });
    Some(if left >= 1440.0 {
        n((left / 1440.0).floor(), "day")
    } else if left >= 60.0 {
        n((left / 60.0).floor(), "hour")
    } else {
        n(left, "minute")
    })
}

/// src/scenes/worldModes.js openBank `dueDateText(minutes, { short: true })` over the record's raw `loanDueDate`: empty
/// with nothing owed, else the time left on the character's clock (`own`, None while no shared clock stands), else
/// the classic date, as offline. A moment that is no JS number (a string) has no time left: its date is said.
// `!(x > 0)` keeps the JS's NaN reading: NaN owes nothing
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn due_short(minutes: Option<&Value>, own: Option<f64>) -> String {
    let m = number(minutes);
    if !(m > 0.0) {
        return String::new();
    }
    let left = own.filter(|_| minutes.is_some_and(Value::is_number)).and_then(|o| own_time_left_short(m, o));
    match left {
        Some(left) if left == "now" => left,
        Some(left) => format!("in {left} of your time"),
        None => date_string(&date_from_classic_minutes(m)),
    }
}

/// src/ui/bankWindow.js `labels()` over the character's record `entity` at bank region `region` (any of Tamriel's 0..70;
/// the record's table answers which hold an account): the account (the Empire's online), the purse and the wagon's
/// coin, the loan and when it falls due. `own` is the character's own clock (src/systems/worldTick.js ownMinutes), None with no
/// shared clock. None where the JS throws: a region the table does not hold.
pub fn bank_view(entity: &Value, region: i64, online: bool, own: Option<f64>) -> Option<BankView> {
    let accounts = entity.get("bankAccounts").and_then(Value::as_array)?;
    let at = |r: i64| validate_region(accounts.len(), r).then(|| &accounts[r as usize]);
    let gold = at(gold_region(accounts.len(), region, online))?;
    let here = at(region)?;
    // the labels print the record's fields raw (`String(accounts[r].accountGold)`), as the wagon's `stackCount ?? 0`
    let text = |v: Option<&Value>| js_string(&v.cloned());
    let wagon = entity
        .get("wagonItems")
        .and_then(Value::as_array)
        .and_then(|w| w.iter().find(|i| i.get("group").and_then(Value::as_str) == Some("Currency")))
        .and_then(|i| i.get("stackCount"))
        .filter(|c| !c.is_null())
        .cloned()
        .unwrap_or(Value::from(0));
    let purse = dfo_js::num_str(dfo_rulesd::systems::act_place::total_gold_amount(entity));
    Some(BankView {
        account: text(gold.get("accountGold")),
        inventory: if number(Some(&wagon)) > 0.0 { format!("{purse} (+{})", text(Some(&wagon))) } else { purse },
        loan_due: text(here.get("loanTotal")),
        loan_by: due_short(here.get("loanDueDate"), own),
        has_loan: number(here.get("loanTotal")) > 0.0,
        marks: None,
    })
}

/// `Guild.arms` off the guild window's account view `v` (GuildBook's `guild`): its `heraldry` made whole and legal
/// (src/net/heraldryLaw.js heraldryOf), None for a guild with no arms or arms the law refuses.
pub fn guild_arms(v: &Value) -> Option<dfo_intent::GuildArms> {
    let h = dfo_society::guild_arms::heraldry_of(v.get("heraldry"))?;
    let s = |k: &str| h.get(k).and_then(Value::as_str).map(str::to_string);
    Some(dfo_intent::GuildArms {
        field: s("field")?,
        border: s("border")?,
        device: s("device")?,
        division: s("division"),
        field2: s("field2"),
        charge: s("charge"),
    })
}

/// src/ui/guild/guildRanksPage.js over the guild's view `v` (the account's guild answer: `ranks`, `members`, `powers`, the reader's
/// `rank`): its rank names (its own, else the defaults), how many members stand at each, the ranks beside the
/// guildmaster that hold each editable power, and whether the reader may edit (`guildMay(rank, 'renameRanks')`).
/// `busy` is the guild book's (an act is out).
pub fn ranks_view(v: &Value, busy: bool) -> RanksView {
    let names: Vec<String> = match v.get("ranks").and_then(Value::as_array) {
        Some(r) if r.len() as i64 >= GUILD_RANKS_MIN => {
            r.iter().map(|n| n.as_str().map_or_else(|| crate::js::stringify(n), str::to_string)).collect()
        }
        _ => GUILD_RANK_NAMES.iter().map(|s| s.to_string()).collect(),
    };
    let n = names.len();
    let members = v.get("members").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let counts = (0..n)
        .map(|r| members.iter().filter(|m| m.get("rank").and_then(Value::as_f64) == Some(r as f64)).count())
        .collect();
    let powers = GUILD_POWERS_EDITABLE
        .iter()
        .map(|&p| {
            let held = v.pointer(&format!("/powers/{p}")).and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
            let ranks = held
                .iter()
                .filter_map(Value::as_f64)
                .filter(|&r| r > 0.0 && r < n as f64 && r.trunc() == r)
                .map(|r| r as usize)
                .collect();
            (p.to_string(), ranks)
        })
        .collect();
    RanksView {
        id: v.get("id").map(|i| i.as_str().map_or_else(|| crate::js::stringify(i), str::to_string)).unwrap_or_default(),
        names,
        counts,
        powers,
        master: guild_may(v.get("rank"), "renameRanks", v.get("powers")),
        busy,
    }
}

/// src/net/guild/guildLaw.js `guildMay(rank, power, table)` over the view's raw table: its row, else the law's row, else none.
pub(crate) fn guild_may(rank: Option<&Value>, power: &str, table: Option<&Value>) -> bool {
    let Some(rank) = rank.and_then(Value::as_f64) else { return false };
    let has = |r: &[i64]| r.iter().any(|&x| x as f64 == rank);
    match table.filter(|t| !t.is_null()) {
        Some(t) => match t.get(power).filter(|r| !r.is_null()) {
            Some(row) => row.as_array().is_some_and(|a| a.iter().any(|x| x.as_f64() == Some(rank))),
            None => GUILD_POWERS.iter().find(|(p, _)| *p == power).is_some_and(|(_, r)| has(r)),
        },
        None => default_powers().iter().find(|(p, _)| *p == power).is_some_and(|(_, r)| has(r)),
    }
}

/// src/player/mountRig.js's transport window rows off the pack `items`: a horse, a cart and a tamed dragon held. `ship` is the
/// scene's (a ship owned and this place able to sail it). With the horse-and-cart mod on, its runtime's answer
/// (whether the team is near) replaces the horse and cart rows on the client that runs it.
pub fn transport_owned(items: &[Value], ship: bool) -> Owned {
    let pack: Vec<Item> = items.iter().filter_map(Item::from_value).collect();
    Owned {
        horse: dfo_sysa::inventory_session::has_horse(&pack),
        cart: dfo_sysa::inventory_session::has_cart(&pack),
        ship,
        dragon: has_dragon(items),
    }
}

/// A house's own door (the town's homes answer for one building): the offer this account has out (`giving`, its id
/// as text: the window only asks whether one is out) and the offer made to it, to answer. Maps to the drawing track's `home_door` field; `map_id` and `building` are the door's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HomeDoorRow {
    pub map_id: i64,
    pub building: i64,
    pub giving: Option<String>,
    pub offer: Option<Offer>,
}

/// src/ui/homeTransferWindow.js's reading of a home (`home.giving`, `home.offer`): an offer out is any truthy `giving`, an
/// offer with no id is none, its price whole and never under 0. The ids a press sends are the record's own
/// ([`crate::intent::NetWorld::home_door`] keeps it for the routes).
pub fn home_door(map_id: i64, building: i64, home: &Value) -> HomeDoorRow {
    let giving = home.get("giving").filter(|g| truthy(g)).map(|g| js_string(&Some(g.clone())));
    let offer = home.get("offer").filter(|o| o.get("id").is_some_and(truthy)).map(|o| {
        let price = number(o.get("price"));
        Offer {
            id: o
                .get("id")
                .map(|i| i.as_str().map_or_else(|| crate::js::stringify(i), str::to_string))
                .unwrap_or_default(),
            price: if price.is_finite() { price.floor().max(0.0) as u64 } else { 0 },
            keep_decor: o.get("keepDecor").is_some_and(truthy),
            keep_items: o.get("keepItems").is_some_and(truthy),
        }
    });
    HomeDoorRow { map_id, building, giving, offer }
}

/// A world box: its rows and whether it answers OK alone (a Yes/No box answers both). Maps to the drawing track's
/// `AskBox { rows, ok_only }`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AskBox {
    pub rows: Vec<String>,
    pub ok_only: bool,
}

/// src/ui/staffMessageBox.js: the box's title, its sender and its words.
pub fn staff_box(m: &StaffMessage) -> AskBox {
    AskBox { rows: vec!["Message from staff".into(), format!("From {}", m.from), m.text.clone()], ok_only: true }
}

/// src/net/staffMessages.js on the net thread: the hub's nudge in (`onStaffMessage`), the account service asked, the
/// boxes shown one at a time, the OK said back. Its requests go out at once, as `call` sends them
/// ([`StaffBox::take_asks`], answered through [`StaffBox::heard_answer`]); the Staff tab's copies as chat lines
/// ([`StaffBox::take_copies`]).
#[derive(Debug, Default)]
pub struct StaffBox {
    book: StaffMessages,
    up: Option<StaffMessage>,
    /// When the pacing wait ends (local clock, ms).
    wait_until: Option<f64>,
    asks: Vec<Ask>,
    copies: Vec<Value>,
}

impl StaffBox {
    fn run(&mut self, outs: Vec<MsgOut>, now: f64) {
        for o in outs {
            match o {
                MsgOut::Ask => self.asks.extend(ar::create_staff_messages_ask().ok()),
                MsgOut::Wait(ms) => self.wait_until = Some(now + ms),
                MsgOut::Copy(line) => self.copies.push(line),
                MsgOut::Show(m) => self.up = Some(m),
                MsgOut::SayOk(id) => self.asks.extend(ar::create_staff_messages_ok(&Value::String(id)).ok()),
            }
        }
    }

    /// The hub's nudge (`onStaffMessage`'s id). `session`: a signed-in session stands.
    pub fn heard(&mut self, mi: &Value, session: bool, now: f64) {
        let outs = self.book.heard(mi, session, now);
        self.run(outs, now);
    }

    /// Once a frame: the pacing wait, when it is over.
    pub fn tick(&mut self, session: bool, now: f64) {
        if self.wait_until.is_some_and(|t| now >= t) {
            self.wait_until = None;
            let outs = self.book.timer_fired(session, now);
            self.run(outs, now);
        }
    }

    /// The service's answer to the ask (`{ ok, data: { messages, more } }`).
    pub fn answered(&mut self, answer: &Value, session: bool, now: f64) {
        let outs = self.book.asked(answer, session, now);
        self.run(outs, now);
    }

    /// The box's OK pressed: its OK said, the next box up.
    pub fn ok(&mut self, session: bool, now: f64) -> bool {
        let Some(m) = self.up.take() else { return false };
        let outs = self.book.ok_pressed(&m.id, session);
        self.run(outs, now);
        true
    }

    /// The service took the OK.
    pub fn ok_said(&mut self, session: bool, now: f64) {
        let outs = self.book.ok_said(session, now);
        self.run(outs, now);
    }

    /// The box up now.
    pub fn ask_box(&self) -> Option<AskBox> {
        self.up.as_ref().map(staff_box)
    }

    /// The service's answer to one of [`StaffBox::take_asks`]' requests (`call`'s `{ ok, data }`, never a throw): the
    /// ask's answer read, the OK's taken. Whether it was one of the box's.
    pub fn heard_answer(&mut self, ask: &Ask, answer: &Value, session: bool, now: f64) -> bool {
        let ask_path = ar::create_staff_messages_ask().map(|a| a.path).unwrap_or_default();
        let ok_path = ar::create_staff_messages_ok(&Value::Null).map(|a| a.path).unwrap_or_default();
        if ask.path == ask_path {
            self.answered(answer, session, now);
        } else if ask.path == ok_path {
            self.ok_said(session, now);
        } else {
            return false;
        }
        true
    }

    /// The account requests owed, oldest first: sent at once, each answer handed to [`StaffBox::heard_answer`].
    pub fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }

    /// The Staff tab's copies owed (`{ text, at, system }`).
    pub fn take_copies(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.copies)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_staff_message_is_asked_shown_and_okd() {
        let mut b = StaffBox::default();
        b.heard(&json!("m1"), true, 0.0);
        assert!(matches!(b.take_asks().as_slice(), [a] if a.path == "/v1/safety/staff-messages"));
        b.answered(
            &json!({"ok": true, "data": {"messages": [{"id": "m1", "from": "Asynian", "text": "Hi"}]}}),
            true,
            1.0,
        );
        assert_eq!(b.take_copies().len(), 1);
        assert_eq!(
            b.ask_box(),
            Some(AskBox { rows: vec!["Message from staff".into(), "From Asynian".into(), "Hi".into()], ok_only: true })
        );
        assert!(b.ok(true, 2.0));
        assert!(b.ask_box().is_none());
        assert!(matches!(b.take_asks().as_slice(), [a] if a.path == "/v1/safety/staff-message-ok"));
        assert!(!b.ok(true, 3.0), "no box up");
        // a nudge inside the pacing gap waits, then asks
        b.heard(&json!("m2"), true, 4.0);
        assert!(b.take_asks().is_empty());
        b.tick(true, 5000.0);
        assert_eq!(b.take_asks().len(), 1);
    }

    #[test]
    fn the_answers_reach_the_box_by_their_request() {
        let mut b = StaffBox::default();
        b.heard(&json!("m1"), true, 0.0);
        let ask = b.take_asks().remove(0);
        let more = json!({"ok": true, "data": {"more": true, "messages": [{"id": "m1", "from": "A", "text": "Hi"}]}});
        assert!(b.heard_answer(&ask, &more, true, 10_000.0));
        assert!(b.ask_box().is_some());
        assert!(b.ok(true, 10_001.0));
        let ok = b.take_asks().remove(0);
        // the last box OK'd and its OK in: the ones past the answer's bound asked
        assert!(b.heard_answer(&ok, &json!({"ok": true}), true, 20_000.0));
        assert!(matches!(b.take_asks().as_slice(), [a] if a.path == "/v1/safety/staff-messages"));
        let other = ar::create_staff_messages_ask().map(|mut a| {
            a.path = "/v1/mail/send".into();
            a
        });
        assert!(!b.heard_answer(&other.unwrap(), &json!({"ok": true}), true, 0.0));
    }

    #[test]
    fn the_bank_prints_the_record_raw() {
        let entity = |a: Value, wagon: Value| {
            let mut accounts = vec![json!({}); 62];
            accounts[5] = a;
            json!({"goldPieces": 120, "bankAccounts": accounts, "wagonItems": [{"group": "Currency", "stackCount": wagon}]})
        };
        let v = bank_view(&entity(json!({"loanTotal": 3}), json!("5")), 5, false, Some(0.0)).unwrap();
        assert_eq!(v.account, "undefined");
        assert_eq!(v.inventory, "120 (+5)");
        assert_eq!(v.loan_due, "3");
        // a due date that is no number has no time left: the classic date
        let date = due_short(Some(&json!("600100")), Some(600_000.0));
        assert!(!date.is_empty() && !date.starts_with("in "), "{date}");
        assert_eq!(date, due_short(Some(&json!(600_100)), None));
        assert_eq!(due_short(Some(&json!(600_100)), Some(600_000.0)), "in 1 hour of your time");
        assert_eq!(due_short(None, Some(0.0)), "");
    }

    #[test]
    fn a_home_door_reads_its_offers() {
        let d = home_door(7, 3, &json!({"giving": "g1", "offer": {"id": "o1", "price": "12.9", "keepDecor": 1}}));
        assert_eq!(d.giving.as_deref(), Some("g1"));
        assert_eq!(d.offer, Some(Offer { id: "o1".into(), price: 12, keep_decor: true, keep_items: false }));
        assert_eq!(home_door(7, 3, &json!({"offer": {"id": "", "price": 5}})).offer, None);
        assert_eq!(home_door(7, 3, &json!({"offer": {"id": "o", "price": -5}})).offer.map(|o| o.price), Some(0));
        assert_eq!(home_door(7, 3, &json!({"giving": 7})).giving.as_deref(), Some("7"), "any truthy giving is out");
        assert_eq!(home_door(7, 3, &json!({"giving": 0})).giving, None);
    }

    #[test]
    fn the_ranks_page_reads_the_guild() {
        let v = json!({
            "id": "g9", "rank": 1, "ranks": ["A", "B", "C", "D", "E"],
            "members": [{"rank": 0}, {"rank": 4}, {"rank": 4}],
            "powers": {"invite": [0, 1, 4, 9], "renameRanks": [0, 1]},
        });
        let r = ranks_view(&v, true);
        assert_eq!(r.names.len(), 5);
        assert_eq!(r.counts, vec![1, 0, 0, 0, 2]);
        assert_eq!(r.powers[0], ("invite".to_string(), vec![1, 4]));
        assert_eq!(r.powers[1], ("remove".to_string(), vec![]));
        assert!(r.master && r.busy);
        // the law's row where the guild's table has none, the defaults with no table
        let r = ranks_view(&json!({"rank": 1, "ranks": ["A"], "powers": {}}), false);
        assert_eq!(r.names, GUILD_RANK_NAMES.map(String::from).to_vec());
        assert!(!r.master);
        assert!(ranks_view(&json!({"rank": 0}), false).master);
    }
}
