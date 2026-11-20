//! The tavern's law (src/systems/tavern.js, DaggerfallTavernWindow, FormulaHelper.CalculateRoomCost): room rental
//! and the food-and-drink menu. The window is the drawing crates'. Rooms are the save's records as JSON.
//!
//! CLIENT-DECIDES: `rentRoom` rolls the bed a fresh room is given (src/systems/tavern.js:207); online the home's rentRoom act
//! (src/systems/serviceActs.js) prices and books the room, so the server would only need to roll the bed index too.

use dfo_economy::trade_modes::{calculate_trade_price, essential_price, holiday_id, Skills};
use serde_json::{json, Value};

/// TEXT.RSC: too many days (`TOO_MANY_DAYS_ID`).
pub const TOO_MANY_DAYS_ID: u32 = 16;
/// TEXT.RSC: the price offer (`OFFER_PRICE_ID`).
pub const OFFER_PRICE_ID: u32 = 262;
/// TEXT.RSC: how many more days (`HOW_MANY_ADDITIONAL_DAYS_ID`).
pub const HOW_MANY_ADDITIONAL_DAYS_ID: u32 = 5100;
/// TEXT.RSC: how many days (`HOW_MANY_DAYS_ID`).
pub const HOW_MANY_DAYS_ID: u32 = 5102;
/// The knight's free room line.
pub const ROOM_FREE_FOR_KNIGHT: &str = "The room is free for a knight such as you.";
/// The Heart's Day free room line.
pub const ROOM_FREE_HEARTS_DAY: &str = "Room is free due to Heart's Day.";
/// The meal refused line.
pub const YOU_ARE_NOT_HUNGRY: &str = "You are not hungry.";
/// The menu, in DFU's order (`TAVERN_MENU`), English.
pub const TAVERN_MENU: [&str; 11] = [
    "Ale (1 gold)",
    "Beer (1 gold)",
    "Mead (2 gold)",
    "Wine (3 gold)",
    "Bread (1 gold)",
    "Broth (1 gold)",
    "Cheese (2 gold)",
    "Fowl (3 gold)",
    "Gruel (2 gold)",
    "Pie (2 gold)",
    "Stew (3 gold)",
];
/// Each row's price (`TAVERN_PRICES`).
pub const TAVERN_PRICES: [f64; 11] = [1.0, 1.0, 2.0, 3.0, 1.0, 1.0, 2.0, 3.0, 2.0, 2.0, 3.0];
/// The rental ceiling, days already rented counting (`MAX_RENTAL_DAYS`).
pub const MAX_RENTAL_DAYS: f64 = 350.0;
/// Heart's Day's day of the year.
pub const HEARTS_DAY: f64 = 46.0;
/// The nightly rate.
pub const ROOM_COST_PER_DAY: f64 = 7.0;
/// Four game hours between meals (`EAT_INTERVAL_MINUTES`).
pub const EAT_INTERVAL_MINUTES: f64 = 240.0;
/// src/systems/holidays.js HOLIDAYS.Harvest_End.
const HARVEST_END: f64 = 37.0;
/// src/systems/holidays.js HOLIDAYS.New_Life.
const NEW_LIFE: f64 = 1.0;

/// `tavernMenuPrice(index, { online })`: the row's price, online the essentials' half.
pub fn tavern_menu_price(index: usize, online: bool) -> Option<f64> {
    TAVERN_PRICES.get(index).map(|p| essential_price(*p, online))
}

/// `tavernMenuLabels({ online })`: the menu's rows with each row's own price (English lines).
pub fn tavern_menu_labels(online: bool) -> Vec<String> {
    TAVERN_MENU
        .iter()
        .zip(TAVERN_PRICES)
        .map(|(line, p)| {
            // the last number before the closing bracket: every English line is "<name> (<n> gold)"
            let open = line.rfind('(').map_or(0, |i| i + 1);
            let digits = line[open..].find(|c: char| !c.is_ascii_digit()).map_or(line.len(), |e| open + e);
            format!("{}{}{}", &line[..open], crate::js::number_to_string(essential_price(p, online)), &line[digits..])
        })
        .collect()
}

/// `calculateRoomCost(days, date)`: `{ cost, freeForHeartsDay }`; a stay that starts on or before Heart's Day and
/// runs past it loses one night's charge. `doy` is the date's day of the year.
pub fn calculate_room_cost(days: f64, doy: f64) -> (f64, bool) {
    let cost = if doy <= HEARTS_DAY && doy + days > HEARTS_DAY {
        ROOM_COST_PER_DAY * (days - 1.0)
    } else {
        ROOM_COST_PER_DAY * days
    };
    (cost, cost == 0.0)
}

/// `roomPrice(days, date, quality, skills, { online })`: the haggled room cost, online the essentials' half.
/// `page_online` is the haggle's own isOnlinePage() (its skills held to 0..100).
pub fn room_price(days: f64, doy: f64, quality: f64, skills: Skills, online: bool, page_online: bool) -> f64 {
    essential_price(
        calculate_trade_price(calculate_room_cost(days, doy).0, quality, skills, false, page_online),
        online,
    )
}

fn expiry(room: &Value) -> f64 {
    room.get("expiryMinutes").map_or(f64::NAN, |v| crate::js::to_number(Some(v)))
}

/// `roomRemainingHours(room, now)`: the hours left, rounded up; -1 for no room.
pub fn room_remaining_hours(room: Option<&Value>, now: f64) -> f64 {
    room.map_or(-1.0, |r| ((expiry(r) - now) / 60.0).ceil())
}

/// `removeExpiredRooms(rooms, now)`: the rooms with an hour or more left. The host drops each removed room's
/// permanent scene (src/systems/sceneCache.js) itself.
pub fn remove_expired_rooms(rooms: &[Value], now: f64) -> Vec<Value> {
    rooms.iter().filter(|r| room_remaining_hours(Some(r), now) >= 1.0).cloned().collect()
}

/// `findRentedRoom(rooms, mapId, buildingKey, inn)`: this inn's room by map and building, while its layout stands
/// (`stands`, src/systems/layoutPins.js recordStands); else, at an inn, a room in this town whose building no longer stands.
pub fn find_rented_room(
    rooms: &[Value],
    map_id: &Value,
    building_key: &Value,
    inn: bool,
    stands: impl Fn(&Value) -> bool,
) -> Option<usize> {
    let same = |r: &Value, k: &str, v: &Value| crate::js::strict_eq(r.get(k), Some(v));
    rooms
        .iter()
        .position(|r| same(r, "mapId", map_id) && same(r, "buildingKey", building_key) && stands(r))
        .or_else(|| if inn { rooms.iter().position(|r| same(r, "mapId", map_id) && !stands(r)) } else { None })
}

/// `daysAlreadyRented(room, now)`: whole days still to run, never below 0.
pub fn days_already_rented(room: Option<&Value>, now: f64) -> f64 {
    let Some(r) = room else { return 0.0 };
    let days = ((expiry(r) - now) / (24.0 * 60.0)).trunc();
    if days < 0.0 {
        0.0
    } else {
        days
    }
}

/// `Number.parseInt(input, 10)`: leading blanks, a sign, then digits; NaN when none.
fn parse_int(input: &str) -> f64 {
    let s = crate::js::trim(input);
    let (neg, rest) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return f64::NAN;
    }
    let n: f64 = digits.parse().unwrap_or(f64::NAN);
    if neg {
        -n
    } else {
        n
    }
}

/// What `rentalDecision` is asked with.
#[derive(Clone, Debug, Default)]
pub struct RentalAsk<'a> {
    /// This inn's room, if rented.
    pub room: Option<&'a Value>,
    /// The game clock's minutes.
    pub now_minutes: f64,
    /// The date's day of the year.
    pub doy: f64,
    /// The inn's quality.
    pub quality: f64,
    /// KnightlyOrder.FreeTavernRooms.
    pub free: bool,
    /// The haggle's skills.
    pub skills: Skills,
    /// Online: the essentials' half.
    pub online: bool,
    /// The haggle's isOnlinePage().
    pub page_online: bool,
}

/// `rentalDecision(input, ask)`: `{ kind: 'ignore' | 'tooMany' | 'free' | 'offer', days, price, heartsDay }`.
pub fn rental_decision(input: &str, a: &RentalAsk) -> Value {
    let days = parse_int(input);
    if !days.is_finite() || days < 1.0 {
        return json!({ "kind": "ignore" });
    }
    if days + days_already_rented(a.room, a.now_minutes) > MAX_RENTAL_DAYS {
        return json!({ "kind": "tooMany", "days": days });
    }
    if a.free {
        return json!({ "kind": "free", "days": days });
    }
    let (cost, hearts) = calculate_room_cost(days, a.doy);
    let price = essential_price(calculate_trade_price(cost, a.quality, a.skills, false, a.page_online), a.online);
    json!({ "kind": "offer", "days": days, "price": price, "heartsDay": hearts })
}

/// `rentRoom(rooms, ...)`'s renewal: the room's expiry runs `days` longer, and its nights with it where it counts
/// them.
pub fn renew_room(room: &mut Value, days: f64) {
    let e = expiry(room) + 24.0 * 60.0 * days;
    if let Some(o) = room.as_object_mut() {
        o.insert("expiryMinutes".into(), json!(e));
        if let Some(n) = o.get("nights").and_then(Value::as_f64) {
            o.insert("nights".into(), json!(n + days));
        }
    }
}

/// `rentRoom`'s fresh record: a bed of `bed_count` picked by `roll01`. The host stamps the inn's layout
/// (src/systems/layoutPins.js stampLayout) and adds the room's permanent scene.
pub fn fresh_room(
    name: &Value,
    map_id: &Value,
    building_key: &Value,
    bed_count: f64,
    now: f64,
    days: f64,
    roll01: f64,
) -> Value {
    json!({
        "name": name, "mapId": map_id, "buildingKey": building_key,
        "allocatedBedIndex": (roll01 * crate::js::max(1.0, bed_count)).floor(),
        "expiryMinutes": now + 24.0 * 60.0 * days, "nights": days,
    })
}

/// `canEat(lastAte, now)`: four game hours since the last meal (`None` is never).
pub fn can_eat(last_ate: Option<f64>, now: f64) -> bool {
    now - last_ate.unwrap_or(0.0) >= EAT_INTERVAL_MINUTES
}

/// `eatOrDrink(index, { gold, gameMinutes, online })`: `{ kind: 'ignore' | 'poor' | 'ate', spend, heal }`.
/// Harvest's End halves a price (at least 1); New Life feeds for nothing and heals as if bought.
pub fn eat_or_drink(index: usize, gold: f64, game_minutes: f64, online: bool) -> Value {
    let Some(&base) = TAVERN_PRICES.get(index) else { return json!({ "kind": "ignore" }) };
    let holiday = holiday_id(game_minutes, 0.0);
    let mut price = base;
    if holiday == HARVEST_END {
        price = (price / 2.0).floor();
        if price == 0.0 {
            price = 1.0;
        }
    }
    let new_life = holiday == NEW_LIFE;
    let cost = essential_price(price, online);
    if !new_life && gold < cost {
        return json!({ "kind": "poor" });
    }
    json!({ "kind": "ate", "spend": if new_life { 0.0 } else { cost }, "heal": 2.0 * price })
}
