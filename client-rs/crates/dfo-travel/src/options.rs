//! Travel Options' rules the UI and the journey read (src/systems/travel/travelOptions.js): the settings bag, the
//! speed multiplier, a location's type word, the avoid roll's chance, a town's rects and border corners, the walk
//! round a town's ring, a clicked spot put out of a town, the corner a circumnavigation walks to next, and the road
//! leg a one-pixel gap bridges.
//!
//! createTravelOptions' follow journey (the follow key, the junction's stop, the ring walk, the junction map) is
//! [`crate::follow`]'s. Its other journeys (a named place, coordinates, the travel view's routes, the sea, the dragon)
//! and its encounters are the host's: they are not ported here.

use serde_json::{json, Map, Value};

use crate::autopilot::{rect_contains, rect_min_max, rect_of, Rect};
use crate::js;
use crate::js::JsMath;
use crate::route::{Leg, NativePt, RingArg, MP_WORLD_UNITS};

pub const TRAVEL_OPTIONS_VENDOR: &str = "travel-options";
/// The route legs whose ground is a road.
pub const ROAD_LEG_KINDS: [&str; 2] = ["road", "track"];
/// Seconds encounters are ignored after a successful avoidance.
pub const IGNORE_ENCOUNTERS_SECONDS: f64 = 15.0;
/// A sailed leg's square, native units, and its low edge in its pixel.
pub const SEA_LEG_SIZE: f64 = 8192.0;
pub const SEA_LEG_LO: f64 = (32768.0 - SEA_LEG_SIZE) / 2.0;
/// A spot on the water's square.
pub const SEA_SPOT_SIZE: f64 = 2048.0;
/// The most legs a frame may end and go on from.
pub const LEG_CHAIN_MAX: usize = 8;
/// The avoid roll is luck + Stealth - this.
pub const AVOID_ENCOUNTER_OFFSET: f64 = 50.0;
pub const LOCATION_BORDER_TILES: f64 = 1.0;
pub const LOCATION_BORDER_TILES_CITY: f64 = 1.5;
/// MapsFile.Climates.Ocean.
pub const CLIMATE_OCEAN: i64 = 223;
/// A place's middle: this share of its half-width, never less than PLACE_MIDDLE_MIN native units.
pub const PLACE_MIDDLE_SHARE: f64 = 0.4;
pub const PLACE_MIDDLE_MIN: f64 = 3072.0;
/// The settings carried from the world's load (they wait for a restart).
pub const TRAVEL_OPTIONS_RESTART_KEYS: [&str; 11] = [
    "roadsIntegration",
    "variableSizeDots",
    "roadsJunctionMap",
    "waterwaysEnabled",
    "streamsToggle",
    "teleportCost",
    "junctionMapSize",
    "junctionMapX",
    "junctionMapY",
    "junctionMapOpaque",
    "junctionMapBackground",
];

/// One open leg between two road legs, one pixel from the leg before, is the road's.
pub fn bridged_road_leg(legs: &[Leg], i: usize) -> bool {
    let (Some(leg), Some(next)) = (legs.get(i), legs.get(i + 1)) else { return false };
    let Some(prev) = i.checked_sub(1).and_then(|j| legs.get(j)) else { return false };
    if leg.kind != "open" {
        return false;
    }
    if !ROAD_LEG_KINDS.contains(&prev.kind.as_str()) || !ROAD_LEG_KINDS.contains(&next.kind.as_str()) {
        return false;
    }
    (leg.x - prev.x).abs().max((leg.y - prev.y).abs()) <= 1
}

/// JS truthiness of a setting's value (absent reads as `null`).
pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// JS `Number(v)` for a setting's value.
pub fn to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => str_number(s),
        Value::Array(a) if a.is_empty() => 0.0,
        Value::Array(a) if a.len() == 1 => match &a[0] {
            Value::Null => 0.0,
            Value::String(s) => str_number(s),
            Value::Array(_) | Value::Object(_) => f64::NAN,
            x => to_number(x),
        },
        _ => f64::NAN,
    }
}

fn str_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (p, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(d) = t.strip_prefix(p) {
            return u64::from_str_radix(d, radix).map_or(f64::NAN, |n| n as f64);
        }
    }
    let ok = t.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'));
    if ok {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// `v | 0`.
pub fn int_of(v: &Value) -> i64 {
    i64::from(js::to_int32(to_number(v)))
}

/// A colour setting as [r, g, b, a] (0..255), or `None`.
pub fn color_key_rgba(v: &Value) -> Option<[i64; 4]> {
    if let Value::Array(a) = v {
        if a.len() == 4 && a.iter().all(|n| n.as_f64().is_some_and(f64::is_finite)) {
            let c = |i: usize| a[i].as_f64().map_or(0, |n| n.trunc().clamp(0.0, 255.0) as i64);
            return Some([c(0), c(1), c(2), c(3)]);
        }
    }
    let Value::String(s) = v else { return None };
    let s = s.trim();
    let s = s.strip_prefix('#').unwrap_or(s);
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let doubled = |s: &str| s.chars().flat_map(|c| [c, c]).collect::<String>();
    let full = match s.len() {
        3 => doubled(s) + "ff",
        4 => doubled(s),
        6 => format!("{s}ff"),
        8 => s.to_string(),
        _ => return None,
    };
    let c = |i: usize| i64::from_str_radix(&full[i..i + 2], 16).unwrap_or(0);
    Some([c(0), c(2), c(4), c(6)])
}

fn color_json(v: &Value) -> Value {
    color_key_rgba(v).map_or(Value::Null, |c| json!(c))
}

/// The settings bag (LoadSettings and Awake in one): `read(vendor, key)` a setting's value (absent: `null`); `boot`
/// the bag read at the world's load, whose restart keys are kept.
pub fn read_travel_options_settings(read: &dyn Fn(&str, &str) -> Value, boot: Option<&Value>) -> Value {
    let get = |k: &str| read(TRAVEL_OPTIONS_VENDOR, k);
    let on = |k: &str| truthy(&get(k));
    let int = |k: &str| int_of(&get(k));
    let roads_mod = truthy(&read("roads-hazelnut", "Enabled"));
    let rivers = truthy(&read("roads-hazelnut", "RiversAndStreams"));
    let roads_integration = on("RoadsIntegration.Enable") && roads_mod;
    let variable_size_dots = roads_integration && on("RoadsIntegration.VariableSizeDots");
    let roads_junction_map = match boot {
        Some(b) => truthy(&b["roadsJunctionMap"]),
        None => roads_integration && on("RoadsJunctionMap.Enable"),
    };
    let waterways = roads_integration && on("RoadsIntegration.EnableWaterways") && rivers;
    let streams = roads_integration && on("RoadsIntegration.EnableStreamsToggle") && rivers;
    let speed_penalty = int("CautiousTravel.SpeedPenalty");
    let colours = [
        "DungeonLabyrinth",
        "DungeonKeep",
        "DungeonRuin",
        "Graveyard",
        "Coven",
        "Farm",
        "WealthyHome",
        "PoorHome",
        "Temple",
        "Cult",
        "Tavern",
        "City",
        "Hamlet",
        "Village",
    ];
    let mut bag = json!({
        "targetCoordsAllowed": on("GeneralOptions.AllowTargetingMapCoordinates"),
        "enableWeather": on("GeneralOptions.AllowWeather"),
        "enableSounds": on("GeneralOptions.AllowAnnoyingSounds"),
        "enableRealGrass": on("GeneralOptions.AllowRealGrass"),
        "locationPause": int("GeneralOptions.LocationPause"),
        "avoidObstacles": on("GeneralOptions.AvoidObstacles"),
        "cautiousTravel": on("CautiousTravel.PlayerControlledCautiousTravel"),
        "recklessTravelMultiplier": 1,
        "cautiousTravelMultiplier": 1.0 - (speed_penalty as f64 / 100.0),
        "maxAvoidChance": int("CautiousTravel.MaxChanceToAvoidEncounter"),
        "cautiousHealthMinPc": int("CautiousTravel.HealthMinimumPercentage"),
        "cautiousFatigueMin": i64::from(js::to_int32(to_number(&get("CautiousTravel.FatigueMinimumValue")))) + 1,
        "stopAtInnsTravel": on("StopAtInnsTravel.PlayerControlledInnsTravel"),
        "shipTravelPortsOnly": on("ShipTravel.OnlyFromPorts"),
        "shipTravelDestinationPortsOnly": on("ShipTravel.OnlyToPorts"),
        "teleportCost": on("Teleportation.EnablePaidTeleportation"),
        "roadsIntegration": roads_integration,
        "variableSizeDots": variable_size_dots,
        "roadsJunctionMap": roads_junction_map,
        "waterwaysEnabled": waterways,
        "streamsToggle": streams,
        "markLocationColor": color_json(&get("RoadsIntegration.MarkLocationColor")),
        "persistentJunctionMap": roads_junction_map && on("RoadsJunctionMap.PersistentMap"),
        "toggleMapOffPaths": roads_junction_map && on("RoadsJunctionMap.ToggleMapOffPaths"),
        "junctionMapCircular": if roads_junction_map { on("RoadsJunctionMap.Circular") } else { true },
        "junctionMapFilterMode": if roads_junction_map { int("RoadsJunctionMap.FilterMode") } else { 0 },
        "junctionMapSize": int("RoadsJunctionMap.ScreenSize"),
        "junctionMapX": int("RoadsJunctionMap.ScreenPositionX"),
        "junctionMapY": int("RoadsJunctionMap.ScreenPositionY"),
        "junctionMapOpaque": on("RoadsJunctionMap.Opaque"),
        "playerColor": color_json(&get("RoadsJunctionMap.PlayerColor")),
        "junctionMapBackground": color_json(&get("RoadsJunctionMap.BackgroundColor")),
        "fastTravelCostScaleFactor": int("FastTravelCostScaling.FastTravelCostScaleFactor"),
        "shipTravelCostScaleFactor": int("FastTravelCostScaling.ShipTravelCostScaleFactor"),
        "locationColors": colours.iter().map(|n| color_json(&get(&format!("LocationColours.{n}")))).collect::<Vec<_>>(),
    });
    if let (Some(b), Some(o)) = (boot, bag.as_object_mut()) {
        for k in TRAVEL_OPTIONS_RESTART_KEYS {
            match b.get(k) {
                Some(v) => o.insert(k.to_string(), v.clone()),
                None => o.remove(k), // an absent key is `undefined`: JSON drops it
            };
        }
    }
    bag
}

/// GetTravelSpeedMultiplier.
pub fn travel_speed_multiplier(cautious: bool, settings: &Map<String, Value>) -> Value {
    let k = if cautious { "cautiousTravelMultiplier" } else { "recklessTravelMultiplier" };
    settings.get(k).cloned().unwrap_or(Value::Null)
}

/// The word DFU's %lt macro gives a location type.
pub fn location_type_name(t: i64) -> &'static str {
    match t {
        0 => "city",
        1 => "town",
        2 => "village",
        3 => "farm",
        4 => "labyrinth",
        5 => "temple",
        6 => "tavern",
        7 => "keep",
        8 => "manor",
        9 => "shrine",
        10 => "ruin",
        11 => "farmstead",
        12 => "graveyard",
        13 => "coven",
        _ => "place",
    }
}

/// LocationTypeString: the three dungeons' own words, else the macro's name, else the type's word.
pub fn location_type_string(t: i64, macro_name: &str) -> String {
    match t {
        7 => "Keep".into(),
        4 => "Labyrinth".into(),
        10 => "Ruin".into(),
        _ if !macro_name.is_empty() => macro_name.into(),
        _ => location_type_name(t).into(),
    }
}

/// The avoid roll's chance: luck + Stealth - 50, capped at the setting.
pub fn avoid_encounter_chance(luck: f64, stealth: f64, max_avoid_chance: f64) -> f64 {
    (luck + stealth - AVOID_ENCOUNTER_OFFSET).js_min(max_avoid_chance)
}

/// A terrain tile rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// SetLocationRects: the location's rect, its border rect, and whether its centre may be aimed at.
pub fn location_rects_of(
    world_origin_x: f64,
    world_origin_z: f64,
    tile: TileRect,
    is_city: bool,
    has_custom_position: bool,
) -> (Rect, Rect, bool) {
    let t_size = MP_WORLD_UNITS / 128.0;
    let border = if is_city { LOCATION_BORDER_TILES_CITY } else { LOCATION_BORDER_TILES };
    let (x_min, z_min) = (tile.x + 1.0, tile.y + 1.0);
    let (x_max, z_max) = (tile.x + tile.width, tile.y + tile.height);
    let border_rect = rect_of(
        world_origin_x + (x_min * t_size),
        world_origin_z + (z_min * t_size),
        (x_max - x_min) * t_size,
        (z_max - z_min) * t_size,
    );
    let (ix_min, iz_min, ix_max, iz_max) = (x_min + border, z_min + border, x_max - border, z_max - border);
    let location_rect = rect_of(
        world_origin_x + (ix_min * t_size),
        world_origin_z + (iz_min * t_size),
        (ix_max - ix_min) * t_size,
        (iz_max - iz_min) * t_size,
    );
    (location_rect, border_rect, !has_custom_position)
}

/// The four corners of a town's border ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corners {
    pub ne: Rect,
    pub se: Rect,
    pub sw: Rect,
    pub nw: Rect,
}

/// SetupLocBorderCornerRects.
pub fn loc_border_corner_rects(l: &Rect, b: &Rect) -> Corners {
    Corners {
        ne: rect_min_max(l.x_max, l.z_max, b.x_max, b.z_max),
        se: rect_min_max(l.x_max, b.z_min, b.x_max, l.z_min),
        sw: rect_min_max(b.x_min, b.z_min, l.x_min, l.z_min),
        nw: rect_min_max(b.x_min, l.z_max, l.x_min, b.z_max),
    }
}

/// The ring's sides in order round it.
pub const RING_ORDER: [&str; 8] = ["n", "ne", "e", "se", "s", "sw", "w", "nw"];

fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// The ring's side a step toward a neighbour leaves by (map y runs south); "" for none.
pub fn ring_side_of(dx: f64, dy: f64) -> String {
    let (sx, sy) = (sign(dx), sign(dy));
    let v = if sy < 0.0 {
        "n"
    } else if sy > 0.0 {
        "s"
    } else {
        ""
    };
    let h = if sx > 0.0 {
        "e"
    } else if sx < 0.0 {
        "w"
    } else {
        ""
    };
    format!("{v}{h}")
}

/// The side of a town's ring a point stands on; "" inside the rect.
pub fn ring_side_at(l: &Rect, p: NativePt) -> String {
    let v = if p.z > l.z_max {
        "n"
    } else if p.z < l.z_min {
        "s"
    } else {
        ""
    };
    let h = if p.x > l.x_max {
        "e"
    } else if p.x < l.x_min {
        "w"
    } else {
        ""
    };
    format!("{v}{h}")
}

/// Whether the straight walk a..b crosses the rect grown by `pad` (Liang-Barsky).
pub fn segment_crosses_rect(a: NativePt, b: NativePt, r: &Rect, pad: f64) -> bool {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    let (mut t0, mut t1) = (0.0, 1.0);
    for (p, q) in [
        (-dx, a.x - (r.x_min - pad)),
        (dx, (r.x_max + pad) - a.x),
        (-dz, a.z - (r.z_min - pad)),
        (dz, (r.z_max + pad) - a.z),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
            continue;
        }
        let t = q / p;
        if p < 0.0 {
            if t > t1 {
                return false;
            }
            if t > t0 {
                t0 = t;
            }
        } else {
            if t < t0 {
                return false;
            }
            if t < t1 {
                t1 = t;
            }
        }
    }
    t0 <= t1
}

/// A spot inside a town's rect put out on the ring's band nearest it; a spot outside is kept.
pub fn spot_off_town(l: &Rect, b: &Rect, p: NativePt) -> NativePt {
    if !(p.x > l.x_min && p.x < l.x_max && p.z > l.z_min && p.z < l.z_max) {
        return p;
    }
    let (wx, ex) = ((b.x_min + l.x_min) / 2.0, (l.x_max + b.x_max) / 2.0);
    let (nz, sz) = ((l.z_max + b.z_max) / 2.0, (b.z_min + l.z_min) / 2.0);
    let d = [("w", p.x - l.x_min), ("e", l.x_max - p.x), ("s", p.z - l.z_min), ("n", l.z_max - p.z)];
    let mut side = d[0];
    for k in d {
        if k.1 < side.1 {
            side = k;
        }
    }
    match side.0 {
        "w" => NativePt { x: wx, z: p.z },
        "e" => NativePt { x: ex, z: p.z },
        "n" => NativePt { x: p.x, z: nz },
        _ => NativePt { x: p.x, z: sz },
    }
}

/// A place's middle box: min/max x and z and its centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaceBox {
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
    pub cx: f64,
    pub cz: f64,
}

/// Whether a click stands in a place's own middle (src/systems/travel/travelPathMode.js pickNearPlaceMiddle).
pub fn pick_near_place_middle(p: NativePt, r: &PlaceBox, grow: f64) -> bool {
    let hx = 0f64.js_max((r.max_x - r.min_x) / 2.0 - grow);
    let hz = 0f64.js_max((r.max_z - r.min_z) / 2.0 - grow);
    let rx = PLACE_MIDDLE_MIN.js_max(hx * PLACE_MIDDLE_SHARE);
    let rz = PLACE_MIDDLE_MIN.js_max(hz * PLACE_MIDDLE_SHARE);
    (p.x - r.cx).abs() <= rx && (p.z - r.cz).abs() <= rz
}

/// A clicked spot in a town's pixel put out on its ring, unless the traveller stands in the town or the spot is in the
/// place's middle. `rects` (location rect, border rect).
pub fn spot_off_town_for(p: NativePt, rects: Option<(Rect, Rect)>, me: Option<NativePt>) -> NativePt {
    let Some((l, b)) = rects else { return p };
    if me.is_some_and(|m| m.x >= l.x_min && m.x <= l.x_max && m.z >= l.z_min && m.z <= l.z_max) {
        return p;
    }
    let mid = PlaceBox {
        min_x: l.x_min,
        max_x: l.x_max,
        min_z: l.z_min,
        max_z: l.z_max,
        cx: (l.x_min + l.x_max) / 2.0,
        cz: (l.z_min + l.z_max) / 2.0,
    };
    if pick_near_place_middle(p, &mid, 0.0) {
        return p;
    }
    spot_off_town(&l, &b, p)
}

fn pointy(v: RingArg) -> Option<NativePt> {
    match v {
        RingArg::Point(p) if p.x.is_finite() && p.z.is_finite() => Some(p),
        _ => None,
    }
}

/// The points a route through a town's pixel walks round its border ring: `from`/`to` the steps toward the pixel
/// before and after, or a route's own end points; `mid` the pixel's middle, native.
pub fn ring_pass_points(l: &Rect, b: &Rect, from: RingArg, to: RingArg, mid: NativePt) -> Vec<NativePt> {
    let side_of_step = |v: RingArg| match v {
        RingArg::Step(dx, dy) => ring_side_of(dx as f64, dy as f64),
        RingArg::Point(_) => String::new(),
    };
    let (pf, pt) = (pointy(from), pointy(to));
    if pf.is_some() || pt.is_some() {
        let step_pt = |v: RingArg| match (pointy(v), v) {
            (Some(p), _) => p,
            (None, RingArg::Step(dx, dy)) => {
                NativePt { x: mid.x + dx as f64 * MP_WORLD_UNITS, z: mid.z - dy as f64 * MP_WORLD_UNITS }
            }
            (None, RingArg::Point(_)) => NativePt { x: f64::NAN, z: f64::NAN },
        };
        let (a, bb) = (step_pt(from), step_pt(to));
        let sa = pf.map_or_else(|| side_of_step(from), |p| ring_side_at(l, p));
        let sb = pt.map_or_else(|| side_of_step(to), |p| ring_side_at(l, p));
        if sa.is_empty() || sb.is_empty() || !segment_crosses_rect(a, bb, l, 0.0) {
            return vec![];
        }
        return ring_walk(l, b, &sa, &sb, mid, Some((pf, pt)));
    }
    ring_walk(l, b, &side_of_step(from), &side_of_step(to), mid, None)
}

fn ring_index(s: &str) -> Option<usize> {
    RING_ORDER.iter().position(|&r| r == s)
}

fn ring_walk(
    l: &Rect,
    b: &Rect,
    s_a: &str,
    s_b: &str,
    mid: NativePt,
    ends: Option<(Option<NativePt>, Option<NativePt>)>,
) -> Vec<NativePt> {
    let (wx, ex) = ((b.x_min + l.x_min) / 2.0, (l.x_max + b.x_max) / 2.0);
    let (nz, sz) = ((l.z_max + b.z_max) / 2.0, (b.z_min + l.z_min) / 2.0);
    let cx = l.x_max.js_min(l.x_min.js_max(mid.x));
    let cz = l.z_max.js_min(l.z_min.js_max(mid.z));
    let at = |side: &str| match side {
        "n" => NativePt { x: cx, z: nz },
        "ne" => NativePt { x: ex, z: nz },
        "e" => NativePt { x: ex, z: cz },
        "se" => NativePt { x: ex, z: sz },
        "s" => NativePt { x: cx, z: sz },
        "sw" => NativePt { x: wx, z: sz },
        "w" => NativePt { x: wx, z: cz },
        _ => NativePt { x: wx, z: nz },
    };
    let road = |side: &'static str| -> (NativePt, &'static str) {
        let sx = if side.contains('e') { 1.0 } else { -1.0 };
        let sz2 = if side.contains('n') { 1.0 } else { -1.0 };
        let s_in = 0f64.js_max((if sx > 0.0 { l.x_max - mid.x } else { mid.x - l.x_min }).js_min(if sz2 > 0.0 {
            l.z_max - mid.z
        } else {
            mid.z - l.z_min
        }));
        let s_out = s_in.js_max((if sx > 0.0 { b.x_max - mid.x } else { mid.x - b.x_min }).js_min(if sz2 > 0.0 {
            b.z_max - mid.z
        } else {
            mid.z - b.z_min
        }));
        let q = NativePt { x: mid.x + sx * (s_in + s_out) / 2.0, z: mid.z + sz2 * (s_in + s_out) / 2.0 };
        let band = if q.x > l.x_min && q.x < l.x_max {
            if sz2 > 0.0 {
                "n"
            } else {
                "s"
            }
        } else if q.z > l.z_min && q.z < l.z_max {
            if sx > 0.0 {
                "e"
            } else {
                "w"
            }
        } else {
            side
        };
        (q, band)
    };
    let (Some(a), Some(bi)) = (ring_index(s_a), ring_index(s_b)) else { return vec![] };
    let (side_a, side_b) = (RING_ORDER[a], RING_ORDER[bi]);
    let level = |side: &str, p: NativePt| {
        if side.len() == 2 {
            at(side)
        } else if side == "n" || side == "s" {
            NativePt { x: l.x_max.js_min(l.x_min.js_max(p.x)), z: at(side).z }
        } else {
            NativePt { x: at(side).x, z: l.z_max.js_min(l.z_min.js_max(p.z)) }
        }
    };
    let end_or = |side: &'static str, p: Option<NativePt>| match p {
        Some(p) => (level(side, p), side),
        None if side.len() == 2 => road(side),
        None => (at(side), side),
    };
    let in_a = end_or(side_a, ends.and_then(|e| e.0));
    let out_b = end_or(side_b, ends.and_then(|e| e.1));
    if a == bi {
        return if ends.is_some() { vec![] } else { vec![in_a.0] };
    }
    let walk = |step: i64| {
        let mut out = vec![in_a.0];
        let idx = |s: &str| ring_index(s).unwrap_or(0) as i64;
        if in_a.1 != side_a && (idx(in_a.1) + step + 8) % 8 == a as i64 {
            out.push(at(side_a));
        }
        let mut i = (a as i64 + step + 8) % 8;
        while i != bi as i64 {
            if RING_ORDER[i as usize].len() == 2 {
                out.push(at(RING_ORDER[i as usize]));
            }
            i = (i + step + 8) % 8;
        }
        if out_b.1 != side_b && (idx(out_b.1) - step + 8) % 8 == bi as i64 {
            out.push(at(side_b));
        }
        out.push(out_b.0);
        out
    };
    let cw = (bi as i64 - a as i64 + 8) % 8;
    let step = if cw <= 4 { 1 } else { -1 };
    if ends.is_none() {
        return walk(step);
    }
    let len = |pts: &[NativePt]| {
        pts.iter().enumerate().fold(0.0, |m, (k, q)| {
            m + if k > 0 { dfo_motor::jsmath::hypot2(q.x - pts[k - 1].x, q.z - pts[k - 1].z) } else { 0.0 }
        })
    };
    let (one, other) = (walk(1), walk(-1));
    if len(&one) <= len(&other) {
        one
    } else {
        other
    }
}

/// CircumnavigateLocation's pick: the corner of the border ring to walk to next ("ne", "se", "sw", "nw"), or `None`.
pub fn circumnavigate_target(
    world_x: f64,
    world_z: f64,
    yaw: f64,
    l: &Rect,
    b: &Rect,
    c: &Corners,
) -> Option<&'static str> {
    let pick = |cond: bool, y: &'static str, n: &'static str| Some(if cond { y } else { n });
    if rect_contains(&c.ne, world_x, world_z) {
        return pick(yaw > 45.0 && yaw < 225.0, "se", "nw");
    }
    if rect_contains(&c.se, world_x, world_z) {
        return pick(yaw > 135.0 && yaw < 315.0, "sw", "ne");
    }
    if rect_contains(&c.sw, world_x, world_z) {
        return pick(yaw > 45.0 && yaw < 225.0, "se", "nw");
    }
    if rect_contains(&c.nw, world_x, world_z) {
        return pick(yaw > 135.0 && yaw < 315.0, "sw", "ne");
    }
    if world_z > l.z_max && world_z < b.z_max {
        return pick(yaw > 180.0 && yaw < 360.0, "nw", "ne");
    }
    if world_z > b.z_min && world_z < l.z_min {
        return pick(yaw > 180.0 && yaw < 360.0, "sw", "se");
    }
    if world_x > l.x_max && world_x < b.x_max {
        return pick(yaw > 90.0 && yaw < 270.0, "se", "ne");
    }
    if world_x > b.x_min && world_x < l.x_min {
        return pick(yaw > 90.0 && yaw < 270.0, "sw", "nw");
    }
    None
}
