//! The places past the Bay as the world registry's rows and as the landforms' sites (`// src/world/pastBayRows.js`):
//! every slice of a standing capital, then every other place of the model that stands on its pixel with a template.
//!
//! The capitals' own geometry (world/tamrielCapitals.js: where each stands on the live fit, its slices' names, its
//! harbour and canal) is not ported here: the host hands each capital in already read ([`CapitalIn`]).

use dfo_travel::world::{area_of_district, district_of};

use crate::bay_places::PlaceRow;

/// The registry's name for the places past the Bay.
pub const PAST_BAY_SOURCE: &str = "tesa";
/// tamrielCapitals.js CAPITAL_INDEX_BASE; capitalLane.js CAPITAL_LANE.
pub const CAPITAL_INDEX_BASE: f64 = 41_000_000.0;
pub const CAPITAL_LANE: u32 = 0x341;
/// arenaLocations.js: the places' lane, their ids' base, their location indices' base; tamrielPlaces.js slots.
pub const ARENA_PLACE_SALT: u32 = 0xa7;
pub const ARENA_PLACE_BASE: u32 = 500_000;
pub const ARENA_INDEX_BASE: f64 = 1_000_000.0;
pub const PLACES_PER_PROVINCE: f64 = 48.0;
/// mapsFile.js LOCATION_TYPES: TownCity, TownHamlet, TownVillage.
pub const TOWN_CITY: f64 = 0.0;
pub const TOWN_HAMLET: f64 = 1.0;
pub const TOWN_VILLAGE: f64 = 2.0;
/// worldGrid.js THEATRE_KEYS: the Bay, then the provinces by id.
pub const THEATRE_KEYS: [&str; 10] = [
    "IliacBay",
    "HighRock",
    "Hammerfell",
    "Skyrim",
    "Morrowind",
    "Sumurset",
    "Valenwood",
    "Elsweyr",
    "BlackMarsh",
    "Imperial",
];

/// A capital as the rows read it, its geometry already resolved by the host.
#[derive(Clone, Debug, PartialEq)]
pub struct CapitalIn {
    pub name: String,
    pub province: String,
    /// Its centre's pixel on the live fit (`capitalPin`), None where it has none.
    pub pin: Option<(f64, f64)>,
    /// `capitalDims`: `w` x `h` slices, its own slice at (`mx`, `my`).
    pub w: f64,
    pub h: f64,
    pub mx: f64,
    pub my: f64,
    /// Each slice's name, in slice order (`capitalSliceName`).
    pub slice_names: Vec<String>,
    /// Its plan's columns and rows (None: no plan).
    pub plan: Option<(f64, f64)>,
    /// Its harbour's slice (`capitalHarbourSlice`: its centre where it has no harbour).
    pub harbour_slice: f64,
    /// Whether its harbour meets its canal (`capitalCanalOpen`).
    pub canal_open: bool,
    /// Whether it stands at the sea's shore (`cap.shore`).
    pub shore: bool,
}

/// A place of the model standing on its pixel (arenaPlaces.js `stood`).
#[derive(Clone, Debug, PartialEq)]
pub struct StoodPlace {
    pub name: String,
    pub bx: f64,
    pub by: f64,
    /// "city-state", "town" or "village".
    pub kind: String,
    pub port: bool,
    /// Pinned on a capital's pixel: it stands as its capital.
    pub pinned: bool,
    /// Its province's index and its slot in it (the place's ordinal).
    pub province_index: f64,
    pub id: f64,
}

/// A template a place clones: its block grid (None: no exterior data).
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    pub width: Option<f64>,
    pub height: Option<f64>,
}

/// A capital slice's map id (`capitalPlaceId`).
pub fn capital_place_id(k: f64, so: f64) -> u32 {
    (CAPITAL_LANE << 20) | 0x80000 | dfo_js::to_uint32(k + 16.0 * so)
}

/// A capital slice's location index (`capitalLocationIndex`).
pub fn capital_location_index(k: f64, so: f64) -> f64 {
    -(CAPITAL_INDEX_BASE + k + 16.0 * so)
}

/// A capital's centre slice (`capitalCentre`).
pub fn capital_centre(c: &CapitalIn) -> f64 {
    c.my * c.w + c.mx
}

/// A slice's ordinal (`capitalSliceOrdinal`): the centre 0, the rest 1 on.
pub fn capital_slice_ordinal(c: &CapitalIn, s: f64) -> f64 {
    let centre = capital_centre(c);
    if s == centre {
        0.0
    } else {
        1.0 + if s < centre { s } else { s - 1.0 }
    }
}

/// A capital slice's port word (`capitalSlicePort`): its harbour's slice, where the place pinned on its centre is a
/// port or its harbour meets its canal.
pub fn capital_slice_port(c: &CapitalIn, s: f64, pin_port: bool) -> bool {
    c.harbour_slice == s && (pin_port || c.canal_open)
}

fn arena_ordinal(p: &StoodPlace) -> f64 {
    p.province_index * PLACES_PER_PROVINCE + p.id
}

/// A place's map id (`arenaPlaceId`).
pub fn arena_place_id(p: &StoodPlace) -> u32 {
    (ARENA_PLACE_SALT << 20) | dfo_js::to_uint32(f64::from(ARENA_PLACE_BASE) + arena_ordinal(p))
}

/// A place's location index (`arenaLocationIndex`).
pub fn arena_location_index(p: &StoodPlace) -> f64 {
    -(ARENA_INDEX_BASE + arena_ordinal(p))
}

/// A kind's location type (`ARENA_TEMPLATE_KINDS[kind].type`); None for an unknown kind.
pub fn arena_kind_type(kind: &str) -> Option<f64> {
    match kind {
        "city-state" => Some(TOWN_CITY),
        "town" => Some(TOWN_HAMLET),
        "village" => Some(TOWN_VILLAGE),
        _ => None,
    }
}

/// The registry's rows past the Bay (`pastBayPlaceRows`). `pin_port(px, py)` whether the place of the model pinned on
/// that pixel is a port; `template_of` a place's template (None: no clone of its kind). `capitals` None where the
/// capitals do not stand.
pub fn past_bay_place_rows(
    capitals: Option<&[CapitalIn]>,
    stood: &[StoodPlace],
    pin_port: impl Fn(f64, f64) -> bool,
    template_of: impl Fn(&StoodPlace) -> Option<Template>,
) -> Vec<PlaceRow> {
    let mut rows = Vec::new();
    for (k, cap) in capitals.unwrap_or(&[]).iter().enumerate() {
        let Some((ax, ay)) = cap.pin else { continue };
        let many = cap.w * cap.h > 1.0;
        let pinned_port = pin_port(ax, ay);
        let t = THEATRE_KEYS.iter().position(|p| *p == cap.province).map_or(-1, |t| t as i64);
        let slices = (cap.w * cap.h).max(0.0) as usize;
        for s in 0..slices {
            let s = s as f64;
            let sx = s % cap.w;
            let sy = (s - sx) / cap.w;
            let (px, py) = (ax + sx - cap.mx, ay + sy - cap.my);
            let (cx, cy) = district_of(px as i64, py as i64);
            let so = capital_slice_ordinal(cap, s);
            let (pw, ph) = cap.plan.unwrap_or((f64::NAN, f64::NAN));
            rows.push(PlaceRow {
                map_id: capital_place_id(k as f64, so),
                name: cap.slice_names.get(s as usize).cloned().unwrap_or_else(|| cap.name.clone()),
                px,
                py,
                area: (t > 0).then(|| area_of_district(t, cx, cy) as f64),
                kind: TOWN_CITY,
                region: None,
                w: if many { 8.0 } else { pw },
                h: if many { 8.0 } else { ph },
                port: capital_slice_port(cap, s, pinned_port),
                dungeon_type: None,
                has_dungeon: None,
                location: Some(capital_location_index(k as f64, so)),
            });
        }
    }
    for p in stood {
        if p.pinned && capitals.is_some() {
            continue; // it stands as its capital
        }
        let Some(template) = template_of(p) else { continue };
        rows.push(PlaceRow {
            map_id: arena_place_id(p),
            name: p.name.clone(),
            px: p.bx,
            py: p.by,
            area: None,
            kind: arena_kind_type(&p.kind).unwrap_or(f64::NAN),
            region: None,
            w: template.width.unwrap_or(1.0),
            h: template.height.unwrap_or(1.0),
            port: p.port,
            dungeon_type: None,
            has_dungeon: None,
            location: Some(arena_location_index(p)),
        });
    }
    rows
}

/// A landform site's location: a capital levelled as a town is (its plan's grid, a TownCity), or a place's template.
#[derive(Clone, Debug, PartialEq)]
pub enum SiteLoc<'a> {
    Capital { width: f64, height: f64 },
    Template(&'a StoodPlace, Template),
}

/// The places past the Bay as the landforms' sites (`pastBaySites`): a one-pixel inland capital with its canal shut,
/// and every other place with a template.
pub fn past_bay_sites<'a>(
    capitals: Option<&[CapitalIn]>,
    stood: &'a [StoodPlace],
    template_of: impl Fn(&StoodPlace) -> Option<Template>,
) -> Vec<(f64, f64, SiteLoc<'a>)> {
    let mut out = Vec::new();
    for cap in capitals.unwrap_or(&[]) {
        let Some((pw, ph)) = cap.plan else { continue };
        if cap.w * cap.h > 1.0 || cap.shore || cap.canal_open {
            continue; // its own ground's law
        }
        let Some((px, py)) = cap.pin else { continue };
        out.push((px, py, SiteLoc::Capital { width: pw, height: ph }));
    }
    for p in stood {
        if p.pinned && capitals.is_some() {
            continue;
        }
        if let Some(t) = template_of(p) {
            out.push((p.bx, p.by, SiteLoc::Template(p, t)));
        }
    }
    out
}
