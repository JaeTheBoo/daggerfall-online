//! The horse cart's word on the wire (src/systems/horse/horseCartWire.js): my record from what the pool shows, a peer's
//! record through the door, its change key, and the snap-or-ease a reader shows between two words. The relay carries
//! the record as it stands; these are the client's own shape and bounds.

use dfo_motor::jsmath::{exp, hypot, max};
use dfo_wire::relay::law::core::name_allowed;
use serde::Serialize;
use serde_json::{json, Map, Value};

use super::law::{HORSE_NAME_MAX, V3};
use crate::js;

/// What the wagon shown is: the team's trailing wagon behind the cart, the parked wagon, the following team's.
pub mod kind {
    pub const TRAILING: f64 = 1.0;
    pub const DEPLOYED: f64 = 2.0;
    pub const FOLLOWING: f64 = 3.0;
}

/// src/net/wire.js POSE_BOUND and POSE_Y_BOUND.
pub const POSE_BOUND: f64 = 268_435_456.0;
pub const POSE_Y_BOUND: f64 = 100_000.0;
/// src/net/wire.js MAP_PIXELS_X / MAP_PIXELS_Y: the travel map a journey sets out on.
pub const MAP_PIXELS_X: f64 = 1000.0;
pub const MAP_PIXELS_Y: f64 = 500.0;
/// src/systems/wagon/wagonSeats.js MAX_SEATS.
pub const MAX_SEATS: usize = 4;
/// src/systems/wagon/wagonLooks.js LOOK_COUNT and the highest look code.
pub const LOOK_COUNT: f64 = 6.0;
pub const WAGON_LOOK_CODE_MAX: f64 = 1295.0;
/// src/systems/horse/horseCoats.js HORSE_LOOK_CODE_MAX (the item's four parts) and HORSE_LOOK_WORN_MAX (a mount look laid over them).
pub const HORSE_LOOK_CODE_MAX: f64 = 6_881_279.0;
pub const HORSE_LOOK_WORN_MAX: f64 = 34_406_399.0;
/// src/net/homeLaw.js HOME_ENTRIES: who may enter, by wire code; the first is the default.
pub const HOME_ENTRIES: [&str; 4] = ["private", "party", "public", "guild"];
pub const CARAVAN_GUILD_CODE: f64 = 3.0;
const CARGO_TIERS: [f64; 5] = [0.0, 25.0, 50.0, 75.0, 90.0];

fn r2(v: f64) -> f64 {
    js::round(v * 100.0) / 100.0
}
fn r4(v: f64) -> f64 {
    js::round(v * 10000.0) / 10000.0
}
fn finite3(p: &[f64]) -> bool {
    p.len() == 3 && p.iter().all(|x| x.is_finite())
}
fn in_bounds(p: V3) -> bool {
    p[0].abs() <= POSE_BOUND && p[2].abs() <= POSE_BOUND && p[1].abs() <= POSE_Y_BOUND
}
fn int_of(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|&x| js::is_integer(x))
}

/// src/net/wire.js sanitizeLabel(text, max) with the name filter: printable ASCII, spaces collapsed, trimmed, cut; '' when
/// nothing is left or the filter refuses it.
pub fn sanitize_label(text: &str, max: usize) -> String {
    let kept: String = text.chars().filter(|c| (' '..='~').contains(c)).collect();
    let collapsed = kept.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let cut = collapsed.get(..max.min(collapsed.len())).unwrap_or_default().trim_matches(' ');
    if cut.is_empty() || name_allowed(&Value::String(cut.into())) != Value::Bool(true) {
        return String::new();
    }
    cut.to_string()
}
/// hccHorseNameOnWire: a non-string is ''.
pub fn hcc_horse_name_on_wire(name: Option<&str>) -> String {
    name.map_or_else(String::new, |n| sanitize_label(n, HORSE_NAME_MAX))
}
/// src/systems/wagon/wagonSeats.js validPeerId.
pub fn valid_peer_id(v: &Value) -> bool {
    v.as_str().is_some_and(|s| {
        (1..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}
/// src/systems/wagon/wagonSeats.js validPassengers: at most four `[peer, seat]`, each seat and rider once; None where it is not one.
/// `raw` None is the field left out (no passengers).
pub fn valid_passengers(raw: Option<&Value>) -> Option<Vec<(String, f64)>> {
    let Some(raw) = raw else { return Some(Vec::new()) };
    let list = raw.as_array().filter(|a| a.len() <= MAX_SEATS)?;
    let mut out: Vec<(String, f64)> = Vec::new();
    for e in list {
        let pair = e.as_array().filter(|p| p.len() == 2)?;
        if !valid_peer_id(&pair[0]) {
            return None;
        }
        let seat = int_of(Some(&pair[1])).filter(|&s| s >= 0.0 && s < MAX_SEATS as f64)?;
        let id = pair[0].as_str().unwrap_or_default();
        if out.iter().any(|(r, s)| *s == seat || r == id) {
            return None;
        }
        out.push((id.to_string(), seat));
    }
    Some(out)
}

/// A wagon's paint: outside, walls, floor, ceiling (each 0..6, 0 as built).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct WagonLook {
    pub o: f64,
    pub w: f64,
    pub f: f64,
    pub c: f64,
}
fn look_index(v: f64) -> f64 {
    if js::is_integer(v) && (0.0..LOOK_COUNT).contains(&v) {
        v
    } else {
        0.0
    }
}
/// src/systems/wagon/wagonLooks.js wagonLookCode over a look's raw `[o, w, f, c]` (an index the law does not know reads 0).
pub fn wagon_look_code(look: [f64; 4]) -> f64 {
    let [o, w, f, c] = look.map(look_index);
    o + LOOK_COUNT * (w + LOOK_COUNT * (f + LOOK_COUNT * c))
}
/// src/systems/wagon/wagonLooks.js wagonLookOfCode: the wagon as built for anything the law does not know.
pub fn wagon_look_of_code(code: f64) -> WagonLook {
    if !js::is_integer(code) || !(0.0..=WAGON_LOOK_CODE_MAX).contains(&code) {
        return WagonLook::default();
    }
    WagonLook {
        o: code % LOOK_COUNT,
        w: (code / LOOK_COUNT).floor() % LOOK_COUNT,
        f: (code / (LOOK_COUNT * LOOK_COUNT)).floor() % LOOK_COUNT,
        c: (code / (LOOK_COUNT * LOOK_COUNT * LOOK_COUNT)).floor(),
    }
}
/// src/systems/caravanVisit.js caravanEntryCode: an entry the law does not know is the owner's alone (0).
pub fn caravan_entry_code(entry: Option<&str>) -> f64 {
    entry.and_then(|e| HOME_ENTRIES.iter().position(|k| *k == e)).unwrap_or(0) as f64
}
/// src/systems/caravanVisit.js caravanEntryOfCode.
pub fn caravan_entry_of_code(code: Option<&Value>) -> &'static str {
    match int_of(code) {
        Some(c) if c > 0.0 && c < HOME_ENTRIES.len() as f64 => HOME_ENTRIES[c as usize],
        _ => HOME_ENTRIES[0],
    }
}
/// src/systems/caravanVisit.js caravanGuildTag: `^[A-Z0-9]{2,4}$`, or None.
pub fn caravan_guild_tag(tag: Option<&str>) -> Option<String> {
    tag.filter(|t| (2..=4).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()))
        .map(str::to_string)
}
/// src/systems/horse/horseCoats.js wireHorseLook: a horse look code with its mount look taken off (0 for anything else).
pub fn wire_horse_look(code: f64) -> f64 {
    if js::is_integer(code) && (0.0..=HORSE_LOOK_WORN_MAX).contains(&code) {
        // + 0: the JS rebuilds the code from its parts, so a -0 comes back 0
        code % (HORSE_LOOK_CODE_MAX + 1.0) + 0.0
    } else {
        0.0
    }
}

/// The wagon the pool shows (scene units).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WagonShown {
    pub kind: f64,
    pub position: Vec<f64>,
    pub rotation: Vec<f64>,
    pub tier: f64,
    pub angle: Option<f64>,
    /// Its wagon kind's key (None for the Small Cart).
    pub model: Option<String>,
    pub hitched: bool,
    /// Its paint's raw `[o, w, f, c]`.
    pub look: [f64; 4],
    pub entry: Option<String>,
    pub guild: Option<String>,
    /// Its riders as the pool holds them; None is none.
    pub passengers: Option<Value>,
}
/// The horse the pool shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HorseShown {
    pub position: Vec<f64>,
    pub forward: Vec<f64>,
    pub walking: bool,
}
/// The pool's `shown()`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HccView {
    pub wagon: Option<WagonShown>,
    pub horse: Option<HorseShown>,
    pub name: Option<String>,
    /// The horse look code (a mount look laid over it is taken off).
    pub look: f64,
    /// A journey the owner's riders go on, `[x, y, days]`.
    pub go: Option<Vec<f64>>,
    /// Who was turned away.
    pub declined: Option<Vec<Value>>,
}

/// hccWireRecord: my word `{ w?, wk?, wh?, wl?, we?, wg?, ps?, go?, pn?, h?, n?, hc? }`, or None when nothing stands;
/// `to_wire` turns a scene point to the wire frame.
pub fn hcc_wire_record(view: Option<&HccView>, to_wire: &dyn Fn(V3) -> V3) -> Option<Value> {
    let view = view?;
    let mut out = Map::new();
    if let Some(w) = view.wagon.as_ref().filter(|w| finite3(&w.position) && w.rotation.len() == 4) {
        let p = to_wire([w.position[0], w.position[1], w.position[2]]);
        let q = &w.rotation;
        out.insert(
            "w".into(),
            json!([
                js::to_int32(w.kind),
                r2(p[0]),
                r2(p[1]),
                r2(p[2]),
                r4(q[0]),
                r4(q[1]),
                r4(q[2]),
                r4(q[3]),
                js::to_int32(w.tier),
                r2(w.angle.unwrap_or(0.0))
            ]),
        );
        let wk = dfo_travel::wagon::wagon_kind_code(w.model.as_deref());
        if wk != 0 {
            out.insert("wk".into(), json!(wk));
        }
        if w.hitched && f64::from(js::to_int32(w.kind)) == kind::DEPLOYED {
            out.insert("wh".into(), json!(1));
        }
        let wl = wagon_look_code(w.look);
        if wl != 0.0 {
            out.insert("wl".into(), json!(wl));
        }
        let we = caravan_entry_code(w.entry.as_deref());
        if we != 0.0 {
            out.insert("we".into(), json!(we));
            if we == CARAVAN_GUILD_CODE {
                if let Some(wg) = caravan_guild_tag(w.guild.as_deref()) {
                    out.insert("wg".into(), json!(wg));
                }
            }
        }
        if let Some(ps) = valid_passengers(w.passengers.as_ref()).filter(|p| !p.is_empty()) {
            out.insert("ps".into(), json!(ps));
        }
    }
    if let Some(go) = view.go.as_ref().filter(|g| g.len() == 3 && g.iter().all(|&x| js::is_integer(x))) {
        out.insert("go".into(), json!(go));
    }
    if let Some(d) = view.declined.as_ref().filter(|d| !d.is_empty()) {
        let pn: Vec<Value> = d.iter().filter(|v| valid_peer_id(v)).take(MAX_SEATS * 2).cloned().collect();
        out.insert("pn".into(), Value::Array(pn));
    }
    if let Some(h) = view.horse.as_ref().filter(|h| finite3(&h.position) && finite3(&h.forward)) {
        let p = to_wire([h.position[0], h.position[1], h.position[2]]);
        out.insert(
            "h".into(),
            json!([r2(p[0]), r2(p[1]), r2(p[2]), r4(h.forward[0]), r4(h.forward[2]), u8::from(h.walking)]),
        );
    }
    let n = hcc_horse_name_on_wire(view.name.as_deref());
    if !n.is_empty() && out.contains_key("h") {
        out.insert("n".into(), json!(n));
    }
    let hc = wire_horse_look(view.look);
    if hc != 0.0 && (out.contains_key("w") || out.contains_key("h")) {
        out.insert("hc".into(), json!(hc));
    }
    let stands = ["w", "h", "go", "pn"].iter().any(|k| out.contains_key(*k));
    stands.then_some(Value::Object(out))
}

/// A peer's wagon through the door.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WagonRecord {
    pub kind: f64,
    pub position: V3,
    pub rotation: [f64; 4],
    pub tier: f64,
    pub angle: f64,
    /// The wagon kind's key ("cart" for anything the law does not know).
    pub model: &'static str,
    pub hitched: bool,
    pub look: WagonLook,
    pub passengers: Vec<(String, f64)>,
    pub entry: &'static str,
    pub guild: Option<String>,
}
/// A peer's horse through the door.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HorseRecord {
    pub position: V3,
    pub forward: V3,
    pub walking: bool,
}
/// validHccRecord's answer.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct HccRecord {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<WagonRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub go: Option<[f64; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pn: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<HorseRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hc: Option<f64>,
}

fn finite_list(v: &Value, len: usize) -> Option<Vec<f64>> {
    let a = v.as_array().filter(|a| a.len() == len)?;
    a.iter().map(|x| x.as_f64().filter(|f| f.is_finite())).collect()
}

/// validHccRecord: a peer's word through the door - shape, bounds, a unit quaternion, a known kind and tier, a walking
/// bit; anything else drops the record whole. The name alone is cleaned rather than refused.
pub fn valid_hcc_record(raw: &Value) -> Option<HccRecord> {
    let raw = raw.as_object()?;
    let mut out = HccRecord::default();
    if let Some(w) = raw.get("w") {
        let w = finite_list(w, 10)?;
        if !(1.0..=3.0).contains(&w[0]) || !js::is_integer(w[0]) {
            return None;
        }
        let p = [w[1], w[2], w[3]];
        if !in_bounds(p) {
            return None;
        }
        let q = [w[4], w[5], w[6], w[7]];
        let len = hypot(&q);
        if !(len > 0.5 && len < 2.0) || !CARGO_TIERS.contains(&w[8]) {
            return None;
        }
        let wk = match raw.get("wk") {
            None | Some(Value::Null) => 0.0,
            Some(v) => v.as_f64().unwrap_or(f64::NAN),
        };
        let wl = int_of(raw.get("wl")).filter(|&c| c > 0.0 && c <= WAGON_LOOK_CODE_MAX).unwrap_or(0.0);
        let entry = caravan_entry_of_code(raw.get("we"));
        out.w = Some(WagonRecord {
            kind: w[0],
            position: p,
            rotation: q.map(|v| v / len),
            tier: w[8],
            angle: ((w[9] % 360.0) + 360.0) % 360.0,
            model: dfo_travel::wagon::wagon_kind_of_code(wk),
            hitched: raw.get("wh").and_then(Value::as_f64) == Some(1.0),
            look: wagon_look_of_code(wl),
            passengers: valid_passengers(raw.get("ps")).unwrap_or_default(),
            entry,
            guild: if entry == "guild" { caravan_guild_tag(raw.get("wg").and_then(Value::as_str)) } else { None },
        });
    }
    // BAY-OWN: a journey sets out from a pixel of the Bay's travel map (MapsFile's 1000 x 500), as the JS bounds it
    if let Some(g) = raw.get("go").and_then(Value::as_array).filter(|g| g.len() == 3) {
        let g: Option<Vec<f64>> = g.iter().map(|x| int_of(Some(x))).collect();
        if let Some(g) =
            g.filter(|g| g[0] >= 0.0 && g[0] < MAP_PIXELS_X && g[1] >= 0.0 && g[1] < MAP_PIXELS_Y && g[2] >= 0.0)
        {
            out.go = Some([g[0], g[1], g[2]]);
        }
    }
    if let Some(pn) = raw.get("pn").and_then(Value::as_array).filter(|p| p.len() <= MAX_SEATS * 2) {
        out.pn = Some(pn.iter().filter(|v| valid_peer_id(v)).filter_map(Value::as_str).map(str::to_string).collect());
    }
    if let Some(h) = raw.get("h") {
        let h = finite_list(h, 6)?;
        let p = [h[0], h[1], h[2]];
        if !in_bounds(p) {
            return None;
        }
        let fl = hypot(&[h[3], h[4]]);
        if !(fl > 1e-6) || (h[5] != 0.0 && h[5] != 1.0) {
            return None;
        }
        out.h = Some(HorseRecord { position: p, forward: [h[3] / fl, 0.0, h[4] / fl], walking: h[5] == 1.0 });
    }
    if let Some(n) = raw.get("n") {
        let n = n.as_str().filter(|s| js::js_len(s) <= HORSE_NAME_MAX * 4)?;
        out.n = Some(hcc_horse_name_on_wire(Some(n)));
    }
    if let Some(hc) = int_of(raw.get("hc")) {
        if (1.0..=HORSE_LOOK_CODE_MAX).contains(&hc) && (out.w.is_some() || out.h.is_some()) {
            out.hc = Some(hc);
        }
    }
    if out.w.is_none() && out.h.is_none() && out.go.is_none() && out.pn.as_ref().is_none_or(Vec::is_empty) {
        return None;
    }
    Some(out)
}

/// hccRecordKey: a change key, so a frame carries the record only when the word moved.
pub fn hcc_record_key(rec: Option<&Value>) -> String {
    let Some(rec) = rec.filter(|r| r.is_object()) else { return String::new() };
    let pick = |k: &str, dflt: Value| match rec.get(k) {
        None | Some(Value::Null) => dflt,
        Some(v) => v.clone(),
    };
    let key = Value::Array(vec![
        pick("w", json!(0)),
        pick("h", json!(0)),
        pick("n", json!("")),
        pick("wk", json!(0)),
        pick("wh", json!(0)),
        pick("ps", json!(0)),
        pick("go", json!(0)),
        pick("pn", json!(0)),
        pick("wl", json!(0)),
        pick("we", json!(0)),
        pick("wg", json!("")),
        pick("hc", json!(0)),
    ]);
    js::js_stringify(&key)
}

/// easeToward: a step past `snap` metres snaps (a teleport); anything nearer eases at `rate` per second.
pub fn ease_toward(shown: Option<V3>, target: V3, dt: f64, rate: f64, snap: f64) -> V3 {
    let Some(s) = shown else { return target };
    let (dx, dy, dz) = (target[0] - s[0], target[1] - s[1], target[2] - s[2]);
    if dx * dx + dy * dy + dz * dz > snap * snap {
        return target;
    }
    let t = 1.0 - exp(-max(0.0, rate) * max(0.0, dt));
    [s[0] + dx * t, s[1] + dy * t, s[2] + dz * t]
}
