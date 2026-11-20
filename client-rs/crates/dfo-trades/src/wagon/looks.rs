//! The wagons' paint (src/systems/wagon/wagonLooks.js): a look is four indices on the wagon item, `{ o, w, f, c }`,
//! one wire number base LOOK_COUNT. Only the law; the pictures are the renderer's.

use dfo_travel::js;
use dfo_travel::wagon::valid_wagon_kind;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::upkeep::item::{self, Item};

/// How many choices each list holds (the wire's digit).
pub const LOOK_COUNT: f64 = 6.0;
pub const CART_OUTSIDE: [&str; 6] = ["oak", "red", "blue", "green", "black", "white"];
pub const OPEN_WAGON_OUTSIDE: [&str; 6] = ["cream", "red", "blue", "green", "ochre", "black"];
pub const CARAVAN_OUTSIDE: [&str; 6] = ["green", "oxblood", "blue", "ochre", "black", "white"];
pub const WALLS: [&str; 6] = ["green", "oak", "whitewash", "blue", "oxblood", "ochre"];
pub const FLOOR: [&str; 6] = ["pine", "oak", "dark", "redRug", "blueRug", "checker"];
pub const CEILING: [&str; 6] = ["boards", "whitewash", "night", "green", "oak", "ochre"];
/// The inside's parts, in the paint tab's order.
pub const CARAVAN_INSIDE_PARTS: [&str; 3] = ["walls", "floor", "ceiling"];

/// What each paint is called on the card and in the tab.
pub fn look_name(k: &str) -> &'static str {
    match k {
        "oak" => "Weathered oak",
        "red" => "Red",
        "blue" => "Blue",
        "green" => "Green",
        "black" => "Black",
        "white" => "White",
        "cream" => "Cream canvas",
        "ochre" => "Ochre",
        "oxblood" => "Oxblood",
        "whitewash" => "Whitewash",
        "pine" => "Pine boards",
        "dark" => "Dark boards",
        "redRug" => "Red rug",
        "blueRug" => "Blue rug",
        "checker" => "Checkered tiles",
        "boards" => "Painted boards",
        "night" => "Night sky",
        _ => "",
    }
}
/// The card's and the tab's words.
pub mod text {
    pub const PAINT: &str = "Paint";
    pub const OUTSIDE: &str = "Outside";
    pub const NO_WAGON: &str = "You have no wagon to paint.";
    pub const NOT_CARAVAN: &str = "Only a caravan has an inside to paint.";
    pub fn part_name(p: &str) -> &'static str {
        match p {
            "walls" => "Walls",
            "floor" => "Floor",
            "ceiling" => "Ceiling",
            "outside" => OUTSIDE,
            _ => "",
        }
    }
    pub fn painted(name: &str) -> String {
        format!("Your wagon is painted {}.", name.to_lowercase())
    }
    pub fn painted_inside(part: &str, name: &str) -> String {
        format!("The {part} {} now {}.", if part == "walls" { "are" } else { "is" }, name.to_lowercase())
    }
}

/// A look: an index into each list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct WagonLook {
    pub o: u8,
    pub w: u8,
    pub f: u8,
    pub c: u8,
}
fn index(v: Option<&Value>) -> u8 {
    match v.and_then(Value::as_f64) {
        Some(x) if js::is_integer(x) && (0.0..LOOK_COUNT).contains(&x) => x as u8,
        _ => 0,
    }
}
fn index_of(i: f64) -> u8 {
    if js::is_integer(i) && (0.0..LOOK_COUNT).contains(&i) {
        i as u8
    } else {
        0
    }
}
/// A look, checked: every index the law knows, else 0 (the wagon as built).
pub fn read_wagon_look(v: &Value) -> WagonLook {
    let g = |k: &str| index(v.as_object().and_then(|o| o.get(k)));
    WagonLook { o: g("o"), w: g("w"), f: g("f"), c: g("c") }
}
fn is_wagon(it: &Item) -> bool {
    item::is_template(it, dfo_travel::wagon::TRANSPORT_SMALL_CART as f64)
}
/// A wagon item's look; the wagon as built for anything else.
pub fn wagon_look_of(it: &Item) -> WagonLook {
    if is_wagon(it) {
        read_wagon_look(it.get("wagonLook").unwrap_or(&Value::Null))
    } else {
        WagonLook::default()
    }
}
pub fn is_built_look(l: &WagonLook) -> bool {
    *l == WagonLook::default()
}
/// The look as the wire says it (`wl`).
pub fn wagon_look_code(l: &WagonLook) -> f64 {
    let n = LOOK_COUNT;
    f64::from(l.o) + n * (f64::from(l.w) + n * (f64::from(l.f) + n * f64::from(l.c)))
}
pub const WAGON_LOOK_CODE_MAX: f64 = 1295.0;
/// The look a wire code names; the wagon as built for anything the law does not know.
pub fn wagon_look_of_code(code: f64) -> WagonLook {
    if !js::is_integer(code) || !(0.0..=WAGON_LOOK_CODE_MAX).contains(&code) {
        return WagonLook::default();
    }
    let c = code as u32;
    let d = |k: u32| (c / 6u32.pow(k) % 6) as u8;
    WagonLook { o: d(0), w: d(1), f: d(2), c: (c / 216) as u8 }
}
/// A kind's outside paints (the cart's for a kind the law does not know).
pub fn outside_looks_of(kind: Option<&str>) -> [&'static str; 6] {
    match kind.and_then(valid_wagon_kind).map(|k| k.key) {
        Some("openWagon") => OPEN_WAGON_OUTSIDE,
        Some("caravan") => CARAVAN_OUTSIDE,
        _ => CART_OUTSIDE,
    }
}
fn inside_list(part: &str) -> Option<[&'static str; 6]> {
    match part {
        "walls" => Some(WALLS),
        "floor" => Some(FLOOR),
        "ceiling" => Some(CEILING),
        _ => None,
    }
}
pub fn outside_look_name(kind: Option<&str>, o: f64) -> &'static str {
    look_name(outside_looks_of(kind)[index_of(o) as usize])
}
pub fn inside_look_name(part: &str, i: f64) -> &'static str {
    look_name(inside_list(part).map_or("green", |l| l[index_of(i) as usize]))
}
fn kind_of(it: &Item) -> &'static str {
    dfo_travel::wagon::wagon_kind_of(&item::carried(it)).key
}
fn field_of(l: &WagonLook, f: &str) -> u8 {
    match f {
        "o" => l.o,
        "w" => l.w,
        "f" => l.f,
        _ => l.c,
    }
}

/// The item a paint makes: a new item with its look's `part` set to `i`, the field dropped when the look is the wagon
/// as built. None when it is no wagon, or an inside part is asked of anything but a caravan.
pub fn painted_wagon(it: &Item, part: &str, i: f64) -> Option<Item> {
    if !is_wagon(it) {
        return None;
    }
    let field = match part {
        "outside" => "o",
        "walls" => "w",
        "floor" => "f",
        "ceiling" => "c",
        _ => return None,
    };
    let kind = it.get("wagonKind").and_then(Value::as_str).and_then(valid_wagon_kind).map(|k| k.key);
    if field != "o" && kind != Some("caravan") {
        return None;
    }
    let mut look = wagon_look_of(it);
    let v = index_of(i);
    match field {
        "o" => look.o = v,
        "w" => look.w = v,
        "f" => look.f = v,
        _ => look.c = v,
    }
    let mut out = it.clone();
    item::del(&mut out, "wagonLook");
    if !is_built_look(&look) {
        let mut m = Map::new();
        for (k, x) in [("o", look.o), ("w", look.w), ("f", look.f), ("c", look.c)] {
            m.insert(k.into(), Value::from(x));
        }
        item::set(&mut out, "wagonLook", Value::Object(m));
    }
    Some(out)
}
/// The driven wagon painted, in place in the pack: `(ok, text)`, what the Stable or the decorator says.
pub fn paint_driven_wagon(items: &mut [Item], part: &str, i: f64) -> (bool, String) {
    let Some(at) = active_wagon(items) else {
        return (false, text::NO_WAGON.into());
    };
    let kind = kind_of(&items[at]);
    if part != "outside" && kind != "caravan" {
        return (false, text::NOT_CARAVAN.into());
    }
    let Some(painted) = painted_wagon(&items[at], part, i) else {
        return (false, text::NO_WAGON.into());
    };
    let look = wagon_look_of(&painted);
    items[at] = painted;
    if part == "outside" {
        (true, text::painted(outside_look_name(Some(kind), f64::from(look.o))))
    } else {
        let f = &part[..1];
        let name = inside_look_name(part, f64::from(field_of(&look, f)));
        (true, text::painted_inside(&text::part_name(part).to_lowercase(), name))
    }
}
/// The driven wagon (src/systems/wagon/wagonKinds.js activeWagonItem) over a pack of JSON items.
pub fn active_wagon(items: &[Item]) -> Option<usize> {
    let carried: Vec<_> = items.iter().map(item::carried).collect();
    dfo_travel::wagon::active_wagon_item(&carried)
}

/// A paint tab row.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PaintRow {
    pub part: &'static str,
    pub name: &'static str,
    pub choices: Vec<&'static str>,
    pub current: u8,
}
/// The caravan's inside as the decorator lists it.
pub fn caravan_paint_rows(look: &Value) -> Vec<PaintRow> {
    let l = read_wagon_look(look);
    CARAVAN_INSIDE_PARTS
        .iter()
        .map(|&part| PaintRow {
            part,
            name: text::part_name(part),
            choices: inside_list(part).unwrap_or(WALLS).iter().map(|k| look_name(k)).collect(),
            current: field_of(&l, &part[..1]),
        })
        .collect()
}
/// The driven wagon's outside as the Stable lists it: its paints' names and its paint now.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OutsideRow {
    pub choices: Vec<&'static str>,
    pub current: u8,
}
pub fn outside_paint_row(items: &[Item]) -> Option<OutsideRow> {
    let it = &items[active_wagon(items)?];
    Some(OutsideRow {
        choices: outside_looks_of(Some(kind_of(it))).iter().map(|k| look_name(k)).collect(),
        current: wagon_look_of(it).o,
    })
}
