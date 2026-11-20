//! The sea's colours (src/systems/naval/seaColours.js): the paint and the flag of each ship of the sea, off who she
//! is - a crown's navy, a merchant house, a pirate crew, a legend - and the flags drawn near the eye this frame.

use dfo_motor::jsmath::hypot2;
use dfo_sea::marks::{livery_of, ship_flag_of, Flag, Livery, COLOURS, DEVICES, DIVISIONS, FLAG_SHAPES};
use serde_json::{json, Map, Value};

use crate::js::imul;

/// `SHIP_PAINTS` ids by index (src/systems/naval/shipLivery.js); 0 is none.
pub const SHIP_PAINTS: [&str; 15] = [
    "", "oxblood", "crimson", "black", "navy", "bay", "teal", "sea", "forest", "ochre", "gold", "white", "grey",
    "purple", "tan",
];
pub const HOUSE_SALT: u32 = 0x5ea1;
pub const CREW_SALT: u32 = 0xc7e3;
pub const SEA_FLAG_M: f64 = 450.0;

/// A livery by its paints' names: strake, accent, sail (none: 0), stain.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paints {
    pub strake: f64,
    pub accent: f64,
    pub sail: f64,
    pub stain: f64,
}

fn p(id: &str) -> f64 {
    SHIP_PAINTS.iter().position(|x| *x == id && !id.is_empty()).map_or(-1.0, |i| i as f64)
}
fn paints(strake: &str, accent: &str, sail: Option<&str>) -> Paints {
    Paints { strake: p(strake), accent: p(accent), sail: sail.map_or(0.0, p), stain: p(strake) }
}

/// A crown's colours (`CROWN_COLOURS`): field, border, device, charge, and her livery.
pub struct Crown {
    pub field: &'static str,
    pub border: &'static str,
    pub device: &'static str,
    pub charge: &'static str,
    pub livery: (&'static str, &'static str, &'static str),
}

/// `CROWN_COLOURS[name]`.
pub fn crown_colours(name: &str) -> Option<Crown> {
    let c = |field, border, device, charge, livery| Some(Crown { field, border, device, charge, livery });
    match name {
        "Daggerfall" => c("azure", "gold", "dagger", "gold", ("navy", "gold", "white")),
        "Wayrest" => c("crimson", "gold", "rose", "gold", ("crimson", "gold", "white")),
        "Sentinel" => c("gold", "crimson", "sun", "crimson", ("ochre", "black", "white")),
        "the Isles" => c("teal", "argent", "star", "argent", ("teal", "white", "white")),
        _ => None,
    }
}

/// A merchant house (`MERCHANT_HOUSES`): id, livery (strake, accent, sail), colour, division, device.
pub type House =
    (&'static str, (&'static str, &'static str, Option<&'static str>), &'static str, &'static str, &'static str);
pub const MERCHANT_HOUSES: [House; 8] = [
    ("tanners", ("tan", "white", Some("tan")), "umber", "fess", "scales"),
    ("greens", ("sea", "gold", None), "vert", "pale", "ship"),
    ("ochres", ("ochre", "black", Some("tan")), "ochre", "bend", "key"),
    ("bays", ("bay", "white", None), "celeste", "fess", "anchor"),
    ("forests", ("forest", "ochre", Some("tan")), "vert", "chevron", "tree"),
    ("oxbloods", ("oxblood", "white", None), "sanguine", "pale", "chalice"),
    ("greys", ("grey", "gold", Some("white")), "ash", "quarterly", "tower"),
    ("whites", ("white", "navy", None), "argent", "bend-sinister", "fish"),
];

/// A livery as written: strake, accent, sail (none for as built).
pub type LiveryRow = (&'static str, &'static str, Option<&'static str>);
/// A colours row: id, livery, flag.
pub type ColoursRow = (&'static str, LiveryRow, FlagRow);
/// A flag as written: shape, field, border (none), device, charge.
pub type FlagRow = (&'static str, &'static str, Option<&'static str>, &'static str, &'static str);
/// THE PIRATE CREWS (`PIRATE_CREWS`): id, livery, flag.
pub const PIRATE_CREWS: [ColoursRow; 6] = [
    ("bones", ("black", "crimson", Some("grey")), ("flag", "sable", None, "skull", "argent")),
    ("blades", ("oxblood", "black", Some("tan")), ("flag", "sable", None, "swords", "argent")),
    ("serpents", ("forest", "black", Some("grey")), ("swallowtail", "sable", None, "serpent", "vert")),
    ("reds", ("black", "gold", Some("oxblood")), ("flag", "sanguine", None, "skull", "argent")),
    ("knives", ("grey", "crimson", None), ("swallowtail", "sable", None, "dagger", "crimson")),
    ("bats", ("black", "grey", Some("black")), ("flag", "sable", None, "bat", "ash")),
];
/// THE LEGENDS' OWN (`LEGEND_COLOURS`): id, livery, flag.
pub const LEGEND_COLOURS: [ColoursRow; 6] = [
    ("wake", ("grey", "white", Some("black")), ("swallowtail", "ash", Some("sable"), "raven", "sable")),
    ("queen", ("sea", "teal", Some("grey")), ("flag", "teal", Some("argent"), "crown", "argent")),
    ("hunger", ("crimson", "black", Some("oxblood")), ("flag", "sanguine", Some("sable"), "wolf", "gold")),
    ("lantern", ("black", "gold", Some("ochre")), ("pennant", "sable", Some("gold"), "flame", "gold")),
    ("regent", ("purple", "gold", Some("white")), ("flag", "purpure", Some("gold"), "crown", "gold")),
    ("starless", ("black", "black", Some("black")), ("swallowtail", "sable", None, "star", "ash")),
];

/// A seed's pick of `n` on its own stream (`seaPick`).
pub fn sea_pick(seed: f64, salt: u32, n: f64) -> f64 {
    let mut h = imul(f64::from(crate::js::to_uint32(seed) ^ salt), f64::from(0x9e37_79b1u32)) as u32;
    h ^= h >> 16;
    h = imul(f64::from(h), f64::from(0x85eb_ca6bu32)) as u32;
    h ^= h >> 13;
    if n > 0.0 {
        f64::from(h) % n
    } else {
        0.0
    }
}

/// Who a ship of the sea is, as her colours read it (`SeaWho`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeaWho {
    pub faction: String,
    pub hull: f64,
    pub seed: f64,
    pub crown: Option<String>,
    pub legend: Option<String>,
    pub disguise: Option<String>,
}

/// A merchant house a ship is of (`houseOf`).
pub fn house_of(who: &SeaWho) -> &'static House {
    &MERCHANT_HOUSES[sea_pick(who.seed, HOUSE_SALT, MERCHANT_HOUSES.len() as f64) as usize]
}
/// A pirate's crew (`crewOf`), by index into [`PIRATE_CREWS`].
pub fn crew_of(who: &SeaWho) -> usize {
    sea_pick(who.seed, CREW_SALT, PIRATE_CREWS.len() as f64) as usize
}
fn legend_of(who: &SeaWho) -> Option<usize> {
    let l = who.legend.as_deref().filter(|s| !s.is_empty())?;
    LEGEND_COLOURS.iter().position(|x| x.0 == l)
}

fn livery_value(l: (&str, &str, Option<&str>)) -> Value {
    let p = paints(l.0, l.1, l.2);
    json!({ "strake": p.strake, "accent": p.accent, "sail": p.sail, "stain": p.stain })
}

/// Her paint on her hull, or `None` as built (`seaLiveryOf`).
pub fn sea_livery_of(who: &SeaWho) -> Option<Livery> {
    let raw = if let Some(i) = legend_of(who) {
        Some(LEGEND_COLOURS[i].1)
    } else {
        match who.faction.as_str() {
            "navy" => {
                crown_colours(who.crown.as_deref().unwrap_or("")).map(|c| (c.livery.0, c.livery.1, Some(c.livery.2)))
            }
            "merchant" => Some(house_of(who).1),
            "pirate" if who.disguise.as_deref().is_some_and(|s| !s.is_empty()) => Some(house_of(who).1),
            "pirate" => Some(PIRATE_CREWS[crew_of(who)].1),
            _ => None,
        }
    }?;
    let hull = if who.hull.fract() == 0.0 && who.hull.is_finite() { who.hull as i64 } else { -1 };
    livery_of(&livery_value(raw), Some(hull))
}

/// A flag's ask, every key as the JS spreads it (`None` a null).
#[derive(Debug, Clone, Copy, Default)]
pub struct FlagAsk<'a> {
    pub shape: Option<&'a str>,
    pub field: Option<&'a str>,
    pub division: Option<&'a str>,
    pub field2: Option<&'a str>,
    pub border: Option<&'a str>,
    pub device: Option<&'a str>,
    pub charge: Option<&'a str>,
}

/// A flag fitted to the door (src/systems/naval/shipFlag.js `fitFlag`): what is no part of a flag falls back to the default's.
pub fn fit_flag(d: FlagAsk) -> Option<Flag> {
    fn colour(c: Option<&str>) -> Option<&str> {
        c.filter(|c| COLOURS.contains(c))
    }
    let shape = d.shape.filter(|s| FLAG_SHAPES.contains(s)).unwrap_or("flag");
    let field = colour(d.field).unwrap_or("azure");
    let division = d.division.filter(|s| DIVISIONS.contains(s)).unwrap_or("plain");
    let field2 = if division == "plain" {
        None
    } else {
        colour(d.field2)
            .filter(|c| *c != field)
            .or_else(|| ["argent", "sable", "gold", "azure"].into_iter().find(|c| *c != field))
    };
    let border = colour(d.border).filter(|c| *c != field);
    let device = d.device.filter(|s| DEVICES.contains(s));
    let ok = |c: &&str| COLOURS.contains(c) && *c != field && Some(*c) != field2;
    let charge = device.and_then(|_| {
        d.charge
            .filter(ok)
            .or_else(|| [border, Some("argent"), Some("sable"), Some("gold")].into_iter().flatten().find(ok))
    });
    let mut m = Map::new();
    m.insert("shape".into(), shape.into());
    m.insert("field".into(), field.into());
    m.insert("division".into(), division.into());
    m.insert("field2".into(), field2.into());
    m.insert("border".into(), border.into());
    m.insert("device".into(), device.into());
    m.insert("charge".into(), charge.into());
    m.insert("guild".into(), false.into());
    ship_flag_of(&Value::Object(m))
}

fn merchant_flag(crown: Option<&str>, house: &House) -> Option<Flag> {
    let c = crown_colours(crown.unwrap_or(""))?;
    fit_flag(FlagAsk {
        shape: Some("swallowtail"),
        field: Some(c.field),
        division: Some(house.3),
        field2: Some(house.2),
        border: None,
        device: Some(house.4),
        charge: None,
    })
}

fn row_flag(r: &FlagRow) -> Option<Flag> {
    fit_flag(FlagAsk {
        shape: Some(r.0),
        field: Some(r.1),
        division: Some("plain"),
        field2: None,
        border: r.2,
        device: Some(r.3),
        charge: Some(r.4),
    })
}

/// The flag she flies by her colours as they stand (`seaFlagOf`): 'hers', 'false', 'taken', 'struck'.
pub fn sea_flag_of(who: &SeaWho, colours: &str) -> Option<Flag> {
    if colours == "false" {
        let d = who.disguise.as_deref().filter(|s| !s.is_empty())?;
        return merchant_flag(Some(d), house_of(who));
    }
    if colours != "hers" {
        return None;
    }
    if let Some(i) = legend_of(who) {
        return row_flag(&LEGEND_COLOURS[i].2);
    }
    match who.faction.as_str() {
        "navy" => {
            let c = crown_colours(who.crown.as_deref().unwrap_or(""))?;
            fit_flag(FlagAsk {
                shape: Some("flag"),
                field: Some(c.field),
                division: Some("plain"),
                field2: None,
                border: Some(c.border),
                device: Some(c.device),
                charge: Some(c.charge),
            })
        }
        "merchant" => merchant_flag(who.crown.as_deref(), house_of(who)),
        "pirate" => row_flag(&PIRATE_CREWS[crew_of(who)].2),
        _ => None,
    }
}

/// One ship the naval host stands, as the flags pass reads her.
#[derive(Debug, Clone, PartialEq)]
pub struct FlagEntry {
    /// Where she stands; `None` for none.
    pub pos: Option<[f64; 3]>,
    /// `boat.GameObject.activeSelf !== false`.
    pub active: bool,
    pub colours: String,
    pub seed: f64,
    pub who: SeaWho,
}

/// THE SEA'S FLAGS THIS FRAME (`seaFlagsOf`): `(index, flag, phase, d)`, the nearest first, within SEA_FLAG_M.
pub fn sea_flags_of(entries: &[FlagEntry], at: [f64; 3]) -> Vec<(usize, Flag, f64, f64)> {
    let mut out: Vec<(usize, Flag, f64, f64)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.active)
        .filter_map(|(i, e)| {
            let p = e.pos?;
            let d = hypot2(p[0] - at[0], p[2] - at[2]);
            if d.is_nan() || d > SEA_FLAG_M {
                return None;
            }
            sea_flag_of(&e.who, &e.colours).map(|f| (i, f, e.seed, d))
        })
        .collect();
    dfo_js::sort_by(&mut out, |a, b| a.3 - b.3);
    out
}
