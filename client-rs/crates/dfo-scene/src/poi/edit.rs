//! The POI editor's documents (`src/poi/poiEdit.js`): what a builder is changing, and every step back.
//!
//! - The working set ([`PoiEdit::open`], [`PoiEdit::create`]): each POI being edited is its document as the law
//!   keeps it, beside the document as it was last saved, so "unsaved" is a comparison.
//! - Every change is one step ([`PoiEdit::edit`]), on one undo stack across the whole set, with the selection each
//!   step left. A drag (`begin` / `preview` / `commit`) is one step however many frames it moved; `cancel` puts it back.
//! - The transforms: a POI stands in its pixel's frame (east x, north z, metres from the south-west corner), so a move
//!   is made in map metres and the place renormalised; a part's transform is in its POI's frame.
//! - Unity's Euler angles ([`euler_of_quat`], [`quat_of_euler`]): Z, then X, then Y.
//!
//! Documents are JSON values (`serde_json::Value`), as the law and the store keep them.

use super::js::{hypot, round, sign, to_fixed};
use serde_json::{json, Value};
use std::collections::HashMap;

/// The steps the undo stack keeps before the oldest is let go.
pub const POI_UNDO_DEPTH: usize = 200;
/// poiLaw.js: the document's version, a map pixel's side in metres, the world's bound either side of the Bay's corner,
/// a name's length.
pub const POI_DOC_VERSION: i64 = 1;
pub const POI_PIXEL_M: f64 = 819.2;
pub const POI_WORLD_BOUND: i64 = 8192;
pub const POI_NAME_MAX: usize = 64;
const POS_STEP: f64 = 1e-4;

/// A position's number as the editor writes it: to a tenth of a millimetre.
pub fn tidy(v: f64, step: f64) -> f64 {
    let r = round(v / step) * step;
    if r.abs() < step / 2.0 {
        0.0
    } else {
        to_fixed(r, 6)
    }
}
fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    f64::min(hi, f64::max(lo, v))
}

pub type Quat = [f64; 4];
pub type V3 = [f64; 3];

// ── quaternions (world/quat.js) ──
pub fn quat_multiply(a: Quat, b: Quat) -> Quat {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}
fn norm3(v: V3) -> V3 {
    let l = hypot(&v);
    if l > 0.0 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 0.0, 0.0]
    }
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn quat_angle_axis(deg: f64, axis: V3) -> Quat {
    let a = norm3(axis);
    let h = (deg * std::f64::consts::PI) / 180.0 / 2.0;
    let s = libm::sin(h);
    [a[0] * s, a[1] * s, a[2] * s, libm::cos(h)]
}
pub fn quat_rotate(q: Quat, v: V3) -> V3 {
    let [x, y, z, w] = q;
    let u = [x, y, z];
    let uv = cross(u, v);
    let uuv = cross(u, uv);
    [v[0] + 2.0 * (w * uv[0] + uuv[0]), v[1] + 2.0 * (w * uv[1] + uuv[1]), v[2] + 2.0 * (w * uv[2] + uuv[2])]
}
fn conj(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}

/// A unit quaternion with w >= 0, its numbers to a millionth.
pub fn tidy_quat(q: Quat) -> Quat {
    let n = hypot(&q);
    let n = if n != 0.0 && !n.is_nan() { n } else { 1.0 };
    let mut out = q.map(|c| c / n);
    if out[3] < 0.0 {
        out = out.map(|c| -c);
    }
    out.map(|c| {
        let r = round(c * 1e6) / 1e6;
        if r == 0.0 {
            0.0
        } else {
            r
        }
    })
}
const DEG: f64 = 180.0 / std::f64::consts::PI;
const POLE_COS: f64 = 1e-5;

/// Unity's Transform.eulerAngles: [x, y, z] degrees, the turn made as Z, then X, then Y, each in [0, 360).
pub fn euler_of_quat(q: Quat) -> V3 {
    let [x, y, z, w] = q;
    let n = x * x + y * y + z * z + w * w;
    let n = if n != 0.0 && !n.is_nan() { n } else { 1.0 };
    let sx = 2.0 * (w * x - y * z);
    let m02 = 2.0 * (x * z + w * y);
    let m22 = w * w - x * x - y * y + z * z;
    let cx = hypot(&[m02, m22]);
    let (ex, ey, ez);
    if cx / n < POLE_COS {
        // looking straight up or down: all of the yaw and the roll given to the yaw
        let s = {
            let g = sign(sx);
            if g != 0.0 && !g.is_nan() {
                g
            } else {
                1.0
            }
        };
        ex = s * 90.0;
        ey = libm::atan2(s * 2.0 * (x * y - w * z), w * w + x * x - y * y - z * z) * DEG;
        ez = 0.0;
    } else {
        ex = libm::atan2(sx, cx) * DEG;
        ey = libm::atan2(m02, m22) * DEG;
        ez = libm::atan2(2.0 * (w * z + x * y), w * w - x * x + y * y - z * z) * DEG;
    }
    let wrap = |a: f64| {
        let r = ((a % 360.0) + 360.0) % 360.0;
        let t = round(r * 1e4) / 1e4;
        if t >= 360.0 {
            0.0
        } else {
            t
        }
    };
    [wrap(ex), wrap(ey), wrap(ez)]
}
/// Unity's Quaternion.Euler(x, y, z): Z, then X, then Y.
pub fn quat_of_euler(e: V3) -> Quat {
    let qx = quat_angle_axis(e[0], [1.0, 0.0, 0.0]);
    let qy = quat_angle_axis(e[1], [0.0, 1.0, 0.0]);
    let qz = quat_angle_axis(e[2], [0.0, 0.0, 1.0]);
    tidy_quat(quat_multiply(qy, quat_multiply(qx, qz)))
}

// ── the place: map metres and the pixel's frame ──
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn vec_of<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| num(&v[i]))
}
/// A JSON number as JSON.stringify writes a JS number: integral values as integers, so documents compare as text.
fn jn(x: f64) -> Value {
    if x.is_finite() && x == x.trunc() && x.abs() < 9.007_199_254_740_992e15 {
        json!(x as i64)
    } else {
        json!(x)
    }
}
fn jv(xs: &[f64]) -> Value {
    Value::Array(xs.iter().map(|&x| jn(x)).collect())
}

/// A place's spot in map metres: east of the Bay's map's west edge, north of its northern edge.
pub fn map_metres_of(place: &Value) -> [f64; 2] {
    [num(&place["px"]) * POI_PIXEL_M + num(&place["x"]), -num(&place["py"]) * POI_PIXEL_M + num(&place["z"])]
}

/// Stand `place` at map metres (X, Z): the pixel the spot falls in, and the spot in that pixel's frame, clamped to
/// the world's grid.
pub fn place_at_map_metres(place: &mut Value, x: f64, z: f64) {
    let s = POI_PIXEL_M;
    let e = (POI_WORLD_BOUND - 1) as f64;
    let cx = clamp(x, -e * s, (e + 1.0) * s - POS_STEP);
    let cz = clamp(z, -e * s, (e + 1.0) * s - POS_STEP);
    let mut px = (cx / s).floor();
    let mut py = -(cz / s).floor();
    let mut lx = tidy(cx - px * s, POS_STEP);
    let mut lz = tidy(cz + py * s, POS_STEP);
    // a spot tidied onto the edge belongs to the next pixel, at its nought
    if lx >= s {
        px += 1.0;
        lx = 0.0;
    }
    if lz >= s {
        py -= 1.0;
        lz = 0.0;
    }
    place["px"] = jn(clamp(px, -e, e));
    place["py"] = jn(clamp(py, -e, e));
    place["x"] = jn(lx);
    place["z"] = jn(lz);
}

/// Move a place by a world delta (metres: east, up, north).
pub fn move_place(place: &mut Value, d: V3) {
    let [x, z] = map_metres_of(place);
    place_at_map_metres(place, x + d[0], z + d[2]);
    place["y"] = jn(tidy(clamp(num(&place["y"]) + d[1], -4000.0, 4000.0), POS_STEP));
}
/// Turn a place about a world axis through its own origin.
pub fn rotate_place(place: &mut Value, axis: V3, deg: f64) {
    let r = vec_of::<4>(&place["r"]);
    place["r"] = jv(&tidy_quat(quat_multiply(quat_angle_axis(deg, axis), r)));
}
/// Size a place by a factor (0.01 - 100, uniform).
pub fn scale_place(place: &mut Value, f: f64) {
    place["s"] = jn(to_fixed(clamp(num(&place["s"]) * f, 0.01, 100.0), 6));
}

// ── a part: in its POI's frame ──
/// A world delta as a part's own offset change: the place's turn and size taken back out.
pub fn world_to_place(place: &Value, d: V3) -> V3 {
    let s = num(&place["s"]);
    quat_rotate(conj(vec_of::<4>(&place["r"])), d).map(|c| c / s)
}
/// The part's rotation in the world.
pub fn part_world_quat(place: &Value, part: &Value) -> Quat {
    quat_multiply(vec_of::<4>(&place["r"]), vec_of::<4>(&part["r"]))
}
/// Where a part's origin stands from its place's origin, in world metres.
pub fn part_world_offset(place: &Value, part: &Value) -> V3 {
    let s = num(&place["s"]);
    quat_rotate(vec_of::<4>(&place["r"]), vec_of::<3>(&part["t"])).map(|c| c * s)
}
pub fn move_part(place: &Value, part: &mut Value, d: V3) {
    let l = world_to_place(place, d);
    let t = vec_of::<3>(&part["t"]);
    part["t"] = jv(&std::array::from_fn::<f64, 3, _>(|i| tidy(clamp(t[i] + l[i], -2000.0, 2000.0), POS_STEP)));
}
/// Turn a part about a world axis through its own origin.
pub fn rotate_part(place: &Value, part: &mut Value, axis: V3, deg: f64) {
    let local = quat_rotate(conj(vec_of::<4>(&place["r"])), axis);
    part["r"] = jv(&tidy_quat(quat_multiply(quat_angle_axis(deg, local), vec_of::<4>(&part["r"]))));
}
/// Size a part along its own axes (0.001 - 1000 a side; a negative side mirrors it).
pub fn scale_part(part: &mut Value, f: V3) {
    let s = vec_of::<3>(&part["s"]);
    part["s"] = jv(&std::array::from_fn::<f64, 3, _>(|i| {
        let v = s[i] * f[i];
        let g = sign(v);
        let g = if g != 0.0 && !g.is_nan() { g } else { 1.0 };
        to_fixed(g * clamp(v.abs(), 0.001, 1000.0), 6)
    }));
}

// ── making things ──
/// NFKD's base letter for the accented Latin letters a name is likely to hold.
/// shortcut: Latin-1 and Latin Extended-A only (no unicode-normalization crate offline); add the crate when builders
/// name parts in other scripts.
fn base_letter(c: char) -> Option<&'static str> {
    const MAP: &[(&str, &str)] = &[
        ("àáâãäåāăą", "a"),
        ("çćĉċč", "c"),
        ("ďđ", "d"),
        ("èéêëēĕėęě", "e"),
        ("ĝğġģ", "g"),
        ("ĥ", "h"),
        ("ìíîïĩīĭįı", "i"),
        ("ĵ", "j"),
        ("ķ", "k"),
        ("ĺļľ", "l"),
        ("ñńņňŉ", "n"),
        ("òóôõöōŏő", "o"),
        ("ŕŗř", "r"),
        ("śŝşšſ", "s"),
        ("ţť", "t"),
        ("ùúûüũūŭůűų", "u"),
        ("ŵ", "w"),
        ("ýÿŷ", "y"),
        ("źżž", "z"),
        ("²", "2"),
        ("³", "3"),
        ("¹", "1"),
    ];
    MAP.iter().find(|(set, _)| set.contains(c)).map(|(_, b)| *b)
}

/// A part's key from a wanted name: lower case, digits, `_` and `-`, 32 at most, made unique by a number.
pub fn unique_key(doc: &Value, wanted: &str) -> String {
    let taken: Vec<&str> =
        doc["parts"].as_array().map(|ps| ps.iter().filter_map(|p| p["key"].as_str()).collect()).unwrap_or_default();
    // NFKD, then the combining marks (U+0300 - U+036F) taken out
    let mut lower = String::new();
    for c in wanted.to_lowercase().chars() {
        match base_letter(c) {
            Some(b) => lower.push_str(b),
            None if ('\u{300}'..='\u{36f}').contains(&c) => {}
            None => lower.push(c),
        }
    }
    // every run outside [a-z0-9_-] one '-'
    let mut base = String::new();
    let mut in_run = false;
    for c in lower.chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-' {
            base.push(c);
            in_run = false;
        } else if !in_run {
            base.push('-');
            in_run = true;
        }
    }
    let base = base.trim_start_matches(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()));
    let base = base.trim_end_matches('-');
    let mut base: String = base.chars().take(28).collect();
    if base.is_empty() {
        base = "part".into();
    }
    if !taken.contains(&base.as_str()) && key_ok(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|k| !taken.contains(&k.as_str())).expect("a free key")
}
/// poiLaw.js POI_PART_KEY_RE: /^[a-z0-9][a-z0-9_-]{0,31}$/.
fn key_ok(k: &str) -> bool {
    let b = k.as_bytes();
    !b.is_empty()
        && b.len() <= 32
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_' || *c == b'-')
}

/// What no name may hold (poiLaw.js UNSAID_RE): controls, line and paragraph separators, bidirectional controls.
fn unsaid(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}
/// JS's `\s`: Unicode white space and the byte-order mark.
fn js_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}
/// A name as the law takes it: printable, white space one space, trimmed, at most `max` UTF-16 units.
pub fn law_name(s: &str, max: usize) -> String {
    let mut out = String::new();
    let mut space = false;
    for c in s.chars().map(|c| if unsaid(c) { ' ' } else { c }) {
        if js_space(c) {
            space = true;
        } else {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
    }
    // cut to `max` UTF-16 units, never half a pair
    let mut units = 0;
    let cut: String = out
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= max
        })
        .collect();
    cut.trim_matches(js_space).to_string()
}

/// A material as the document keeps it: the default's every field, `over` laid on it.
pub fn new_material(over: &Value) -> Value {
    let mut m = json!({
        "texture": null,
        "color": [1, 1, 1, 1],
        "emissive": null,
        "emissiveColor": [0, 0, 0],
        "alpha": "opaque",
        "cutoff": 0.5,
        "twoSided": false,
        "wrap": ["repeat", "repeat"],
        "filter": "linear",
        "uv": { "offset": [0, 0], "scale": [1, 1], "rotation": 0 },
    });
    if let (Some(m), Some(o)) = (m.as_object_mut(), over.as_object()) {
        for (k, v) in o {
            m.insert(k.clone(), v.clone());
        }
    }
    m
}

/// A new part over a mesh: where it is asked, collided and shadowed, a material a submesh.
#[derive(Debug, Clone)]
pub struct PartSpec {
    pub mesh: String,
    pub submeshes: usize,
    pub name: String,
    pub materials: Vec<Value>,
    pub t: V3,
    pub r: Quat,
    pub s: V3,
}
impl Default for PartSpec {
    fn default() -> Self {
        PartSpec {
            mesh: String::new(),
            submeshes: 1,
            name: String::new(),
            materials: vec![],
            t: [0.0; 3],
            r: [0.0, 0.0, 0.0, 1.0],
            s: [1.0; 3],
        }
    }
}
pub fn new_part(doc: &Value, o: &PartSpec) -> Value {
    let n = o.submeshes.max(1);
    let mats: Vec<Value> = (0..n).map(|i| new_material(o.materials.get(i).unwrap_or(&json!({})))).collect();
    let nm = law_name(&o.name, POI_NAME_MAX);
    let mut part = serde_json::Map::new();
    part.insert("key".into(), json!(unique_key(doc, if nm.is_empty() { "part" } else { &nm })));
    if !nm.is_empty() {
        part.insert("name".into(), json!(nm));
    }
    part.insert("mesh".into(), json!(o.mesh));
    part.insert("t".into(), jv(&o.t.map(|c| tidy(c, POS_STEP))));
    part.insert("r".into(), jv(&tidy_quat(o.r)));
    part.insert("s".into(), jv(&o.s));
    part.insert("collide".into(), json!("mesh"));
    part.insert("shadow".into(), json!(true));
    part.insert("materials".into(), Value::Array(mats));
    Value::Object(part)
}
/// A light at a POI's origin: warm, five metres, steady.
pub fn new_light(t: V3) -> Value {
    json!({ "t": jv(&t.map(|c| tidy(c, POS_STEP))), "color": [1, 0.85, 0.6], "radius": 5, "intensity": 1, "flicker": false })
}

/// Where a new POI stands and its name.
#[derive(Debug, Clone, PartialEq)]
pub struct At {
    pub px: i64,
    pub py: i64,
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub name: String,
}

/// A fresh document at a spot: no parts yet, standing on the ground, unmarked.
pub fn new_poi_doc(id: &str, at: &At) -> Value {
    let mut place = json!({ "px": at.px, "py": at.py, "x": 0, "z": 0, "y": jn(tidy(at.y, POS_STEP)), "ground": "snap",
        "r": [0, 0, 0, 1], "s": 1 });
    place_at_map_metres(&mut place, at.px as f64 * POI_PIXEL_M + at.x, -(at.py as f64) * POI_PIXEL_M + at.z);
    json!({ "v": POI_DOC_VERSION, "id": id, "name": law_name(&at.name, POI_NAME_MAX), "place": place, "parts": [],
        "lights": [], "marker": { "show": false } })
}

/// poiLaw.js mintPoiId: `poi-` and six random bytes in hex.
pub fn mint_poi_id(bytes: [u8; 6]) -> String {
    format!("poi-{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

// ── the working set and its undo ──
/// What is selected: a POI, and in it a part (by key) or a light (by number).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PoiSel {
    pub id: String,
    pub part: Option<String>,
    pub light: Option<usize>,
}

/// An open document: `saved` the text as last saved (None: never), `base` the live revision it was made from, `rev`
/// its own draft's revision, `state` the service's word for it.
#[derive(Debug, Clone, PartialEq)]
pub struct PoiEntry {
    pub doc: Value,
    pub saved: Option<String>,
    pub base: Option<i64>,
    pub rev: Option<i64>,
    pub state: String,
}
#[derive(Debug, Clone, PartialEq)]
struct EntryFields {
    saved: Option<String>,
    base: Option<i64>,
    rev: Option<i64>,
    state: String,
}

#[derive(Debug, Clone)]
struct EditStep {
    id: String,
    label: String,
    before: Option<String>,
    after: Option<String>,
    sel_before: Option<PoiSel>,
    sel_after: Option<PoiSel>,
    entry_before: Option<EntryFields>,
    entry_after: Option<EntryFields>,
}

#[derive(Debug, Clone)]
struct Drag {
    id: String,
    label: String,
    start: String,
    sel_before: Option<PoiSel>,
}

fn text(d: &Value) -> String {
    serde_json::to_string(d).expect("a JSON value writes")
}

/// The selection a new POI leaves, given its id (None: the POI).
pub type SelectFn<'a> = &'a dyn Fn(&str) -> Option<PoiSel>;

/// The editor's working set. `ids()` lists documents in the order they were opened.
pub struct PoiEdit {
    order: Vec<String>,
    docs: HashMap<String, PoiEntry>,
    undo: Vec<EditStep>,
    redo: Vec<EditStep>,
    sel: Option<PoiSel>,
    drag: Option<Drag>,
    gen: u64,
    shown: Vec<(String, Option<Value>)>,
    rand: Box<dyn FnMut() -> [u8; 6]>,
    depth: usize,
}

impl PoiEdit {
    /// `rand` six random bytes for a new POI's id; `depth` the steps kept.
    pub fn new(rand: Box<dyn FnMut() -> [u8; 6]>, depth: usize) -> PoiEdit {
        PoiEdit {
            order: vec![],
            docs: HashMap::new(),
            undo: vec![],
            redo: vec![],
            sel: None,
            drag: None,
            gen: 0,
            shown: Vec::new(),
            rand,
            depth,
        }
    }
    fn changed(&mut self) {
        self.gen += 1;
    }
    fn insert(&mut self, id: &str, e: PoiEntry) {
        if !self.docs.contains_key(id) {
            self.order.push(id.to_string());
        }
        self.docs.insert(id.to_string(), e);
    }
    fn delete(&mut self, id: &str) {
        self.docs.remove(id);
        self.order.retain(|x| x != id);
    }
    fn set_doc(&mut self, id: &str, json: Option<&str>, entry: Option<EntryFields>) {
        let Some(json) = json else {
            self.delete(id);
            if self.sel.as_ref().is_some_and(|s| s.id == id) {
                self.sel = None;
            }
            return;
        };
        let doc: Value = serde_json::from_str(json).expect("a document's own text");
        if let Some(e) = self.docs.get_mut(id) {
            e.doc = doc;
        } else {
            let f = entry.unwrap_or(EntryFields { saved: None, base: None, rev: None, state: "new".into() });
            self.insert(id, PoiEntry { doc, saved: f.saved, base: f.base, rev: f.rev, state: f.state });
        }
    }
    fn entry_fields(&self, id: &str) -> Option<EntryFields> {
        self.docs.get(id).map(|e| EntryFields {
            saved: e.saved.clone(),
            base: e.base,
            rev: e.rev,
            state: e.state.clone(),
        })
    }
    fn push(&mut self, step: EditStep) {
        self.undo.push(step);
        if self.undo.len() > self.depth {
            let n = self.undo.len() - self.depth;
            self.undo.drain(..n);
        }
        self.redo.clear();
    }
    /// A selection that still names something.
    fn valid_sel(&self, s: Option<PoiSel>) -> Option<PoiSel> {
        let s = s?;
        let e = self.docs.get(&s.id)?;
        let bare = PoiSel { id: s.id.clone(), part: None, light: None };
        if let Some(p) = &s.part {
            let has = e.doc["parts"].as_array().is_some_and(|ps| ps.iter().any(|x| x["key"].as_str() == Some(p)));
            if !has {
                return Some(bare);
            }
        }
        if let Some(l) = s.light {
            if l >= e.doc["lights"].as_array().map_or(0, |a| a.len()) {
                return Some(bare);
            }
        }
        Some(s)
    }

    /// Open a document for editing (not a step).
    pub fn open(
        &mut self,
        id: &str,
        doc: &Value,
        saved: Option<&Value>,
        base: Option<i64>,
        rev: Option<i64>,
        state: &str,
    ) {
        if self.drag.is_some() {
            self.commit();
        }
        let saved = Some(text(saved.unwrap_or(doc)));
        self.insert(id, PoiEntry { doc: doc.clone(), saved, base, rev, state: state.into() });
        self.changed();
    }
    /// Let a document go from the working set, and its steps with it.
    pub fn close(&mut self, id: &str) {
        if self.drag.as_ref().is_some_and(|d| d.id == id) {
            self.drag = None;
        }
        self.delete(id);
        self.undo.retain(|s| s.id != id);
        self.redo.retain(|s| s.id != id);
        if self.sel.as_ref().is_some_and(|s| s.id == id) {
            self.sel = None;
        }
        self.changed();
    }
    pub fn has(&self, id: &str) -> bool {
        self.docs.contains_key(id)
    }
    pub fn ids(&self) -> Vec<String> {
        self.order.clone()
    }
    pub fn doc_of(&self, id: &str) -> Option<&Value> {
        self.docs.get(id).map(|e| &e.doc)
    }
    pub fn entry_of(&self, id: &str) -> Option<&PoiEntry> {
        self.docs.get(id)
    }
    /// Whether a document differs from what was last saved (a new one always does).
    pub fn dirty(&self, id: &str) -> bool {
        self.docs.get(id).is_some_and(|e| Some(text(&e.doc)) != e.saved)
    }
    /// The service took the document. `unheld`: its draft is one this editor does not hold.
    pub fn mark_saved(
        &mut self,
        id: &str,
        rev: Option<i64>,
        state: &str,
        base: Option<Option<i64>>,
        doc: Option<&Value>,
        unheld: bool,
    ) {
        let Some(e) = self.docs.get_mut(id) else {
            return;
        };
        e.saved = if unheld { None } else { Some(text(doc.unwrap_or(&e.doc))) };
        e.rev = rev;
        e.state = state.into();
        if let Some(b) = base {
            e.base = b;
        }
        self.changed();
    }
    /// A counter that moves with every change.
    pub fn generation(&self) -> u64 {
        self.gen
    }
    pub fn selection(&self) -> Option<&PoiSel> {
        self.sel.as_ref()
    }
    pub fn select(&mut self, s: Option<PoiSel>) {
        let v = self.valid_sel(s);
        if v != self.sel {
            self.sel = v;
            self.changed();
        }
    }

    /// A new POI at a spot, selected: one step. `fill` lays what it stands up with; `select` the selection it leaves
    /// (else the POI). Answers its id.
    pub fn create(&mut self, at: &At, fill: Option<&mut dyn FnMut(&mut Value)>, select: Option<SelectFn>) -> String {
        if self.drag.is_some() {
            self.commit();
        }
        let id = mint_poi_id((self.rand)());
        let mut doc = new_poi_doc(&id, at);
        if let Some(f) = fill {
            f(&mut doc);
        }
        let sel_before = self.sel.clone();
        let t = text(&doc);
        self.set_doc(&id, Some(&t), None);
        let wanted = select.and_then(|f| f(&id)).unwrap_or(PoiSel { id: id.clone(), part: None, light: None });
        self.sel = self.valid_sel(Some(wanted));
        let step = EditStep {
            id: id.clone(),
            label: "create".into(),
            before: None,
            after: Some(t),
            sel_before,
            sel_after: self.sel.clone(),
            entry_before: None,
            entry_after: Some(EntryFields { saved: None, base: None, rev: None, state: "new".into() }),
        };
        self.push(step);
        self.changed();
        id
    }
    /// Take a document out of the working set as a step.
    pub fn remove(&mut self, id: &str, label: &str) -> bool {
        if self.drag.is_some() {
            self.commit();
        }
        let Some(fields) = self.entry_fields(id) else {
            return false;
        };
        let before = text(&self.docs[id].doc);
        let sel_before = self.sel.clone();
        self.set_doc(id, None, None);
        let step = EditStep {
            id: id.into(),
            label: label.into(),
            before: Some(before),
            after: None,
            sel_before,
            sel_after: self.sel.clone(),
            entry_before: Some(fields),
            entry_after: None,
        };
        self.push(step);
        self.changed();
        true
    }
    /// One step: `f` changes a copy of the document; kept only if it changed something. `select` the selection it
    /// leaves (None: the one it found). Answers whether anything changed.
    pub fn edit(&mut self, id: &str, label: &str, f: impl FnOnce(&mut Value), select: Option<Option<PoiSel>>) -> bool {
        if self.drag.is_some() {
            self.commit();
        }
        if !self.docs.contains_key(id) || self.shown.iter().any(|(k, _)| k == id) {
            return false;
        }
        let before = text(&self.docs[id].doc);
        let mut doc: Value = serde_json::from_str(&before).expect("a document's own text");
        f(&mut doc);
        let after = text(&doc);
        let sel_before = self.sel.clone();
        if after == before {
            if let Some(s) = select {
                self.select(s);
            }
            return false;
        }
        self.docs.get_mut(id).expect("checked").doc = doc;
        self.sel = self.valid_sel(match select {
            Some(s) => s,
            None => self.sel.clone(),
        });
        let step = EditStep {
            id: id.into(),
            label: label.into(),
            before: Some(before),
            after: Some(after),
            sel_before,
            sel_after: self.sel.clone(),
            entry_before: None,
            entry_after: None,
        };
        self.push(step);
        self.changed();
        true
    }
    /// A drag's start.
    pub fn begin(&mut self, id: &str, label: &str) -> bool {
        if self.drag.is_some() {
            self.commit();
        }
        let Some(e) = self.docs.get(id) else {
            return false;
        };
        if self.shown.iter().any(|(k, _)| k == id) {
            return false;
        }
        self.drag =
            Some(Drag { id: id.into(), label: label.into(), start: text(&e.doc), sel_before: self.sel.clone() });
        true
    }
    /// The drag as it stands now: `f` applied to the document as the drag found it.
    pub fn preview(&mut self, f: impl FnOnce(&mut Value)) -> bool {
        let Some(d) = &self.drag else {
            return false;
        };
        if !self.docs.contains_key(&d.id) {
            self.drag = None;
            return false;
        }
        let mut doc: Value = serde_json::from_str(&d.start).expect("a document's own text");
        f(&mut doc);
        let id = d.id.clone();
        self.docs.get_mut(&id).expect("checked").doc = doc;
        self.changed();
        true
    }
    /// The drag kept: one step, if it moved anything.
    pub fn commit(&mut self) -> bool {
        let Some(d) = self.drag.take() else {
            return false;
        };
        let Some(e) = self.docs.get(&d.id) else {
            return false;
        };
        let after = text(&e.doc);
        if after == d.start {
            return false;
        }
        let step = EditStep {
            id: d.id,
            label: d.label,
            before: Some(d.start),
            after: Some(after),
            sel_before: d.sel_before,
            sel_after: self.sel.clone(),
            entry_before: None,
            entry_after: None,
        };
        self.push(step);
        self.changed();
        true
    }
    /// The drag let go: the document as the drag found it.
    pub fn cancel(&mut self) -> bool {
        let Some(d) = self.drag.take() else {
            return false;
        };
        self.set_doc(&d.id, Some(&d.start), None);
        self.changed();
        true
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() && self.drag.is_none()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty() && self.drag.is_none()
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|s| s.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|s| s.label.as_str())
    }
    /// One step back; a drag under way is the step taken back. Answers its label.
    pub fn undo(&mut self) -> Option<String> {
        if let Some(d) = &self.drag {
            let label = d.label.clone();
            self.cancel();
            return Some(label);
        }
        let mut s = self.undo.pop()?;
        if s.before.is_none() {
            s.entry_after = self.entry_fields(&s.id);
        }
        self.set_doc(&s.id, s.before.as_deref(), s.entry_before.clone());
        self.sel = self.valid_sel(s.sel_before.clone());
        let label = s.label.clone();
        self.redo.push(s);
        self.changed();
        Some(label)
    }
    /// One step forward again (a drag under way is let go, and nothing more).
    pub fn redo(&mut self) -> Option<String> {
        if self.drag.is_some() {
            self.cancel();
            return None;
        }
        let mut s = self.redo.pop()?;
        if s.after.is_none() {
            s.entry_before = self.entry_fields(&s.id);
        }
        self.set_doc(&s.id, s.after.as_deref(), s.entry_after.clone());
        self.sel = self.valid_sel(s.sel_after.clone());
        let label = s.label.clone();
        self.undo.push(s);
        self.changed();
        Some(label)
    }
    /// The working set as the feed's overlay: every open document (with its revision, 0 when none) drawn in place of
    /// its live one, unless shown as another (None: nothing there).
    pub fn overlay(&self) -> Vec<(String, Option<(Value, i64)>)> {
        let mut out: Vec<(String, Option<(Value, i64)>)> = self
            .order
            .iter()
            .map(|id| (id.clone(), Some((self.docs[id].doc.clone(), self.docs[id].rev.unwrap_or(0)))))
            .collect();
        for (id, d) in &self.shown {
            let v = d.as_ref().map(|d| (d.clone(), 0));
            match out.iter_mut().find(|(k, _)| k == id) {
                Some(slot) => slot.1 = v,
                None => out.push((id.clone(), v)),
            }
        }
        out
    }
    /// What this screen shows for a POI: `Some(Some(doc))` that document, `Some(None)` nothing, `None` as it would be.
    pub fn show_as(&mut self, id: &str, d: Option<Option<Value>>) {
        match d {
            None => self.shown.retain(|(k, _)| k != id),
            Some(v) => match self.shown.iter_mut().find(|(k, _)| k == id) {
                Some(slot) => slot.1 = v,
                None => self.shown.push((id.into(), v)),
            },
        }
        self.changed();
    }
    pub fn shown_as(&self, id: &str) -> Option<&Option<Value>> {
        self.shown.iter().find(|(k, _)| k == id).map(|(_, v)| v)
    }
}
