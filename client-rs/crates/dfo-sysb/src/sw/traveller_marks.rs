//! The travellers region-wide, the client's half (src/systems/travellerMarks.js): my mark on the overworld, when
//! it is sent, and the book of the others' marks. The mark is the relay's `trav` frame body; past the Bay the mark
//! is the world's own pixel (WORLD_PIXEL_BOUND), never clamped onto the Bay.

use std::f64::consts::PI;

use dfo_wire::relay::limits::{TRAV_KEEPALIVE_MS, TRAV_SEND_MIN_MS, TRAV_STALE_MS, WORLD_PIXEL_BOUND};
use serde_json::{json, Value};

use crate::js::{max, min, round};

/// Native world units per map pixel.
const NATIVE_PIXEL: f64 = 32768.0;
/// The mark's fraction step: a 256th of a pixel (`TRAV_FRACTION`).
pub const TRAV_FRACTION: f64 = NATIVE_PIXEL / 256.0;
/// src/net/wire.js TRAV_MODES, by index.
pub const TRAV_MODES: [&str; 4] = ["foot", "horse", "cart", "ship"];
/// The mark's way at sea (`TRAV_SHIP`).
pub const TRAV_SHIP: f64 = 3.0;
/// While a chase of me runs, my mark is said again this often (`TRAV_CHASE_REFRESH_MS`).
pub const TRAV_CHASE_REFRESH_MS: f64 = TRAV_SEND_MIN_MS as f64;

/// A traveller's mark: the pixel, its 256ths, the heading byte, the way and the journey flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    /// Map pixel x.
    pub px: f64,
    /// Map pixel y (counts south).
    pub py: f64,
    /// The 256th across the pixel.
    pub fx: f64,
    /// The 256th along the pixel's row.
    pub fy: f64,
    /// The heading byte.
    pub h: f64,
    /// The way (TRAV_MODES index).
    pub m: f64,
    /// 1 on a journey.
    pub tv: f64,
}

impl Mark {
    /// The mark as the frame carries it.
    pub fn to_json(&self) -> Value {
        json!({ "px": self.px, "py": self.py, "fx": self.fx, "fy": self.fy, "h": self.h, "m": self.m, "tv": self.tv })
    }
}

/// `isShipMark(p)`.
pub fn is_ship_mark(p: &Value) -> bool {
    p.get("m").and_then(Value::as_f64) == Some(TRAV_SHIP)
}

/// `travelModeIndex(mode)`: the way for a transport mode's name (any case); 0 for none.
pub fn travel_mode_index(mode: &str) -> f64 {
    let m = mode.to_lowercase();
    TRAV_MODES.iter().position(|t| *t == m).map_or(0.0, |i| i as f64)
}

/// `headingByte(yaw)`: a 256th of a turn (yaw in radians, 0 north, clockwise).
pub fn heading_byte(yaw: f64) -> f64 {
    let t = ((yaw / (2.0 * PI)) % 1.0 + 1.0) % 1.0;
    f64::from(crate::js::to_int32(round(t * 256.0)) & 255)
}

/// `yawOfHeading(h)`.
pub fn yaw_of_heading(h: f64) -> f64 {
    (h / 256.0) * 2.0 * PI
}

/// `travellerMarkOf({ x, z, yaw, mode, journey })`: native x/z clamped to the world's bound, then the pixel and
/// its 256ths.
pub fn traveller_mark_of(x: f64, z: f64, yaw: f64, mode: &str, journey: bool) -> Mark {
    let b = WORLD_PIXEL_BOUND as f64;
    let cx = max((1.0 - b) * NATIVE_PIXEL, min(b * NATIVE_PIXEL - 1.0, x));
    let cz = max((500.0 - b) * NATIVE_PIXEL, min((499.0 + b) * NATIVE_PIXEL - 1.0, z));
    let px = (cx / NATIVE_PIXEL).floor();
    let row = (cz / NATIVE_PIXEL).floor();
    let fx = min(255.0, ((cx - px * NATIVE_PIXEL) / TRAV_FRACTION).floor());
    let fy = min(255.0, ((cz - row * NATIVE_PIXEL) / TRAV_FRACTION).floor());
    Mark {
        px,
        py: 499.0 - row,
        fx,
        fy,
        h: heading_byte(yaw),
        m: travel_mode_index(mode),
        tv: if journey { 1.0 } else { 0.0 },
    }
}

/// `travellerWorldOf(p)`: a mark's place in native units, the middle of its 256th.
pub fn traveller_world_of(p: &Mark) -> (f64, f64) {
    let row = 499.0 - p.py;
    (p.px * NATIVE_PIXEL + (p.fx + 0.5) * TRAV_FRACTION, row * NATIVE_PIXEL + (p.fy + 0.5) * TRAV_FRACTION)
}

/// `chaseWordKey(bd, sr)`: who chases me and who is spent (`id:state` per entry), never where.
pub fn chase_word_key(bd: Option<&Value>, sr: Option<&Value>) -> String {
    let key = |w: Option<&Value>| {
        w.and_then(Value::as_array).map_or_else(String::new, |l| {
            l.iter()
                .map(|e| {
                    let s = |i: usize| e.get(i).map_or_else(|| "undefined".into(), crate::js::value_to_string);
                    format!("{}:{}", s(0), s(3))
                })
                .collect::<Vec<_>>()
                .join(",")
        })
    };
    format!("{}|{}", key(bd), key(sr))
}

/// What the relay holds of me: the last mark sent (with its chase words), and when.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sent {
    /// The last mark sent, as the frame carried it; None: none, or cleared.
    pub last: Option<Value>,
    /// When (ms).
    pub at: f64,
}

/// What `travellerDue` decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Due {
    /// Send the mark.
    Send,
    /// Send null: I went indoors, or hid.
    Clear,
}

/// `travellerDue(st, { now, mark, alone, shown, chasing })`. `mark` carries its chase words (`bd`, `sr`).
pub fn traveller_due(
    st: &Sent,
    now: f64,
    mark: Option<&Value>,
    alone: bool,
    shown: bool,
    chasing: Option<bool>,
) -> Option<Due> {
    let Some(mark) = mark.filter(|_| shown) else { return st.last.as_ref().map(|_| Due::Clear) };
    if alone {
        return None;
    }
    let Some(l) = &st.last else { return Some(Due::Send) };
    let same = |k: &str| crate::js::strict_eq(l.get(k), mark.get(k));
    if !(same("px") && same("py") && same("m") && same("tv")) {
        return Some(Due::Send);
    }
    if chase_word_key(l.get("bd"), l.get("sr")) != chase_word_key(mark.get("bd"), mark.get("sr")) {
        return Some(Due::Send);
    }
    let running = chasing.unwrap_or_else(|| {
        ["bd", "sr"].iter().any(|k| {
            mark.get(*k)
                .and_then(Value::as_array)
                .is_some_and(|l| l.iter().any(|e| e.get(3).and_then(Value::as_f64) == Some(1.0)))
        })
    });
    if (running && now - st.at >= TRAV_CHASE_REFRESH_MS) || now - st.at >= TRAV_KEEPALIVE_MS as f64 {
        return Some(Due::Send);
    }
    None
}

/// `createTravellerBook()`: the others' marks in my region, by id, in the order first heard.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TravellerBook {
    marks: Vec<(Value, Value)>,
}

impl TravellerBook {
    /// `put(f, now)`: a frame's mark (a frame with no mark takes it out). The frame's age `ag` (seconds) dates it.
    pub fn put(&mut self, f: &Value, now: f64) {
        let Some(id) = f.get("id").filter(|i| crate::js::truthy(Some(i))) else { return };
        let key = id.clone();
        if !crate::js::truthy(f.get("p")) {
            self.drop_id(&key);
            return;
        }
        let age = f.get("ag").and_then(Value::as_f64).filter(|a| *a > 0.0).map_or(0.0, |a| a * 1000.0);
        let or = |k: &str, d: Value| f.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(d);
        let m = json!({
            "id": id, "name": or("name", json!("")), "sub": or("sub", Value::Null), "title": or("title", Value::Null),
            "glyphs": or("glyphs", json!([])), "lv": or("lv", Value::Null), "gt": or("gt", Value::Null), "p": f["p"],
            "at": now - age,
        });
        match self.marks.iter_mut().find(|(k, _)| crate::js::strict_eq(Some(k), Some(&key))) {
            Some(slot) => slot.1 = m,
            None => self.marks.push((key, m)),
        }
    }
    /// `drop(id)`: a leave.
    pub fn drop_id(&mut self, id: &Value) {
        self.marks.retain(|(k, _)| !crate::js::strict_eq(Some(k), Some(id)));
    }
    /// `reset(list, now)`: a welcome's whole room.
    pub fn reset(&mut self, list: &[Value], now: f64) {
        self.marks.clear();
        for f in list {
            self.put(f, now);
        }
    }
    /// `clear()`.
    pub fn clear(&mut self) {
        self.marks.clear();
    }
    /// `live(now)`: the marks heard within TRAV_STALE_MS, the rest pruned.
    pub fn live(&mut self, now: f64) -> Vec<Value> {
        // a NaN age (JSON holds it as null) is never past the stale line, as in the JS
        self.marks.retain(|(_, m)| {
            let age = now - m["at"].as_f64().unwrap_or(f64::NAN);
            age.is_nan() || age <= TRAV_STALE_MS as f64
        });
        self.marks.iter().map(|(_, m)| m.clone()).collect()
    }
    /// `size`.
    pub fn size(&self) -> usize {
        self.marks.len()
    }
}
