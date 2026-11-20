//! `src/systems/merchantYards.js`: the town's merchant yards - the Stable, the Wagon Yard and the joinery - their
//! names, seeds, counters, rows and directory rows. A yard's stock (`yardStock`, `stableHorses`) mints items with the
//! horse's birth and the shelf's condition roll, which are not ported; [`stable_stream_seed`] is the seed each stall's
//! horse is born on.

use serde_json::{json, Map, Value};

use crate::decor::val::{fin, get, is_num, js_to_string, truthy};
use crate::js::num;

/// A yard kind's words and salt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YardKind {
    pub key: &'static str,
    pub title: &'static str,
    pub sign: &'static str,
    pub trade: &'static str,
    pub keeper: &'static str,
    pub seed: u32,
}
/// `src/net/professionLaw.js` WORKBENCH_FEE.
pub const WORKBENCH_FEE: f64 = 50.0;
/// `YARD_KINDS`, in the order a town stands them.
pub const YARD_KINDS: [YardKind; 3] = [
    YardKind {
        key: "stable",
        title: "Stables",
        sign: "STABLES",
        trade: "Horses bought and sold",
        keeper: "Stablemaster",
        seed: 0x57ab1e,
    },
    YardKind {
        key: "transport",
        title: "Wagon Yard",
        sign: "WAGONS",
        trade: "Carts and wagons bought and sold",
        keeper: "Wagonwright",
        seed: 0x3a90e5,
    },
    YardKind {
        key: "carpenter",
        title: "Joinery",
        sign: "JOINERY",
        trade: "Carpentry at the workbench - 50 gold a craft or a saw",
        keeper: "Carpenter",
        seed: 0xca4be7,
    },
];
pub const YARD_KIND_ORDER: [&str; 2] = ["stable", "transport"];
pub const CRAFT_YARD_ORDER: [&str; 1] = ["carpenter"];
pub const ALL_YARD_KINDS: [&str; 3] = ["stable", "transport", "carpenter"];
/// `validYardKind(k)`: a kind the law knows, or None.
pub fn valid_yard_kind(k: Option<&Value>) -> Option<&'static YardKind> {
    let k = k?.as_str()?;
    YARD_KINDS.iter().find(|y| y.key == k)
}
/// The kind, or the Stable for one the law does not know (`YARD_KINDS[validYardKind(kind) ?? 'stable']`).
fn kind_or_stable(k: Option<&Value>) -> &'static YardKind {
    valid_yard_kind(k).unwrap_or(&YARD_KINDS[0])
}
pub const YARD_QUALITY: f64 = 10.0;
pub const YARD_PRICE_INDEX: f64 = 1000.0;
/// `src/formats/mapsFile.js` LOCATION_TYPES TownCity and TownHamlet: the towns that stand the yards.
pub const YARD_TOWN_TYPES: [f64; 2] = [0.0, 1.0];
/// `isYardTown(loc)`: `location_type` its `mapTableData.locationType`.
pub fn is_yard_town(location_type: Option<&Value>) -> bool {
    fin(location_type).is_some_and(|t| YARD_TOWN_TYPES.contains(&t))
}
pub const STABLE_HORSES_OFFERED: f64 = 3.0;
pub const YARD_OATS_STACK: f64 = 20.0;
pub const YARD_OIL_STACK: f64 = 10.0;
pub const YARD_KITS_STACK: f64 = 5.0;
/// `src/systems/item/itemTemplates.js` TRANSPORT_HORSE and TRANSPORT_SMALL_CART.
pub const TRANSPORT_HORSE: f64 = 94.0;
pub const TRANSPORT_SMALL_CART: f64 = 93.0;

fn imul(a: u32, b: u32) -> u32 {
    a.wrapping_mul(b)
}
/// `mix3(a, b, c)`: a 32-bit mix of three integers (each `>>> 0`).
pub fn mix3(a: u32, b: u32, c: u32) -> u32 {
    let mut h = imul(a ^ 0x9e3779b9, 0x85ebca6b)
        ^ imul(b.wrapping_add(0x632be5ab), 0xc2b2ae35)
        ^ imul(c.wrapping_add(0x27d4eb2f), 0x165667b1);
    h ^= h >> 15;
    h = imul(h, 0x2c1b3c6d);
    h ^= h >> 12;
    h = imul(h, 0x297a2d39);
    h ^= h >> 15;
    h
}
/// The seed a Stable's stall `i` is born on, on world day `day` (`mix3(mapId | 0, day | 0, i)`); its horse's stream is
/// `dfo_sea::js::Mulberry32::new(seed)`.
pub fn stable_stream_seed(map_id: f64, day: f64, i: u32) -> u32 {
    mix3(crate::js::to_int32(map_id) as u32, crate::js::to_int32(day) as u32, i)
}
/// `yardBuysItem(kind, item)`: the Stable a horse, the Wagon Yard a cart or a wagon, the joinery nothing.
pub fn yard_buys_item(kind: Option<&Value>, item: Option<&Value>) -> bool {
    if !truthy(item) {
        return false;
    }
    match valid_yard_kind(kind).map(|k| k.key) {
        Some("stable") => is_num(get(item, "templateIndex"), TRANSPORT_HORSE),
        Some("transport") => is_num(get(item, "templateIndex"), TRANSPORT_SMALL_CART),
        _ => false,
    }
}
/// `townSeed(mapId, salt)`.
pub fn town_seed(map_id: f64, salt: f64) -> u32 {
    imul(crate::js::to_uint32(map_id) ^ 0x9e3779b9, 0x85ebca6b) ^ crate::js::to_uint32(salt)
}
/// `yardSeed(mapId, kind)`.
pub fn yard_seed(map_id: f64, kind: Option<&Value>) -> u32 {
    town_seed(map_id, f64::from(kind_or_stable(kind).seed))
}
/// What `townKeeper(seed)` reads off the seed alone: whether the keeper is a woman and which outfit (0 to 3). Their
/// name and race read the region's name bank and folk, which are not ported here.
pub fn town_keeper_look(seed: u32) -> (bool, u32) {
    (((seed >> 7) & 1) == 1, (seed >> 11) & 3)
}
/// `namedAfter(keeperName, title)`: "Halbrecht's Stables", or "The Stables" with no name.
pub fn named_after(keeper_name: Option<&Value>, title: &str) -> String {
    let s = match keeper_name {
        None | Some(Value::Null) => String::new(),
        Some(v) => js_to_string(v),
    };
    let parts: Vec<&str> =
        crate::decor::val::trim(&s).split(crate::decor::val::is_js_space).filter(|p| !p.is_empty()).collect();
    let who = if parts.len() > 1 { parts[parts.len() - 1] } else { parts.first().copied().unwrap_or("") };
    if who.is_empty() {
        format!("The {title}")
    } else {
        format!("{who}'s {title}")
    }
}
/// `yardName(kind, keeperName)`.
pub fn yard_name(kind: Option<&Value>, keeper_name: Option<&Value>) -> String {
    named_after(keeper_name, kind_or_stable(kind).title)
}
/// `yardCounter(kind, regionIndex, name)` without its `accepts` (that is [`yard_buys_item`] of its `yard`).
pub fn yard_counter(kind: Option<&Value>, region_index: Option<&Value>, name: Option<&Value>) -> Value {
    let k = kind_or_stable(kind);
    let region = match region_index {
        None | Some(Value::Null) => Value::from(0),
        Some(v) => v.clone(),
    };
    let named = name.and_then(Value::as_str).map(crate::decor::val::trim).filter(|n| !n.is_empty());
    json!({
        "buildingType": format!("yard:{}", k.key),
        "quality": num(YARD_QUALITY),
        "regionIndex": region,
        "buildingKey": 0,
        "yard": k.key,
        "name": named.map_or_else(|| format!("The {}", k.title), str::to_string),
        "priceIndex": num(YARD_PRICE_INDEX),
        "noSteal": YARD_TEXT_STEAL,
    })
}
/// `YARD_TEXT`.
pub const YARD_TEXT_STEAL: &str = "The keeper never takes an eye off the stock.";
pub const YARD_TEXT_SHUT: &str = "The yard's counter will not open here.";
/// `YARD_TEXT.ask(keeper)`.
pub fn yard_text_ask(keeper: &str) -> String {
    format!("Ask the {} to buy.", keeper.to_lowercase())
}
/// A keeper's row: its id and label.
pub type YardRow = (&'static str, &'static str);
pub const YARD_ROWS: [YardRow; 2] = [("buy", "Buy"), ("sell", "Sell")];
pub const YARD_MEND_ROW: YardRow = ("mend", "Mend");
pub const YARD_BENCH_ROW: YardRow = ("bench", "Workbench");
/// `yardRowsFor(kind)`: the Stable's two, the Wagon Yard's three, the joinery's bench.
pub fn yard_rows_for(kind: Option<&Value>) -> Vec<YardRow> {
    match valid_yard_kind(kind).map(|k| k.key) {
        Some("carpenter") => vec![YARD_BENCH_ROW],
        Some("transport") => vec![YARD_ROWS[0], YARD_ROWS[1], YARD_MEND_ROW],
        _ => YARD_ROWS.to_vec(),
    }
}
pub const CARPENTER_STEAL_TEXT: &str = "The carpenter never takes an eye off the tools.";
/// `YARD_KEY_BASE` (1 << 25) and each kind's slot past it.
pub const YARD_KEY_BASE: f64 = 33_554_432.0;
/// `yardBuildingKey(kind)`.
pub fn yard_building_key(kind: Option<&Value>) -> f64 {
    YARD_KEY_BASE
        + match kind_or_stable(kind).key {
            "transport" => 1.0,
            "carpenter" => 6.0,
            _ => 0.0,
        }
}
/// `YARD_TALK_GROUPS[kind]`.
pub fn yard_talk_group(kind: &str) -> Option<&'static str> {
    match kind {
        "stable" => Some("Stables"),
        "transport" => Some("Wagon yards"),
        "carpenter" => Some("Carpenters"),
        _ => None,
    }
}
/// `yardDirectoryRows(sites)`: a town's yards as rows of its talk directory (each site `{ kind, x, z, keeper }`).
pub fn yard_directory_rows(sites: Option<&Value>) -> Vec<Value> {
    let mut out = Vec::new();
    for s in sites.and_then(Value::as_array).into_iter().flatten() {
        let Some(k) = valid_yard_kind(get(Some(s), "kind")) else { continue };
        let (Some(x), Some(z)) = (fin(get(Some(s), "x")), fin(get(Some(s), "z"))) else { continue };
        let kind = Value::from(k.key);
        let mut row = Map::new();
        row.insert("name".into(), Value::String(yard_name(Some(&kind), get(get(Some(s), "keeper"), "name"))));
        row.insert("buildingType".into(), Value::String(format!("yard:{}", k.key)));
        row.insert("factionId".into(), Value::from(0));
        row.insert("quality".into(), num(YARD_QUALITY));
        row.insert("position".into(), json!([num(x), 0, num(z)]));
        row.insert("buildingKey".into(), num(yard_building_key(Some(&kind))));
        row.insert("yard".into(), kind);
        out.push(Value::Object(row));
    }
    out
}
