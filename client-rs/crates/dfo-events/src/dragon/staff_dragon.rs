//! The staff dragon ride (`src/systems/staffDragon.js`): who may ride, the pose's ride code and its relay gate, the
//! ride's state, the cannons' volley and aim, the shock ball, and the `/dragon` line. The relay and the glyphs decide who
//! is staff; the client only reads them.

use dfo_motor::jsmath::{hypot2, hypot3};
use serde_json::{json, Value};

use crate::raid::util::js_trim;
use crate::staff::law::relay_at_least;

/// The glyphs that may ride.
pub const DRAGON_GLYPHS: [&str; 2] = ["dev", "shadowfang"];
pub const DRAGON_FLY_MULT: f64 = 10.0;
pub const DRAGON_BOLT_DAMAGE: f64 = 999_999.0;
pub const DRAGON_BOLT_SPEED: f64 = 120.0;
pub const DRAGON_BOLT_COOLDOWN_MS: f64 = 350.0;
/// Where the two barrels sit from the eye: metres to each side, below, ahead.
pub const DRAGON_BARRELS: (f64, f64, f64) = (1.4, 0.6, 2.0);
pub const DRAGON_BOLT_MEET: f64 = 300.0;
pub const DRAGON_AIM_SLACK: f64 = 3.0;
pub const DRAGON_FIRE_SHOW_MS: f64 = 160.0;
pub const SADDLE_PICTURES: [&str; 2] = ["saddle-0", "saddle-1"];
/// `src/net/wire.js POSE_RIDE.Dragon`, and the first relay that keeps it.
pub const DRAGON_POSE_RIDE: f64 = 3.0;
pub const DRAGON_RIDE_RELAY_MIN: f64 = 288.0;
pub const DRAGON_HELP_LINE: &str =
    "/dragon [on|off|blue|brass] - ride the Dwarven Dragon, blue the Aetherbright (Admins only)";

/// `src/net/wire.js relaySupportsDragonRide`.
pub fn relay_supports_dragon_ride(v: &str) -> bool {
    relay_at_least(v, DRAGON_RIDE_RELAY_MIN)
}
/// `mayRideDragon`: does a player wearing `glyphs` wear one that may ride?
pub fn may_ride_dragon(glyphs: &Value) -> bool {
    glyphs.as_array().is_some_and(|g| g.iter().any(|x| x.as_str().is_some_and(|s| DRAGON_GLYPHS.contains(&s))))
}

/// The ride's state: the relay's gate, the ride (its /fly before, its last volley, its look) and the volleys fired.
#[derive(Clone, Debug, Default)]
pub struct DragonRide {
    relay_keeps_ride: bool,
    ride: Option<(bool, f64, f64)>,
    volleys: u32,
}

impl DragonRide {
    pub fn new() -> Self {
        Self::default()
    }
    /// `noteDragonRelay`: the relay's version, as each welcome says it.
    pub fn note_relay(&mut self, v: &str) {
        self.relay_keeps_ride = relay_supports_dragon_ride(v);
    }
    /// `dragonPoseRide`: my pose's `rd` while I ride (or `mode` is the tamed dragon's) on a relay that keeps it.
    pub fn pose_ride(&self, mode: Option<&str>) -> Option<f64> {
        ((self.ride.is_some() || mode == Some("Dragon")) && self.relay_keeps_ride).then_some(DRAGON_POSE_RIDE)
    }
    /// `ridingDragon`.
    pub fn riding(&self) -> bool {
        self.ride.is_some()
    }
    /// `mountDragon`: `fly_was` the /fly before it, `look` the dragon's.
    pub fn mount(&mut self, fly_was: bool, look: f64) {
        self.ride = Some((fly_was, f64::NEG_INFINITY, if look == 1.0 { 1.0 } else { 0.0 }));
    }
    /// `dragonRideLook`.
    pub fn look(&self) -> f64 {
        self.ride.map_or(0.0, |r| r.2)
    }
    /// `setDragonRideLook`.
    pub fn set_look(&mut self, look: f64) {
        if let Some(r) = &mut self.ride {
            r.2 = if look == 1.0 { 1.0 } else { 0.0 };
        }
    }
    /// `landDragon`: what /fly was before the ride, or None when not riding.
    pub fn land(&mut self) -> Option<bool> {
        self.ride.take().map(|r| r.0)
    }
    /// `dragonFlyMult`.
    pub fn fly_mult(&self) -> f64 {
        if self.ride.is_some() {
            DRAGON_FLY_MULT
        } else {
            1.0
        }
    }
    /// `dragonFire`: a volley at `now` when the cannons are ready.
    pub fn fire(&mut self, now: f64) -> bool {
        let Some(r) = &mut self.ride else { return false };
        if now - r.1 < DRAGON_BOLT_COOLDOWN_MS {
            return false;
        }
        r.1 = now;
        self.volleys = (self.volleys + 1) & 0xffff;
        true
    }
    /// `dragonWireCast`: the pose's cast - its count plus my volleys; in the saddle a ranged shock.
    pub fn wire_cast(&self, n: f64, range_type: f64, element: f64) -> (f64, f64, f64) {
        let count = f64::from(crate::js::to_int32(n + f64::from(self.volleys)) & 0xffff);
        if self.ride.is_some() {
            (count, 2.0, 3.0)
        } else {
            (count, range_type, element)
        }
    }
    /// `dragonFiring`: the saddle shows its firing picture.
    pub fn firing(&self, now: f64) -> bool {
        self.ride.is_some_and(|r| now - r.1 < DRAGON_FIRE_SHOW_MS)
    }
}

/// `dragonBolt`: the shock ball's bundle - shock, at range, Damage Health.
pub fn dragon_bolt() -> Value {
    let e = json!({
        "type": 4, "subType": -1, "magnitudeBaseLow": DRAGON_BOLT_DAMAGE, "magnitudeBaseHigh": DRAGON_BOLT_DAMAGE,
        "magnitudeLevelBase": 0, "magnitudeLevelHigh": 0, "magnitudePerLevel": 1, "durationBase": 0, "durationMod": 0,
        "durationPerLevel": 1, "chanceBase": 100, "chanceMod": 0, "chancePerLevel": 1,
    });
    let none = json!({ "type": -1, "subType": -1 });
    json!({ "name": "", "index": -1, "element": 3, "rangeType": 2, "icon": 0, "effects": [e, none, none] })
}

/// A body the aim may meet: its feet and height (None: 2).
#[derive(Clone, Debug)]
pub struct AimBody {
    pub feet: Option<Vec<f64>>,
    pub height: Option<f64>,
}
/// `dragonAimDistance`: the nearest body within DRAGON_AIM_SLACK of the look and nearer than DRAGON_BOLT_MEET.
pub fn dragon_aim_distance(eye: [f64; 3], dir: [f64; 3], bodies: &[AimBody]) -> f64 {
    let l = hypot3(dir[0], dir[1], dir[2]);
    let len = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    let mut best = DRAGON_BOLT_MEET;
    for b in bodies {
        let Some(p) = b.feet.as_ref().filter(|p| p.len() >= 3) else { continue };
        let c = [p[0] - eye[0], p[1] + b.height.unwrap_or(2.0) / 2.0 - eye[1], p[2] - eye[2]];
        let t = (c[0] * dir[0] + c[1] * dir[1] + c[2] * dir[2]) / len;
        if t <= 2.0 || t >= best {
            continue;
        }
        let h = hypot3(c[0], c[1], c[2]);
        if dfo_motor::camera::pow(h, 2.0) - t * t <= DRAGON_AIM_SLACK * DRAGON_AIM_SLACK {
            best = t;
        }
    }
    best
}

/// `dragonVolley`: a ball from each barrel, left then right, both aimed at the point `meet` metres down the look.
pub fn dragon_volley(eye: [f64; 3], dir: [f64; 3], meet: f64) -> [([f64; 3], [f64; 3]); 2] {
    let or1 = |v: f64| if v == 0.0 || v.is_nan() { 1.0 } else { v };
    let len = or1(hypot3(dir[0], dir[1], dir[2]));
    let f = [dir[0] / len, dir[1] / len, dir[2] / len];
    let flat = or1(hypot2(f[0], f[2]));
    let r = [f[2] / flat, 0.0, -f[0] / flat];
    let (side, down, ahead) = DRAGON_BARRELS;
    let aim = [eye[0] + f[0] * meet, eye[1] + f[1] * meet, eye[2] + f[2] * meet];
    [-1.0, 1.0].map(|s| {
        let pos = [
            eye[0] + f[0] * ahead + r[0] * side * s,
            eye[1] + f[1] * ahead - down,
            eye[2] + f[2] * ahead + r[2] * side * s,
        ];
        let d = [aim[0] - pos[0], aim[1] - pos[1], aim[2] - pos[2]];
        let n = or1(hypot3(d[0], d[1], d[2]));
        (pos, [d[0] / n, d[1] / n, d[2] / n])
    })
}

/// `parseDragonCommand`: `/dragon [on|off|blue|brass]`, or None when the line is not one.
pub fn parse_dragon_command(text: &str) -> Option<Value> {
    let t = js_trim(text);
    let head = t.get(..7)?;
    if !head.eq_ignore_ascii_case("/dragon") {
        return None;
    }
    let rest = &t[7..];
    if !rest.is_empty() && !rest.starts_with(|c: char| c.is_whitespace() || c == '\u{feff}') {
        return None;
    }
    let lower = js_trim(rest).to_lowercase();
    let words: Vec<&str> =
        lower.split(|c: char| c.is_whitespace() || c == '\u{feff}').filter(|w| !w.is_empty()).collect();
    let look = match words.first().copied().unwrap_or("") {
        "blue" | "aether" | "aetherbright" => Some(1),
        "brass" => Some(0),
        _ => None,
    };
    if words.len() > 1 || (!words.is_empty() && words[0] != "on" && words[0] != "off" && look.is_none()) {
        return Some(json!({ "error": "Usage: /dragon [on|off|blue|brass]." }));
    }
    if let Some(look) = look {
        return Some(json!({ "cmd": "dragon", "on": true, "look": look }));
    }
    Some(match words.first() {
        Some(w) => json!({ "cmd": "dragon", "on": *w == "on" }),
        None => json!({ "cmd": "dragon" }),
    })
}
