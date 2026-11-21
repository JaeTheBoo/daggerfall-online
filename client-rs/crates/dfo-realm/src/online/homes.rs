//! `src/systems/online/onlineHomes.js`: what a player's home door shows and offers, read off the town's answer (a home's
//! loose record as the account service sends it). The words the door says stay the UI's; this is which rows stand.
//! The service decides every claim, sale and move (`createOnlineHomes`, `buyOnlineHome`, `sellOnlineHome`,
//! `moveArenaHomes`); the client only asks.

use crate::js::{is_safe_integer, to_number, to_uint32, truthy};
use serde_json::Value;

/// `HOME_TOWN_TTL_MS`: how long a town's answer is believed before a door asks again.
pub const HOME_TOWN_TTL_MS: f64 = 60_000.0;
/// `HOME_RETRY_MS`: the wait after the first unanswered ask.
pub const HOME_RETRY_MS: f64 = 10_000.0;
/// `HOME_RETRY_MAX_MS`: the longest wait the doubling reaches.
pub const HOME_RETRY_MAX_MS: f64 = 300_000.0;
/// `HOME_ASK_WAIT_MS`: how long a door waits for a town's first answer.
pub const HOME_ASK_WAIT_MS: f64 = 2_500.0;
/// `HOME_BUY_ARM_MS`: how long a first press on Buy stays armed.
pub const HOME_BUY_ARM_MS: f64 = 5_000.0;
/// `src/net/homeLaw.js HOME_KEY_MAX`.
pub const HOME_KEY_MAX: f64 = 16_777_216.0;
/// `src/systems/banking.js DEED_SELL_MULT`: the deed share a sale gives back.
pub const DEED_SELL_MULT: f64 = 0.85;
/// `src/net/homeVoteLaw.js HOME_VOTE_UP` / `HOME_VOTE_DOWN`.
pub const HOME_VOTE_UP: i64 = 1;
/// One of the table above, as the JS names it.
pub const HOME_VOTE_DOWN: i64 = -1;

/// `homeRetryMs`: the wait before a town's next ask after `n` failures in a row.
pub fn home_retry_ms(n: f64) -> f64 {
    let k = dfo_motor::jsmath::max(0.0, n - 1.0);
    dfo_motor::jsmath::min(HOME_RETRY_MAX_MS, HOME_RETRY_MS * dfo_sheet::jspow::pow(2.0, k))
}

/// `src/net/homeLaw.js homeMapIdOk`.
pub fn home_map_id_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(map_id_ok)
}
/// `src/net/homeLaw.js homeBuildingKeyOk`.
pub fn home_building_key_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(building_key_ok)
}
fn map_id_ok(x: f64) -> bool {
    is_safe_integer(x) && x > 0.0 && x <= 4_294_967_295.0
}
fn building_key_ok(x: f64) -> bool {
    is_safe_integer(x) && x > 0.0 && x <= HOME_KEY_MAX
}

/// `src/world/buildingNames.js BUILDING_TYPES`: the house kinds a home can be.
pub mod building {
    /// One of the table above, as the JS names it.
    pub const HOUSE_FOR_SALE: f64 = 1.0;
    /// One of the table above, as the JS names it.
    pub const HOUSE1: f64 = 17.0;
    /// One of the table above, as the JS names it.
    pub const HOUSE2: f64 = 18.0;
    /// One of the table above, as the JS names it.
    pub const HOUSE4: f64 = 20.0;
    /// One of the table above, as the JS names it.
    pub const HOUSE5: f64 = 21.0;
    /// One of the table above, as the JS names it.
    pub const HOUSE6: f64 = 22.0;
}

fn num_at(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

/// `homeCandidate`: whether a building can be a home at all - a for-sale house or any house kind, never a faction's
/// House2.
pub fn home_candidate(bd: &Value) -> bool {
    if !home_building_key_ok(bd.get("buildingKey")) {
        return false;
    }
    let t = num_at(bd, "buildingType");
    let faction_none = match bd.get("factionId") {
        None | Some(Value::Null) => true,
        Some(f) => f.as_f64() == Some(0.0),
    };
    if t == Some(building::HOUSE2) && !faction_none {
        return false;
    }
    // isResidence compares loosely (`t >= House1`), so a numeric string counts there
    let loose = match bd.get("buildingType") {
        None => f64::NAN,
        v => to_number(v),
    };
    t == Some(building::HOUSE_FOR_SALE)
        || (building::HOUSE1..=building::HOUSE4).contains(&loose)
        || t == Some(building::HOUSE5)
        || t == Some(building::HOUSE6)
}

/// `homePurchasable`: a candidate with a room to enter that no active quest uses and the town's listing keeps on the
/// market (`listed_off`, `src/net/homeListingLaw.js homeListedOff`, is the caller's).
pub fn home_purchasable(bd: &Value, listed_off: bool, quest_building: bool) -> bool {
    !listed_off && home_candidate(bd) && bd.get("hasInterior") != Some(&Value::Bool(false)) && !quest_building
}

/// `src/net/homeScene.js homeSceneName`.
pub fn home_scene_name(map_id: f64, building_key: f64) -> String {
    format!("OnlineHome [MapID={}, BuildingKey={}]", to_uint32(map_id), crate::js::num_to_string(building_key))
}

/// `homeSceneOf`: the home a kept scene is for (a visit's `|<layout>` tail aside), as `(mapId, buildingKey)`.
pub fn home_scene_of(name: &str) -> Option<(f64, f64)> {
    let head = name.split('|').next().unwrap_or("");
    let rest = head.strip_prefix("OnlineHome [MapID=")?.strip_suffix(']')?;
    let (m, k) = rest.split_once(", BuildingKey=")?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(m) || !digits(k) {
        return None;
    }
    let map_id = f64::from(to_uint32(crate::js::string_to_number(m)));
    let key = crate::js::string_to_number(k);
    (map_id_ok(map_id) && building_key_ok(key)).then_some((map_id, key))
}

/// `homeRefund`: the deed share of what was paid.
pub fn home_refund(price: Option<&Value>) -> f64 {
    let p = price.and_then(Value::as_f64).filter(|x| is_safe_integer(*x) && *x > 0.0).unwrap_or(0.0);
    (p * DEED_SELL_MULT).trunc()
}

/// `homeTownBlocks`: a town's size in RMB blocks off its exterior record, 0 unknown.
pub fn home_town_blocks(dfloc: &Value) -> f64 {
    let ext = &dfloc["exterior"]["exteriorData"];
    let side = |k: &str| match ext.get(k) {
        None | Some(Value::Null) => 0.0,
        v => to_number(v),
    };
    let n = side("width") * side("height");
    if is_safe_integer(n) && n > 0.0 {
        n
    } else {
        0.0
    }
}

/// `homeFootprintM2`: a model's box width times depth at `scale` metres a unit, 0 for none.
pub fn home_footprint_m2(size: &Value, scale: f64) -> f64 {
    let side = |k: &str| match size.get(k) {
        None | Some(Value::Null) => 0.0,
        v => to_number(v),
    };
    let m2 = side("x") * side("z") * scale * scale;
    if m2.is_finite() && m2 > 0.0 {
        m2
    } else {
        0.0
    }
}

/// `homeSaleOffer`: the service's own refund when the town's answer carries one, else the deed share of `price`.
pub fn home_sale_offer(home: &Value, price: Option<&Value>) -> f64 {
    match num_at(home, "refund") {
        Some(r) if is_safe_integer(r) && r >= 0.0 => r,
        _ => home_refund(price),
    }
}

/// `homeDoorAnswer`'s words: what a home's door does for this player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    None,
    Own,
    Enter,
    Locked,
}

impl Door {
    /// The JS's word.
    pub fn word(self) -> &'static str {
        match self {
            Door::None => "none",
            Door::Own => "own",
            Door::Enter => "enter",
            Door::Locked => "locked",
        }
    }
}

/// `homeDoorAnswer`. `may_enter` is `src/net/homeLaw.js homeMayEnter`'s answer for the reader.
pub fn home_door_answer(home: Option<&Value>, may_enter: bool, quest_site: bool) -> Door {
    match home {
        None | Some(Value::Null) => Door::None,
        Some(h) if truthy(h.get("own")) => Door::Own,
        _ if may_enter || quest_site => Door::Enter,
        _ => Door::Locked,
    }
}

/// `homeDoorPrompt`'s inputs.
#[derive(Clone, Copy, Debug)]
pub struct Press<'a> {
    /// The JS record's `door`.
    pub door: Door,
    /// The JS record's `mode`.
    pub mode: &'a str,
    /// The JS record's `price`.
    pub price: f64,
    /// The JS record's `declined`.
    pub declined: bool,
    /// The JS record's `asked`.
    pub asked: bool,
    /// The JS record's `isBash`.
    pub is_bash: bool,
    /// The JS record's `hallMenu`.
    pub hall_menu: bool,
}

/// `homeDoorPrompt`: what a press on a house's door asks first - `menu`, `hall-menu`, `offer` - or none.
pub fn home_door_prompt(p: Press) -> Option<&'static str> {
    let info = p.mode == "info";
    if p.is_bash || p.asked {
        return None;
    }
    if p.door == Door::Own {
        return info.then_some("menu");
    }
    if p.hall_menu && p.door == Door::Enter {
        return info.then_some("hall-menu");
    }
    if p.door != Door::None || p.price.is_nan() || p.price <= 0.0 {
        return None;
    }
    if info {
        return Some("offer");
    }
    (!(p.mode == "steal" || p.declined)).then_some("offer")
}

fn is_true(home: &Value, k: &str) -> bool {
    home.get(k) == Some(&Value::Bool(true))
}

/// `homeOutsideKept`: whose yard and outside the playing character keeps.
pub fn home_outside_kept(home: Option<&Value>) -> bool {
    home.is_some_and(|h| truthy(Some(h)) && (is_true(h, "own") || (truthy(h.get("hall")) && is_true(h, "keeper"))))
}

/// `homeStationsServe`: any character of the owner's account uses its stations.
pub fn home_stations_serve(home: Option<&Value>) -> bool {
    home.is_some_and(|h| is_true(h, "mine"))
}

/// `homeVotable` (and `src/systems/online/homeMute.js homeMutable`, the same law): anybody's home but the reader's account's own, a hall
/// of the reader's guild and a knight's deed house.
pub fn home_votable(home: Option<&Value>) -> bool {
    let Some(h) = home.filter(|h| truthy(Some(h))) else { return false };
    !truthy(h.get("own"))
        && !is_true(h, "mine")
        && !is_true(h, "deed")
        && !(truthy(h.get("hall")) && (is_true(h, "member") || is_true(h, "insider")))
}

/// `src/net/homeVoteLaw.js homeMyVoteOf`.
pub fn home_my_vote_of(raw: Option<&Value>) -> i64 {
    match raw.and_then(Value::as_f64) {
        Some(1.0) => HOME_VOTE_UP,
        Some(-1.0) => HOME_VOTE_DOWN,
        _ => 0,
    }
}

/// The door's vote verbs (`HOME_VOTE_VERB`).
pub const VOTE_UP: &str = "home-vote-up";
/// One of the table above, as the JS names it.
pub const VOTE_DOWN: &str = "home-vote-down";
/// One of the table above, as the JS names it.
pub const VOTE_CLEAR: &str = "home-vote-clear";

/// `homeVoteOfVerb`: the vote a row casts, or none for another verb.
pub fn home_vote_of_verb(id: &str) -> Option<i64> {
    match id {
        VOTE_UP => Some(HOME_VOTE_UP),
        VOTE_DOWN => Some(HOME_VOTE_DOWN),
        VOTE_CLEAR => Some(0),
        _ => None,
    }
}

/// `homeVoteRows`' row ids (their words are the UI's).
pub fn home_vote_rows(home: Option<&Value>) -> Vec<&'static str> {
    let mine = home_my_vote_of(home.and_then(|h| h.get("myVote")));
    if !home_votable(home) {
        return if mine != 0 { vec![VOTE_CLEAR] } else { vec![] };
    }
    vec![
        if mine == HOME_VOTE_UP { VOTE_CLEAR } else { VOTE_UP },
        if mine == HOME_VOTE_DOWN { VOTE_CLEAR } else { VOTE_DOWN },
    ]
}

/// `homeVotePressable`: a vote a press may cast - any on a votable home, a take-back of one's own on any.
pub fn home_vote_pressable(home: Option<&Value>, vote: f64) -> bool {
    home_votable(home) || (vote == 0.0 && home_my_vote_of(home.and_then(|h| h.get("myVote"))) != 0)
}

/// `homeVoteChoices`' keys and votes: D the vote down's row (or its take-back), U the other's.
pub fn home_vote_choices(home: Option<&Value>) -> Vec<(&'static str, Option<i64>)> {
    let mine = home_my_vote_of(home.and_then(|h| h.get("myVote")));
    home_vote_rows(home)
        .into_iter()
        .map(|id| {
            let down = id == VOTE_DOWN || (id == VOTE_CLEAR && mine == HOME_VOTE_DOWN);
            (if down { "KeyD" } else { "KeyU" }, home_vote_of_verb(id))
        })
        .collect()
}

/// `HOME_VERB` / `HALL_VERB` row ids.
pub const ENTER: &str = "home-enter";
/// One of the table above, as the JS names it.
pub const BUY: &str = "home-buy";
/// One of the table above, as the JS names it.
pub const ENTRY: &str = "home-entry";
/// One of the table above, as the JS names it.
pub const SELL: &str = "home-sell";
/// One of the table above, as the JS names it.
pub const GIVE: &str = "home-give";
/// One of the table above, as the JS names it.
pub const TAKE: &str = "home-take";
/// One of the table above, as the JS names it.
pub const REFUSE: &str = "home-refuse";
/// `src/systems/homeRent.js RENT_VERB`.
pub const RENT: &str = "home-rent";
/// One of the table above, as the JS names it.
pub const HALL_BUY: &str = "home-hall";
/// One of the table above, as the JS names it.
pub const HALL_ENTRY: &str = "home-hall-entry";
/// One of the table above, as the JS names it.
pub const HALL_SELL: &str = "home-hall-sell";

/// `homeBuyRows`' ids.
pub const BUY_ROWS: [&str; 2] = [ENTER, BUY];
/// `homeOwnerRows`' ids.
pub const OWNER_ROWS: [&str; 4] = [ENTER, ENTRY, SELL, GIVE];

/// `hallEntryTurnable`: the service lets the reader set who may enter the hall.
pub fn hall_entry_turnable(home: Option<&Value>) -> bool {
    home.is_some_and(|h| truthy(h.get("hall")) && truthy(h.get("hallEntry")))
}
/// `hallSellable`.
pub fn hall_sellable(home: Option<&Value>) -> bool {
    home.is_some_and(|h| truthy(h.get("hall")) && is_true(h, "hallSell"))
}
/// `hallManaged`.
pub fn hall_managed(home: Option<&Value>) -> bool {
    hall_entry_turnable(home) || hall_sellable(home)
}

/// `homeHallRows`' ids: a hall's members' rows at a door that lets them in.
pub fn home_hall_rows(home: Option<&Value>, door: Door) -> Option<Vec<&'static str>> {
    if !home.is_some_and(|h| truthy(h.get("hall"))) || door != Door::Enter {
        return None;
    }
    let mut rows = vec![ENTER];
    if hall_entry_turnable(home) {
        rows.push(HALL_ENTRY);
    }
    if hall_sellable(home) {
        rows.push(HALL_SELL);
    }
    Some(rows)
}

/// `homeVisitorRows`' ids. `rent_days_left` is `src/net/homeLaw.js rentDaysLeft(home.tenant, now)`.
pub fn home_visitor_rows(home: Option<&Value>, door: Door, rent_days_left: f64) -> Option<Vec<&'static str>> {
    if home.is_some_and(|h| truthy(h.get("hall"))) {
        return home_hall_rows(home, door);
    }
    let h = home.filter(|h| truthy(Some(h)))?;
    if truthy(h.get("own")) {
        return None;
    }
    let offer: Vec<&str> = if truthy(h.get("offer")) { vec![TAKE, REFUSE] } else { vec![] };
    if rent_days_left > 0.0 {
        return Some([vec![ENTER, RENT], offer].concat());
    }
    if !truthy(h.get("rent")) || truthy(h.get("mine")) {
        return (!offer.is_empty()).then_some(offer);
    }
    let enter: &[&str] = if door == Door::Enter { &[ENTER] } else { &[] };
    Some([enter, &[RENT], &offer[..]].concat())
}

/// `homeHallBuyRow`'s stand: a guildmaster (rank 0) of a guild with no hall may buy one.
pub fn home_hall_buy_row(guild: Option<&Value>) -> bool {
    guild.is_some_and(|g| {
        truthy(Some(g)) && g.get("rank").and_then(Value::as_f64) == Some(0.0) && !truthy(g.get("hall"))
    })
}

/// `checkpointLanded`: a checkpoint's answer says the save landed (none asked counts).
pub fn checkpoint_landed(c: Option<&Value>) -> bool {
    match c {
        None => true,
        Some(Value::Bool(true)) => true,
        Some(v) => v.get("ok") == Some(&Value::Bool(true)),
    }
}

/// `src/systems/online/homeMute.js HOME_MUTE_VERB`: the door's two rows for a home hidden for me alone.
pub const HIDE_ROW: &str = "home-mute-hide";
/// One of the table above, as the JS names it.
pub const SHOW_ROW: &str = "home-mute-show";
