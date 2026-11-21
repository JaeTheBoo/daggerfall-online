//! A home's rooms to rent as the door and the owner's decorator say them (`src/systems/homeRent.js`), the home's sums
//! and accounts in words (`src/systems/homeWords.js`), and the scene an online home's things are kept under (`src/net/homeScene.js`).
//! The service rents, collects and keeps the tenancies; the client words them and asks.
//!
//! Full paths of the JS this module ports: `src/systems/homeWords.js`.

use serde_json::Value;

use crate::home::{
    rent_anchor_of, rent_cost, rent_days_left, rent_price_ok, rent_room_ok, rent_until, RENT_DAYS, RENT_DAYS_MAX,
    RENT_PRICE_MAX, RENT_PRICE_MIN, RENT_ROOMS_MAX,
};
use crate::js::{locale, max, min, num_str, safe_int};

/// `goldSum`: a sum with its thousands.
pub fn gold_sum(n: f64) -> String {
    locale(n)
}
/// `EMPIRE_ACCOUNT_WORDS`.
pub const EMPIRE_ACCOUNT_WORDS: &str = "your account at the Bank of the Empire";
/// `REGION_ACCOUNT_WORDS`.
pub const REGION_ACCOUNT_WORDS: &str = "this region's bank account";
/// `accountWords`: the account a home's sums moved in.
pub fn account_words(empire: bool) -> &'static str {
    if empire {
        EMPIRE_ACCOUNT_WORDS
    } else {
        REGION_ACCOUNT_WORDS
    }
}
/// `homeSceneName`: the scene an online home's things are kept under - the town's unsigned map id and the building key.
pub fn home_scene_name(map_id: f64, building_key: &str) -> String {
    format!("OnlineHome [MapID={}, BuildingKey={building_key}]", dfo_items::js::to_uint32(map_id))
}

/// `RENT_VERB`: the door's verb for a home with a room free.
pub const RENT_VERB: &str = "home-rent";
/// `RENT_PRICE_STEPS`.
pub const RENT_PRICE_STEPS: [f64; 4] = [-100.0, -10.0, 10.0, 100.0];
/// `RENT_PRICE_FIRST`.
pub const RENT_PRICE_FIRST: f64 = 50.0;
/// `RENT_NONE_FREE`.
pub const RENT_NONE_FREE: &str = "No room here is free to rent right now.";
/// `RENT_REALM_ONLY`.
pub const RENT_REALM_ONLY: &str = "Only an online character can rent a room.";

fn days(n: f64) -> String {
    format!("{} day{}", num_str(n), if n == 1.0 { "" } else { "s" })
}
/// `rentRowLabel`.
pub fn rent_row_label(from: f64) -> String {
    format!("Rent a room: from {} gold a day", gold_sum(from))
}
/// `rentTenantLabel`.
pub fn rent_tenant_label(days_left: f64) -> String {
    format!("Renew your room: {} left", days(days_left))
}
/// `rentWelcomeLine`.
pub fn rent_welcome_line(days_left: f64) -> String {
    format!("You rent a room here, with {} left. You can rest here.", days(days_left))
}
/// `rentPickLines`.
pub fn rent_pick_lines(owner: &str) -> [String; 2] {
    [
        format!("Rooms to rent in {owner}'s home."),
        format!("The rent is paid now, from your purse and {EMPIRE_ACCOUNT_WORDS}."),
    ]
}
/// `rentDaysLines`.
pub fn rent_days_lines(room: f64, price: f64) -> [String; 2] {
    [
        format!("Room {} - {} gold a day.", num_str(room), gold_sum(price)),
        "For how many days? These are real days.".into(),
    ]
}
/// `rentConfirmLines`.
pub fn rent_confirm_lines(room: f64, d: f64, price: f64) -> [String; 2] {
    [
        format!("Rent room {} for {}?", num_str(room), days(d)),
        format!("It costs {} gold.", gold_sum(rent_cost(price, d))),
    ]
}
/// `rentDoneLine`.
pub fn rent_done_line(room: f64, d: f64) -> String {
    format!("Room {} is yours for {}. The door will open for you.", num_str(room), days(d))
}
/// `rentShortLine`.
pub fn rent_short_line(cost: f64) -> String {
    format!("You need {} gold, in your purse and {EMPIRE_ACCOUNT_WORDS} together.", gold_sum(cost))
}
/// `RENT_FULL_LINE`.
pub fn rent_full_line() -> String {
    format!(
        "Your room is paid for {} days ahead, the most allowed. Renew it once some of those days have passed.",
        num_str(RENT_DAYS_MAX)
    )
}

fn is_true(v: &Value, k: &str) -> bool {
    v.get(k) == Some(&Value::Bool(true))
}
fn until_of(v: &Value) -> f64 {
    v.get("until").and_then(Value::as_f64).unwrap_or(f64::NAN)
}
/// `homeBedIsMine`: an online home's bed is the player's - its owner's, a hall member's, or its tenant's while the
/// tenancy runs (`home` the town answer's row).
pub fn home_bed_is_mine(home: Option<&Value>, now_s: f64) -> bool {
    let Some(h) = home.filter(|h| dfo_items::js::truthy(Some(h))) else { return false };
    is_true(h, "own")
        || (dfo_items::js::truthy(h.get("hall")) && dfo_items::js::truthy(h.get("member")))
        || rent_days_left(h.get("tenant").and_then(Value::as_f64).unwrap_or(f64::NAN), now_s) > 0.0
}
/// `rentDayRows`: the days the door offers for a room - those whose tenancy ends within RENT_DAYS_MAX days.
pub fn rent_day_rows(room: Option<&Value>, now_s: f64) -> Vec<f64> {
    let from = room.filter(|r| dfo_items::js::truthy(r.get("yours"))).map_or(0.0, until_of);
    RENT_DAYS.iter().copied().filter(|d| rent_until(now_s, from, *d).is_some()).collect()
}
/// `rentNoneLine`: what the door says with no room to rent.
pub fn rent_none_line(rooms: &[Value], now_s: f64) -> String {
    let Some(mine) =
        rooms.iter().find(|r| dfo_items::js::truthy(r.get("yours")) && !dfo_items::js::truthy(r.get("listed")))
    else {
        return RENT_NONE_FREE.into();
    };
    let left = rent_days_left(until_of(mine), now_s);
    format!(
        "Room {} is no longer offered to rent. It is yours for {} more {}, and cannot be renewed.",
        dfo_items::js::value_to_string(mine.get("room").unwrap_or(&Value::Null)),
        num_str(left),
        if left == 1.0 { "day" } else { "days" }
    )
}
/// `rentable`: the rooms a visitor may rent now - offered and free, or their own.
pub fn rentable(rooms: &[Value]) -> Vec<Value> {
    rooms
        .iter()
        .filter(|r| {
            dfo_items::js::truthy(r.get("listed"))
                && (!dfo_items::js::truthy(r.get("taken")) || dfo_items::js::truthy(r.get("yours")))
        })
        .cloned()
        .collect()
}
/// `rentPriceStep`: a price moved by `step`, kept within the law.
pub fn rent_price_step(price: f64, step: f64) -> f64 {
    min(RENT_PRICE_MAX, max(RENT_PRICE_MIN, (if rent_price_ok(price) { price } else { RENT_PRICE_FIRST }) + step))
}
/// `rentRowSub`: an owner's room row - not offered, offered at a price, or rented and until when.
pub fn rent_row_sub(offer: Option<&Value>, offerable: bool, now_s: f64) -> String {
    let Some(o) = offer else {
        return if offerable {
            "Not offered to rent".into()
        } else {
            format!("Only {} rooms can be offered", num_str(RENT_ROOMS_MAX))
        };
    };
    if dfo_items::js::truthy(o.get("taken")) {
        let left = rent_days_left(until_of(o), now_s);
        let tenant = match o.get("tenant") {
            None | Some(Value::Null) => "a tenant".to_string(),
            Some(t) => dfo_items::js::value_to_string(t),
        };
        let tail = if dfo_items::js::truthy(o.get("listed")) { "" } else { ", then no longer offered" };
        return format!("Rented by {tenant} - {} left{tail}", days(left));
    }
    if !dfo_items::js::truthy(o.get("listed")) {
        return "No longer offered to rent".into();
    }
    format!("Offered at {} gold a day", gold_sum(crate::js::to_number(o.get("price"))))
}
/// `rentAnchorOfRoom`: the anchor a found room is offered by - its eye, from the building's origin.
pub fn rent_anchor_of_room(eye: [f64; 3], origin: [f64; 3]) -> Option<[f64; 3]> {
    rent_anchor_of(&serde_json::json!([eye[0] - origin[0], eye[1] - origin[1], eye[2] - origin[2]]))
}

/// A room the house's walls part it into (src/systems/decor/decorRooms.js): its id, name and eye.
#[derive(Debug, Clone, PartialEq)]
pub struct FoundRoom {
    pub id: f64,
    pub name: String,
    pub eye: [f64; 3],
}
/// One of the owner's rows: a found room (or an offer whose room the walls no longer make, `id` None) beside its offer.
#[derive(Debug, Clone, PartialEq)]
pub struct RentRow {
    pub id: Option<f64>,
    pub name: String,
    pub eye: Option<[f64; 3]>,
    pub offer: Option<Value>,
    /// The room number an offer is written under.
    pub number: Option<f64>,
    pub offerable: bool,
}
/// `ARENA_TEXT.homeMove.roomMoved`: a room the arena's move carried, offered to nobody.
pub fn room_moved_text(n: &Value) -> String {
    format!("Room {} (moved, closes when its rent runs out)", dfo_items::js::value_to_string(n))
}
/// `rentRoomsView`: the owner's rooms - each found room beside the offer whose point stands in it (`room_of(point)`
/// the finder's room id), then every offer whose room is gone, so it can still be withdrawn.
pub fn rent_rooms_view(
    found: &[FoundRoom],
    offers: &[Value],
    room_of: impl Fn([f64; 3]) -> Option<f64>,
    origin: [f64; 3],
) -> Vec<RentRow> {
    let room_n = |o: &Value| safe_int(o.get("room"));
    let held: Vec<Value> = offers.iter().map(|o| o.get("room").cloned().unwrap_or(Value::Null)).collect();
    let is_held = |n: f64| held.iter().any(|h| h.as_f64() == Some(n));
    let next = (1..=RENT_ROOMS_MAX as i64).map(|n| n as f64).find(|n| !is_held(*n));
    let mut used: Vec<Value> = Vec::new();
    let mut rows = Vec::new();
    for f in found {
        let o = offers
            .iter()
            .find(|x| {
                let room = x.get("room").cloned().unwrap_or(Value::Null);
                if used.contains(&room) {
                    return false;
                }
                let Some(a) = x.get("anchor").and_then(Value::as_array) else { return false };
                let at = |i: usize| a.get(i).map_or(f64::NAN, |v| crate::js::to_number(Some(v)));
                room_of([origin[0] + at(0), origin[1] + at(1), origin[2] + at(2)]) == Some(f.id)
            })
            .cloned();
        if let Some(o) = &o {
            used.push(o.get("room").cloned().unwrap_or(Value::Null));
        }
        let number = match &o {
            Some(o) => room_n(o).or_else(|| o.get("room").and_then(Value::as_f64)),
            None if rent_room_ok(f.id) && !is_held(f.id) => Some(f.id),
            None => next,
        };
        rows.push(RentRow {
            id: Some(f.id),
            name: f.name.clone(),
            eye: Some(f.eye),
            offerable: number.is_some(),
            offer: o,
            number,
        });
    }
    for o in offers {
        let room = o.get("room").cloned().unwrap_or(Value::Null);
        if used.contains(&room) {
            continue;
        }
        let name = if o.get("anchor").is_some_and(Value::is_array) {
            format!("Room {} (its walls have changed)", dfo_items::js::value_to_string(&room))
        } else {
            room_moved_text(&room)
        };
        rows.push(RentRow {
            id: None,
            name,
            eye: None,
            offer: Some(o.clone()),
            number: room.as_f64(),
            offerable: false,
        });
    }
    rows
}
