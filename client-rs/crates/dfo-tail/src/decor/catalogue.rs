//! `src/systems/decor/decorCatalogue.js`'s lookups and filters: a piece's kind and key, which models furnish a
//! dungeon or a street, the size bands, a room's offer and the panel's filters. Building the catalogue itself
//! (`collectDecor`, `decorCatalogue`) reads the game's blocks and the world's tables, and is the scan's.

use std::cmp::Ordering;
use std::collections::HashSet;

use serde_json::Value;

use super::doorways::is_door_model;
use super::law::decor_price;
use super::val::{at, get, is_str, js_number, js_to_string, nullish, safe_int, strict_eq, truthy};

/// `DECOR_KINDS`: each kind and the panel's word for it, in the panel's order.
pub const DECOR_KINDS: [(&str, &str); 22] = [
    ("bed", "Beds"),
    ("storage", "Storage"),
    ("shelf", "Shelves"),
    ("furniture", "Furniture"),
    ("door", "Doors"),
    ("light", "Lights"),
    ("clothing", "Clothing"),
    ("boxes", "Boxes and bottles"),
    ("arms", "Arms and armor"),
    ("books", "Books and scrolls"),
    ("misc", "Odds and ends"),
    ("treasure", "Treasure"),
    ("decor", "Decorations"),
    ("statues", "Statues"),
    ("tools", "Tools"),
    ("animals", "Animals"),
    ("remains", "Remains"),
    ("people", "Vendors"),
    ("dungeon", "Dungeon pieces"),
    ("outdoor", "Outdoors"),
    ("nature", "Trees and plants"),
    ("mods", "Town mods' furnishings"),
];
/// `DECOR_KINDS[kind]`.
pub fn decor_kind_word(kind: &str) -> Option<&'static str> {
    DECOR_KINDS.iter().find(|(k, _)| *k == kind).map(|(_, w)| *w)
}
/// `KIND_ONE[kind]`: a kind's word for one piece of it.
pub fn decor_kind_one(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "bed" => "Bed",
        "storage" => "Cupboard",
        "shelf" => "Shelves",
        "furniture" => "Furniture",
        "door" => "Door",
        "light" => "Light",
        "clothing" => "Clothing",
        "boxes" => "Box",
        "arms" => "Arms",
        "books" => "Books",
        "misc" => "Odds and ends",
        "treasure" => "Treasure",
        "decor" => "Decoration",
        "people" => "Vendor",
        "dungeon" => "Dungeon piece",
        "outdoor" => "Outdoor piece",
        "nature" => "Plant",
        "mods" => "Furnishing",
        "statues" => "Statue",
        "tools" => "Tool",
        "animals" => "Animal",
        "remains" => "Remains",
        _ => return None,
    })
}
/// TEXTURE.210, the lights.
pub const LIGHTS_ARCHIVE: f64 = 210.0;
/// `LIGHT_NAMES[record]`: TEXTURE.210's records as DFU's light table names them.
pub fn light_name(record: f64) -> Option<&'static str> {
    Some(match record as i64 {
        _ if record.fract() != 0.0 => return None,
        0 => "Bowl with fire",
        1 => "Campfire",
        2 => "Skull candle",
        3 => "Candle",
        4 => "Candle with base",
        5 => "Candleholder with three candles",
        6 => "Skull torch",
        8 => "Turquoise lamp",
        9 => "Chandelier with candles",
        11 => "Candle in lamp",
        13 => "Round lamp",
        17 => "Mounted torch",
        20 => "Brazier torch",
        21 => "Standing candle",
        22 => "Round lantern",
        24 => "Lantern with long chain",
        25 => "Lantern with medium chain",
        26 => "Lantern with short chain",
        27 => "Lantern",
        _ => return None,
    })
}

/// A table keyed as a JS object is: by the key's spelling.
fn keyed<'a>(table: &[(&str, &'a str)], key: &Value) -> Option<&'a str> {
    let k = js_to_string(key);
    table.iter().find(|(t, _)| *t == k).map(|(_, v)| *v)
}
const FLAT_ARCHIVE_KIND: [(&str, &str); 7] = [
    ("204", "clothing"),
    ("205", "boxes"),
    ("207", "arms"),
    ("209", "books"),
    ("210", "light"),
    ("211", "misc"),
    ("216", "treasure"),
];
const FLAT_WHAT: [(&str, &str); 18] = [
    ("53", "outdoor"),
    ("96", "remains"),
    ("97", "statues"),
    ("98", "statues"),
    ("100", "dungeon"),
    ("190", "dungeon"),
    ("200", "decor"),
    ("201", "animals"),
    ("202", "statues"),
    ("203", "statues"),
    ("206", "remains"),
    ("208", "decor"),
    ("212", "outdoor"),
    ("213", "nature"),
    ("214", "tools"),
    ("218", "boxes"),
    ("300", "dungeon"),
    ("301", "nature"),
];
const FLAT_100_WHAT: [(&str, &str); 13] = [
    ("9", "remains"),
    ("10", "remains"),
    ("11", "remains"),
    ("12", "remains"),
    ("17", "remains"),
    ("18", "remains"),
    ("23", "remains"),
    ("24", "remains"),
    ("25", "remains"),
    ("26", "remains"),
    ("27", "remains"),
    ("28", "remains"),
    ("29", "remains"),
];
const FLAT_190_WHAT: [(&str, &str); 3] = [("10", "statues"), ("11", "statues"), ("12", "statues")];
/// `FLAT_BASE[archive]`: a re-filed archive's own word for one piece.
pub fn flat_base(archive: &Value) -> Option<&'static str> {
    keyed(&[("213", "Houseplant"), ("301", "Crop"), ("218", "Pot")], archive)
}
const MODEL_WHAT: [(&str, &str); 26] = [
    ("62317", "statues"),
    ("62323", "statues"),
    ("62324", "statues"),
    ("62325", "statues"),
    ("62326", "statues"),
    ("62327", "statues"),
    ("62328", "statues"),
    ("62329", "statues"),
    ("62330", "statues"),
    ("74009", "statues"),
    ("74201", "statues"),
    ("74082", "statues"),
    ("74086", "statues"),
    ("74091", "statues"),
    ("74237", "statues"),
    ("74221", "arms"),
    ("74224", "arms"),
    ("74225", "arms"),
    ("74226", "arms"),
    ("74227", "arms"),
    ("74228", "arms"),
    ("99800", "arms"),
    ("74800", "decor"),
    ("74804", "decor"),
    ("74806", "decor"),
    ("75800", "decor"),
];
const EXTERIOR_FIRST: f64 = 43000.0;
const EXTERIOR_LAST: f64 = 43999.0;
/// `src/systems/roleplayRealism/rrRealism.js` BED_MODELS.
pub const BED_MODELS: [f64; 3] = [41000.0, 41001.0, 41002.0];
/// `src/systems/shopStock.js` CONTAINER_MODEL_OFFSET and SHOP_SHELF_MODEL_INDICES.
pub const CONTAINER_MODEL_OFFSET: f64 = 41000.0;
pub const SHOP_SHELF_MODEL_INDICES: [f64; 27] = [
    5.0, 6.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 26.0, 28.0, 29.0, 31.0, 35.0, 36.0, 37.0, 40.0,
    41.0, 42.0, 44.0, 46.0, 47.0, 48.0, 49.0, 808.0,
];
/// `src/systems/containers.js` HOUSE_CONTAINER_GROUP and HOUSE_CONTAINER_INDICES.
pub const HOUSE_CONTAINER_GROUP: f64 = 418.0;
pub const HOUSE_CONTAINER_INDICES: [f64; 13] =
    [3.0, 4.0, 7.0, 8.0, 27.0, 32.0, 33.0, 34.0, 35.0, 37.0, 38.0, 50.0, 51.0];

/// `isShopShelfModel(model)`.
pub fn is_shop_shelf_model(model: Option<&Value>) -> bool {
    SHOP_SHELF_MODEL_INDICES.contains(&(js_number(model) - CONTAINER_MODEL_OFFSET))
}
/// `isHouseContainerModel(model)`.
pub fn is_house_container_model(model: Option<&Value>) -> bool {
    let m = js_number(model);
    (m / 100.0).floor() == HOUSE_CONTAINER_GROUP || HOUSE_CONTAINER_INDICES.contains(&(m - CONTAINER_MODEL_OFFSET))
}
/// `modelKind(model)`: door, bed, shelf, storage or furniture.
pub fn model_kind(model: Option<&Value>) -> &'static str {
    if is_door_model(model) {
        "door"
    } else if model.and_then(Value::as_f64).is_some_and(|m| BED_MODELS.contains(&m)) {
        "bed"
    } else if is_shop_shelf_model(model) {
        "shelf"
    } else if is_house_container_model(model) {
        "storage"
    } else {
        "furniture"
    }
}
/// `flatKind(archive)`: the archive's filing, else a decoration.
pub fn flat_kind(archive: &Value) -> &'static str {
    keyed(&FLAT_ARCHIVE_KIND, archive).unwrap_or("decor")
}
/// `decorWhatKind(what)`: what a piece is, by its picture or its model, or None where nothing says.
pub fn decor_what_kind(what: Option<&Value>) -> Option<&'static str> {
    let model = get(what, "model");
    if !nullish(model) {
        let filed = model_kind(model);
        if filed != "furniture" {
            return Some(filed);
        }
        let m = model?;
        if let Some(k) = keyed(&MODEL_WHAT, m) {
            return Some(k);
        }
        let n = js_number(Some(m));
        if (DECOR_FURNITURE_FIRST..EXTERIOR_FIRST).contains(&n) {
            return Some("furniture");
        }
        return (EXTERIOR_FIRST..=EXTERIOR_LAST).contains(&n).then_some("outdoor");
    }
    let flat = get(what, "flat").filter(|f| f.is_array())?;
    let a = at(Some(flat), 0).cloned().unwrap_or(Value::Null);
    let r = at(Some(flat), 1).cloned().unwrap_or(Value::Null);
    if let Some(k) = keyed(&FLAT_ARCHIVE_KIND, &a) {
        return Some(k);
    }
    let rec = match js_to_string(&a).as_str() {
        "100" => keyed(&FLAT_100_WHAT, &r),
        "190" => keyed(&FLAT_190_WHAT, &r),
        _ => None,
    };
    rec.or_else(|| keyed(&FLAT_WHAT, &a))
}

/// `decorKey(what)`: `m41000` or `f210.4`.
pub fn decor_key(what: &Value) -> String {
    let s = |v: Option<&Value>| v.map_or_else(|| "undefined".to_string(), js_to_string);
    if !nullish(what.get("model")) {
        format!("m{}", s(what.get("model")))
    } else {
        let f = what.get("flat");
        format!("f{}.{}", s(at(f, 0)), s(at(f, 1)))
    }
}

/// `DECOR_FROM[place]`: where a piece was found, in the order a shared name is numbered.
pub fn decor_from(place: &str) -> Option<f64> {
    ["room", "dungeon", "street", "nature", "mod", "modstreet"].iter().position(|p| *p == place).map(|i| i as f64)
}
fn mod_from(v: Option<&Value>) -> bool {
    is_str(v, "mod") || is_str(v, "modstreet")
}
/// `isDecorModEntry(e)`: a town mod's piece.
pub fn is_decor_mod_entry(e: Option<&Value>) -> bool {
    mod_from(get(e, "from"))
}
pub const DECOR_FURNITURE_FIRST: f64 = 41000.0;
pub const DECOR_FURNITURE_LAST: f64 = 43999.0;
/// `DECOR_FREE_STANDING`: the pieces among a dungeon's architecture ids that stand free all the same.
pub const DECOR_FREE_STANDING: [f64; 37] = [
    60512.0, 60520.0, 62317.0, 62318.0, 62319.0, 62321.0, 62323.0, 62324.0, 62325.0, 62326.0, 62327.0, 62328.0,
    62329.0, 62330.0, 74009.0, 74201.0, 74069.0, 74071.0, 74072.0, 74073.0, 74082.0, 74086.0, 74091.0, 74237.0,
    74094.0, 74221.0, 74224.0, 74225.0, 74226.0, 74227.0, 74228.0, 74229.0, 74800.0, 74804.0, 74806.0, 75800.0,
    99800.0,
];
/// `src/player/enterExit.js` LADDER_MODEL_ID.
pub const LADDER_MODEL_ID: f64 = 41409.0;
/// `src/world/rmbLayout.js` WINDMILL_MODEL_ID, BULLETIN_BOARD_MODEL_ID and the city gates.
pub const WINDMILL_MODEL_ID: f64 = 41600.0;
pub const BULLETIN_BOARD_MODEL_ID: f64 = 41739.0;
pub const CITY_GATE_OPEN_MODEL_ID: f64 = 446.0;
pub const CITY_GATE_CLOSED_MODEL_ID: f64 = 447.0;
/// `isDungeonFurnishing(id)`.
pub fn is_dungeon_furnishing(id: Option<&Value>) -> bool {
    safe_int(id).is_some_and(|id| {
        id != LADDER_MODEL_ID
            && ((DECOR_FURNITURE_FIRST..=DECOR_FURNITURE_LAST).contains(&id) || DECOR_FREE_STANDING.contains(&id))
    })
}
/// `isStreetPiece(id)`.
pub fn is_street_piece(id: Option<&Value>) -> bool {
    safe_int(id).is_some_and(|id| {
        id > 0.0
            && id != LADDER_MODEL_ID
            && id != WINDMILL_MODEL_ID
            && id != BULLETIN_BOARD_MODEL_ID
            && id != CITY_GATE_OPEN_MODEL_ID
            && id != CITY_GATE_CLOSED_MODEL_ID
    })
}
pub const DECOR_NATURE_RECORDS: f64 = 31.0;

/// `decorSize(radiusMetres)`: small, medium or large, or None for no size.
pub fn decor_size(radius: Option<f64>) -> Option<&'static str> {
    let r = radius?;
    if !(r > 0.0) {
        return None;
    }
    Some(if r < 0.5 {
        "small"
    } else if r < 1.25 {
        "medium"
    } else {
        "large"
    })
}
/// `DECOR_SIZES[band]` in English.
pub fn decor_size_word(band: &str) -> Option<&'static str> {
    match band {
        "small" => Some("Small"),
        "medium" => Some("Medium"),
        "large" => Some("Large"),
        _ => None,
    }
}

/// A room as `decorRoomEntries` reads it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoomOffer {
    pub hall: bool,
    pub yard: bool,
    pub seat: bool,
    pub nature_base: Option<Value>,
}
/// `decorRoomEntries(entries, room, show, mods)`: the catalogue a room offers. `show` the Show Nudity setting, `mods`
/// the keys of the town mods' pieces standing now (None: none).
pub fn decor_room_entries<'a>(
    entries: &'a [Value],
    room: Option<&RoomOffer>,
    show: bool,
    mods: Option<&HashSet<String>>,
) -> Vec<&'a Value> {
    let nude = !show;
    let hall = room.is_some_and(|r| r.hall);
    let yard = room.is_some_and(|r| r.yard);
    let seat = room.is_some_and(|r| r.seat);
    let base = room.and_then(|r| r.nature_base.as_ref());
    entries
        .iter()
        .filter(|e| {
            let e = Some(*e);
            (!truthy(get(e, "hall")) || (hall && !yard))
                && !(!nullish(get(e, "guild")) && seat)
                && !(yard && is_str(get(e, "kind"), "door"))
                && !(nude && truthy(get(e, "nude")))
                && (!truthy(get(e, "outside")) || yard || truthy(get(e, "inRoom")))
                && (nullish(get(e, "nature")) || strict_eq(get(e, "nature"), base))
                && (!mod_from(get(e, "from"))
                    || get(e, "key").and_then(Value::as_str).is_some_and(|k| mods.is_some_and(|m| m.contains(k))))
        })
        .collect()
}

/// The panel's filters (`filterDecor`'s options).
#[derive(Debug, Clone, Default)]
pub struct DecorFilter {
    pub kinds: Option<Vec<String>>,
    pub text: String,
    pub size: Option<String>,
    pub storage: Option<bool>,
    pub light: Option<bool>,
    pub favourite: Option<HashSet<String>>,
    /// "common" (as listed), "name" or "price".
    pub sort: String,
}
/// `filterDecor(entries, opts)`: `radius_of` the host's measure (None while unmeasured), `name_cmp` the names'
/// `localeCompare`.
pub fn filter_decor<'a>(
    entries: &'a [Value],
    o: &DecorFilter,
    radius_of: &dyn Fn(&Value) -> Option<f64>,
    name_cmp: &dyn Fn(&str, &str) -> Ordering,
) -> Vec<&'a Value> {
    let want = o.kinds.as_ref().filter(|k| !k.is_empty());
    let text = o.text.to_lowercase();
    let words: Vec<&str> = text.split(super::val::is_js_space).filter(|w| !w.is_empty()).collect();
    let mut out: Vec<&Value> = entries
        .iter()
        .filter(|e| {
            let ev = Some(*e);
            if want.is_some_and(|w| !w.iter().any(|k| is_str(get(ev, "kind"), k))) {
                return false;
            }
            if let Some(f) = &o.favourite {
                if !get(ev, "key").and_then(Value::as_str).is_some_and(|k| f.contains(k)) {
                    return false;
                }
            }
            if let Some(s) = o.storage {
                if get(ev, "storage") != Some(&Value::Bool(s)) {
                    return false;
                }
            }
            if let Some(l) = o.light {
                if (get(ev, "light") != Some(&Value::Null)) != l {
                    return false;
                }
            }
            if let Some(size) = &o.size {
                if decor_size(radius_of(e)) != Some(size.as_str()) {
                    return false;
                }
            }
            if !words.is_empty() {
                let word = get(ev, "kind").and_then(Value::as_str).and_then(decor_kind_word).unwrap_or("undefined");
                let name = get(ev, "name").map_or_else(|| "undefined".to_string(), js_to_string);
                let hay = format!("{name} {word}").to_lowercase();
                if !words.iter().all(|w| hay.contains(w)) {
                    return false;
                }
            }
            true
        })
        .collect();
    let name = |e: &Value| get(Some(e), "name").and_then(Value::as_str).unwrap_or("").to_string();
    if o.sort == "name" {
        out.sort_by(|a, b| name_cmp(&name(a), &name(b)));
    } else if o.sort == "price" {
        let p = |e: &Value| {
            let x = decor_price(radius_of(e).unwrap_or(0.0), 1.0);
            if x == 0.0 {
                f64::INFINITY
            } else {
                x
            }
        };
        dfo_js::sort_by(&mut out, |a, b| {
            let d = p(a) - p(b);
            if d != 0.0 && !d.is_nan() {
                d
            } else {
                f64::from(name_cmp(&name(a), &name(b)) as i8)
            }
        });
    }
    out
}
