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
        // writBook.js fulfil({ region, commission, provenance, wear }, piece): the piece the fill picker chose (args:
        // commission, provenance, wear). Online it goes through the realm's piece act over the home's lease
        // (ui/lend_trade.rs, the driver's trade_act); this route is the one without a home.
        "Fill" => match (a.at(1), num(2)) {
            (Some(_), Some(_)) => {
                UiRoute::Local("writBook.js fulfil: the piece picked, sent through the realm's piece act")
            }
            _ => UiRoute::Refused,
        },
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
    /// guildBook.js _refresh: the character's guild view (`accountGuilds.mine`'s `guild`), for the Ranks page.
    pub guild_view: Option<Value>,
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
    /// The player's pixel is a port town (harbour_rows is_port_town), set by the feed: bankActAsk.js shipBuyAsk's `p`.
    pub port_here: bool,
    /// The pack picker's last pick (packPicker.js pick -> marketTab.js `st.list.good`), by the piece's id.
    pub list_pick: Option<String>,
    /// The writs' list answer's `data` (`/v1/writs/list`, src/net/writBook.js list): the Work tab's guild writs,
    /// contracts and commissions (src/ui/workTab.js entries), and how many were heard.
    pub work: Option<Value>,
    pub work_heard: u64,
    /// The last writ act's answer (`{ ok, data, error }`), and how many were heard (workTab.js act's word).
    pub work_said: Option<Value>,
    pub work_said_n: u64,
    /// The bounty ledger's save record (bountyHost.js getSaveData: held, paid, dropped, paidIds), read from the save's
    /// `modData.bountyBoard` and written back to it.
    pub bounty_save: Option<Value>,
    /// The board's Take, Drop and Share presses (verb, bounty id) since the feed last applied them.
    pub bounty_presses: Vec<(String, String)>,
    /// The pack items used since the feed last read them (Intent::UseItem's ids): a bottle drunk starts its kinds'
    /// waits (pvpPotions.js pvpPotionDrunk), read by the Spire HUD.
    pub used: Vec<u64>,
    /// Each potion kind's last drink, wall ms (pvpPotions.js `last`).
    pub potion_last: Vec<(String, f64)>,
    /// The rest's heal share, the room's word (`eheal` why `rest`): (breach, hall, share) (egClient.js pres.restP).
    pub rest_p: Option<(String, i64, f64)>,
    /// My feet in the hall's frame (egClient.js feetInHall: egLocalX of my slot), set by the feed each frame.
    pub spire_feet: Option<(f64, f64)>,
    /// I watch as a witness (my member's `wit`), set by the feed.
    pub spire_witness: bool,
    /// The member a witness watches, by index among the living (egClient.js witness.idx).
    pub watch_idx: i64,
    /// When my Spirebridge was last asked, and my last ping (wall ms; egClient.js bridgeAskedAt, pingAt).
    pub bridge_at: f64,
    pub ping_at: f64,
    /// Lines the Spire's presses say, said as HUD notices by NetWorld.
    pub said: Vec<String>,
    /// marketBook.js keptAct's `mint(r.data.piece)`: crafted pieces a cancel gave back, for the driver's mint.
    pub minted: Vec<Value>,
    /// vendorHost.js collectedAtPress: deliveries a cancel put on the road, for the driver's collect under the lease.
    pub collects: Vec<String>,
    /// marketBook.js / writBook.js holdsPiece: the provenances a realm act holds under its lease (the driver's hold).
    pub kept: Vec<String>,
}

/// `EG_PING_MS` (egBrain.js): a ping's cooldown.
pub const EG_PING_MS: f64 = 3000.0;
/// egClient.js bridgeAsk: an ask is held this long before another.
pub const EG_BRIDGE_HOLD_MS: f64 = 1000.0;

/// The writs' acts' paths (accountWrits.*), whose answer is the Work tab's word.
pub const WRIT_ACT_PATHS: [&str; 9] = [
    "/v1/writs/fulfil",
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
        // Buy and Put go through the realm act over the home's lease (ui/lend_trade.rs); without a home they stay here.
        "Buy" | "Put" => UiRoute::Local("vendorHost.js vendorBuy/vendorPut: marketBook's buy and list"),
        // vendorHost.js vendorTake: marketBook.js cancel(listing, mint), its piece minted or its delivery collected
        "TakeBack" => match (a.at(0), b.character.clone(), b.rids.fresh('k')) {
            (Some(id), Some(c), Some(rid)) => {
                acct(ar::account_market_cancel(&Value::String(c), &Value::String(id.into()), &Value::String(rid)))
            }
            _ => UiRoute::Refused,
        },
        "Waypoint" => UiRoute::Local("vendorHost.js vendorWaypointOn: the waypoint on the trader's house"),
        _ => UiRoute::Refused,
    })
}

impl TradeInbound {
    /// The bounty board's ledger presses (bountyWindow.js take/drop/share, through bountyHost.js take/drop/share): held
    /// here and run by the feed's bounty host against the ledger. None for another press.
    pub fn route_bounty(&mut self, ask: &dfo_intent::UiAsk) -> Option<super::UiRoute> {
        if ask.screen != "bounty" || !matches!(ask.verb.as_str(), "Take" | "Drop" | "Share") {
            return None;
        }
        let id = ask.args.first().cloned().unwrap_or_default();
        if id.is_empty() {
            return Some(super::UiRoute::Refused);
        }
        self.bounty_presses.push((ask.verb.clone(), id));
        Some(super::UiRoute::Local("bountyHost.js take/drop/share: the ledger on NetWorld (trade.bounty_save)"))
    }

    /// What is left of my ping's cooldown at `now` (egClient.js pingLeft).
    pub fn ping_left(&self, now: f64) -> f64 {
        (EG_PING_MS - (now - self.ping_at)).max(0.0)
    }

    /// The Spire HUD's ping, Spirebridge and witness presses (screen `spire` Touch, egClient.js touchAct): the ping
    /// past its cooldown at my feet (pingSay: `ping` a witness, else `lping`), the bridge once a second (bridgeAsk:
    /// `mast`), whom a witness watches (`prev`/`next`). None for another press.
    pub fn route_spire(&mut self, ask: &dfo_intent::UiAsk, now: f64) -> Option<super::UiRoute> {
        use super::UiRoute;
        use serde_json::json;
        if ask.screen != "spire" || ask.verb != "Touch" {
            return None;
        }
        let eg = |k: &str, f: Value| UiRoute::RelaySend { send: "send_eg", arg: json!([k, f]) };
        Some(match ask.args.first().map(String::as_str) {
            Some("ping") => {
                let left = self.ping_left(now);
                if left > 0.0 {
                    self.said.push(format!("Your ping is ready in {}s.", (left / 1000.0).ceil()));
                    return Some(UiRoute::Refused);
                }
                // shortcut: a witness pings at my own feet, not the watched member's pose; upgrade with the poses' place.
                let Some((x, z)) = self.spire_feet else { return Some(UiRoute::Refused) };
                self.ping_at = now;
                let r = |v: f64| (v * 100.0).round() / 100.0;
                eg(if self.spire_witness { "ping" } else { "lping" }, json!({ "x": r(x), "z": r(z), "w": 0 }))
            }
            Some("bridge") => {
                if now - self.bridge_at < EG_BRIDGE_HOLD_MS {
                    return Some(UiRoute::Window);
                }
                self.bridge_at = now;
                eg("mast", json!({}))
            }
            Some("prev") => {
                self.watch_idx -= 1;
                UiRoute::Window
            }
            Some("next") => {
                self.watch_idx += 1;
                UiRoute::Window
            }
            _ => return None,
        })
    }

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
        // guildRanksPage.js reads the guild book's view; the read is handed on (intent.rs keeps the Guild too)
        if ask.route == "accountGuilds.mine" && answer.get("ok") == Some(&Value::Bool(true)) {
            self.guild_view = answer.get("data").unwrap_or(answer).get("guild").filter(|g| g.is_object()).cloned();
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
        if ask.path == "/v1/market/cancel" {
            // vendorTake: the piece minted at once, or its delivery collected; a refusal in the service's words
            let data = &answer["data"];
            if answer["ok"] == Value::Bool(true) {
                if data["piece"].is_object() {
                    self.minted.push(data["piece"].clone());
                }
                if let Some(d) = data["delivery"]["id"].as_str() {
                    self.collects.push(d.to_string());
                }
            } else {
                let why = answer["error"].as_str().unwrap_or("server");
                self.said.push(crate::account::account_refusal_text(why).to_string());
            }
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
    /// and my party (`members`, me first, eight at most: the hub party's subs, dfo-app netfeed_trade).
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
            // egClient.js onEg: `eheal` for the rest says the share it healed, kept against this breach and hall
            let rest = w.get("k").and_then(Value::as_str) == Some("eheal")
                && w.get("why").and_then(Value::as_str) == Some("rest");
            if rest {
                let e = self.eg.as_ref();
                let b = e.and_then(|e| e.get("b")).and_then(Value::as_str).unwrap_or("").to_string();
                let h = e.and_then(|e| e.get("h")).and_then(Value::as_i64).unwrap_or(0);
                let p = w.get("p").and_then(Value::as_f64).filter(|p| *p != 0.0).unwrap_or(1.0);
                self.rest_p = Some((b, h, p));
            }
            // egLink.js foldEg whole, foldFight with it (the bodies, blows, zones, tethers): dfo-loot's port
            let s = self.eg.take().unwrap_or_else(dfo_loot::left::eg_link::eg_state_empty);
            self.eg = Some(dfo_loot::left::eg_link::fold_eg(&s, w, now));
        }
        true
    }
}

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
    /// A crafted piece's record (`row.piece`), named by the client's mint (marketPieceName).
    pub piece: Option<Value>,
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
        piece: r.get("piece").filter(|p| p.is_object()).cloned(),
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
