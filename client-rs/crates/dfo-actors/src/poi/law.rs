//! `src/poi/poiLaw.js`: what a POI document is. The editor checks a draft with it, the account service refuses what
//! it does not answer, and the game stands only what it answers. Every problem is a path and a stable code with the
//! numbers it turns on, never a sentence (`poi::text` says it).
//!
//! A place's pixel may be any pixel of the world within `POI_WORLD_BOUND` either side of the Bay's corner; its id is
//! MapsFile's on the Bay's own map and the world grid's past it (`poi_pixel_key`).

use super::js::{self, get, num, number, object_like, string};
use crate::shared::jsmath;
use serde_json::{json, Value};

pub const POI_DOC_VERSION: f64 = 1.0;
/// A map pixel's side in metres.
pub const POI_PIXEL_M: f64 = 819.2;
/// `POI_WORLD_BOUND`: a place's pixel is a whole number under this either side of zero.
pub const POI_WORLD_BOUND: f64 = 8192.0;
/// The Bay's own map, MAPS.BSA's 1000 x 500: the pixels whose id is MapsFile's.
pub const POI_MAP_W: f64 = 1000.0;
pub const POI_MAP_H: f64 = 500.0;
/// The first id past the Bay's.
pub const POI_PAST_BAY_ID_BASE: f64 = POI_MAP_W * POI_MAP_H;

/// `POI_LIMITS`: text lengths in UTF-16 units, counts, and the document's JSON bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoiLimits {
    pub name: usize,
    pub about: usize,
    pub tags: usize,
    pub tag: usize,
    pub parts: usize,
    pub lights: usize,
    pub materials: usize,
    pub label: usize,
    pub doc_bytes: usize,
    pub note: usize,
}

pub const POI_LIMITS: PoiLimits = PoiLimits {
    name: 64,
    about: 2000,
    tags: 8,
    tag: 24,
    parts: 128,
    lights: 32,
    materials: 64,
    label: 48,
    doc_bytes: 96 * 1024,
    note: 500,
};

/// `POI_BUDGET`: what one POI may ask of a player's machine as a whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoiBudget {
    pub triangles: f64,
    pub vertices: f64,
    pub bytes: f64,
    pub pixels: f64,
    pub reach: f64,
}

pub const POI_BUDGET: PoiBudget = PoiBudget {
    triangles: 1_048_576.0,
    vertices: 1_048_576.0,
    bytes: 64.0 * 1024.0 * 1024.0,
    pixels: 2.0 * 4096.0 * 4096.0,
    reach: 2048.0,
};

pub const POI_ALPHA: [&str; 3] = ["opaque", "cutout", "blend"];
pub const POI_WRAP: [&str; 3] = ["repeat", "clamp", "mirror"];
pub const POI_FILTER: [&str; 2] = ["linear", "nearest"];
pub const POI_COLLIDE: [&str; 2] = ["mesh", "none"];
pub const POI_GROUND: [&str; 2] = ["snap", "absolute"];

/// A way a document falls short: where (`path`, as the document spells it) and what (`code`), with its numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct PoiProblem {
    pub path: String,
    pub code: &'static str,
    pub args: Vec<(&'static str, Value)>,
}

impl PoiProblem {
    /// The problem as the JS object `{ path, code, ...args }`.
    pub fn to_json(&self) -> Value {
        let mut m = serde_json::Map::new();
        m.insert("path".into(), self.path.clone().into());
        m.insert("code".into(), self.code.into());
        for (k, v) in &self.args {
            m.insert((*k).into(), v.clone());
        }
        Value::Object(m)
    }
}

/// `problemLine`: `path: code`.
pub fn problem_line(p: &PoiProblem) -> String {
    format!("{}: {}", p.path, p.code)
}

fn lower_hex(s: &str) -> bool {
    s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// `POI_ID_RE`: `poi-` and 12 lower hex digits.
pub fn poi_id_ok(s: &str) -> bool {
    s.strip_prefix("poi-").is_some_and(|h| h.len() == 12 && lower_hex(h))
}

/// `POI_SHELF_ID_RE`: `lib-` and 12 lower hex digits.
pub fn shelf_id_ok(s: &str) -> bool {
    s.strip_prefix("lib-").is_some_and(|h| h.len() == 12 && lower_hex(h))
}

/// `POI_SHA_RE`: 64 lower hex digits.
pub fn sha_ok(s: &str) -> bool {
    s.len() == 64 && lower_hex(s)
}

/// `POI_PART_KEY_RE`: a lower letter or digit, then up to 31 of those, `_` or `-`.
pub fn part_key_ok(s: &str) -> bool {
    let b = s.as_bytes();
    let head = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit();
    !b.is_empty() && b.len() <= 32 && head(b[0]) && b[1..].iter().all(|&c| head(c) || c == b'_' || c == b'-')
}

/// `poiPixelOk`: a whole number within `POI_WORLD_BOUND`.
pub fn poi_pixel_ok(v: Option<&Value>) -> bool {
    number(v).is_some_and(|x| x.fract() == 0.0 && x.abs() < POI_WORLD_BOUND)
}

/// `poiPixelKey`: MapsFile's `py * 1000 + px` on the Bay's map, past it after the Bay's ids by the world grid's rows
/// and columns, so no two pixels share an id.
pub fn poi_pixel_key(px: f64, py: f64) -> f64 {
    if px >= 0.0 && py >= 0.0 && px < POI_MAP_W && py < POI_MAP_H {
        py * POI_MAP_W + px
    } else {
        POI_PAST_BAY_ID_BASE + (py + POI_WORLD_BOUND) * (2.0 * POI_WORLD_BOUND) + (px + POI_WORLD_BOUND)
    }
}

/// `poiPixelId`: a document's pixel id, each axis read as `Number(v)`. Where the JS adds a string or an array to a
/// number it concatenates instead; a document the law passed has neither.
pub fn poi_pixel_id(doc: &Value) -> f64 {
    let place = get(Some(doc), "place");
    let at = |k| js::to_number(get(place, k));
    poi_pixel_key(at("px"), at("py"))
}

fn hex6(prefix: &str, bytes: [u8; 6]) -> String {
    let mut s = prefix.to_string();
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// `mintPoiId` over the six random bytes the caller drew.
pub fn mint_poi_id(bytes: [u8; 6]) -> String {
    hex6("poi-", bytes)
}

/// `mintShelfId` over the six random bytes the caller drew.
pub fn mint_shelf_id(bytes: [u8; 6]) -> String {
    hex6("lib-", bytes)
}

/// `vec(v, n)`: an array of exactly `n` numbers.
fn vec_of(v: Option<&Value>, n: usize) -> Option<Vec<f64>> {
    match v {
        Some(Value::Array(a)) if a.len() == n => a.iter().map(|x| number(Some(x))).collect(),
        _ => None,
    }
}

/// `unitQuat`: four numbers whose length is 1 within a thousandth, renormalised, or `None`.
pub fn unit_quat(q: Option<&Value>) -> Option<[f64; 4]> {
    let q = vec_of(q, 4)?;
    let n = jsmath::hypot(&q);
    // NaN fails too: the JS's `!(x <= 1e-3)`
    if (n - 1.0).abs().partial_cmp(&1e-3).is_none_or(|o| o.is_gt()) {
        return None;
    }
    Some([q[0] / n, q[1] / n, q[2] / n, q[3] / n])
}

/// `DEFAULT_MATERIAL`: white, opaque, one-sided, its UVs as made.
pub fn default_material() -> Value {
    json!({
        "texture": null, "color": [1, 1, 1, 1], "emissive": null, "emissiveColor": [0, 0, 0], "alpha": "opaque",
        "cutoff": 0.5, "twoSided": false, "wrap": ["repeat", "repeat"], "filter": "linear",
        "uv": { "offset": [0, 0], "scale": [1, 1], "rotation": 0 },
    })
}

fn unsaid(c: char, prose: bool) -> bool {
    let u = c as u32;
    let cc = u < 0x20 || (0x7f..=0x9f).contains(&u);
    (if prose { cc && c != '\n' } else { cc }) || matches!(u, 0x2028 | 0x2029 | 0x202a..=0x202e | 0x2066..=0x2069)
}

/// `textOk`: a string of `min..=max` UTF-16 units, trimmed, with no control, separator or bidi character.
fn text_ok(v: Option<&Value>, max: usize, min: usize) -> bool {
    string(v).is_some_and(|s| {
        let n = js::len16(s);
        n >= min && n <= max && s == js::trim(s) && !s.chars().any(|c| unsaid(c, false))
    })
}

fn enum_ok(v: Option<&Value>, list: &[&str]) -> bool {
    string(v).is_some_and(|s| list.contains(&s))
}

fn finite(v: Option<&Value>) -> Option<f64> {
    number(v)
}

fn sha_ref(v: Option<&Value>) -> bool {
    string(v).is_some_and(sha_ok)
}

struct Say(Vec<PoiProblem>);

impl Say {
    fn say(&mut self, path: impl Into<String>, code: &'static str, args: &[(&'static str, f64)]) {
        self.args(path, code, args.iter().map(|(k, v)| (*k, num(*v))).collect());
    }
    fn args(&mut self, path: impl Into<String>, code: &'static str, args: Vec<(&'static str, Value)>) {
        if self.0.len() < 200 {
            self.0.push(PoiProblem { path: path.into(), code, args });
        }
    }
}

const DOC_KEYS: &[&str] = &["v", "id", "name", "about", "tags", "place", "parts", "lights", "marker"];
const SHELF_KEYS: &[&str] = &["v", "id", "name", "about", "tags", "parts", "lights", "thumb"];
const PLACE_KEYS: &[&str] = &["px", "py", "x", "z", "y", "ground", "r", "s"];
const PART_KEYS: &[&str] = &["key", "name", "mesh", "t", "r", "s", "collide", "shadow", "materials"];
const LIGHT_KEYS: &[&str] = &["t", "color", "radius", "intensity", "flicker"];
const MARKER_KEYS: &[&str] = &["show", "label"];
const MATERIAL_KEYS: &[&str] =
    &["texture", "color", "emissive", "emissiveColor", "alpha", "cutoff", "twoSided", "wrap", "filter", "uv"];
const UV_KEYS: &[&str] = &["offset", "scale", "rotation"];

fn unknown_problems(o: &Value, known: &[&str], at: &str, say: &mut Say) {
    for k in js::keys_of(o) {
        if !known.contains(&k.as_str()) {
            say.say(format!("{at}.{k}"), "unknown", &[]);
        }
    }
}

/// An array whose elements all pass `bad` false.
fn vec_none(v: Option<&Value>, n: usize, bad: impl Fn(f64) -> bool) -> bool {
    vec_of(v, n).is_some_and(|xs| !xs.iter().any(|&c| bad(c)))
}

fn material_problems(m: &Value, at: &str, say: &mut Say) {
    let mm = Some(m);
    if !js::truthy(mm) || !object_like(mm) {
        say.say(at, "not-object", &[]);
        return;
    }
    let f = |k| get(mm, k);
    if !matches!(f("texture"), Some(Value::Null)) && !sha_ref(f("texture")) {
        say.say(format!("{at}.texture"), "texture-ref", &[]);
    }
    if !matches!(f("emissive"), Some(Value::Null)) && !sha_ref(f("emissive")) {
        say.say(format!("{at}.emissive"), "texture-ref", &[]);
    }
    if !vec_none(f("color"), 4, |c| !(0.0..=1.0).contains(&c)) {
        say.say(format!("{at}.color"), "color4", &[]);
    }
    if !vec_none(f("emissiveColor"), 3, |c| !(0.0..=16.0).contains(&c)) {
        say.say(format!("{at}.emissiveColor"), "emissive-color", &[("max", 16.0)]);
    }
    if !enum_ok(f("alpha"), &POI_ALPHA) {
        say.say(format!("{at}.alpha"), "alpha", &[]);
    }
    if !finite(f("cutoff")).is_some_and(|c| (0.0..=1.0).contains(&c)) {
        say.say(format!("{at}.cutoff"), "cutoff", &[]);
    }
    if !matches!(f("twoSided"), Some(Value::Bool(_))) {
        say.say(format!("{at}.twoSided"), "bool", &[]);
    }
    let wrap_ok =
        matches!(f("wrap"), Some(Value::Array(w)) if w.len() == 2 && w.iter().all(|x| enum_ok(Some(x), &POI_WRAP)));
    if !wrap_ok {
        say.say(format!("{at}.wrap"), "wrap", &[]);
    }
    if !enum_ok(f("filter"), &POI_FILTER) {
        say.say(format!("{at}.filter"), "filter", &[]);
    }
    let uv = f("uv");
    let uv_ok = js::truthy(uv)
        && object_like(uv)
        && vec_none(get(uv, "offset"), 2, |c| c.abs() > 1e4)
        && vec_none(get(uv, "scale"), 2, |c| c.abs() < 1e-4 || c.abs() > 1e4)
        && finite(get(uv, "rotation")).is_some();
    if !uv_ok {
        say.say(format!("{at}.uv"), "uv", &[]);
    }
    if let Some(u) = uv.filter(|u| object_like(Some(u))) {
        unknown_problems(u, UV_KEYS, &format!("{at}.uv"), say);
    }
    unknown_problems(m, MATERIAL_KEYS, at, say);
}

fn offset_ok(v: Option<&Value>) -> bool {
    vec_none(v, 3, |c| c.abs() > 2000.0)
}

/// `poiDocProblems`: every way `raw` falls short of a POI document (a shelf entry's with `shelf`), at most 200.
/// Only the document's own shape: whether its assets exist is `poi_asset_problems`'.
pub fn poi_doc_problems(raw: &Value, shelf: bool) -> Vec<PoiProblem> {
    let mut say = Say(Vec::new());
    let r = Some(raw);
    if !matches!(raw, Value::Object(_)) {
        return vec![PoiProblem { path: "doc".into(), code: "not-object", args: vec![] }];
    }
    let f = |k| get(r, k);
    let bytes = js::stringify(raw).len();
    if bytes > POI_LIMITS.doc_bytes {
        say.say("doc", "too-large", &[("bytes", bytes as f64), ("max", POI_LIMITS.doc_bytes as f64)]);
    }
    if number(f("v")) != Some(POI_DOC_VERSION) {
        say.say("v", "version", &[("want", POI_DOC_VERSION)]);
    }
    let id_ok = if shelf { shelf_id_ok } else { poi_id_ok };
    if !string(f("id")).is_some_and(id_ok) {
        say.say("id", "id", &[]);
    }
    if !text_ok(f("name"), POI_LIMITS.name, 1) {
        say.say("name", "name", &[("max", POI_LIMITS.name as f64)]);
    }
    if let Some(about) = f("about") {
        let ok = string(Some(about))
            .is_some_and(|s| js::len16(s) <= POI_LIMITS.about && !s.chars().any(|c| unsaid(c, true)));
        if !ok {
            say.say("about", "about", &[("max", POI_LIMITS.about as f64)]);
        }
    }
    if let Some(tags) = f("tags") {
        match tags {
            Value::Array(ts) if ts.len() <= POI_LIMITS.tags => {
                for (i, t) in ts.iter().enumerate() {
                    if !text_ok(Some(t), POI_LIMITS.tag, 1) {
                        say.say(format!("tags[{i}]"), "tag", &[("max", POI_LIMITS.tag as f64)]);
                    }
                }
            }
            _ => say.say("tags", "tags", &[("max", POI_LIMITS.tags as f64)]),
        }
    }

    let p = f("place");
    if shelf {
        if !matches!(f("thumb"), Some(Value::Null)) && !sha_ref(f("thumb")) {
            say.say("thumb", "texture-ref", &[]);
        }
    } else if !js::truthy(p) || !object_like(p) {
        say.say("place", "missing", &[]);
    } else {
        let g = |k| get(p, k);
        let bound = [("min", 1.0 - POI_WORLD_BOUND), ("max", POI_WORLD_BOUND - 1.0)];
        if !poi_pixel_ok(g("px")) {
            say.say("place.px", "px", &bound);
        }
        if !poi_pixel_ok(g("py")) {
            say.say("place.py", "py", &bound);
        }
        let in_pixel = |v: Option<&Value>| finite(v).is_some_and(|x| (0.0..POI_PIXEL_M).contains(&x));
        if !in_pixel(g("x")) {
            say.say("place.x", "in-pixel", &[("max", POI_PIXEL_M)]);
        }
        if !in_pixel(g("z")) {
            say.say("place.z", "in-pixel", &[("max", POI_PIXEL_M)]);
        }
        if !finite(g("y")).is_some_and(|y| y.abs() <= 4000.0) {
            say.say("place.y", "height", &[("max", 4000.0)]);
        }
        if !enum_ok(g("ground"), &POI_GROUND) {
            say.say("place.ground", "ground", &[]);
        }
        if unit_quat(g("r")).is_none() {
            say.say("place.r", "quat", &[]);
        }
        if !finite(g("s")).is_some_and(|s| (0.01..=100.0).contains(&s)) {
            say.say("place.s", "size", &[("min", 0.01), ("max", 100.0)]);
        }
        if let Some(p) = p {
            unknown_problems(p, PLACE_KEYS, "place", &mut say);
        }
    }

    match f("parts") {
        Some(Value::Array(ps)) if !ps.is_empty() => {
            if ps.len() > POI_LIMITS.parts {
                say.say("parts", "parts-many", &[("max", POI_LIMITS.parts as f64)]);
            } else {
                let mut keys: Vec<&str> = Vec::new();
                for (i, part) in ps.iter().enumerate() {
                    part_problems(part, &format!("parts[{i}]"), &mut keys, &mut say);
                }
            }
        }
        _ => say.say("parts", "parts-none", &[]),
    }

    if let Some(lights) = f("lights") {
        match lights {
            Value::Array(ls) if ls.len() <= POI_LIMITS.lights => {
                for (i, l) in ls.iter().enumerate() {
                    light_problems(l, &format!("lights[{i}]"), &mut say);
                }
            }
            _ => say.say("lights", "lights", &[("max", POI_LIMITS.lights as f64)]),
        }
    }

    if let (Some(m), false) = (f("marker"), shelf) {
        if !js::truthy(Some(m)) || !object_like(Some(m)) {
            say.say("marker", "not-object", &[]);
        } else {
            if !matches!(get(Some(m), "show"), Some(Value::Bool(_))) {
                say.say("marker.show", "bool", &[]);
            }
            let label = get(Some(m), "label");
            if label.is_some() && !text_ok(label, POI_LIMITS.label, 0) {
                say.say("marker.label", "label", &[("max", POI_LIMITS.label as f64)]);
            }
            unknown_problems(m, MARKER_KEYS, "marker", &mut say);
        }
    }

    let known = if shelf { SHELF_KEYS } else { DOC_KEYS };
    for k in js::keys_of(raw) {
        if !known.contains(&k.as_str()) {
            say.say(k, "unknown", &[]);
        }
    }
    say.0
}

fn part_problems<'a>(part: &'a Value, at: &str, keys: &mut Vec<&'a str>, say: &mut Say) {
    let pp = Some(part);
    if !js::truthy(pp) || !object_like(pp) {
        say.say(at, "not-object", &[]);
        return;
    }
    let f = |k| get(pp, k);
    match string(f("key")) {
        Some(k) if part_key_ok(k) => {
            if keys.contains(&k) {
                say.args(format!("{at}.key"), "key-twice", vec![("key", k.into())]);
            } else {
                keys.push(k);
            }
        }
        _ => say.say(format!("{at}.key"), "key", &[]),
    }
    if f("name").is_some() && !text_ok(f("name"), POI_LIMITS.name, 0) {
        say.say(format!("{at}.name"), "part-name", &[("max", POI_LIMITS.name as f64)]);
    }
    if !sha_ref(f("mesh")) {
        say.say(format!("{at}.mesh"), "mesh-ref", &[]);
    }
    if !offset_ok(f("t")) {
        say.say(format!("{at}.t"), "offset", &[("max", 2000.0)]);
    }
    if unit_quat(f("r")).is_none() {
        say.say(format!("{at}.r"), "quat", &[]);
    }
    if !vec_none(f("s"), 3, |c| c.abs() < 0.001 || c.abs() > 1000.0) {
        say.say(format!("{at}.s"), "scale", &[("min", 0.001), ("max", 1000.0)]);
    }
    if !enum_ok(f("collide"), &POI_COLLIDE) {
        say.say(format!("{at}.collide"), "collide", &[]);
    }
    if !matches!(f("shadow"), Some(Value::Bool(_))) {
        say.say(format!("{at}.shadow"), "bool", &[]);
    }
    match f("materials") {
        Some(Value::Array(ms)) if !ms.is_empty() && ms.len() <= POI_LIMITS.materials => {
            for (k, m) in ms.iter().enumerate() {
                material_problems(m, &format!("{at}.materials[{k}]"), say);
            }
        }
        _ => say.say(format!("{at}.materials"), "materials", &[("max", POI_LIMITS.materials as f64)]),
    }
    unknown_problems(part, PART_KEYS, at, say);
}

fn light_problems(l: &Value, at: &str, say: &mut Say) {
    let ll = Some(l);
    if !js::truthy(ll) || !object_like(ll) {
        say.say(at, "not-object", &[]);
        return;
    }
    let f = |k| get(ll, k);
    if !offset_ok(f("t")) {
        say.say(format!("{at}.t"), "offset", &[("max", 2000.0)]);
    }
    if !vec_none(f("color"), 3, |c| !(0.0..=1.0).contains(&c)) {
        say.say(format!("{at}.color"), "color3", &[]);
    }
    if !finite(f("radius")).is_some_and(|r| (0.5..=100.0).contains(&r)) {
        say.say(format!("{at}.radius"), "radius", &[("min", 0.5), ("max", 100.0)]);
    }
    if !finite(f("intensity")).is_some_and(|r| (0.0..=10.0).contains(&r)) {
        say.say(format!("{at}.intensity"), "intensity", &[("max", 10.0)]);
    }
    if !matches!(f("flicker"), Some(Value::Bool(_))) {
        say.say(format!("{at}.flicker"), "bool", &[]);
    }
    unknown_problems(l, LIGHT_KEYS, at, say);
}

/// `poiShelfProblems`: every way `raw` falls short of a library shelf entry.
pub fn poi_shelf_problems(raw: &Value) -> Vec<PoiProblem> {
    poi_doc_problems(raw, true)
}

/// The assets a document names, each once in the order first named.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PoiAssets {
    pub meshes: Vec<String>,
    pub textures: Vec<String>,
}

fn add_once(set: &mut Vec<String>, s: &str) {
    if !set.iter().any(|x| x == s) {
        set.push(s.to_string());
    }
}

/// The elements `for (x of v ?? [])` walks: an array's. A string's characters name no asset, so they are skipped
/// here too; any other value the JS would throw on reads as none.
fn elements(v: Option<&Value>) -> &[Value] {
    match v {
        Some(Value::Array(a)) => a,
        _ => &[],
    }
}

/// `poiAssetsOf`: the meshes and textures (the shelf picture first) a document names.
pub fn poi_assets_of(doc: &Value) -> PoiAssets {
    let d = Some(doc);
    let mut out = PoiAssets::default();
    if let Some(t) = string(get(d, "thumb")) {
        add_once(&mut out.textures, t);
    }
    for part in elements(get(d, "parts")) {
        if let Some(m) = string(get(Some(part), "mesh")) {
            add_once(&mut out.meshes, m);
        }
        for m in elements(get(Some(part), "materials")) {
            for k in ["texture", "emissive"] {
                if let Some(t) = string(get(Some(m), k)) {
                    add_once(&mut out.textures, t);
                }
            }
        }
    }
    out
}

/// `v` turned by the unit quaternion `q` ([x, y, z, w]).
fn turned(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let [x, y, z, w] = q;
    let cx = y * v[2] - z * v[1];
    let cy = z * v[0] - x * v[2];
    let cz = x * v[1] - y * v[0];
    [
        v[0] + 2.0 * (w * cx + y * cz - z * cy),
        v[1] + 2.0 * (w * cy + z * cx - x * cz),
        v[2] + 2.0 * (w * cz + x * cy - y * cx),
    ]
}

/// How far a part's mesh box reaches from the POI's origin before the place's size; 0 for a transform or box the law
/// has not taken.
fn part_reach(part: &Value, mesh: &Value) -> f64 {
    let p = Some(part);
    let (Some(r), Some(t), Some(s), Some(lo), Some(hi)) = (
        unit_quat(get(p, "r")),
        vec_of(get(p, "t"), 3),
        vec_of(get(p, "s"), 3),
        vec_of(get(Some(mesh), "min"), 3),
        vec_of(get(Some(mesh), "max"), 3),
    ) else {
        return 0.0;
    };
    let mut far = 0.0;
    for c in 0..8 {
        let corner: [f64; 3] = std::array::from_fn(|k| (if (c >> k) & 1 == 1 { hi[k] } else { lo[k] }) * s[k]);
        let q = turned(r, corner);
        far = jsmath::max(far, jsmath::hypot3(q[0] + t[0], q[1] + t[1], q[2] + t[2]));
    }
    far
}

/// `Number(v) || 0`.
fn num_or0(v: Option<&Value>) -> f64 {
    let x = js::to_number(v);
    if x.is_nan() || x == 0.0 {
        0.0
    } else {
        x
    }
}

fn is_kind(meta: &Value, kind: &str) -> bool {
    string(get(Some(meta), "kind")) == Some(kind)
}

/// `poiAssetProblems`: every way a document's assets fall short. `meta_of` answers an asset's stored facts
/// (`{ kind: 'mesh', submeshes, vertices, triangles, min, max, bytes }` or `{ kind: 'texture', w, h, bytes }`) for
/// the value the document names there (`None`: the field is absent), or `None` for one never stored.
pub fn poi_asset_problems(doc: &Value, meta_of: impl Fn(Option<&Value>) -> Option<Value>) -> Vec<PoiProblem> {
    let d = Some(doc);
    let mut out = Vec::new();
    let mut push = |path: String, code: &'static str, args: Vec<(&'static str, Value)>| {
        out.push(PoiProblem { path, code, args });
    };
    let meta = |v: Option<&Value>| meta_of(v).filter(|m| js::truthy(Some(m)));
    // every distinct asset named, its facts: the bytes fetched and the pixels held once each, in the order first named
    let mut distinct: Vec<(Value, Value)> = Vec::new();
    let mut keep = |k: &Value, m: Value| match distinct.iter_mut().find(|(x, _)| js::strict_eq(Some(x), Some(k))) {
        Some(slot) => slot.1 = m,
        None => distinct.push((k.clone(), m)),
    };
    let (mut triangles, mut vertices, mut reach) = (0.0, 0.0, 0.0);
    if let Some(thumb) = get(d, "thumb").filter(|t| !t.is_null()) {
        match meta(Some(thumb)) {
            None => push("thumb".into(), "not-uploaded", vec![]),
            Some(t) if !is_kind(&t, "texture") => push("thumb".into(), "not-a-texture", vec![]),
            Some(t) => keep(thumb, t),
        }
    }
    for (i, part) in elements(get(d, "parts")).iter().enumerate() {
        let p = Some(part);
        let mesh_ref = get(p, "mesh");
        match meta(mesh_ref) {
            None => push(format!("parts[{i}].mesh"), "not-uploaded", vec![]),
            Some(m) if !is_kind(&m, "mesh") => push(format!("parts[{i}].mesh"), "not-a-mesh", vec![]),
            Some(m) => {
                let have = js::length(get(p, "materials"));
                let want = get(Some(&m), "submeshes");
                let same = match (want, have) {
                    (None, None) => true,
                    (Some(Value::Number(w)), Some(h)) => w.as_f64() == Some(h),
                    _ => false,
                };
                if !same {
                    push(
                        format!("parts[{i}].materials"),
                        "material-count",
                        vec![("have", num(have.unwrap_or(0.0))), ("want", want.cloned().unwrap_or(Value::Null))],
                    );
                }
                triangles += num_or0(get(Some(&m), "triangles"));
                vertices += num_or0(get(Some(&m), "vertices"));
                reach = jsmath::max(reach, part_reach(part, &m));
                keep(mesh_ref.unwrap_or(&Value::Null), m);
            }
        }
        for (k, mat) in elements(get(p, "materials")).iter().enumerate() {
            for field in ["texture", "emissive"] {
                let Some(tex) = get(Some(mat), field).filter(|t| !t.is_null()) else { continue };
                let path = format!("parts[{i}].materials[{k}].{field}");
                match meta(Some(tex)) {
                    None => push(path, "not-uploaded", vec![]),
                    Some(t) if !is_kind(&t, "texture") => push(path, "not-a-texture", vec![]),
                    Some(t) => keep(tex, t),
                }
            }
        }
    }
    let (mut bytes, mut pixels) = (0.0, 0.0);
    for (_, f) in &distinct {
        bytes += num_or0(get(Some(f), "bytes"));
        if is_kind(f, "texture") {
            pixels += num_or0(get(Some(f), "w")) * num_or0(get(Some(f), "h"));
        }
    }
    reach *= number(get(get(d, "place"), "s")).unwrap_or(1.0);
    let mut over = |code: &'static str, have: f64, max: f64| {
        if have > max {
            push("doc".into(), code, vec![("have", num(have)), ("max", num(max))]);
        }
    };
    over("budget-triangles", triangles, POI_BUDGET.triangles);
    over("budget-vertices", vertices, POI_BUDGET.vertices);
    over("budget-bytes", bytes, POI_BUDGET.bytes);
    over("budget-pixels", pixels, POI_BUDGET.pixels);
    over("budget-reach", jsmath::ceil(reach), POI_BUDGET.reach);
    out
}
