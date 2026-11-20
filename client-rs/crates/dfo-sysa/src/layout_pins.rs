//! A town keeps the layout a save's things were made in (`src/systems/layoutPins.js`): a house, a room, a quest's
//! site or the place the player stands is stamped with the layout mods that served its town, and a session pins each
//! such town to that stamp, so a mod switched on or off later never moves a building out from under them.
//!
//! The world's lookups (map ids, pixels, grids, the town names, the mods loaded and the files they carry) are the
//! host's: `LayoutWorld` hands them in.

use serde_json::Value;

/// The world-data mods that change a town's layout.
pub const LAYOUT_MODS: [&str; 2] = ["beautiful-villages", "beautiful-cities"];
/// The versions the port ships.
pub const LAYOUT_MOD_VERSIONS: [(&str, &str); 2] = [("beautiful-villages", "1.4.2"), ("beautiful-cities", "0.5.0")];
pub const PINS_DROPPED_LINE: &str =
    "Some of your places could not be shown as you left them. Switch on Replace Game Artwork, or check your connection, then reload.";
/// The stamp of Daggerfall's own layout.
pub const CLASSIC_LAYOUT: &str = "classic";
pub const HOME_LAYOUTS_WAIT_MS: f64 = 6000.0;
pub const HOME_LAYOUTS_RETRIES: f64 = 4.0;

/// A record kind's weight: the heaviest record a town holds sets its pin.
pub fn record_weight(kind: &str) -> f64 {
    match kind {
        "house" => 5.0,
        "room" => 4.0,
        "quest" | "questor" => 3.0,
        "inside" | "anchor" => 2.0,
        "repair" => 1.0,
        _ => 0.0,
    }
}

/// The host's lookups (`configureLayoutPins`); each defaults to "nothing known".
pub trait LayoutWorld {
    /// A layout mod loaded for this game.
    fn vendor_on(&self, _vendor: &str) -> bool {
        false
    }
    /// Its version, carried in a stamp ('' for none).
    fn vendor_version(&self, _vendor: &str) -> String {
        String::new()
    }
    /// A town's map id to its location key.
    fn key_of_map_id(&self, _map_id: &Value) -> Option<f64> {
        None
    }
    /// A map pixel to the location key of the town on it.
    fn key_of_pixel(&self, _x: f64, _y: f64) -> Option<f64> {
        None
    }
    /// The block names a town is laid out from now.
    fn grid_of(&self, _key: f64) -> Option<Vec<Value>> {
        None
    }
    /// (region, town name) to its location key.
    fn key_of_town(&self, _region: f64, _name: &str) -> Option<f64> {
        None
    }
    /// A location key's MapTable LocationType.
    fn type_of(&self, _key: f64) -> Option<f64> {
        None
    }
    /// A record whose building the port itself took away.
    fn displaced(&self, _rec: &Value) -> bool {
        false
    }
    /// `worldDataVendorCarries(vendor, fileName)`: the vendor's pack has the file.
    fn carries(&self, _vendor: &str, _file: &str) -> bool {
        false
    }
}

/// A town's pin: the mods pinned out of it and into it, the stamp it keeps and why.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pin {
    pub out: Vec<String>,
    pub inn: Vec<String>,
    pub stamp: String,
    pub why: String,
}

/// A town the curated list keeps classic.
struct Curated {
    vendor: &'static str,
    location_type: Option<f64>,
    blocks: &'static [&'static str],
    locations: &'static [f64],
}

const CURATED_CLASSIC: [Curated; 2] = [
    Curated {
        vendor: "beautiful-villages",
        location_type: Some(6.0),
        blocks: &["TVRNAS00.RMB", "TVRNAS06.RMB"],
        locations: &[],
    },
    Curated {
        vendor: "beautiful-villages",
        location_type: None,
        blocks: &[],
        locations: &[
            4401.0, 4501.0, 6442.0, 6801.0, 7001.0, 7842.0, 10142.0, 10801.0, 17760.0, 19442.0, 20301.0, 20701.0,
            22901.0, 26201.0, 27201.0, 28560.0, 29401.0, 31360.0, 35801.0, 41901.0, 43660.0, 46060.0, 46101.0, 46801.0,
            48201.0, 51501.0, 51901.0, 57801.0, 62601.0, 63001.0, 67301.0, 85801.0, 88701.0, 89701.0,
        ],
    },
];

fn push_once(list: &mut Vec<String>, v: &str) {
    if !list.iter().any(|x| x == v) {
        list.push(v.into());
    }
}

/// `layoutStampOf(vendors)`: the layout mods among them, sorted, each `vendor@version`, joined by `+`; or classic.
pub fn layout_stamp_of(w: &dyn LayoutWorld, vendors: &[String]) -> String {
    let mut list: Vec<&String> = vendors.iter().filter(|v| LAYOUT_MODS.contains(&v.as_str())).collect();
    list.sort();
    let parts: Vec<String> = list
        .iter()
        .map(|v| {
            let ver = w.vendor_version(v);
            format!("{v}@{}", if ver.is_empty() { "?".into() } else { ver })
        })
        .collect();
    if parts.is_empty() {
        CLASSIC_LAYOUT.into()
    } else {
        parts.join("+")
    }
}

/// `stampVendors(stamp)`: the layout mods a stamp names.
pub fn stamp_vendors(stamp: Option<&Value>) -> Vec<String> {
    let Some(s) = stamp.and_then(Value::as_str).filter(|s| !s.is_empty() && *s != CLASSIC_LAYOUT) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for part in s.split('+') {
        let v = part.split('@').next().unwrap_or("");
        if LAYOUT_MODS.contains(&v) {
            push_once(&mut out, v);
        }
    }
    out
}

/// `layoutsMatch(a, b)`: the same layout mods.
pub fn layouts_match(a: Option<&Value>, b: Option<&Value>) -> bool {
    let (va, vb) = (stamp_vendors(a), stamp_vendors(b));
    va.len() == vb.len() && va.iter().all(|v| vb.contains(v))
}

/// `stampLayout(rec, stamp)`: a stamp other than classic is written on the record; classic or none removes it.
pub fn stamp_layout(rec: &mut Value, stamp: Option<&str>) {
    let Some(o) = rec.as_object_mut() else { return };
    match stamp.filter(|s| !s.is_empty() && *s != CLASSIC_LAYOUT) {
        Some(s) => {
            o.insert("layout".into(), Value::from(s));
        }
        None => {
            o.remove("layout");
        }
    }
}

/// One record a town's layout is pinned by (`layoutRecordsOf`'s rows).
#[derive(Clone, Debug, PartialEq)]
pub struct LayoutRecord {
    pub location_key: Option<f64>,
    pub stamp: Option<Value>,
    pub kind: &'static str,
}

/// The session's pins and what it could not honour.
#[derive(Clone, Debug, Default)]
pub struct LayoutPins {
    pins: Vec<(f64, Pin)>,
    held_back: Vec<f64>,
    missing: Vec<String>,
    curating: std::cell::Cell<bool>,
}

impl LayoutPins {
    /// `layoutModTouches(vendor, locationKey)`: whether the mod changes anything in this town (an unknown town: yes).
    pub fn layout_mod_touches(w: &dyn LayoutWorld, vendor: &str, key: Option<f64>) -> bool {
        let Some(key) = key.filter(|k| *k >= 0.0) else { return true };
        let region = key % 100.0;
        let location = (key / 100.0).floor();
        let file = format!("location-{}-{}.json", crate::js::num_str(region), crate::js::num_str(location));
        if w.carries(vendor, &file) {
            return true;
        }
        let Some(grid) = w.grid_of(key) else { return true };
        grid.iter().any(|n| n.as_str().is_some_and(|n| w.carries(vendor, &format!("{n}.json"))))
    }

    /// `curatedOut(locationKey)`: the mods the curated list keeps out of this town, or None.
    pub fn curated_out(&self, w: &dyn LayoutWorld, key: Option<f64>) -> Option<Vec<String>> {
        let key = key.filter(|k| *k >= 0.0)?;
        if self.curating.get() {
            return None;
        }
        self.curating.set(true);
        let mut out: Option<Vec<String>> = None;
        for c in &CURATED_CLASSIC {
            if c.locations.contains(&key) {
                push_once(out.get_or_insert_with(Vec::new), c.vendor);
            }
        }
        if let Some(ty) = w.type_of(key) {
            for c in &CURATED_CLASSIC {
                if c.blocks.is_empty() || c.location_type != Some(ty) {
                    continue;
                }
                let grid = w.grid_of(key);
                if grid.is_some_and(|g| g.iter().any(|n| n.as_str().is_some_and(|n| c.blocks.contains(&n)))) {
                    push_once(out.get_or_insert_with(Vec::new), c.vendor);
                }
            }
        }
        self.curating.set(false);
        out
    }

    fn serves_unpinned(&self, w: &dyn LayoutWorld, v: &str, key: f64) -> bool {
        w.vendor_on(v) && !self.curated_out(w, Some(key)).is_some_and(|o| o.iter().any(|x| x == v))
    }

    /// `pinAt(locationKey)`: the session's pin, else the curated list's.
    pub fn pin_at(&self, w: &dyn LayoutWorld, key: f64) -> Option<Pin> {
        if let Some((_, p)) = self.pins.iter().find(|(k, _)| *k == key) {
            return Some(p.clone());
        }
        let out = self.curated_out(w, Some(key))?;
        Some(Pin { out, inn: Vec::new(), stamp: CLASSIC_LAYOUT.into(), why: "curated".into() })
    }

    /// `layoutStampAt(locationKey)`: the stamp the town is served in now.
    pub fn layout_stamp_at(&self, w: &dyn LayoutWorld, key: Option<f64>) -> String {
        let p = key.and_then(|k| self.pin_at(w, k));
        let has = |l: &[String], v: &str| l.iter().any(|x| x == v);
        let live: Vec<String> = LAYOUT_MODS
            .iter()
            .filter(|v| {
                p.as_ref().is_some_and(|p| has(&p.inn, v))
                    || (w.vendor_on(v) && !p.as_ref().is_some_and(|p| has(&p.out, v)))
            })
            .filter(|v| Self::layout_mod_touches(w, v, key))
            .map(|v| v.to_string())
            .collect();
        layout_stamp_of(w, &live)
    }

    /// `layoutStampOfMapId(mapId)`.
    pub fn layout_stamp_of_map_id(&self, w: &dyn LayoutWorld, map_id: &Value) -> String {
        let key = if crate::js::truthy(map_id) { w.key_of_map_id(map_id) } else { None };
        self.layout_stamp_at(w, key)
    }

    /// `layoutStampOfPixel(x, y)`.
    pub fn layout_stamp_of_pixel(&self, w: &dyn LayoutWorld, x: f64, y: f64) -> String {
        let key = if x.is_finite() && y.is_finite() { w.key_of_pixel(x, y) } else { None };
        self.layout_stamp_at(w, key)
    }

    /// `layoutStampOfTown(locationId)`: a discovery id `<region>:<name>`.
    pub fn layout_stamp_of_town(&self, w: &dyn LayoutWorld, id: &str) -> Option<String> {
        let (r, name) = id.split_once(':')?;
        if r.is_empty() || !r.bytes().all(|b| b.is_ascii_digit()) || name.is_empty() {
            return None;
        }
        let key = w.key_of_town(crate::js::number(r), name)?;
        Some(self.layout_stamp_at(w, Some(key)))
    }

    /// `layoutLocationKeyOfMapId(mapId)`.
    pub fn location_key_of_map_id(w: &dyn LayoutWorld, map_id: &Value) -> Option<f64> {
        if crate::js::truthy(map_id) {
            w.key_of_map_id(map_id)
        } else {
            None
        }
    }

    /// `recordStands(rec)`: the record's town is served in the layout it was made in.
    pub fn record_stands(&self, w: &dyn LayoutWorld, rec: &Value) -> bool {
        let map_id = rec.get("mapId").cloned().unwrap_or(Value::Null);
        if !crate::js::truthy(&map_id) || Self::location_key_of_map_id(w, &map_id).is_none() {
            return true;
        }
        if w.displaced(rec) {
            return false;
        }
        layouts_match(rec.get("layout"), Some(&Value::from(self.layout_stamp_of_map_id(w, &map_id))))
    }

    /// `recordHeldBack(rec)`: the record's town could not be shown as it was left this session.
    pub fn record_held_back(&self, w: &dyn LayoutWorld, rec: &Value) -> bool {
        let id = crate::js::nn(rec.get("mapId"))
            .or_else(|| crate::js::nn(rec.get("mapID")))
            .cloned()
            .unwrap_or(Value::from(0));
        let Some(key) = Self::location_key_of_map_id(w, &id) else { return false };
        if self.held_back.contains(&key) {
            return true;
        }
        stamp_vendors(rec.get("layout")).iter().any(|v| self.missing.contains(v))
    }

    /// `pinsFrom(records)`: each town's heaviest record's stamp, as the mods to pin out and in.
    pub fn pins_from(&self, w: &dyn LayoutWorld, records: &[LayoutRecord]) -> Vec<(f64, Pin)> {
        let mut best: Vec<(f64, f64, &LayoutRecord)> = Vec::new();
        for r in records {
            let Some(key) = r.location_key.filter(|k| *k >= 0.0) else { continue };
            let wt = record_weight(r.kind);
            match best.iter_mut().find(|(k, _, _)| *k == key) {
                Some(b) if wt > b.1 => *b = (key, wt, r),
                Some(_) => {}
                None => best.push((key, wt, r)),
            }
        }
        let mut pins = Vec::new();
        for (key, _, r) in best {
            let want = stamp_vendors(r.stamp.as_ref());
            let (mut out, mut inn) = (Vec::new(), Vec::new());
            for v in LAYOUT_MODS {
                let on = self.serves_unpinned(w, v, key);
                let wanted = want.iter().any(|x| x == v);
                if on && !wanted && Self::layout_mod_touches(w, v, Some(key)) {
                    out.push(v.to_string());
                }
                if !on && wanted {
                    inn.push(v.to_string());
                }
            }
            if !out.is_empty() || !inn.is_empty() {
                let stamp =
                    r.stamp.as_ref().and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or(CLASSIC_LAYOUT);
                pins.push((key, Pin { out, inn, stamp: stamp.into(), why: r.kind.into() }));
            }
        }
        pins
    }

    /// `setLayoutPins(pins, { heldBack, missing })`: answers the towns whose pin changed (in or out sets).
    pub fn set_layout_pins(&mut self, pins: Vec<(f64, Pin)>, held_back: Vec<f64>, missing: Vec<String>) -> Vec<f64> {
        self.held_back = held_back;
        self.missing = missing;
        let same_set = |a: &[String], b: &[String]| a.len() == b.len() && a.iter().all(|v| b.contains(v));
        let mut changed: Vec<f64> = Vec::new();
        for (k, p) in &pins {
            let old = self.pins.iter().find(|(o, _)| o == k).map(|(_, p)| p);
            if !old.is_some_and(|o| same_set(&p.out, &o.out) && same_set(&p.inn, &o.inn)) && !changed.contains(k) {
                changed.push(*k);
            }
        }
        for (k, _) in &self.pins {
            if !pins.iter().any(|(n, _)| n == k) && !changed.contains(k) {
                changed.push(*k);
            }
        }
        self.pins = pins;
        changed
    }

    /// `vendorsPinnedIn()`: every mod some pin needs loaded.
    pub fn vendors_pinned_in(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (_, p) in &self.pins {
            for v in &p.inn {
                push_once(&mut out, v);
            }
        }
        out
    }

    /// `layoutPins()`: a copy of the session's pins.
    pub fn layout_pins(&self) -> Vec<(f64, Pin)> {
        self.pins.clone()
    }
}

/// `admitPinnedPacks(pins, ensure)`: a pinned-in mod whose pack would not load is dropped from its pin; answers how
/// many were dropped and the towns held back.
pub fn admit_pinned_packs(pins: &mut [(f64, Pin)], mut ensure: impl FnMut(&str) -> bool) -> (usize, Vec<f64>) {
    let mut dropped = 0;
    let mut held = Vec::new();
    for (key, pin) in pins.iter_mut() {
        let wanted = pin.inn.clone();
        for v in wanted {
            if !ensure(&v) {
                pin.inn.retain(|x| *x != v);
                dropped += 1;
                if !held.contains(key) {
                    held.push(*key);
                }
            }
        }
    }
    (dropped, held)
}

/// What a save holds that pins a layout (`layoutRecordsOf`'s argument).
#[derive(Clone, Debug, Default)]
pub struct SaveRecords {
    pub houses: Vec<Value>,
    pub rooms: Vec<Value>,
    pub sites: Vec<Value>,
    pub questors: Vec<Value>,
    pub repairs: Vec<Value>,
    pub anchor: Option<Value>,
    pub inside: Option<Value>,
}

/// `layoutRecordsOf(save, lookups)`: every record that pins a town.
pub fn layout_records_of(w: &dyn LayoutWorld, s: &SaveRecords) -> Vec<LayoutRecord> {
    use crate::js::truthy;
    let mut out = Vec::new();
    let building =
        |r: &Value, id: &str| crate::js::to_number(r.get("buildingKey")) > 0.0 && r.get(id).is_some_and(truthy);
    let mut row = |r: &Value, id: &str, kind: &'static str| {
        if truthy(r) && building(r, id) {
            out.push(LayoutRecord { location_key: w.key_of_map_id(&r[id]), stamp: r.get("layout").cloned(), kind });
        }
    };
    for h in &s.houses {
        row(h, "mapId", "house");
    }
    for r in &s.rooms {
        row(r, "mapId", "room");
    }
    for site in &s.sites {
        let merged = match site.get("unseated").filter(|u| truthy(u)) {
            Some(Value::Object(u)) => {
                let mut m = site.as_object().cloned().unwrap_or_default();
                for (k, v) in u {
                    m.insert(k.clone(), v.clone());
                }
                Value::Object(m)
            }
            _ => site.clone(),
        };
        row(&merged, "mapId", "quest");
    }
    for q in &s.questors {
        row(q, "mapID", "questor");
    }
    for d in &s.repairs {
        row(d, "mapId", "repair");
    }
    let pixel = |v: &Value| -> Option<(f64, f64)> {
        let p = v.get("pixel").filter(|p| truthy(p))?;
        Some((crate::js::to_number(p.get("x")), crate::js::to_number(p.get("y"))))
    };
    if let Some(a) = &s.anchor {
        if a.get("insideBuilding").is_some_and(truthy) {
            if let Some((x, y)) = pixel(a) {
                out.push(LayoutRecord {
                    location_key: w.key_of_pixel(x, y),
                    stamp: a.get("layout").cloned(),
                    kind: "anchor",
                });
            }
        }
    }
    if let Some(i) = &s.inside {
        if let Some((x, y)) = pixel(i) {
            out.push(LayoutRecord {
                location_key: w.key_of_pixel(x, y),
                stamp: i.get("layout").cloned(),
                kind: "inside",
            });
        }
    }
    out
}
