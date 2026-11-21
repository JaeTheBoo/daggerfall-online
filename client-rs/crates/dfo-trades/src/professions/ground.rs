//! What the book reads of the ground and the bag: a node's id read back and a pixel's key (`src/net/nodeLaw.js`), the
//! witnessed ground's tiles (`src/net/witnessTileLaw.js`), and the carried counts (`src/net/bagLaw.js`).

use serde_json::Value;

use dfo_travel::js::{is_safe_integer, num_str, to_int32};
use dfo_travel::world::world_pixel_ok;

use super::law::{js_number, STORES_MAX, WITHDRAW_MAX};

/// A JS value as a template string writes it (`${v}`).
pub fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { js_string(x) }).collect::<Vec<_>>().join(",")
        }
        Value::Object(_) => "[object Object]".into(),
    }
}
/// `pixelKey(x, y)`.
pub fn pixel_key(x: &Value, y: &Value) -> String {
    format!("{},{}", js_string(x), js_string(y))
}
/// `pixelOk`: a pixel of the world's grid.
pub fn pixel_ok(x: f64, y: f64) -> bool {
    is_safe_integer(x) && is_safe_integer(y) && world_pixel_ok(x) && world_pixel_ok(y)
}
/// `DUNGEON_ID_MAX`: an unsigned 32-bit id.
pub const DUNGEON_ID_MAX: f64 = 4_294_967_295.0;
/// `dungeonOk`.
pub fn dungeon_ok(id: f64) -> bool {
    is_safe_integer(id) && (0.0..=DUNGEON_ID_MAX).contains(&id)
}

/// A node id read back (`parseNodeKey`), the parts the book reads.
#[derive(Clone, Debug, PartialEq)]
pub enum NodeKey {
    Body { day: f64, id: String },
    Haul { x: f64, y: f64, day: f64, id: String },
    Dvein { dungeon: f64, day: f64, slot: f64 },
    Node { kind: String, x: f64, y: f64, day: f64, slot: f64 },
}
/// A number in its one spelling: `-?` when allowed, 1..=`max` digits, no leading zero, never `-0`.
fn canon(s: &str, max: usize, signed: bool) -> Option<f64> {
    let (neg, d) = match s.strip_prefix('-') {
        Some(d) if signed => (true, d),
        _ => (false, s),
    };
    if d.is_empty() || d.len() > max || !d.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if d.len() > 1 && d.starts_with('0') || neg && d == "0" {
        return None;
    }
    let n: f64 = d.parse().ok()?;
    Some(if neg { -n } else { n })
}
fn hex12(s: &str) -> bool {
    s.len() == 12 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// `parseNodeKey`: a node's id in its one spelling, or None.
pub fn parse_node_key(s: &str) -> Option<NodeKey> {
    let p: Vec<&str> = s.split(':').collect();
    match p.as_slice() {
        ["body", day, id] => {
            let day = canon(day, 6, false)?;
            hex12(id).then(|| NodeKey::Body { day, id: (*id).into() })
        }
        ["haul", x, y, day, id] => {
            let (x, y, day) = (canon(x, 4, true)?, canon(y, 4, true)?, canon(day, 6, false)?);
            (hex12(id) && pixel_ok(x, y)).then(|| NodeKey::Haul { x, y, day, id: (*id).into() })
        }
        ["dvein", d, day, slot] => {
            let (dungeon, day, slot) = (canon(d, 10, false)?, canon(day, 6, false)?, canon(slot, 2, false)?);
            dungeon_ok(dungeon).then_some(NodeKey::Dvein { dungeon, day, slot })
        }
        [kind @ ("tree" | "herb" | "vein" | "boulder"), x, y, day, slot] => {
            let (x, y) = (canon(x, 4, true)?, canon(y, 4, true)?);
            let (day, slot) = (canon(day, 6, false)?, canon(slot, 2, false)?);
            pixel_ok(x, y).then(|| NodeKey::Node { kind: (*kind).into(), x, y, day, slot })
        }
        _ => None,
    }
}
/// `factConfirmed`: a pixel the witnesses confirmed (or confirmed and then disputed).
pub fn fact_confirmed(fact: &Value) -> bool {
    matches!(fact.get("state").and_then(Value::as_str), Some("confirmed" | "disputed"))
}

/// `WITNESS_TILE`: a tile's side in map pixels.
pub const WITNESS_TILE: f64 = 64.0;
/// `WITNESS_TILES_ASK`: the tiles one ask names at most.
pub const WITNESS_TILES_ASK: usize = 64;
/// `TILES_SPAN`: the world's grid in tiles each side of the Bay's corner.
pub const TILES_SPAN: f64 = 8192.0 / WITNESS_TILE;
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// `tileOk`.
pub fn tile_ok(tx: f64, ty: f64) -> bool {
    is_safe_integer(tx)
        && is_safe_integer(ty)
        && (-TILES_SPAN..TILES_SPAN).contains(&tx)
        && (-TILES_SPAN..TILES_SPAN).contains(&ty)
}
/// `tileOf`: the tile a map pixel lies in.
pub fn tile_of(x: f64, y: f64) -> (f64, f64) {
    ((x / WITNESS_TILE).floor(), (y / WITNESS_TILE).floor())
}
/// `tileKey`.
pub fn tile_key(tx: f64, ty: f64) -> String {
    format!("{},{}", num_str(tx), num_str(ty))
}
/// `unpackTile`: a tile's string as its pixels, or None for a string no tile wrote.
pub fn unpack_tile(tx: f64, ty: f64, s: &Value) -> Option<Vec<(f64, f64)>> {
    let s = s.as_str()?;
    // a string's length in UTF-16 units, as `s.length % 2` reads it
    if !tile_ok(tx, ty) || s.encode_utf16().count() % 2 != 0 {
        return None;
    }
    let (x0, y0) = (tx * WITNESS_TILE, ty * WITNESS_TILE);
    let digit = |c: char| DIGITS.iter().position(|d| *d as char == c);
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    for pair in chars.chunks(2) {
        let (r, c) = (digit(pair[0])?, digit(*pair.get(1)?)?);
        out.push((x0 + c as f64, y0 + r as f64));
    }
    Some(out)
}

// ---- src/net/bagLaw.js: what a character carries, counted ----

/// `CARRIED_MAX`: the service's carried count of one material, at most.
pub const CARRIED_MAX: f64 = STORES_MAX;
/// `DEPOSIT_MAX`: one deposit, at most.
pub const DEPOSIT_MAX: f64 = WITHDRAW_MAX;
/// `LOOSE_ORIGIN`: a station's put-in from the pack.
pub const LOOSE_ORIGIN: &str = "loose";
/// `x | 0` of a field.
pub fn int_of(v: Option<&Value>) -> f64 {
    f64::from(to_int32(js_number(v)))
}
/// A carried count's three origins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carried {
    pub own: f64,
    pub bought: f64,
    pub gold: f64,
}
/// `clampCarried`: a count cut to what the pack holds - gold's first, bought, then own.
pub fn clamp_carried(c: &Value, held: f64) -> Carried {
    let mut out = Carried {
        own: int_of(c.get("own")).max(0.0),
        bought: int_of(c.get("bought")).max(0.0),
        gold: int_of(c.get("gold")).max(0.0),
    };
    let mut over = out.own + out.bought + out.gold - f64::from(to_int32(held)).max(0.0);
    for slot in [&mut out.gold, &mut out.bought, &mut out.own] {
        if over <= 0.0 {
            break;
        }
        let cut = over.min(*slot);
        *slot -= cut;
        over -= cut;
    }
    out
}
/// `carriedTotal`.
pub fn carried_total(c: Option<&Value>) -> f64 {
    let f = |k: &str| int_of(c.and_then(|c| c.get(k)));
    f("own") + f("bought") + f("gold")
}
/// `carriedUsable`: the count as far as the pack still holds it, never gold's.
pub fn carried_usable(c: &Value, held: f64) -> f64 {
    let k = clamp_carried(c, held);
    k.own + k.bought
}
/// `carriedWorkable`: every unit held but the gold-bought ones the count still names.
pub fn carried_workable(c: &Value, held: f64) -> f64 {
    f64::max(0.0, f64::from(to_int32(held)).max(0.0) - clamp_carried(c, held).gold)
}
/// `extraStored`: a carried harvest's second find went to the Stores.
pub fn extra_stored(d: &Value) -> bool {
    d.get("carry") == Some(&Value::Bool(true))
        && d.get("extra").is_some_and(Value::is_string)
        && d.get("extraCarried").is_none_or(Value::is_null)
}
