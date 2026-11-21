//! src/systems/online/onlineHomes.js createOnlineHomes: each town's homes as the account service last answered,
//! asked again once its answer is older than HOME_TOWN_TTL_MS, and after a failure on homeRetryMs's wait. The door's
//! words (homeLockedLine, homeOwnerLines, homeEntryLine) are onlineHomes.js's.
//! CLIENT-DECIDES: nothing here claims or changes a home; the service answers every ask.

use std::collections::{HashMap, HashSet};

use dfo_net::account_routes::{account_homes_entry, account_homes_town, Ask};
use dfo_realm::online::homes::{home_building_key_ok, home_map_id_ok, home_retry_ms, HOME_TOWN_TTL_MS};
use serde_json::{json, Value};

/// src/net/homeLaw.js HOME_ENTRIES, and onlineHomes.js HOME_ENTRY_WORDS.
pub const HOME_ENTRIES: [(&str, &str); 4] =
    [("private", "Only me"), ("party", "My party"), ("public", "Anyone"), ("guild", "My guild")];
/// The keyed boxes' hosts: the owner's menu, and who may enter.
pub const MENU: &str = "home-door";
pub const ENTRY: &str = "home-entry";

/// The towns heard, the asks out, and the lines the answers say.
#[derive(Default)]
pub struct Homes {
    towns: HashMap<u32, (f64, HashMap<u64, Value>)>,
    asking: HashSet<u32>,
    failed: HashMap<u32, (f64, f64)>,
    /// The account asks to send (the driver sends them and hands each answer to [`Homes::heard`]).
    pub asks: Vec<Ask>,
    /// The character playing (`character()`): its tenancies ride the town's answer, and `own` is read against it.
    pub character: Option<String>,
    /// Lines for the HUD.
    pub says: Vec<String>,
    /// A room's placed pieces as the service last listed them: its town, its building key, the pieces
    /// (decorLaw.js decorPieceOf over `data.pieces`, as homeDecorShownHere lets them stand).
    pub decor: Option<(u32, u64, Vec<Value>)>,
    /// The door a box was stood for (its town, its key, the home or the offer), and the houses whose offer was
    /// declined this session.
    pub at: Option<(u32, u64, Value)>,
    pub declined: HashSet<(u32, u64)>,
    /// The character's realm deeds (the save's `houses`): a Knightly Order's house is not offered back to its owner.
    pub houses: Value,
    /// The offered house's answer being asked: take (true) or decline.
    pub giving: Option<bool>,
}

fn entry_word(entry: &str) -> &'static str {
    HOME_ENTRIES.iter().find(|(e, _)| *e == entry).map_or(HOME_ENTRIES[0].1, |(_, w)| w)
}

/// `homeEntryLine`.
pub fn home_entry_line(entry: &str) -> String {
    format!("Who may enter: {}.", entry_word(entry))
}
/// `homeLockedLine`.
pub fn home_locked_line(home: &Value) -> String {
    match home["hall"]["name"].as_str() {
        Some(name) => format!("This is the hall of {name}. Its doors open to its members."),
        None => format!("This is {}'s home. The door is locked.", home["owner"].as_str().unwrap_or_default()),
    }
}
/// `homeOwnerLines`.
pub fn home_owner_lines(home: &Value) -> Vec<String> {
    vec!["This is your home.".into(), home_entry_line(home["entry"].as_str().unwrap_or_default())]
}

/// A town row as `ensure` keeps it (its loose record, the entry put in HOME_ENTRIES), or None for a row it drops.
fn row_of(h: &Value) -> Option<(u64, Value)> {
    if !home_building_key_ok(h.get("buildingKey")) || !h["owner"].is_string() {
        return None;
    }
    let mut r = h.clone();
    if !HOME_ENTRIES.iter().any(|(e, _)| h["entry"] == *e) {
        r["entry"] = json!(HOME_ENTRIES[0].0);
    }
    Some((h["buildingKey"].as_f64()? as u64, r))
}

impl Homes {
    /// `ensure`: ask for a town unless its answer is fresh, one ask in flight a town; whether the town is known.
    pub fn ensure(&mut self, map_id: u32, now_ms: f64, force: bool) -> bool {
        if !home_map_id_ok(Some(&json!(map_id))) {
            return false;
        }
        let had = self.towns.get(&map_id).map(|t| t.0);
        if !force && had.is_some_and(|at| now_ms - at < HOME_TOWN_TTL_MS) {
            return true;
        }
        if self.asking.contains(&map_id) {
            return had.is_some();
        }
        if let Some((at, n)) = self.failed.get(&map_id) {
            if !force && now_ms - at < home_retry_ms(*n) {
                return had.is_some();
            }
        }
        let who = self.character.as_ref().map_or(Value::Null, |c| json!(c));
        if let Ok(a) = account_homes_town(&json!(map_id), &who) {
            self.asks.push(a);
            self.asking.insert(map_id);
        }
        had.is_some()
    }

    /// `known`.
    pub fn known(&self, map_id: u32) -> bool {
        self.towns.contains_key(&map_id)
    }

    /// `homeAt`: the home a building is, `own` read against the character playing; a deed held for it is none.
    pub fn home_at(&self, map_id: u32, key: u64) -> Option<Value> {
        let row = self.towns.get(&map_id)?.1.get(&key)?;
        let (mine, deed) = (row["mine"] == true, row["deed"] == true);
        if mine && deed && self.character.is_some() && row["character"].as_str() == self.character.as_deref() {
            return None;
        }
        let mut h = row.clone();
        h["own"] = json!(mine && !deed);
        Some(h)
    }

    /// worldModes.js's room list ask (accountDecor.list): the pieces placed in a home's room.
    pub fn list_decor(&mut self, map_id: u32, key: u64) {
        if let Ok(a) =
            dfo_net::account_routes::account_decor_list(&json!(map_id), &json!(key), &json!(false), &json!(false))
        {
            self.asks.push(a);
        }
    }

    /// openHomeEntryMenu's pick: who may walk in, asked of the service.
    pub fn set_entry(&mut self, map_id: u32, key: u64, entry: &str) {
        if let Ok(a) = account_homes_entry(&json!(map_id), &json!(key), &json!(entry)) {
            self.asks.push(a);
        }
    }

    /// An account answer: a town's homes, or an entry set (its line said, and the town asked again).
    pub fn heard(&mut self, ask: &Ask, v: &Value, now_ms: f64) {
        let Some(map_id) = ask.body.as_ref().and_then(|b| b["mapId"].as_u64()).map(|m| m as u32) else { return };
        match ask.route {
            "accountDecor.list" => {
                let Some(list) = v["data"]["pieces"].as_array().filter(|_| v["ok"] == true) else { return };
                let key = ask.body.as_ref().and_then(|b| b["buildingKey"].as_u64()).unwrap_or(0);
                // homeDecorShownHere: a home voted down stands its hired trader alone, but to its insiders
                let seen = self.home_at(map_id, key).map(|h| dfo_seats::home_vote::HomeSeen {
                    mine: h["mine"] == true,
                    member: h["member"] == true,
                    insider: h["insider"] == true,
                    score: h["score"].clone(),
                });
                let shown = dfo_seats::home_vote::home_decor_shown(seen.as_ref());
                let pieces = list.iter().filter_map(|p| dfo_tail::decor::law::decor_piece_of(Some(p)));
                let pieces =
                    pieces.filter(|p| shown || dfo_seats::home_vote::decor_stays_shunned(p["station"].as_str()));
                self.decor = Some((map_id, key, pieces.collect()));
            }
            "accountHomes.town" => {
                self.asking.remove(&map_id);
                let list = if v["ok"] == true { v["data"]["homes"].as_array() } else { None };
                let Some(list) = list else {
                    let n = self.failed.get(&map_id).map_or(0.0, |f| f.1) + 1.0;
                    self.failed.insert(map_id, (now_ms, n));
                    return;
                };
                self.towns.insert(map_id, (now_ms, list.iter().filter_map(row_of).collect()));
                self.failed.remove(&map_id);
            }
            "accountHomes.claim" | "accountHomes.release" | "accountHomes.vote" | "accountHomes.transfer" => {
                let line = match (ask.route, v["ok"] == true) {
                    ("accountHomes.transfer", true) => {
                        let op =
                            ask.body.as_ref().and_then(|b| b["op"].as_str().map(str::to_string)).unwrap_or_default();
                        if op == "accept" { "The house is yours." } else { "The offer is declined." }.to_string()
                    }
                    ("accountHomes.claim", true) => HOME_BOUGHT_LINE.to_string(),
                    ("accountHomes.release", true) => {
                        let d = &v["data"];
                        let n = |k: &str| d[k].as_f64().filter(|x| *x > 0.0).unwrap_or(0.0);
                        home_sold_line(n("refund"), n("decorBack"), n("rent"))
                    }
                    ("accountHomes.vote", true) => {
                        let vote = ask.body.as_ref().and_then(|b| b["vote"].as_i64()).unwrap_or(0);
                        home_voted_line(vote, &v["data"]["score"])
                    }
                    _ => dfo_net::account::account_refusal_text(v["error"].as_str().unwrap_or("server")).into(),
                };
                self.says.push(line);
                self.ensure(map_id, now_ms, true);
            }
            "accountHomes.entry" => {
                if v["ok"] == true {
                    let entry = ask.body.as_ref().and_then(|b| b["entry"].as_str()).unwrap_or_default();
                    self.says.push(home_entry_line(entry));
                } else {
                    let e = v["error"].as_str().unwrap_or("server");
                    self.says.push(dfo_net::account::account_refusal_text(e).into());
                }
                self.ensure(map_id, now_ms, true);
            }
            _ => {}
        }
    }
}

/// What a home's door does with a press, before Daggerfall's lock ladder.
#[derive(Clone, Debug, PartialEq)]
pub enum Rung {
    /// No home's word: the ladder, opened where the home lets this player in (`homeOpen`).
    Ladder { open: bool },
    /// A home that shuts this player out: its line.
    Locked(String),
    /// A keyed box at the door: the owner's menu, a house's offer, a home's votes.
    Menu(crate::hosts::windows::HostBox),
    /// A room to rent asked (openHomeRent), as an intent for the rent window.
    Rent,
}

/// The press a door asks of [`door_rung`].
pub struct DoorAsk {
    pub map_id: u32,
    pub key: u64,
    pub building_type: f64,
    pub faction_id: f64,
    pub info: bool,
    pub steal: bool,
    pub is_bash: bool,
    pub now_ms: f64,
    /// The party's names (`host.partyNames`).
    pub party: Vec<String>,
    /// The building's ground (m2) and its town's blocks: its online price (homeOnlinePrice).
    pub ground: f64,
    pub town_blocks: f64,
    /// An active quest is set in this residence (questSiteHere: isActiveQuestBuilding, residences only).
    pub quest_site: bool,
    /// The street's region (the realm deed's slot).
    pub region: f64,
}

/// The offer's and the sale's boxes, and a home's votes.
pub const OFFER: &str = "home-offer";
/// A house offered to me (another's transfer), and the answer asked.
pub const GIVEN: &str = "home-given";
pub const GIVEN_ANSWER: &str = "home-given-answer";

/// answerHomeTransfer's ask: take (with its price and what stays) or decline.
pub fn home_given_answer_line(offer: &Value, accept: bool) -> String {
    let price = offer["price"].as_f64().unwrap_or(0.0).max(0.0).floor();
    let mut kept =
        if offer["keepDecor"] == true { "The furnishings stay." } else { "The furnishings do not stay." }.to_string();
    if offer["keepItems"] == true {
        kept += " The goods stay.";
    }
    match (accept, price > 0.0) {
        (true, true) => format!("Take this house for {price} gold? {kept}"),
        (true, false) => format!("Take this house? {kept}"),
        (false, _) => "Decline this house?".into(),
    }
}
pub const SALE: &str = "home-sale";
pub const VOTE: &str = "home-vote";

fn boxed(screen: &'static str, lines: Vec<String>, options: &[(&str, String)]) -> crate::hosts::windows::HostBox {
    let options = options.iter().map(|(c, l)| ((*c).to_string(), l.clone())).collect();
    crate::hosts::windows::HostBox { screen, lines, options }
}

/// homeOfferLines.
pub fn home_offer_lines(price: f64) -> Vec<String> {
    use dfo_seats::home_rent::{gold_sum, EMPIRE_ACCOUNT_WORDS};
    let cost = format!("It costs {} gold, from your purse and {EMPIRE_ACCOUNT_WORDS}.", gold_sum(price));
    vec!["This house can be your home.".into(), cost, "Buy it?".into()]
}

/// homeSaleLines.
pub fn home_sale_lines(refund: f64, rent_due: f64) -> Vec<String> {
    use dfo_seats::home_rent::{gold_sum, EMPIRE_ACCOUNT_WORDS};
    let first = if rent_due > 0.0 {
        let (r, d) = (gold_sum(refund), gold_sum(rent_due));
        format!("Sell your home for {r} gold, and the {d} gold of rent you have not collected?")
    } else {
        format!("Sell your home for {} gold?", gold_sum(refund))
    };
    vec![
        first,
        format!("The gold goes to {EMPIRE_ACCOUNT_WORDS}. Anything left inside is lost."),
        "Its placed decorations are sold too, for half their cost. Your own items go back to your pack.".into(),
    ]
}

/// homeSoldLine.
pub fn home_sold_line(refund: f64, pieces_back: f64, rent: f64) -> String {
    use dfo_seats::home_rent::{gold_sum, EMPIRE_ACCOUNT_WORDS};
    let mut s =
        format!("You sold your home. {} gold went to {EMPIRE_ACCOUNT_WORDS}", gold_sum(refund + pieces_back + rent));
    let parts: Vec<String> = [
        (pieces_back > 0.0).then(|| format!("{} of it for its placed pieces", gold_sum(pieces_back))),
        (rent > 0.0).then(|| format!("{} of it rent you had not collected", gold_sum(rent))),
    ]
    .into_iter()
    .flatten()
    .collect();
    for (i, t) in parts.iter().enumerate() {
        s += &if i == 0 { format!(", {t}") } else { format!(" and {t}") };
    }
    s + "."
}

/// homeVotedLine.
pub fn home_voted_line(vote: i64, score: &Value) -> String {
    let n = dfo_seats::home_vote::home_score_text(score);
    match vote {
        1 => format!("You voted this home up. Its votes: {n}."),
        -1 => format!("You voted this home down. Its votes: {n}."),
        _ => format!("You took your vote back. Its votes: {n}."),
    }
}

/// HOME_BOUGHT_LINE.
pub const HOME_BOUGHT_LINE: &str = "This house is your home now. Only you can enter it until you say otherwise.";

/// homeOfferPrice: what a house nobody owns costs online, its town heard (0 for none).
// homeListingLaw.js rows (homeListings.json) and the realm's deeds; the claim's layout is none (the client loads no
// layout mods), so a deed stands where its record names no layout (banking.js deedStands)
fn offer_price(homes: &Homes, a: &DoorAsk, bd: &Value) -> f64 {
    use dfo_realm::online::homes::home_purchasable;
    use dfo_seats::home_listing::{home_listed_off, home_listed_price, home_listings};
    static ROWS: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    let rows = ROWS.get_or_init(home_listings);
    let (map, key) = (f64::from(a.map_id), a.key as f64);
    if !homes.known(a.map_id) || homes.home_at(a.map_id, a.key).is_some() {
        return 0.0;
    }
    let stands = |slot: &Value| slot.get("layout").is_none_or(|l| l.is_null() || l == "");
    if dfo_rulesk::realm_deeds::realm_deed_at(&homes.houses, a.region, map, &serde_json::json!(a.key), &stands) {
        return 0.0;
    }
    let listed_off = home_listed_off(map, key, rows, &Value::Null);
    if !home_purchasable(bd, listed_off, a.quest_site) {
        return 0.0;
    }
    let price = dfo_seats::home::home_online_price(a.ground, a.town_blocks);
    if dfo_seats::home::home_price_ok(price) {
        home_listed_price(map, key, price, rows, &Value::Null)
    } else {
        0.0
    }
}

/// worldModes.js activateStaticDoor's home rungs: homeDoorAnswer, the rent ask, the Info press's vote box,
/// homeLockedLine, then homeDoorPrompt's owner menu or offer.
/// A town not heard yet falls through to the ladder (the JS waits HOME_ASK_WAIT_MS first; the ask still goes out).
pub fn door_rung(homes: &mut Homes, a: &DoorAsk) -> Rung {
    use dfo_realm::online::homes::{
        hall_managed, home_candidate, home_door_answer, home_door_prompt, home_vote_choices, home_vote_rows, Door,
        Press,
    };
    let bd = json!({ "buildingKey": a.key, "buildingType": a.building_type, "factionId": a.faction_id });
    if !home_candidate(&bd) {
        return Rung::Ladder { open: false };
    }
    homes.ensure(a.map_id, a.now_ms, false);
    let home = homes.home_at(a.map_id, a.key);
    let may = home.as_ref().is_some_and(|h| {
        let d = dfo_seats::home::HomeDoor {
            hall: h["hall"].is_object(),
            member: h["member"] == true,
            mine: h["mine"] == true,
            entry: h["entry"].as_str().unwrap_or_default().into(),
            owner: h["owner"].as_str().unwrap_or_default().into(),
            tenant: h["tenant"].as_f64().unwrap_or(f64::NAN),
            guildmate: h["guildmate"] == true,
        };
        dfo_seats::home::home_may_enter(Some(&d), &a.party, (a.now_ms / 1000.0).floor())
    });
    let door = home_door_answer(home.as_ref(), may, a.quest_site);
    let free = !a.is_bash && !a.steal;
    if let Some(h) = home.as_ref().filter(|h| free && h["own"] != true) {
        // HOME-RENT: a home that shuts me out but has a room to rent asks which room
        if door == Door::Locked && h["rent"].is_object() {
            homes.at = Some((a.map_id, a.key, h.clone()));
            return Rung::Rent;
        }
        // HOME-GIVE: a house another offered me (home.offer): take it or decline it (answerHomeTransfer)
        // departure: the JS asks through the plaque's take and refuse rows; this client draws no plaque, so the door asks
        if h["offer"]["id"].is_string() && (h["offer"]["price"].is_i64() || h["offer"]["price"].is_u64()) {
            homes.at = Some((a.map_id, a.key, h.clone()));
            let options = [
                ("KeyT", "T - take it".to_string()),
                ("KeyR", "R - refuse it".into()),
                ("Escape", "Esc - not now".into()),
            ];
            return Rung::Menu(boxed(GIVEN, vec!["This house is offered to you.".into()], &options));
        }
        // HOME-VOTE: an Info press on a home I may vote on asks
        if a.info && !home_vote_rows(home.as_ref()).is_empty() {
            let title = format!("{}'s home", h["owner"].as_str().unwrap_or_default());
            let mut lines = vec![title];
            if door == Door::Locked {
                lines.push(home_locked_line(h));
            }
            lines.push(format!("Its votes: {}.", dfo_seats::home_vote::home_score_text(&h["score"])));
            let mut options: Vec<(&str, String)> = Vec::new();
            if door == Door::Enter {
                options.push(("KeyG", "G - go in".into()));
            }
            for (code, vote) in home_vote_choices(home.as_ref()) {
                let word = match vote {
                    Some(1) => "Vote up",
                    Some(-1) => "Vote down",
                    _ => "Take back your vote",
                };
                options.push((code, format!("{} - {word}", &code[3..])));
            }
            options.push(("Escape", "Esc - close".into()));
            homes.at = Some((a.map_id, a.key, h.clone()));
            return Rung::Menu(boxed(VOTE, lines, &options));
        }
    }
    if door == Door::Locked {
        return Rung::Locked(home_locked_line(home.as_ref().unwrap_or(&Value::Null)));
    }
    let mode = if a.info {
        "info"
    } else if a.steal {
        "steal"
    } else {
        "grab"
    };
    let price = if door == Door::None { offer_price(homes, a, &bd) } else { 0.0 };
    let p = Press {
        door,
        mode,
        price,
        declined: homes.declined.contains(&(a.map_id, a.key)),
        asked: false,
        is_bash: a.is_bash,
        hall_menu: hall_managed(home.as_ref()),
    };
    match home_door_prompt(p) {
        Some("menu") => {
            let h = home.clone().unwrap_or(Value::Null);
            homes.at = Some((a.map_id, a.key, h.clone()));
            let options = [
                ("KeyG", "G - go in".to_string()),
                ("KeyW", "W - who may enter".into()),
                ("KeyS", "S - sell it".into()),
                ("KeyT", "T - transfer it".into()),
                ("Escape", "Esc - close".into()),
            ];
            Rung::Menu(boxed(MENU, home_owner_lines(&h), &options))
        }
        Some("offer") => {
            homes.at =
                Some((a.map_id, a.key, json!({ "price": price, "ground": a.ground, "townBlocks": a.town_blocks })));
            let options = [("KeyY", "Y - yes".to_string()), ("KeyN", "N - no".into())];
            Rung::Menu(boxed(OFFER, home_offer_lines(price), &options))
        }
        _ => Rung::Ladder { open: door != Door::None },
    }
}

/// What a pick on one of the door's boxes asks.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// Go in through the door (homeOnward).
    GoIn,
    /// A box to stand next.
    Box(crate::hosts::windows::HostBox),
    /// Asked of the service, or left to a window (a Ui intent).
    Asked,
    Intent(dfo_intent::Intent),
    None,
}

impl Homes {
    /// A pick on the owner's menu, the offer, the sale or the vote box, for the door [`door_rung`] last asked.
    // CLIENT-DECIDES: none; the service claims, sells, gives and counts a vote; the client asks.
    pub fn pick(&mut self, screen: &str, code: &str, region: i64) -> Pick {
        let Some((map_id, key, h)) = self.at.clone() else { return Pick::None };
        let who = self.character.as_ref().map_or(Value::Null, |c| json!(c));
        match (screen, code) {
            (MENU | VOTE, "KeyG") => Pick::GoIn,
            (MENU, "KeyW") => Pick::Box(entry_box(h["entry"].as_str().unwrap_or_default())),
            (MENU, "KeyS") => {
                let refund = dfo_realm::online::homes::home_sale_offer(&h, h.get("price"));
                let rent_due = h["rentDue"].as_f64().unwrap_or(0.0);
                let options = [("KeyY", "Y - sell it".to_string()), ("KeyN", "N - keep it".into())];
                Pick::Box(boxed(SALE, home_sale_lines(refund, rent_due), &options))
            }
            (MENU, "KeyT") => {
                let (m, k) = (map_id.to_string(), key.to_string());
                Pick::Intent(crate::hosts::windows::ask("homes", "transfer", &[&m, &k]))
            }
            (SALE, "KeyY") => {
                self.push(dfo_net::account_routes::account_homes_release(&json!(map_id), &json!(key), &Value::Null));
                Pick::Asked
            }
            (OFFER, "KeyY") => {
                let body = json!({ "mapId": map_id, "buildingKey": key, "region": region, "character": who,
                    "price": h["price"], "layout": Value::Null, "ground": h["ground"], "townBlocks": h["townBlocks"] });
                self.push(dfo_net::account_routes::account_homes_claim(&body));
                Pick::Asked
            }
            // a No goes on through the door; the offer is not asked again this session
            (OFFER, "KeyN") => {
                self.declined.insert((map_id, key));
                Pick::GoIn
            }
            (GIVEN, "KeyT" | "KeyR") => {
                let accept = code == "KeyT";
                self.giving = Some(accept);
                let label = if accept { "Y - accept" } else { "Y - decline" };
                let options = [("KeyY", label.to_string()), ("Escape", "Esc - not now".into())];
                Pick::Box(boxed(GIVEN_ANSWER, vec![home_given_answer_line(&h["offer"], accept)], &options))
            }
            (GIVEN_ANSWER, "KeyY") => {
                let Some(accept) = self.giving.take() else { return Pick::None };
                let op = if accept { "accept" } else { "decline" };
                let body = json!({ "op": op, "id": h["offer"]["id"], "mapId": map_id, "buildingKey": key });
                self.push(dfo_net::account_routes::account_homes_transfer(&body));
                Pick::Asked
            }
            (VOTE, "KeyU" | "KeyD") => {
                let choices = dfo_realm::online::homes::home_vote_choices(Some(&h));
                let Some((_, Some(vote))) = choices.into_iter().find(|(c, _)| *c == code) else { return Pick::None };
                let owner = if vote != 0 { h["owner"].clone() } else { Value::Null };
                let body = json!({ "mapId": map_id, "buildingKey": key, "vote": vote, "owner": owner });
                self.push(dfo_net::account_routes::account_homes_vote(&body));
                Pick::Asked
            }
            _ => Pick::None,
        }
    }

    /// The rent ask at a home that shuts me out (openHomeRent): the rent window's intent.
    pub fn rent_intent(&self) -> Option<dfo_intent::Intent> {
        let (map_id, key, _) = self.at.as_ref()?;
        let (m, k) = (map_id.to_string(), key.to_string());
        Some(crate::hosts::windows::ask("homes", "rent", &[&m, &k]))
    }

    fn push(&mut self, a: Result<Ask, dfo_net::account::jsops::Thrown>) {
        if let Ok(a) = a {
            self.asks.push(a);
        }
    }
}

/// openHomeEntryMenu's box: who may enter, the current word, a digit a choice.
pub fn entry_box(current: &str) -> crate::hosts::windows::HostBox {
    let mut options: Vec<(String, String)> = HOME_ENTRIES
        .iter()
        .enumerate()
        .map(|(i, (_, w))| (format!("Digit{}", i + 1), format!("{} - {w}", i + 1)))
        .collect();
    options.push(("Escape".into(), "Esc - close".into()));
    let lines = vec!["Who may enter your home?".into(), home_entry_line(current)];
    crate::hosts::windows::HostBox { screen: ENTRY, lines, options }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask_for(homes: &mut Homes, map_id: u32) -> Ask {
        assert!(!homes.ensure(map_id, 0.0, false));
        homes.asks.pop().expect("a town ask")
    }

    #[test]
    fn a_town_heard_names_its_homes_and_their_doors() {
        let mut h = Homes { character: Some("c1".into()), ..Default::default() };
        // a town past the Bay counts as any other
        let a = ask_for(&mut h, 1_500_123);
        assert_eq!(a.route, "accountHomes.town");
        let homes = json!([
            { "buildingKey": 77, "owner": "Ana", "entry": "bogus" },
            { "buildingKey": 78, "owner": "Me", "mine": true, "entry": "public" },
        ]);
        h.heard(&a, &json!({ "ok": true, "data": { "homes": homes } }), 1.0);
        assert!(h.known(1_500_123) && h.ensure(1_500_123, 2.0, false) && h.asks.is_empty());
        let ana = h.home_at(1_500_123, 77).expect("a home");
        assert_eq!((ana["entry"].as_str(), ana["own"].as_bool()), (Some("private"), Some(false)));
        let ask = |key, info| DoorAsk {
            map_id: 1_500_123,
            key,
            building_type: 17.0,
            faction_id: 0.0,
            info,
            steal: false,
            is_bash: false,
            now_ms: 2.0,
            party: vec![],
            ground: 120.0,
            town_blocks: 16.0,
            quest_site: false,
            region: 17.0,
        };
        assert_eq!(door_rung(&mut h, &ask(77, false)), Rung::Locked("This is Ana's home. The door is locked.".into()));
        // a house Ana offers me: the door asks, T asks the take, Y sends it
        let offered =
            json!({ "buildingKey": 77, "owner": "Ana", "offer": { "id": "o1", "price": 500, "keepDecor": true } });
        h.towns.get_mut(&1_500_123).expect("the town").1.insert(77, offered);
        assert!(matches!(door_rung(&mut h, &ask(77, false)), Rung::Menu(b) if b.screen == GIVEN));
        let Pick::Box(b) = h.pick(GIVEN, "KeyT", 0) else { panic!("no answer box") };
        assert_eq!(b.lines[0], "Take this house for 500 gold? The furnishings stay.");
        assert_eq!(h.pick(GIVEN_ANSWER, "KeyY", 0), Pick::Asked);
        let sent = h.asks.pop().expect("the transfer ask");
        assert_eq!(
            (sent.route, sent.body.as_ref().map(|b| b["op"].clone())),
            ("accountHomes.transfer", Some(json!("accept")))
        );
        h.towns
            .get_mut(&1_500_123)
            .expect("the town")
            .1
            .insert(77, json!({ "buildingKey": 77, "owner": "Ana", "entry": "private", "own": false }));
        // a quest set in the residence opens its door (the lock ladder's quest rung)
        assert_eq!(door_rung(&mut h, &DoorAsk { quest_site: true, ..ask(77, false) }), Rung::Ladder { open: true });
        // a house the realm gave me is not offered back to me
        let mut houses = vec![json!({}); 17];
        houses.push(json!({ "mapId": 1_500_123, "buildingKey": 79 }));
        h.houses = Value::Array(houses);
        let deeded =
            offer_price(&h, &ask(79, false), &json!({ "buildingKey": 79, "buildingType": 17.0, "factionId": 0.0 }));
        h.houses = Value::Null;
        let free =
            offer_price(&h, &ask(79, false), &json!({ "buildingKey": 79, "buildingType": 17.0, "factionId": 0.0 }));
        assert!(free > 0.0 && deeded == 0.0, "offered to anyone but the deed's holder: {free} {deeded}");
        assert!(matches!(door_rung(&mut h, &ask(78, true)), Rung::Menu(b) if b.lines[1] == "Who may enter: Anyone."));
        assert_eq!(door_rung(&mut h, &ask(78, false)), Rung::Ladder { open: true });
        assert!(matches!(door_rung(&mut h, &ask(79, false)), Rung::Menu(b) if b.screen == OFFER));
        assert_eq!(h.pick(OFFER, "KeyN", 0), Pick::GoIn);
        assert_eq!(door_rung(&mut h, &ask(79, false)), Rung::Ladder { open: false });
        // my own menu: S puts the sale box up, Y on it asks the release, T asks the transfer window
        assert!(matches!(door_rung(&mut h, &ask(78, true)), Rung::Menu(_)));
        assert!(matches!(h.pick(MENU, "KeyS", 0), Pick::Box(b) if b.screen == SALE));
        assert_eq!(h.pick(SALE, "KeyY", 0), Pick::Asked);
        assert_eq!(h.asks.pop().map(|a| a.route), Some("accountHomes.release"));
        assert!(matches!(h.pick(MENU, "KeyT", 0), Pick::Intent(dfo_intent::Intent::Ui(a)) if a.verb == "transfer"));
        assert_eq!(h.pick(MENU, "KeyG", 0), Pick::GoIn);
    }

    #[test]
    fn a_rooms_pieces_are_read_and_a_shunned_home_keeps_its_trader_alone() {
        let mut h = Homes::default();
        let a = ask_for(&mut h, 7);
        let homes = json!([{ "buildingKey": 77, "owner": "Ana", "score": -50 }]);
        h.heard(&a, &json!({ "ok": true, "data": { "homes": homes } }), 0.0);
        h.list_decor(7, 77);
        let list = h.asks.pop().expect("a list ask");
        assert_eq!(list.route, "accountDecor.list");
        let piece = |id: &str, station: Value| json!({ "id": id, "model": 41000, "pos": [1.0, 0.0, 2.0], "rot": [0, 0, 0], "scale": 1, "paid": 0, "station": station });
        let pieces = json!([piece("a", Value::Null), piece("t", json!("vendor"))]);
        h.heard(&list, &json!({ "ok": true, "data": { "pieces": pieces } }), 0.0);
        let (map, key, got) = h.decor.take().expect("the room's pieces");
        assert_eq!((map, key, got.len(), got[0]["id"].as_str()), (7, 77, 1, Some("t")));
    }

    #[test]
    fn an_unanswered_town_waits_before_it_is_asked_again() {
        let mut h = Homes::default();
        let a = ask_for(&mut h, 42);
        h.heard(&a, &json!({ "ok": false, "error": "server" }), 0.0);
        assert!(!h.ensure(42, 5_000.0, false) && h.asks.is_empty());
        assert!(!h.ensure(42, 10_000.0, false) && h.asks.len() == 1);
    }
}
