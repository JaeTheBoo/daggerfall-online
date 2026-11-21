//! The trade panels' rows from what the net thread already hears (pkg-panels-trade): the market's read answer (the
//! account service's `/v1/market/read`, src/net/marketBook.js `read`) and the breach's room word (`onEg`, the relay's
//! validEgOut projection, src/net/eliteGates/egLink.js). The panels' own states are built from these in dfo-app
//! (panels/netfeed_trade.rs); nothing here decides a price or an outcome.

use serde_json::Value;

use super::Ask;

/// The market read's path (account_routes `account_market_read`).
pub const MARKET_READ_PATH: &str = "/v1/market/read";

/// The Work tab's guild cards' and forms' presses (screen `guildwork`, dfo-app panels/work_tab.rs), as
/// src/net/writBook.js sends them: each act under one `w` request id a press (`idAct`, kept while unanswered).
fn work_route(verb: &str, a: &super::args::Args, b: &mut super::social::SocialBooks) -> super::UiRoute {
    use super::UiRoute;
    use crate::account_routes as ar;
    use serde_json::json;
    let acct = |r: Result<Ask, crate::account::jsops::Thrown>| r.map_or(UiRoute::Refused, UiRoute::Account);
    let (Some(ch), Some(region)) = (b.character.clone(), b.region) else { return UiRoute::Refused };
    let id = a.at(0).unwrap_or("").to_string();
    let num = |i: usize| a.at(i).and_then(|v| v.parse::<i64>().ok());
    let mut rid = |key: String| b.rids.once('w', &key, "").map(Value::String);
    match verb {
        "Read" => acct(ar::account_prof_writs(&json!(ch), &json!(region))),
        "Close" | "Form" | "Edit" | "Pick" => UiRoute::Window,
        // workTab.js guildWritCard: supply({ region, writ, units, material })
        "Deliver" => match (num(1), a.at(2), rid(format!("supply|{id}"))) {
            (Some(units), Some(material), Some(r)) => acct(ar::account_writs_supply(
                &json!({ "character": ch, "region": region, "writ": id, "units": units, "material": material, "rid": r }),
            )),
            _ => UiRoute::Refused,
        },
        "Withdraw" => match rid(format!("withdraw|{id}")) {
            Some(r) => acct(ar::account_writs_withdraw(&json!({ "character": ch, "writ": id, "rid": r }))),
            None => UiRoute::Refused,
        },
        "WithdrawContract" => match rid(format!("cwithdraw|{id}")) {
            Some(r) => acct(ar::account_writs_withdraw_contract(&json!({ "character": ch, "contract": id, "rid": r }))),
            None => UiRoute::Refused,
        },
        "Cancel" => match rid(format!("cancel|{id}")) {
            Some(r) => acct(ar::account_writs_cancel(&json!(id), &r)),
            None => UiRoute::Refused,
        },
        "Decline" => match rid(format!("decline|{id}")) {
            Some(r) => acct(ar::account_writs_decline(&json!(id), &r)),
            None => UiRoute::Refused,
        },
        // shortcut: the fill picker lists the save's pieces that answer a commission and fulfils through the realm's
        // piece act (writBook.js fulfil, realmPieceAct); upgrade once the save's pieces are on the client.
        "Fill" => UiRoute::Local("writBook.js fulfil: the piece picked, sent through the realm's piece act"),
        // workTab.js writForm: post({ region, material, units, pay })
        "PostWrit" => match (a.at(0), num(1), num(2)) {
            (Some(m), Some(units), Some(pay)) => match rid(format!("post|{m}|{units}|{pay}")) {
                Some(r) => acct(ar::account_writs_post(&json!({
                    "character": ch, "region": region, "material": m, "units": units, "pay": pay, "rid": r }))),
                None => UiRoute::Refused,
            },
            _ => UiRoute::Refused,
        },
        // workTab.js contractForm: contract({ region, kind: 'raid', pay, deeds })
        "PostContract" => match (num(0), num(1)) {
            (Some(pay), Some(deeds)) => match rid(format!("contract|{pay}|{deeds}")) {
                Some(r) => acct(ar::account_writs_contract(&json!({
                    "character": ch, "region": region, "kind": "raid", "pay": pay, "deeds": deeds, "rid": r }))),
                None => UiRoute::Refused,
            },
            _ => UiRoute::Refused,
        },
        // workTab.js commissionForm: commission({ region, crafter, recipe, quality, pay })
        "Commission" => match (a.at(0), a.at(1), num(2), num(3)) {
            (Some(crafter), Some(recipe), q, Some(pay)) if !crafter.trim().is_empty() => {
                match rid(format!("commission|{crafter}|{recipe}|{pay}")) {
                    Some(r) => acct(ar::account_writs_commission(&json!({
                        "character": ch, "region": region, "crafter": crafter.trim(), "recipe": recipe,
                        "quality": q, "pay": pay, "rid": r }))),
                    None => UiRoute::Refused,
                }
            }
            _ => UiRoute::Refused,
        },
        _ => UiRoute::Refused,
    }
}

/// What the trade panels have heard.
#[derive(Debug, Default, Clone)]
pub struct TradeInbound {
    /// The last market read's answer (`data`), and the body it answered.
    pub market: Option<(Value, Value)>,
    /// The last market read's refusal words (`accountRefusalText`'s), when it failed.
    pub market_fail: Option<String>,
    /// A market read is under way (src/ui/marketTab.js `st.loading`).
    pub market_busy: bool,
    /// The breach room's last projection (`onEg`'s first argument), None outside a breach.
    pub eg: Option<Value>,
    /// The Elite Breach start's preflight answer (`/v1/eg/starts` `data`: keys, starts, rehearsal).
    pub eg_starts: Option<Value>,
    /// The boards' answer (`/v1/eg/board` `data`, or `{ error }`), None while read.
    pub eg_board: Option<Value>,
    /// The door word the preflight was last asked for (one ask a door's opening).
    pub eg_asked_for: Option<String>,
    /// The asks owed the service with no press (the preflight), sent through NetWorld::take_account_asks.
    pub asks: Vec<Ask>,
    /// The traders' last read answer as the service gave it (`{ ok, data, error }`): the region's board
    /// (`/v1/market/vendors`) or a stall's stock (`/v1/market/vendor`), src/ui/vendor/vendorTab.js load.
    pub vendors: Option<Value>,
    /// How many traders' answers were heard (the tab drops an answer it already read).
    pub vendors_heard: u64,
    /// The writs' list answer's `data` (`/v1/writs/list`, src/net/writBook.js list): the Work tab's guild writs,
    /// contracts and commissions (src/ui/workTab.js entries), and how many were heard.
    pub work: Option<Value>,
    pub work_heard: u64,
    /// The last writ act's answer (`{ ok, data, error }`), and how many were heard (workTab.js act's word).
    pub work_said: Option<Value>,
    pub work_said_n: u64,
}

/// The writs' acts' paths (accountWrits.*), whose answer is the Work tab's word.
pub const WRIT_ACT_PATHS: [&str; 8] = [
    "/v1/writs/post",
    "/v1/writs/supply",
    "/v1/writs/withdraw",
    "/v1/writs/contract",
    "/v1/writs/contract-withdraw",
    "/v1/writs/commission",
    "/v1/writs/cancel",
    "/v1/writs/decline",
];

/// The traders' reads' paths (vendorHost.js vendorReachable, marketBook.js vendorStock).
pub const VENDOR_PATHS: [&str; 2] = ["/v1/market/vendors", "/v1/market/vendor"];

/// The Vendors tab's presses (screen `vendors`, dfo-app panels/vendor_tab.rs) on the wire, or None for another screen.
/// src/scenes/vendorHost.js vendorBoardHost.read (the region's traders) and openHomeVendorWindow's read (a stall).
pub fn route(
    screen: &str,
    verb: &str,
    a: &super::args::Args,
    b: &mut super::social::SocialBooks,
) -> Option<super::UiRoute> {
    use super::UiRoute;
    use crate::account_routes as ar;
    if screen == "guildwork" {
        return Some(work_route(verb, a, b));
    }
    if screen != "vendors" {
        return None;
    }
    let acct = |r: Result<Ask, crate::account::jsops::Thrown>| r.map_or(UiRoute::Refused, UiRoute::Account);
    Some(match verb {
        "Read" => match b.region {
            Some(r) => acct(ar::account_market_vendors(
                &serde_json::json!(r),
                &b.character.clone().map_or(Value::Null, Value::String),
            )),
            None => UiRoute::Refused,
        },
        "Stock" => match a.at(0) {
            Some(v) => acct(ar::account_market_vendor(&Value::String(v.to_string()))),
            None => UiRoute::Refused,
        },
        "Pick" | "Search" | "Close" => UiRoute::Window,
        // shortcut: the buy, the take-back and the put-up go through marketBook with the item mint
        // (vendorHost.js vendorBuy/vendorTake/vendorPut); upgrade once the market's mint is on the client.
        "Buy" | "TakeBack" => UiRoute::Local("vendorHost.js vendorBuy/vendorTake: marketBook's buy and cancel"),
        "Waypoint" => UiRoute::Local("vendorHost.js vendorWaypointOn: the waypoint on the trader's house"),
        _ => UiRoute::Refused,
    })
}

impl TradeInbound {
    /// A route sent: a market read marks the tab busy. Whether it was one.
    pub fn sent(&mut self, ask: &Ask) -> bool {
        let read = ask.path == MARKET_READ_PATH;
        if read {
            self.market_busy = true;
        }
        read
    }

    /// The service's answer (`{ ok, data }`) to an ask; whether it was one the trade panels read.
    // src/ui/marketTab.js load: `r.ok` keeps the data, else its words (and Retry)
    pub fn heard_account(&mut self, ask: &Ask, answer: &Value) -> bool {
        if self.heard_eg(ask, answer) {
            return true;
        }
        if ask.path == "/v1/writs/list" && answer.get("ok") == Some(&Value::Bool(true)) {
            // the Notice's Court writs read the same answer: it is kept here and handed on
            self.work = answer.get("data").cloned();
            self.work_heard += 1;
        }
        if WRIT_ACT_PATHS.contains(&ask.path.as_str()) {
            self.work_said = Some(answer.clone());
            self.work_said_n += 1;
            return true;
        }
        if VENDOR_PATHS.contains(&ask.path.as_str()) {
            self.vendors = Some(answer.clone());
            self.vendors_heard += 1;
            return true;
        }
        if ask.path != MARKET_READ_PATH {
            return false;
        }
        self.market_busy = false;
        if answer.get("ok") == Some(&Value::Bool(true)) {
            let data = answer.get("data").cloned().unwrap_or(Value::Null);
            self.market = Some((data, ask.body.clone().unwrap_or(Value::Null)));
            self.market_fail = None;
        } else {
            let why = answer.get("error").and_then(Value::as_str).unwrap_or("server");
            // src/net/accountClient.js accountRefusalText: the reason's words, else the server's
            let text = |k: &str| crate::account::refusals::REFUSALS.iter().find(|(r, _)| *r == k).map(|(_, t)| *t);
            self.market_fail =
                Some(text(why).or_else(|| text("server")).unwrap_or("The market cannot be read now.").to_string());
        }
        true
    }

    /// src/scenes/eliteGates/egClient.js askStart: the start window's preflight, asked once as its door opens, for me
    /// and my party (`members`, me first, eight at most). // shortcut: egClient asks for the party's subs too; here the
    /// caller passes what it knows (me alone until the party's subs are on the net world).
    pub fn ask_eg_start(&mut self, door: &str, members: &[String]) {
        if self.eg_asked_for.as_deref() == Some(door) {
            return;
        }
        self.eg_asked_for = Some(door.to_string());
        let subs: Vec<Value> = members.iter().take(8).map(|m| Value::String(m.clone())).collect();
        if let Ok(a) = crate::account_routes::account_eg_starts(&Value::Array(subs)) {
            self.asks.push(a);
        }
    }

    /// The door shut: the next opening asks again.
    pub fn eg_door_shut(&mut self) {
        self.eg_asked_for = None;
    }

    /// The asks owed the service, oldest first.
    pub fn take_asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }

    // src/scenes/eliteGates/egClient.js askStart (the preflight's answer) and egBoardWindow.js openEgBoard (the boards'
    // answer, or its refusal as `{ error }`)
    fn heard_eg(&mut self, ask: &Ask, answer: &Value) -> bool {
        let ok = answer.get("ok") == Some(&Value::Bool(true));
        let data = answer.get("data").cloned().unwrap_or(Value::Null);
        match ask.path.as_str() {
            "/v1/eg/starts" | "/v1/eg/keys" => {
                if ok {
                    let mut kept = self.eg_starts.take().unwrap_or_else(|| serde_json::json!({}));
                    if let (Some(k), Some(o)) = (data.as_object(), kept.as_object_mut()) {
                        for (key, v) in k {
                            o.insert(key.clone(), v.clone());
                        }
                    }
                    self.eg_starts = Some(kept);
                }
                // the open, the claim and the find take their keys elsewhere; this only keeps the balance shown
                false
            }
            "/v1/eg/board" => {
                self.eg_board = Some(if ok {
                    data
                } else {
                    serde_json::json!({ "error": answer.get("error").and_then(Value::as_str).unwrap_or("server") })
                });
                true
            }
            _ => false,
        }
    }

    /// A relay word; whether it was the breach's. src/scenes/world.js online.onEg: each word folded into the breach's
    /// state (src/net/eliteGates/egLink.js foldEg) at the relay's clock `now`.
    pub fn heard_relay(&mut self, on: &str, args: &[Value], now: f64) -> bool {
        if on != "onEg" {
            return false;
        }
        if let Some(w) = args.first().filter(|v| v.is_object()) {
            let s = self.eg.take().unwrap_or_else(eg_state_empty);
            self.eg = Some(fold_eg(s, w, now));
        }
        true
    }
}

/// egLink.js EG_STATE_EMPTY (the fight's own lists aside: see [`fold_eg`]).
pub fn eg_state_empty() -> Value {
    serde_json::from_str(EG_STATE_EMPTY).unwrap_or_default()
}

const EG_STATE_EMPTY: &str = r#"{
        "call": null, "b": null, "seed": 0, "egv": 0, "op": 0, "wk": 0, "h": 0, "sg": "wait", "sa": 0, "su": 0, "cl": 0,
        "ca": 0, "hw": 0, "dn": 0, "tm": 0, "co": [], "rd": 0, "rh": 0, "dg": 0, "end": null, "dc": [], "nx": [], "pr": "",
        "wg": [], "td": "", "sr": [], "geo": 0, "ms": [], "ca2": "", "mm": [], "rp": 0, "sp": 0, "as": [],
        "fight": {"h": 0, "wk": 0, "mk": [], "pg": {}, "says": [], "bodies": []},
        "offer": null, "tally": {}, "asked": {}, "got": [], "rises": [], "pings": [], "heals": [], "pz": null,
        "falls": [], "redoubt": null, "no": null, "heardAt": 0, "site": null, "ds": [], "chart": null
    }"#;

// egLink.js FIGHT_WORDS
const FIGHT_WORDS: [&str; 13] =
    ["efs", "ead", "emv", "ehp", "edie", "efl", "eb", "ecut", "etx", "emk", "eph", "efell", "esay"];

fn keep_last(list: &Value, item: Value, n: usize) -> Value {
    let mut v = list.as_array().cloned().unwrap_or_default();
    v.push(item);
    let skip = v.len().saturating_sub(n);
    Value::Array(v.into_iter().skip(skip).collect())
}

/// egLink.js foldEg: one word folded into the breach's state. // shortcut: the fight's words (egLink.js foldFight, the
/// bodies' wire) keep only the hall, its wake, its marks (`emk`) and its progress (`efs`'s `pg`); upgrade when egBodies.js
/// is ported for the Spire's own HUD.
pub fn fold_eg(mut s: Value, w: &Value, now: f64) -> Value {
    use serde_json::json;
    let k = w.get("k").and_then(Value::as_str).unwrap_or("");
    let g = |f: &str| w.get(f).cloned().unwrap_or(Value::Null);
    let set = |s: &mut Value, f: &str, v: Value| {
        if let Some(o) = s.as_object_mut() {
            o.insert(f.to_string(), v);
        }
    };
    let stage = |s: &mut Value| {
        for f in ["h", "sg", "sa", "su", "cl", "ca", "hw", "dn"] {
            set(s, f, g(f));
        }
        set(s, "tm", w.get("tm").cloned().filter(|v| !v.is_null()).unwrap_or(json!(0)));
    };
    let empty_fight = || json!({"h": 0, "wk": 0, "mk": [], "pg": {}, "says": [], "bodies": []});
    if FIGHT_WORDS.contains(&k) {
        let mut f = s["fight"].clone();
        if k != "efs" && k != "esay" && f["h"].as_f64().unwrap_or(0.0) != 0.0 && f["h"] != s["h"] {
            f = empty_fight();
        }
        match k {
            "efs" => {
                f = empty_fight();
                set(&mut f, "h", g("h"));
                set(&mut f, "wk", g("wk"));
                set(&mut f, "pg", w.get("pg").cloned().filter(Value::is_object).unwrap_or(json!({})));
            }
            "emk" => set(&mut f, "mk", w.get("mk").cloned().filter(Value::is_array).unwrap_or(json!([]))),
            "esay" => {
                let says = keep_last(&f["says"], json!({"w": g("w"), "at": now}), EG_SAYS_KEPT);
                set(&mut f, "says", says);
            }
            _ => {}
        }
        set(&mut s, "fight", f);
        set(&mut s, "heardAt", json!(now));
        return s;
    }
    let live_held = dfo_events::elite::link::eg_live_held(&s);
    match k {
        "call" => {
            if s["b"] == w["b"] || live_held {
                set(&mut s, "call", w.clone());
            } else {
                s = eg_state_empty();
                set(&mut s, "call", w.clone());
                for f in ["b", "seed", "op", "rh"] {
                    set(&mut s, f, g(f));
                }
            }
        }
        "st" => {
            let same = s["b"] == w["b"];
            let mut n = if same { s.clone() } else { eg_state_empty() };
            if !same {
                set(&mut n, "call", Value::Null);
            }
            for f in [
                "b", "seed", "egv", "op", "wk", "co", "rd", "rh", "dg", "end", "dc", "pr", "wg", "td", "sr", "geo",
                "ms", "ca2", "mm", "rp", "sp", "as",
            ] {
                set(&mut n, f, g(f));
            }
            stage(&mut n);
            set(&mut n, "nx", w.get("nx").cloned().filter(|v| !v.is_null()).unwrap_or(json!([])));
            set(&mut n, "ds", w.get("ds").cloned().filter(|v| !v.is_null()).unwrap_or(json!([])));
            let site = w.get("site").cloned().filter(|v| !v.is_null());
            set(&mut n, "site", site.unwrap_or(if same { s["site"].clone() } else { Value::Null }));
            if !(same && s["fight"]["h"] == w["h"]) {
                set(&mut n, "fight", empty_fight());
            }
            s = n;
        }
        "sg" => {
            if w["h"] != s["h"] {
                set(&mut s, "dg", json!(0));
            }
            if w["h"] != s["fight"]["h"] {
                set(&mut s, "fight", empty_fight());
            }
            stage(&mut s);
            if w["sg"] != "rest" {
                set(&mut s, "offer", Value::Null);
            }
        }
        "co" => set(&mut s, "co", g("co")),
        "fall" => {
            let f = keep_last(
                &s["falls"],
                json!({"s": g("s"), "n": g("n"), "at": g("at"), "fin": g("fin")}),
                EG_FALLS_KEPT,
            );
            set(&mut s, "falls", f);
        }
        "rd" => {
            set(&mut s, "rd", g("w"));
            let r = json!({"w": g("w"), "h": g("h"), "at": g("at"), "cl": g("cl"), "g": g("g"), "v": g("v"), "cov": g("cov")});
            set(&mut s, "redoubt", r);
            if !g("dm").is_null() {
                set(&mut s, "chart", json!({"at": g("at"), "h": g("h"), "dm": g("dm")}));
            }
        }
        "end" => {
            set(&mut s, "end", g("why"));
            set(&mut s, "sg", json!("end"));
            set(&mut s, "offer", Value::Null);
            set(&mut s, "as", json!([]));
            if w["ds"].as_array().is_some_and(|d| !d.is_empty()) {
                set(&mut s, "ds", g("ds"));
            }
            if !g("dm").is_null() {
                let h = s["h"].clone();
                set(&mut s, "chart", json!({"at": g("at"), "h": h, "dm": g("dm")}));
            }
        }
        "no" => set(&mut s, "no", g("m")),
        "offer" => {
            let ok = w["v"].as_array().is_some_and(|v| !v.is_empty()) && w["n"].as_f64().is_some_and(|n| n > 0.0);
            set(&mut s, "offer", if ok { json!({"v": g("v"), "n": g("n"), "at": now}) } else { Value::Null });
        }
        "ask" => {
            let mut a: Vec<Value> = s["as"].as_array().cloned().unwrap_or_default();
            a.retain(|x| x[0] != w["q"]);
            a.push(json!([g("q"), g("o"), g("until")]));
            set(&mut s, "as", Value::Array(a));
        }
        "asked" => {
            let mut a: Vec<Value> = s["as"].as_array().cloned().unwrap_or_default();
            a.retain(|x| x[0] != w["q"]);
            set(&mut s, "as", Value::Array(a));
            if let (Some(q), Some(o)) = (w["q"].as_str(), s.get_mut("asked").and_then(Value::as_object_mut)) {
                o.insert(q.to_string(), g("r"));
            }
        }
        "tally" => {
            if let (Some(q), Some(o)) = (w["q"].as_str(), s.get_mut("tally").and_then(Value::as_object_mut)) {
                o.insert(q.to_string(), g("v"));
            }
        }
        "egot" => {
            let got = keep_last(&s["got"], json!({"w": g("w"), "at": now}), 8);
            set(&mut s, "got", got);
        }
        "run" => {
            let mut ms: Vec<Value> = s["ms"].as_array().cloned().unwrap_or_default();
            ms.retain(|r| r[0] != w["r"][0]);
            ms.push(g("r"));
            set(&mut s, "ms", Value::Array(ms));
        }
        "rise" | "eping" | "eheal" | "pz" => {
            // the screen's flashes (rises, pings, heals) and the orrery's stones: kept for the Spire's HUD
            let mut item = w.clone();
            set(&mut item, "at", json!(now));
            let (list, n) = match k {
                "rise" => ("rises", 4),
                "eping" => ("pings", 16),
                "eheal" => ("heals", 6),
                _ => ("", 0),
            };
            if n > 0 {
                let kept = keep_last(&s[list], item, n);
                set(&mut s, list, kept);
            } else {
                set(&mut s, "pz", item);
                let mut pg = s["fight"]["pg"].clone();
                if !pg.is_object() {
                    pg = json!({});
                }
                for f in ["st", "f", "lit"] {
                    set(&mut pg, f, g(f));
                }
                if let Some(f) = s.get_mut("fight") {
                    set(f, "pg", pg);
                }
            }
        }
        _ => return s,
    }
    set(&mut s, "heardAt", json!(now));
    s
}

/// egLink.js EG_FALLS_KEPT and EG_SAYS_KEPT.
pub const EG_FALLS_KEPT: usize = 8;
pub const EG_SAYS_KEPT: usize = 12;

/// One market row as the service sends it (src/ui/marketTab.js materialRow, pieceRow, goodRow).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MarketRowIn {
    pub id: String,
    /// The material key, a piece's name or a good's name.
    pub name: String,
    pub units: i64,
    pub price: i64,
    pub gold: bool,
    pub region: i64,
    pub mine: bool,
    pub reports: Option<u64>,
    /// An auction's next bid (`a.next`).
    pub next: Option<i64>,
    /// The courier's road from the board's hub, map pixels (`row.road.road`; marketTab.js courierOf), and its seconds.
    pub road: Option<f64>,
    pub road_s: Option<f64>,
}

/// The rows of a market read's answer (`data.rows`, an auction view's `data.auctions`).
pub fn market_rows(data: &Value) -> Vec<MarketRowIn> {
    let list = data.get("rows").or_else(|| data.get("auctions")).and_then(Value::as_array);
    list.into_iter().flatten().filter_map(market_row).collect()
}

fn market_row(r: &Value) -> Option<MarketRowIn> {
    let id = r.get("id").and_then(Value::as_str)?.to_string();
    let s = |k: &str| r.get(k).and_then(Value::as_str);
    let n = |k: &str| r.get(k).and_then(Value::as_i64);
    let name = s("material")
        .or_else(|| r.get("piece").and_then(|p| p.get("name")).and_then(Value::as_str))
        .or_else(|| r.get("item").and_then(|p| p.get("name")).and_then(Value::as_str))
        .or_else(|| s("name"))
        .unwrap_or("?")
        .to_string();
    Some(MarketRowIn {
        id,
        name,
        units: n("units").unwrap_or(1).max(1),
        price: n("price").or_else(|| n("bid")).unwrap_or(0),
        gold: s("currency") == Some("gold"),
        region: n("region").unwrap_or(-1),
        mine: r.get("mine") == Some(&Value::Bool(true)),
        reports: r.get("reports").and_then(Value::as_u64),
        next: n("next"),
        road: r.get("road").and_then(|x| x.get("road")).and_then(Value::as_f64),
        road_s: r.get("road").and_then(|x| x.get("seconds")).and_then(Value::as_f64),
    })
}

/// A paged view's total (`data.total`).
pub fn market_total(data: &Value) -> Option<u64> {
    data.get("total").and_then(Value::as_u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ask(path: &str) -> Ask {
        let mut a = crate::account_routes::account_market_read(&json!({"view": "materials"})).unwrap();
        a.path = path.into();
        a
    }

    #[test]
    fn a_market_read_answer_is_kept_and_read() {
        let mut t = TradeInbound::default();
        assert!(t.sent(&ask(MARKET_READ_PATH)) && t.market_busy);
        let ans = json!({"ok": true, "data": {"total": 3, "rows": [
            {"id": "l1", "material": "ingot:iron", "units": 20, "price": 3, "region": 17, "mine": true},
            {"id": "l2", "piece": {"name": "Steel Sword"}, "price": 90, "currency": "gold"},
            {"price": 1}
        ]}});
        assert!(t.heard_account(&ask(MARKET_READ_PATH), &ans));
        assert!(!t.market_busy);
        let rows = market_rows(&t.market.as_ref().unwrap().0);
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].name.as_str(), rows[0].units, rows[0].mine), ("ingot:iron", 20, true));
        assert!(rows[1].gold && rows[1].units == 1);
        assert_eq!(market_total(&t.market.as_ref().unwrap().0), Some(3));
        assert!(!t.heard_account(&ask("/v1/other"), &ans));
    }

    #[test]
    fn the_breach_word_is_kept_until_it_ends() {
        let mut t = TradeInbound::default();
        let st = json!({"k": "st", "b": "B1", "h": 3, "sg": "trial", "co": [["me", "A", 1, 1, 0, 1]], "cl": 60000});
        assert!(t.heard_relay("onEg", &[st], 5.0));
        let e = t.eg.clone().unwrap();
        assert_eq!((e["h"].as_i64(), e["sg"].as_str(), e["heardAt"].as_f64()), (Some(3), Some("trial"), Some(5.0)));
        t.heard_relay("onEg", &[json!({"k": "sg", "h": 4, "sg": "closing", "su": 9})], 6.0);
        assert_eq!(t.eg.as_ref().unwrap()["h"], 4);
        t.heard_relay("onEg", &[json!({"k": "end", "why": "cleared"})], 7.0);
        assert_eq!(t.eg.as_ref().unwrap()["sg"], "end");
        // a call of another breach while this one ended starts the state over
        t.heard_relay("onEg", &[json!({"k": "call", "b": "B2", "op": 1})], 8.0);
        assert_eq!(t.eg.as_ref().unwrap()["b"], "B2");
        assert!(!t.heard_relay("onChat", &[], 0.0));
    }

    #[test]
    fn the_breach_preflight_is_asked_once_a_door_and_kept() {
        let mut t = TradeInbound::default();
        t.ask_eg_start("egstart", &["me".into()]);
        t.ask_eg_start("egstart", &["me".into()]);
        let asks = t.take_asks();
        assert_eq!(asks.len(), 1);
        assert_eq!(asks[0].path, "/v1/eg/starts");
        t.heard_account(&asks[0], &json!({"ok": true, "data": {"keys": 3, "starts": {"me": [0, 2]}}}));
        assert_eq!(t.eg_starts.as_ref().unwrap()["keys"], 3);
        let b = crate::account_routes::account_eg_board().unwrap();
        assert!(t.heard_account(&b, &json!({"ok": false, "error": "busy"})));
        assert_eq!(t.eg_board.as_ref().unwrap()["error"], "busy");
    }
}
