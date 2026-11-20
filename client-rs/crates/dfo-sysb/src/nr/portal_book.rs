//! The Portal Book (src/systems/portalBook.js): the house doors a character's Portal Stones open on. A spot is kept
//! from inside a house the player could walk into and is the front door outside it. Spots are plain JSON objects
//! (`k`, `n`, `t`, `m`, `b`, `d`, `a`, `w`), as the save holds them.

use crate::js::{num_v, safe_int_v, to_uint32, utf16_len, value_to_string};
use dfo_travel::camp::{POSE_BOUND, POSE_Y_BOUND};
use dfo_travel::world::world_pixel_ok;
use serde_json::{json, Map, Value};

/// The most spots one book keeps.
pub const PORTAL_BOOK_MAX: usize = 10;
/// The kinds of house a spot is kept at.
pub const PORTAL_BOOK_KINDS: [&str; 3] = ["home", "hall", "friend"];
/// The longest name a spot carries.
pub const PORTAL_SPOT_NAME_MAX: usize = 60;
/// The longest town a spot carries.
pub const PORTAL_SPOT_TOWN_MAX: usize = 40;
/// World units per map pixel.
const NATIVE_PIXEL: f64 = 32768.0;

fn finite3(a: &Value) -> Option<[f64; 3]> {
    let a = a.as_array().filter(|a| a.len() == 3)?;
    let mut out = [0.0; 3];
    for (o, v) in out.iter_mut().zip(a) {
        *o = v.as_f64().filter(|x| x.is_finite())?;
    }
    Some(out)
}

/// `nativeOnPixel(a, d)`: whether a native [x, y, z] stands on map pixel `d`.
pub fn native_on_pixel(a: [f64; 3], d: [f64; 2]) -> bool {
    (a[0] / NATIVE_PIXEL).floor() == d[0] && 499.0 - (a[2] / NATIVE_PIXEL).floor() == d[1]
}

/// `nativePointOk(a)`: a native point of the wire's law, answered as its three numbers.
pub fn native_point_ok(a: &Value) -> Option<[f64; 3]> {
    finite3(a).filter(|p| p[0].abs() <= POSE_BOUND && p[2].abs() <= POSE_BOUND && p[1].abs() <= POSE_Y_BOUND)
}

fn text_ok(s: Option<&Value>, max: usize, empty: bool) -> bool {
    let Some(s) = s.and_then(Value::as_str) else { return false };
    let n = utf16_len(s);
    (empty || n > 0) && n <= max && !s.chars().any(|c| (c as u32) < 0x20)
}

fn uint(v: Option<&Value>) -> bool {
    safe_int_v(v).is_some_and(|x| (0.0..=4_294_967_295.0).contains(&x))
}

/// `d`, a map pixel: two whole numbers each inside the world's span.
pub fn pixel_of(d: Option<&Value>) -> Option<[f64; 2]> {
    let d = d?.as_array().filter(|d| d.len() == 2)?;
    let x = d[0].as_f64().filter(|&x| crate::js::is_integer(x) && world_pixel_ok(x))?;
    let y = d[1].as_f64().filter(|&y| crate::js::is_integer(y) && world_pixel_ok(y))?;
    Some([x, y])
}

/// `readPortalSpot(s)`: a kept spot, or None when any field is outside its law.
pub fn read_portal_spot(s: &Value) -> Option<Value> {
    let o = s.as_object()?;
    let k = o.get("k").and_then(Value::as_str).filter(|k| PORTAL_BOOK_KINDS.contains(k))?;
    if !text_ok(o.get("n"), PORTAL_SPOT_NAME_MAX, k != "friend")
        || (k == "home" && o.get("n").and_then(Value::as_str) != Some(""))
        || !text_ok(o.get("t"), PORTAL_SPOT_TOWN_MAX, false)
    {
        return None;
    }
    if !uint(o.get("m")) || !uint(o.get("b")) {
        return None;
    }
    let d = pixel_of(o.get("d"))?;
    let a = o.get("a").and_then(native_point_ok).filter(|a| native_on_pixel(*a, d))?;
    let w = num_v(o.get("w")).filter(|w| w.is_finite())?;
    Some(json!({
        "k": k, "n": o["n"], "t": o["t"], "m": o["m"], "b": o["b"],
        "d": [d[0], d[1]], "a": [a[0], a[1], a[2]], "w": w,
    }))
}

fn same_house(a: &Value, b: &Value) -> bool {
    a["m"].as_f64() == b["m"].as_f64() && a["b"].as_f64() == b["b"].as_f64()
}

/// `readPortalBook(raw)`: its lawful spots, one a house, at most [`PORTAL_BOOK_MAX`].
pub fn read_portal_book(raw: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for s in raw.as_array().map(Vec::as_slice).unwrap_or_default() {
        if let Some(spot) = read_portal_spot(s) {
            if !out.iter().any(|o| same_house(o, &spot)) && out.len() < PORTAL_BOOK_MAX {
                out.push(spot);
            }
        }
    }
    out
}

/// What `portalSpotOf` reads of the house the player stands in.
#[derive(Clone, Debug, Default)]
pub struct SpotPlace {
    /// The online home the visit holds (`own`, `owner`, `hall`, `member`), or None.
    pub home: Option<Value>,
    /// Whether a Daggerfall deed in this save owns the building.
    pub deed: bool,
    pub map_id: f64,
    pub building_key: f64,
    pub town: Value,
    /// The map pixel `{ x, y }`.
    pub pixel: Value,
    /// The landing outside its front door (native).
    pub at: Value,
    pub yaw: Value,
}

fn slice16(s: &str, n: usize) -> String {
    crate::js::slice_units(s, n)
}

fn string_or_empty(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(v) => value_to_string(v),
    }
}

/// `portalSpotOf(place)`: the spot of the house the player stands in, or None.
pub fn portal_spot_of(p: &SpotPlace) -> Option<Value> {
    let home = p.home.as_ref().filter(|h| !h.is_null());
    let t = |v: Option<&Value>| crate::js::truthy(v);
    let k = match home {
        Some(h) if t(h.get("hall")) => "hall",
        Some(h) if t(h.get("own")) => "home",
        None if p.deed => "home",
        Some(_) => "friend",
        None => return None,
    };
    let n = match (k, home) {
        ("hall", Some(h)) if t(h.get("member")) => String::new(),
        ("hall", Some(h)) => string_or_empty(h.get("hall").and_then(|x| x.get("name"))),
        ("home", _) => String::new(),
        (_, Some(h)) => string_or_empty(h.get("owner")),
        _ => String::new(),
    };
    let mut spot = Map::new();
    spot.insert("k".into(), k.into());
    spot.insert("n".into(), slice16(&n, PORTAL_SPOT_NAME_MAX).into());
    spot.insert("t".into(), slice16(&string_or_empty(Some(&p.town)), PORTAL_SPOT_TOWN_MAX).into());
    spot.insert("m".into(), f64::from(to_uint32(p.map_id)).into());
    spot.insert("b".into(), f64::from(to_uint32(p.building_key)).into());
    spot.insert("d".into(), json!([p.pixel.get("x"), p.pixel.get("y")]));
    spot.insert("a".into(), p.at.clone());
    spot.insert("w".into(), p.yaw.clone());
    read_portal_spot(&Value::Object(spot))
}

/// `portalSpotLabel(s)`: "Your home in Daggerfall".
pub fn portal_spot_label(s: &Value) -> String {
    let town = string_or_empty(s.get("t"));
    let name = string_or_empty(s.get("n"));
    match s.get("k").and_then(Value::as_str) {
        Some("home") => format!("Your home in {town}"),
        Some("friend") => format!("{name}'s home in {town}"),
        _ if !name.is_empty() => format!("{name}'s hall in {town}"),
        _ => format!("Your guild's hall in {town}"),
    }
}

/// What the keep answers.
#[derive(Clone, Debug, PartialEq)]
pub enum Keep {
    /// The new book, and whether the same house moved its spot.
    Kept { book: Vec<Value>, again: bool },
    /// `spot` (outside its law) or `full`.
    Refused(&'static str),
}

/// `keepPortalSpot(book, spot)`: the spot written into a copy of the book.
pub fn keep_portal_spot(book: &Value, spot: &Value) -> Keep {
    let Some(s) = read_portal_spot(spot) else { return Keep::Refused("spot") };
    let mut list = read_portal_book(book);
    if let Some(i) = list.iter().position(|o| same_house(o, &s)) {
        list[i] = s;
        return Keep::Kept { book: list, again: true };
    }
    if list.len() >= PORTAL_BOOK_MAX {
        return Keep::Refused("full");
    }
    list.push(s);
    Keep::Kept { book: list, again: false }
}

/// `forgetPortalSpot(book, i)`: the book without its `i`th spot (a copy).
pub fn forget_portal_spot(book: &Value, i: f64) -> Vec<Value> {
    read_portal_book(book).into_iter().enumerate().filter(|(j, _)| *j as f64 != i).map(|(_, s)| s).collect()
}

/// The book's words (`PORTAL_BOOK_TEXT`).
pub mod text {
    use super::PORTAL_BOOK_MAX;
    pub const TITLE: &str = "Portal Book";
    pub const EMPTY: &str = "No spots kept. Open the book inside a house to keep its door.";
    pub const KEEP: &str = "K - keep this house";
    pub const FORGET: &str = "F - forget a spot";
    pub const FORGET_WHICH: &str = "Forget which spot?";
    pub const CLOSE: &str = "Esc - close";
    pub const NO_HOUSE: &str = "Keep a spot from inside your home, your guild hall or a friend's home.";
    pub const NO_STONE: &str = "You have no Portal Stone. Buy them at any shop.";
    pub const INDOORS: &str = "Go outside to open a portal. Keep this house with K.";
    /// `stones(n)`.
    pub fn stones(n: f64) -> String {
        if n == 1.0 {
            "You carry 1 Portal Stone.".into()
        } else {
            format!("You carry {} Portal Stones.", crate::js::number_to_string(n))
        }
    }
    pub fn kept(spot: &str) -> String {
        format!("Kept: {spot}.")
    }
    pub fn moved(spot: &str) -> String {
        format!("Spot moved: {spot}.")
    }
    pub fn forgot(spot: &str) -> String {
        format!("Forgot: {spot}.")
    }
    pub fn full() -> String {
        format!("The book is full. Forget a spot first ({PORTAL_BOOK_MAX} at most).")
    }
}

/// `portalBookLines()`: the book's lines on its item card.
pub fn portal_book_lines() -> [String; 3] {
    [
        format!("Keeps up to {PORTAL_BOOK_MAX} house doors."),
        "Use it inside a house to keep its door.".into(),
        "One Portal Stone opens a portal to a kept door.".into(),
    ]
}
