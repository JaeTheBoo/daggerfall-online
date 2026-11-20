//! What a player feels of a fight online: `src/net/combatFeel.js` (round trips, how long a blow, shot, cast or take
//! waits for its answer, a foe's blow against its wind-up, how far a puppet snaps or a fix moves the body, the frame
//! time while fighting), with the puppet's lead it measures snaps against (`src/scenes/puppetLead.js`) and the owner's
//! clock (`src/net/ownerClock.js` ownerTmDiffS, `src/net/wire.js` poseTsDiff).
//!
//! The JS asks its clock, its relay id and its body's place through callbacks; here the caller hands the time to each
//! call and keeps [`CombatFeel::rid`] and [`CombatFeel::pos`] current. Frames are the JSON frames as heard and sent.

use dfo_motor::jsmath;
use dfo_sheet::js::round as js_round;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// The window the percentiles are read over (ms).
pub const FEEL_WINDOW_MS: f64 = 60_000.0;
/// The most samples one measure keeps.
pub const FEEL_SAMPLES_MAX: usize = 2048;
/// A blow, shot or cast with no answer by then is unanswered (ms).
pub const ANSWER_WAIT_MS: f64 = 1500.0;
/// The share of the last round trip a blow must be older than to be the one a drop answers.
pub const ANSWER_LEAD_SHARE: f64 = 0.8;
/// A take with no verdict by then is unanswered (ms).
pub const TAKE_WAIT_MS: f64 = 5000.0;
/// A wind-up whose blow never came is let go this long after its landing (ms).
pub const WINDUP_KEEP_MS: f64 = 2000.0;
/// The page counts as fighting this long after its last blow, harm, or foe hunting it (ms).
pub const FIGHT_HOLD_MS: f64 = 5000.0;
/// How often a round trip is asked (ms).
pub const ROUND_TRIP_EVERY_MS: f64 = 1000.0;
/// A gap past this between two frames is a page put away (ms).
pub const FRAME_GAP_MAX_MS: f64 = 1000.0;
/// A record that moves a puppet further than this is drawn as a jump (m).
pub const SNAP_FAR_M: f64 = 3.0;
/// src/ai/puppetBlows.js WIRE_LANDED: the wind-up word's landed bit.
pub const WIRE_LANDED: i64 = 32;

/// Each measure and its unit, in the JS's order.
pub const FEEL_MEASURES: [(&str, &str); 10] = [
    ("roundTrip", "ms"),
    ("blow", "ms"),
    ("shot", "ms"),
    ("cast", "ms"),
    ("take", "ms"),
    ("foeBlow", "ms"),
    ("foeGap", "ms"),
    ("snap", "m"),
    ("fix", "m"),
    ("frame", "ms"),
];

// ---- the owner's clock and the puppet's lead ---------------------------------------------------------------------------

/// src/net/wire.js POSE_TS_MOD: the pose and owner clocks wrap here (ms).
pub const POSE_TS_MOD: f64 = 16_777_216.0;

/// src/net/wire.js poseTsDiff: `a - b` wrapped into (-MOD/2, MOD/2] (ms).
pub fn pose_ts_diff(a: f64, b: f64) -> f64 {
    let d = (((a - b) % POSE_TS_MOD) + POSE_TS_MOD) % POSE_TS_MOD;
    if d > POSE_TS_MOD / 2.0 {
        d - POSE_TS_MOD
    } else {
        d
    }
}

/// src/net/ownerClock.js ownerTmDiffS: the owner's time between two of its words (s).
pub fn owner_tm_diff_s(a: f64, b: f64) -> f64 {
    pose_ts_diff(a, b) / 1000.0
}

/// The longest a record is carried forward (s).
pub const LEAD_MAX_S: f64 = 0.3;
/// The fastest a puppet is believed to go (m/s).
pub const LEAD_SPEED_MAX: f64 = 9.0;
/// The furthest ahead of its record a puppet is led (m).
pub const LEAD_DIST_MAX: f64 = 1.0;
const LEAD_DT_MIN: f64 = 0.04;
const LEAD_DT_MAX: f64 = 1.2;
/// The longest a record is carried for a slow owner (s).
pub const LEAD_SLOW_MAX_S: f64 = 0.75;
/// The furthest such a record is led (m).
pub const LEAD_DIST_SLOW_MAX: f64 = (LEAD_DIST_MAX * LEAD_SLOW_MAX_S) / LEAD_MAX_S;
/// A frame of the road's jitter past the owner's interval (s).
pub const LEAD_SLACK_S: f64 = 0.1;
/// How much of a shorter interval the observed one takes each word.
pub const LEAD_GAP_EASE: f64 = 0.25;

/// The lead's memory (src/scenes/puppetLead.js `p._lead`).
#[derive(Clone, Debug, PartialEq)]
pub struct Lead {
    x: f64,
    y: f64,
    z: f64,
    at: f64,
    tm: Option<i64>,
    gap: f64,
    cap: f64,
    vx: f64,
    vz: f64,
}

/// A puppet's streamed state as the lead reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Puppet {
    /// Its owner says it moves.
    pub moving: bool,
    /// The owner's clock for its last record.
    pub tm: Option<i64>,
    /// The lead's memory.
    pub lead: Option<Lead>,
}

/// puppetLead: where the puppet's ease should walk now, its record `t` carried forward along its last velocity.
pub fn puppet_lead(p: &mut Puppet, t: [f64; 3], now_s: f64) -> [f64; 3] {
    if !now_s.is_finite() {
        return t;
    }
    let tm = p.tm;
    let Some(l) = p.lead.as_mut() else {
        p.lead = Some(Lead { x: t[0], y: t[1], z: t[2], at: now_s, tm, gap: 0.0, cap: LEAD_MAX_S, vx: 0.0, vz: 0.0 });
        return t;
    };
    if t[0] != l.x || t[1] != l.y || t[2] != l.z || (tm.is_some() && tm != l.tm) {
        let owned = tm.is_some() && l.tm.is_some() && tm != l.tm;
        let dt = match (owned, tm, l.tm) {
            (true, Some(a), Some(b)) => owner_tm_diff_s(a as f64, b as f64),
            _ => now_s - l.at,
        };
        let (dx, dz) = (t[0] - l.x, t[2] - l.z);
        l.vx = 0.0;
        l.vz = 0.0;
        if (LEAD_DT_MIN..=LEAD_DT_MAX).contains(&dt) {
            let (vx, vz) = (dx / dt, dz / dt);
            if vx * vx + vz * vz <= LEAD_SPEED_MAX * LEAD_SPEED_MAX {
                l.vx = vx;
                l.vz = vz;
            }
            if owned {
                l.gap = if dt >= l.gap { dt } else { l.gap + (dt - l.gap) * LEAD_GAP_EASE };
            }
        }
        l.cap = if owned {
            jsmath::min(LEAD_SLOW_MAX_S, jsmath::max(LEAD_MAX_S, l.gap + LEAD_SLACK_S))
        } else {
            LEAD_MAX_S
        };
        l.x = t[0];
        l.y = t[1];
        l.z = t[2];
        l.at = now_s;
        l.tm = tm;
    }
    if !p.moving || (l.vx == 0.0 && l.vz == 0.0) {
        return t;
    }
    let age = jsmath::min(jsmath::max(0.0, now_s - l.at), l.cap);
    let (mut ox, mut oz) = (l.vx * age, l.vz * age);
    let d = jsmath::hypot2(ox, oz);
    let far = LEAD_DIST_MAX * (l.cap / LEAD_MAX_S);
    if d > far {
        ox *= far / d;
        oz *= far / d;
    }
    [t[0] + ox, t[1], t[2] + oz]
}

// ---- the measures ------------------------------------------------------------------------------------------------------

/// percentileOf: the value at share `share` of `sorted`, by nearest rank.
pub fn percentile_of(sorted: &[f64], share: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let n = sorted.len() as f64;
    let i = jsmath::min(n - 1.0, jsmath::max(0.0, (share * n).ceil() - 1.0));
    // a NaN share indexes nothing in the JS (undefined)
    if i.is_nan() {
        return None;
    }
    Some(sorted[i as usize])
}

/// p50, p95 and p99 of a measure, rounded to hundredths, and its count.
#[derive(Clone, Debug, PartialEq)]
pub struct Spread {
    /// The count.
    pub n: usize,
    /// The median.
    pub p50: Option<f64>,
    /// The 95th percentile.
    pub p95: Option<f64>,
    /// The 99th percentile.
    pub p99: Option<f64>,
}

/// spreadOf.
pub fn spread_of(values: &[f64]) -> Spread {
    let mut sorted = values.to_vec();
    // Float64Array's sort: numeric, -0 before +0, every NaN last
    sorted.sort_by(|a, b| a.is_nan().cmp(&b.is_nan()).then(a.total_cmp(b)));
    let round = |v: Option<f64>| v.map(|v| js_round(v * 100.0) / 100.0);
    Spread {
        n: sorted.len(),
        p50: round(percentile_of(&sorted, 0.5)),
        p95: round(percentile_of(&sorted, 0.95)),
        p99: round(percentile_of(&sorted, 0.99)),
    }
}

/// One measure's samples: a ring of the last `max`, each stamped, read over the last `window_ms`.
#[derive(Clone, Debug)]
pub struct SampleWindow {
    window_ms: f64,
    max: usize,
    values: Vec<f64>,
    stamps: Vec<f64>,
    head: usize,
    size: usize,
}

impl SampleWindow {
    /// A window of `window_ms` keeping at most `max` samples (at least one).
    pub fn new(window_ms: f64, max: usize) -> Self {
        let max = max.max(1);
        SampleWindow { window_ms, max, values: vec![0.0; max], stamps: vec![0.0; max], head: 0, size: 0 }
    }
    /// Add a sample; one that is no finite number is none.
    pub fn add(&mut self, value: f64, at_ms: f64) {
        if !value.is_finite() {
            return;
        }
        self.values[self.head] = value;
        self.stamps[self.head] = at_ms;
        self.head = (self.head + 1) % self.max;
        self.size = (self.size + 1).min(self.max);
    }
    /// The samples inside the window that ends at `now_ms`, oldest first.
    pub fn live(&self, now_ms: f64) -> Vec<f64> {
        let from = now_ms - self.window_ms;
        (0..self.size)
            .map(|k| (self.head + self.max - self.size + k) % self.max)
            .filter(|s| self.stamps[*s] >= from)
            .map(|s| self.values[s])
            .collect()
    }
    /// Empty it.
    pub fn clear(&mut self) {
        self.head = 0;
        self.size = 0;
    }
}

/// The counts the feel keeps.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeelCounts {
    /// Blows sent.
    pub blows: f64,
    /// Blows, shots and casts never answered.
    pub unanswered: f64,
    /// Shots sent.
    pub shots: f64,
    /// Casts sent.
    pub casts: f64,
    /// Takes sent.
    pub takes: f64,
    /// Takes refused.
    pub takes_refused: f64,
    /// Takes never answered.
    pub takes_unanswered: f64,
    /// Harms heard.
    pub harms: f64,
    /// Wind-ups at this player.
    pub windups: f64,
    /// Fixes heard.
    pub fixes: f64,
    /// Cuts heard.
    pub cuts: f64,
    /// Health cut.
    pub cut_health: f64,
    /// Deaths heard.
    pub deaths: f64,
    /// Foes frames heard.
    pub foes_frames: f64,
    /// Puppet snaps past SNAP_FAR_M.
    pub snaps_far: f64,
    /// Round trips measured.
    pub round_trips: f64,
}

impl FeelCounts {
    /// The counts as the JS names them.
    pub fn to_value(&self) -> Value {
        json!({
            "blows": self.blows, "unanswered": self.unanswered, "shots": self.shots, "casts": self.casts,
            "takes": self.takes, "takesRefused": self.takes_refused, "takesUnanswered": self.takes_unanswered,
            "harms": self.harms, "windups": self.windups, "fixes": self.fixes, "cuts": self.cuts,
            "cutHealth": self.cut_health, "deaths": self.deaths, "foesFrames": self.foes_frames,
            "snapsFar": self.snaps_far, "roundTrips": self.round_trips,
        })
    }
}

/// foeKey: a layout foe by its index, a rest encounter by its number.
pub fn foe_key(index: i64, encounter: bool) -> String {
    if encounter {
        format!("x{index}")
    } else {
        format!("{index}")
    }
}

fn distance(from: &[f64; 3], to: &[f64; 3]) -> f64 {
    jsmath::hypot3(to[0] - from[0], to[1] - from[1], to[2] - from[2])
}

#[derive(Clone, Debug)]
struct Open {
    kind: &'static str,
    key: Option<String>,
    at: f64,
}

#[derive(Clone, Debug, Default)]
struct FoeSeen {
    health: Option<f64>,
    feet: Option<[f64; 3]>,
    puppet: Puppet,
}

#[derive(Clone, Debug)]
struct Windup {
    serial: Value,
    land_at: f64,
}

/// A JS integer (Number.isInteger).
fn js_int(v: Option<&Value>) -> Option<i64> {
    let n = v?.as_f64()?;
    (n.is_finite() && n.fract() == 0.0).then_some(n as i64)
}

fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|n| n.is_finite())
}

/// `x === n` for a JS number.
fn is(v: Option<&Value>, n: f64) -> bool {
    v.and_then(Value::as_f64) == Some(n)
}

/// The measures of one player (createCombatFeel).
#[derive(Clone, Debug)]
pub struct CombatFeel {
    /// This page's relay id, which names it in a foe's target.
    pub rid: Option<String>,
    /// Where its body stands in the room's frame.
    pub pos: Option<[f64; 3]>,
    window_ms: f64,
    windows: Vec<SampleWindow>,
    counts: FeelCounts,
    started_at: f64,
    foes: HashMap<String, FoeSeen>,
    pending: Vec<Open>,
    /// Takes sent, by claim id, in the order sent (a JS Map).
    claims: Vec<(String, f64)>,
    /// Wind-ups by foe key, in insertion order (a JS Map).
    windups: Vec<(String, Windup)>,
    last_foes_at: Option<f64>,
    fight_at: f64,
    served: bool,
    answers_round_trip: bool,
    round_trip_n: u32,
    round_trip_out: Option<(u32, f64)>,
    round_trip_at: f64,
    last_round_trip: f64,
}

fn measure(name: &str) -> usize {
    FEEL_MEASURES.iter().position(|(n, _)| *n == name).unwrap_or(0)
}

impl CombatFeel {
    /// createCombatFeel at `now_ms`.
    pub fn new(now_ms: f64, window_ms: f64, max: usize) -> Self {
        CombatFeel {
            rid: None,
            pos: None,
            window_ms,
            windows: FEEL_MEASURES.iter().map(|_| SampleWindow::new(window_ms, max)).collect(),
            counts: FeelCounts::default(),
            started_at: now_ms,
            foes: HashMap::new(),
            pending: Vec::new(),
            claims: Vec::new(),
            windups: Vec::new(),
            last_foes_at: None,
            fight_at: f64::NEG_INFINITY,
            served: false,
            answers_round_trip: false,
            round_trip_n: 0,
            round_trip_out: None,
            round_trip_at: f64::NEG_INFINITY,
            last_round_trip: 0.0,
        }
    }

    /// The game server runs the foes this page sees.
    pub fn served(&self) -> bool {
        self.served
    }

    /// The counts.
    pub fn counts(&self) -> &FeelCounts {
        &self.counts
    }

    fn add(&mut self, name: &str, value: f64, at: f64) {
        self.windows[measure(name)].add(value, at);
    }

    fn answered(&mut self, key: &str, at: f64) {
        let on_foe: Vec<usize> = (0..self.pending.len())
            .filter(|i| self.pending[*i].key.as_deref() == Some(key) && self.pending[*i].at <= at)
            .collect();
        let Some(first) = on_foe.first().copied() else { return };
        let lead = at - self.last_round_trip * ANSWER_LEAD_SHARE;
        let mut hit = first;
        for i in &on_foe {
            if self.pending[*i].at <= lead {
                hit = *i;
            }
        }
        let (kind, hit_at) = (self.pending[hit].kind, self.pending[hit].at);
        self.add(kind, at - hit_at, at);
        let missed: Vec<usize> = on_foe.iter().copied().filter(|i| self.pending[*i].at < hit_at).collect();
        self.counts.unanswered += missed.len() as f64;
        let mut i = 0;
        self.pending.retain(|_| {
            let keep = i != hit && !missed.contains(&i);
            i += 1;
            keep
        });
    }

    fn expire(&mut self, at: f64) {
        let before = self.pending.len();
        self.pending.retain(|o| at - o.at <= ANSWER_WAIT_MS);
        self.counts.unanswered += (before - self.pending.len()) as f64;
        let before = self.claims.len();
        self.claims.retain(|(_, sent)| at - sent <= TAKE_WAIT_MS);
        self.counts.takes_unanswered += (before - self.claims.len()) as f64;
        self.windups.retain(|(_, w)| at - w.land_at <= WINDUP_KEEP_MS);
    }

    fn record(&mut self, rec: &Value, encounter: bool, owner_tm: Option<i64>, at: f64) {
        let Some(i) = js_int(rec.get("i")) else { return };
        let key = foe_key(i, encounter);
        let health = num(rec.get("h")).or(if is(rec.get("d"), 1.0) { Some(0.0) } else { None });
        let mut answer = false;
        let foe = self.foes.entry(key.clone()).or_default();
        if let Some(h) = health {
            if foe.health.is_some_and(|was| h < was) {
                answer = true;
            }
            foe.health = Some(h);
        }
        let mut snap = None;
        let feet3 = rec.get("f").and_then(Value::as_array).filter(|f| f.len() == 3).and_then(|f| {
            let v: Vec<f64> = f.iter().filter_map(|x| num(Some(x))).collect();
            (v.len() == 3).then(|| [v[0], v[1], v[2]])
        });
        if let Some(feet) = feet3 {
            let at_s = at / 1000.0;
            if let Some(was) = foe.feet {
                if !is(rec.get("d"), 1.0) && (foe.puppet.moving || is(rec.get("m"), 1.0)) {
                    let led = puppet_lead(&mut foe.puppet, was, at_s);
                    snap = Some(distance(&led, &feet));
                }
            }
            foe.puppet.moving = is(rec.get("m"), 1.0);
            foe.puppet.tm = owner_tm;
            puppet_lead(&mut foe.puppet, feet, at_s);
            foe.feet = Some(feet);
        }
        // the JS answers a drop before it reads the feet; the order of the two does not touch the same state
        if answer {
            self.answered(&key, at);
        }
        if let Some(s) = snap {
            self.add("snap", s, at);
            if s > SNAP_FAR_M {
                self.counts.snaps_far += 1.0;
            }
        }
        let me = self.rid.clone();
        let mine = me.as_deref().is_some_and(|me| !me.is_empty() && rec.get("g").and_then(Value::as_str) == Some(me));
        if mine && !is(rec.get("d"), 1.0) {
            self.fight_at = at;
        }
        if mine {
            if let (Some(wk), Some(wl)) = (js_int(rec.get("wk")), num(rec.get("wl"))) {
                if wk & WIRE_LANDED == 0 {
                    let serial = rec.get("wn").cloned().unwrap_or(Value::Null);
                    let was = self.windups.iter().position(|(k, _)| *k == key);
                    if was.is_none_or(|w| self.windups[w].1.serial != serial) {
                        let w = Windup { serial, land_at: at + wl };
                        match was {
                            Some(i) => self.windups[i].1 = w,
                            None => self.windups.push((key, w)),
                        }
                        self.counts.windups += 1.0;
                    }
                }
            }
        }
    }

    /// A room's foes frame, from the game server or the relay's host.
    pub fn foes_frame(&mut self, data: &Value, now_ms: f64) {
        if !(data.is_object() || data.is_array()) {
            return;
        }
        let at = now_ms;
        self.counts.foes_frames += 1.0;
        if let Some(last) = self.last_foes_at {
            self.add("foeGap", at - last, at);
        }
        self.last_foes_at = Some(at);
        let owner_tm = js_int(data.get("tm"));
        for (list, encounter) in [("f", false), ("x", true)] {
            if let Some(recs) = data.get(list).and_then(Value::as_array) {
                for rec in recs {
                    self.record(rec, encounter, owner_tm, at);
                }
            }
        }
        self.expire(at);
    }

    /// A blow this page's own hand landed on a foe the room shares: `kind` melee, arrow or spell.
    pub fn blow_landed(&mut self, index: i64, encounter: bool, kind: &str, now_ms: f64) {
        let at = now_ms;
        let key = foe_key(index, encounter);
        self.fight_at = at;
        if kind == "melee" {
            if self.served {
                return;
            }
            self.counts.blows += 1.0;
            self.pending.push(Open { kind: "blow", key: Some(key), at });
            return;
        }
        let wanted = if kind == "arrow" { "shot" } else { "cast" };
        match self.pending.iter_mut().find(|o| o.kind == wanted && o.key.is_none()) {
            Some(open) => open.key = Some(key),
            None => self.pending.push(Open { kind: wanted, key: Some(key), at }),
        }
    }

    /// A frame this page sent the game server.
    pub fn said(&mut self, frame: &Value, now_ms: f64) {
        if !(frame.is_object() || frame.is_array()) {
            return;
        }
        let at = now_ms;
        let t = frame.get("t").and_then(Value::as_str);
        if t == Some("hit") && js_int(frame.get("i")).is_some() {
            self.counts.blows += 1.0;
            self.fight_at = at;
            let key = foe_key(js_int(frame.get("i")).unwrap_or(0), is(frame.get("xs"), 1.0));
            self.pending.push(Open { kind: "blow", key: Some(key), at });
        } else if t == Some("shot") || t == Some("cast") {
            let shot = t == Some("shot");
            if shot {
                self.counts.shots += 1.0;
            } else {
                self.counts.casts += 1.0;
            }
            self.fight_at = at;
            self.pending.push(Open { kind: if shot { "shot" } else { "cast" }, key: None, at });
        } else if t == Some("claim") {
            let Some(w) = frame.get("w").filter(|w| w.is_object() || w.is_array()) else { return };
            let lists = ["q", "bq"].map(|k| w.get(k).and_then(Value::as_array).cloned().unwrap_or_default());
            for claim in lists.iter().flatten() {
                let Some(id) = claim.get("id").and_then(Value::as_str) else { continue };
                if self.claims.iter().any(|(c, _)| c == id) {
                    continue;
                }
                self.claims.push((id.to_string(), at));
                self.counts.takes += 1.0;
            }
        }
    }

    /// A frame the game server sent this page.
    pub fn heard(&mut self, frame: &Value, now_ms: f64) {
        if !(frame.is_object() || frame.is_array()) {
            return;
        }
        let at = now_ms;
        match frame.get("t").and_then(Value::as_str) {
            Some("welcome") => {
                self.served = frame.get("foes") == Some(&Value::Bool(true));
                self.answers_round_trip = is(frame.get("rt"), 1.0);
                self.foes.clear();
                self.windups.clear();
                self.pending.clear();
                self.last_foes_at = None;
            }
            Some("foes") => {
                if let Some(d) = frame.get("data") {
                    self.foes_frame(d, now_ms);
                }
            }
            Some("harm") => {
                self.counts.harms += 1.0;
                self.fight_at = at;
                // foeKey(frame.i, ...): a JS template of whatever `i` is; an integer or a string can name a wind-up
                let xs = is(frame.get("xs"), 1.0);
                let key = match frame.get("i") {
                    Some(Value::String(s)) if xs => format!("x{s}"),
                    Some(Value::String(s)) => s.clone(),
                    i => js_int(i).map_or_else(|| String::from("\u{0}"), |i| foe_key(i, xs)),
                };
                let ranged = frame.get("k").and_then(Value::as_str) == Some("arrow")
                    || !matches!(frame.get("sp"), None | Some(Value::Null));
                if !ranged {
                    if let Some(w) = self.windups.iter().position(|(k, _)| *k == key) {
                        let land = self.windups[w].1.land_at;
                        self.add("foeBlow", at - land, at);
                        self.windups.remove(w);
                    }
                }
            }
            Some("loot") => {
                let Some(words) = frame.get("l").and_then(Value::as_array) else { return };
                for word in words {
                    let Some(ys) = word.get("y").and_then(Value::as_array) else { continue };
                    for verdict in ys {
                        let Some(id) = verdict.get(0).and_then(Value::as_str) else { continue };
                        let Some(c) = self.claims.iter().position(|(k, _)| k == id) else { continue };
                        let sent = self.claims.remove(c).1;
                        self.add("take", at - sent, at);
                        if !verdict.get(1).and_then(Value::as_f64).is_some_and(|n| n > 0.0) {
                            self.counts.takes_refused += 1.0;
                        }
                    }
                }
            }
            Some("fix") => {
                let p = frame.get("p").and_then(Value::as_array).filter(|p| p.len() == 3);
                if let Some(p) = p {
                    self.counts.fixes += 1.0;
                    if let Some(body) = self.pos {
                        let to = [0, 1, 2].map(|i| p[i].as_f64().unwrap_or(f64::NAN));
                        let d = distance(&body, &to);
                        self.add("fix", d, at);
                    }
                }
            }
            Some("vit") => {
                if let Some(c) = frame.get("c").and_then(Value::as_f64).filter(|c| *c > 0.0) {
                    self.counts.cuts += 1.0;
                    self.counts.cut_health += c;
                }
                if is(frame.get("d"), 1.0) {
                    self.counts.deaths += 1.0;
                }
            }
            Some("rt") => {
                if let Some((n, sent)) = self.round_trip_out {
                    if is(frame.get("n"), n as f64) {
                        self.round_trip(at - sent, now_ms);
                        self.round_trip_out = None;
                    }
                }
            }
            _ => {}
        }
    }

    /// A round trip measured another way, such as a socket's own ping.
    pub fn round_trip(&mut self, elapsed_ms: f64, now_ms: f64) {
        self.counts.round_trips += 1.0;
        self.last_round_trip = elapsed_ms;
        self.add("roundTrip", elapsed_ms, now_ms);
    }

    /// The round trip's ask, when one is due and the server answers it.
    pub fn due(&mut self, now_ms: f64) -> Option<Value> {
        if !self.answers_round_trip || now_ms - self.round_trip_at < ROUND_TRIP_EVERY_MS {
            return None;
        }
        self.round_trip_at = now_ms;
        self.round_trip_n = (self.round_trip_n % 0xffff) + 1;
        self.round_trip_out = Some((self.round_trip_n, now_ms));
        Some(json!({ "t": "rt", "n": self.round_trip_n }))
    }

    /// One frame drawn `elapsed_ms` after the last: kept only while this page fights.
    pub fn frame(&mut self, elapsed_ms: f64, now_ms: f64) {
        if elapsed_ms > 0.0 && elapsed_ms < FRAME_GAP_MAX_MS && now_ms - self.fight_at <= FIGHT_HOLD_MS {
            self.add("frame", elapsed_ms, now_ms);
        }
    }

    /// Whether this page fought within FIGHT_HOLD_MS.
    pub fn fighting(&self, now_ms: f64) -> bool {
        now_ms - self.fight_at <= FIGHT_HOLD_MS
    }

    /// Each measure's samples inside the window, by name.
    pub fn samples(&mut self, now_ms: f64) -> Vec<(&'static str, Vec<f64>)> {
        self.expire(now_ms);
        FEEL_MEASURES.iter().enumerate().map(|(i, (n, _))| (*n, self.windows[i].live(now_ms))).collect()
    }

    /// Every measure and count from nought.
    pub fn reset(&mut self) {
        for w in &mut self.windows {
            w.clear();
        }
        self.counts = FeelCounts::default();
        self.pending.clear();
        self.claims.clear();
        self.windups.clear();
        self.last_foes_at = None;
    }

    /// The measures as one plain object, as the JS's snapshot.
    pub fn snapshot(&mut self, now_ms: f64) -> Value {
        self.expire(now_ms);
        let minutes = jsmath::max(1.0 / 60.0, jsmath::min(self.window_ms, now_ms - self.started_at) / 60_000.0);
        let mut measures = Map::new();
        for (i, (name, unit)) in FEEL_MEASURES.iter().enumerate() {
            let s = spread_of(&self.windows[i].live(now_ms));
            measures
                .insert((*name).into(), json!({ "unit": unit, "n": s.n, "p50": s.p50, "p95": s.p95, "p99": s.p99 }));
        }
        let mut counts = self.counts.to_value();
        counts["fixesPerMinute"] = json!(js_round((self.counts.fixes / minutes) * 100.0) / 100.0);
        json!({
            "windowS": js_round(self.window_ms / 1000.0),
            "served": self.served,
            "fighting": now_ms - self.fight_at <= FIGHT_HOLD_MS,
            "measures": measures,
            "counts": counts,
        })
    }
}
