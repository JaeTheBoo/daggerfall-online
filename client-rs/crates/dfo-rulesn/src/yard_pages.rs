//! The shipmaster's window's pages past the ships for sale (src/scenes/shipyardHost.js `model` for the fleet, yard,
//! refits and crew pages): every ship of the player's with her worth, the shipmaster's offer and why he will not buy
//! her; the ship the shipwright, the refits and the crew hall work on, chosen from those at hand; her named hands and
//! her place for another; the day's recruits with their price and why not. The ships page is dfo-app's
//! (`hosts::combat::sea`).
//!
//! The reads are the host's, handed in per ship ([`YardShip`]): the Fleet's row and record (src/scenes/fleetHost.js
//! model, whereIs; src/systems/fleet.js fleetShip, fleetCrossed), her hold, her hands ashore and aboard, her cabin's
//! goods, the sea fight's hands and away set and shipwright's model (src/scenes/naval/navalHost.js crewHands, awayOf,
//! yardModelOf), the refits' offer (fleetHost.js offer); and the day's recruits (dfo-sysa `crew_hall::recruits_of`,
//! asked with [`serving`]) with the slots other players signed today (src/scenes/crewSignBook.js taken).
//!
//! CLIENT-DECIDES: src/scenes/shipyardHost.js:211 - the shipmaster's offer for a ship is the client's haggle
//! (shipSalePrice), and src/scenes/shipyardHost.js:278 a recruit's price (hireCharge).

use dfo_netrest::side::crew_sign::crew_sign_of;
use dfo_sysa::crew_hall::{
    crew_ashore, crew_short, enlist_plan, hire_charge, Enlist, CREW_HALL_TEXT_FIGHTING, CREW_HALL_TEXT_NO_SEA,
    CREW_HALL_TEXT_NO_SHIP,
};
use dfo_tail::yards::shipyard::{sale_refusal, ship_sale_price, ship_worth, CounterLaw, SaleAsk, Skills};
use serde_json::{json, Map, Value};

use crate::ledger::{int32, to_number, truthy};

/// The window's pages, in its tabs' order (`SHIPYARD_PAGES`).
pub const SHIPYARD_PAGES: [&str; 5] = ["ships", "fleet", "yard", "refits", "crew"];
/// Where a ship lies that the shipmaster can work on her (`AT_HAND`).
pub const AT_HAND: [&str; 3] = ["here", "sailing", "laidup"];
/// The hulls with hands aboard (src/scenes/fleetHost.js `CREWED_HULLS`).
pub const CREWED_HULLS: [f64; 3] = [2.0, 3.0, 4.0];
/// A Bard's class (src/systems/naval/navalBoarding.js `MOBILE.Bard`).
const MOBILE_BARD: f64 = 134.0;
const NO_SHIP_HERE: &str = "No ship of yours lies at this port or laid up.";
const CABIN_FULL: &str = "Empty the cabin first. Anything left in it is sold with the ship.";

/// A ship of the player's as the host reads her.
#[derive(Debug, Clone, Default)]
pub struct YardShip {
    /// The Fleet page's row (fleetHost.js model's `ships`).
    pub row: Value,
    /// Her Fleet record (fleetShip), `None` for none.
    pub rec: Option<Value>,
    /// Where she lies (whereIs): 'here', 'sailing', 'laidup', 'away', 'packed'.
    pub at: String,
    /// She stands as a boat in the world.
    pub boat: bool,
    /// The goods in her hold (holdOf), her hands ashore at the player's side (ashoreOf), the players aboard her
    /// (passengersAboard), the goods in her cabin (cabinHolds), and whether she came in through customs (fleetCrossed).
    pub hold: f64,
    pub ashore: f64,
    pub aboard: f64,
    pub cabin: f64,
    pub crossed: bool,
    /// The sea fight's hands of her boat (crewHands) and the roster places of theirs ashore (awayOf).
    pub hands: Vec<Value>,
    pub away: Vec<f64>,
    /// The shipwright's model of her (yardModelOf) and her refits' (fleetHost.js offer).
    pub yard: Option<Value>,
    pub refit: Option<Value>,
}

/// What the page reads besides the ships.
#[derive(Debug, Clone)]
pub struct YardWorld {
    /// The purse as the host gives it (read as the JS reads `deps.gold()`).
    pub gold: Value,
    pub skills: Skills,
    pub law: CounterLaw,
    /// Come Sail Away is on; the sea fight is on.
    pub sailing: bool,
    pub sea: bool,
    /// The day's recruits (recruitsOf's answer, JSON), and the hall's slots other players hold today, and whether that
    /// read is still in flight.
    pub recruits: Vec<Value>,
    pub slots: Vec<f64>,
    pub wait: Value,
}

/// The hall ids of the hands serving every crewed ship of the player's at a boat (`serving`): recruitsOf leaves them out.
pub fn serving(ships: &[YardShip], sea: bool) -> Vec<String> {
    if !sea {
        return Vec::new();
    }
    ships
        .iter()
        .filter(|s| crewed(s))
        .flat_map(|s| s.hands.iter().filter_map(|h| h.get("hall").filter(|v| truthy(Some(v))).map(js_str)))
        .collect()
}
fn js_str(v: &Value) -> String {
    crate::ledger::js_string(v)
}
fn crewed(s: &YardShip) -> bool {
    s.row.get("hull").and_then(Value::as_f64).is_some_and(|h| CREWED_HULLS.contains(&h)) && s.boat
}
fn get<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v.and_then(|v| v.get(k))
}
/// `a ?? b` of a field: a string for the page.
fn or(v: Option<&Value>, b: &str) -> Value {
    v.filter(|v| !v.is_null()).cloned().unwrap_or_else(|| Value::from(b))
}
fn uid_of(s: &YardShip) -> Value {
    s.row.get("uid").cloned().unwrap_or(Value::Null)
}
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        (None, None) => true,
        (Some(Value::Null), Some(Value::Null)) => true,
        _ => false,
    }
}

/// The page's model (`model(site, view)`): `None` for the ships page (dfo-app's), the page an unknown name turns to.
pub fn yard_page<'a>(
    site: &Value,
    page: &Value,
    uid: Option<&Value>,
    ships: &'a [YardShip],
    w: &YardWorld,
) -> Option<Value> {
    let page = page.as_str().filter(|p| SHIPYARD_PAGES.contains(p)).unwrap_or("ships");
    if page == "ships" {
        return None;
    }
    let purse = {
        let g = to_number(Some(&w.gold));
        (if g.is_nan() { 0.0 } else { g }).floor().max(0.0)
    };
    let site = Some(site).filter(|s| !s.is_null());
    let mut m = Map::new();
    m.insert("page".into(), page.into());
    m.insert("title".into(), or(get(site, "name"), "The Shipyard"));
    m.insert("keeper".into(), or(get(get(site, "keeper"), "name"), ""));
    m.insert("crewName".into(), or(get(site, "crewName"), "The Crew Hall"));
    m.insert("crewmaster".into(), or(get(get(site, "crewmaster"), "name"), ""));
    m.insert("town".into(), or(get(site, "townName"), ""));
    m.insert("gold".into(), json!(purse));
    m.insert("sailing".into(), w.sailing.into());
    m.insert("sea".into(), w.sea.into());
    let at_hand: Vec<&YardShip> = ships.iter().filter(|s| AT_HAND.contains(&s.at.as_str())).collect();
    let pick = |c: &[&'a YardShip]| -> Option<&'a YardShip> {
        c.iter().find(|s| same(s.row.get("uid"), uid)).or(c.first()).copied()
    };
    let choice = |c: &[&YardShip]| -> Value {
        Value::Array(
            c.iter()
                .map(|s| json!({ "uid": uid_of(s), "label": s.row.get("label"), "hullName": s.row.get("hullName") }))
                .collect(),
        )
    };
    let can = |s: &YardShip, k: &str| s.row.get("can").and_then(|c| c.get(k)).is_none_or(Value::is_null);
    let chosen = |m: &mut Map<String, Value>, c: &[&YardShip], s: Option<&YardShip>| {
        m.insert("choices".into(), choice(c));
        m.insert("uid".into(), s.map_or(Value::Null, uid_of));
        m.insert("ship".into(), s.map_or(Value::Null, |s| s.row.clone()));
    };
    match page {
        "fleet" => {
            let rows = ships.iter().map(|s| {
                let st = s.row.get("status").filter(|v| truthy(Some(v)));
                let max_hull = to_number(get(st, "maxHull"));
                let share = if st.is_some() && max_hull > 0.0 { to_number(get(st, "hull")) / max_hull } else { 1.0 };
                let worth = ship_worth(s.rec.as_ref(), share);
                let offer = ship_sale_price(worth, w.skills, w.law);
                let mut row = s.row.as_object().cloned().unwrap_or_default();
                row.insert("worth".into(), json!(worth));
                row.insert("offer".into(), json!(offer));
                row.insert("sell".into(), sale_why(s).map_or(Value::Null, Value::from));
                Value::Object(row)
            });
            m.insert("fleet".into(), Value::Array(rows.collect()));
        }
        "yard" => {
            let cands: Vec<&YardShip> = at_hand.iter().copied().filter(|s| can(s, "yard")).collect();
            let s = pick(&cands);
            chosen(&mut m, &cands, s);
            let yard = s.filter(|s| s.boat && w.sea).and_then(|s| s.yard.clone());
            m.insert("yard".into(), yard.unwrap_or(Value::Null));
            let why = if !w.sea {
                Some("Turn on Naval Combat to use the shipwrights.")
            } else if cands.is_empty() {
                Some(NO_SHIP_HERE)
            } else {
                None
            };
            m.insert("why".into(), why.map_or(Value::Null, Value::from));
        }
        "refits" => {
            let cands: Vec<&YardShip> =
                at_hand.iter().copied().filter(|s| can(s, "refit") || truthy(s.row.get("loan"))).collect();
            let s = pick(&cands);
            chosen(&mut m, &cands, s);
            m.insert("refit".into(), s.and_then(|s| s.refit.clone()).unwrap_or(Value::Null));
            m.insert("why".into(), if cands.is_empty() { NO_SHIP_HERE.into() } else { Value::Null });
        }
        _ => crew_page(&mut m, &at_hand, pick, chosen, purse, w),
    }
    Some(Value::Object(m))
}

/// Why the shipmaster will not buy her here (`saleWhy`), or `None`.
fn sale_why(s: &YardShip) -> Option<&'static str> {
    let ask = SaleAsk {
        at: s.at.clone(),
        hold: s.hold,
        ashore: s.ashore,
        fighting: truthy(get(s.row.get("status"), "inFight")),
        aboard: if s.boat && s.at == "here" { s.aboard } else { 0.0 },
        at_port: true,
        crossed: s.crossed,
    };
    sale_refusal(&ask).or((s.cabin > 0.0).then_some(CABIN_FULL))
}

/// The crew hall's page.
fn crew_page<'a>(
    m: &mut Map<String, Value>,
    at_hand: &[&'a YardShip],
    pick: impl Fn(&[&'a YardShip]) -> Option<&'a YardShip>,
    chosen: impl Fn(&mut Map<String, Value>, &[&YardShip], Option<&YardShip>),
    purse: f64,
    w: &YardWorld,
) {
    let crewed_list: Vec<&YardShip> = at_hand.iter().copied().filter(|s| crewed(s)).collect();
    let s = pick(&crewed_list);
    let recruits: Vec<&Value> =
        w.recruits.iter().filter(|r| !w.slots.contains(&crew_sign_of(r.get("id")).map_or(-1.0, |c| c.slot))).collect();
    let mut hands: Vec<Value> = Vec::new();
    let mut room: Option<Enlist> = None;
    if let Some(s) = s.filter(|_| w.sea) {
        hands = s
            .hands
            .iter()
            .enumerate()
            .map(|(i, h)| {
                json!({
                    "name": h.get("name"), "role": h.get("role"), "fights": int32(h.get("fights")),
                    "boardings": int32(h.get("boardings")), "mobile": h.get("mobile"),
                    "bard": h.get("mobile").and_then(Value::as_f64) == Some(MOBILE_BARD), "gender": h.get("gender"),
                    "ashore": s.away.contains(&(i as f64)),
                })
            })
            .collect();
        let st = s.row.get("status").filter(|v| truthy(Some(v)));
        room = st.map(|st| {
            enlist_plan(
                to_number(s.row.get("hull")),
                to_number(st.get("crew")),
                to_number(st.get("maxCrew")),
                hands.len() as f64,
            )
        });
    }
    let fighting = truthy(s.and_then(|s| get(s.row.get("status"), "inFight")));
    let swappable = hands.iter().any(|h| h["ashore"] == false);
    let (ok, full, room_why, raise) = match &room {
        Some(Enlist::Ok { raise, .. }) => (true, false, None, *raise),
        Some(Enlist::No { full, why }) => (false, *full, Some(*why), 0.0),
        None => (false, false, None, 0.0),
    };
    let price_of = |r: &Value| {
        let fee = to_number(r.get("fee"));
        if ok {
            hire_charge(fee, raise)
        } else {
            fee
        }
    };
    let why_of = |r: &Value| -> Option<String> {
        if !w.sea {
            Some(CREW_HALL_TEXT_NO_SEA.into())
        } else if s.is_none() {
            Some(CREW_HALL_TEXT_NO_SHIP.into())
        } else if fighting {
            Some(CREW_HALL_TEXT_FIGHTING.into())
        } else if room.is_some() && !ok && !full {
            room_why.map(String::from)
        } else if full && !swappable {
            Some(crew_ashore("The whole crew"))
        } else if purse < price_of(r) {
            Some(crew_short(price_of(r)))
        } else {
            None
        }
    };
    chosen(m, &crewed_list, s);
    m.insert("hands".into(), Value::Array(hands.clone()));
    m.insert(
        "room".into(),
        match &room {
            Some(Enlist::Ok { crew, raise }) => json!({ "ok": true, "full": false, "crew": crew, "raise": raise }),
            Some(Enlist::No { full, why }) => json!({ "ok": false, "full": full, "why": why }),
            None => Value::Null,
        },
    );
    m.insert("fighting".into(), fighting.into());
    let rows = recruits.iter().map(|r| {
        let mut o = r.as_object().cloned().unwrap_or_default();
        o.insert("price".into(), json!(price_of(r)));
        o.insert("swap".into(), full.into());
        o.insert("why".into(), why_of(r).map_or(Value::Null, Value::from));
        Value::Object(o)
    });
    m.insert("recruits".into(), Value::Array(rows.collect()));
    let why = if !w.sea {
        Some(CREW_HALL_TEXT_NO_SEA)
    } else if crewed_list.is_empty() {
        Some(CREW_HALL_TEXT_NO_SHIP)
    } else if fighting {
        Some(CREW_HALL_TEXT_FIGHTING)
    } else {
        None
    };
    m.insert("why".into(), why.map_or(Value::Null, Value::from));
    m.insert("wait".into(), w.wait.clone());
}
