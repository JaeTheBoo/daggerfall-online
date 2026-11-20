//! The crowd's law (`src/systems/arena/arenaCrowd.js`): its mood and favour from the bout's events, what it says, the
//! cues it sounds, how it moves, what it throws, who sits where and the banners' halves.

use super::bout::BoutEvent;
use super::text::{self, barks};
use dfo_motor::jsmath;
use serde::{Deserialize, Serialize};

/// `MOOD_SETTLE_S`.
pub const MOOD_SETTLE_S: f64 = 7.0;
/// `MOOD_PUSH`: what each event does to the mood.
pub mod mood_push {
    #![allow(missing_docs)]
    pub const CALL: f64 = 0.15;
    pub const FIGHT: f64 = 0.25;
    pub const HIT: f64 = 0.05;
    pub const CRIT: f64 = 0.22;
    pub const KNOCKDOWN: f64 = 0.28;
    pub const COMEBACK: f64 = 0.4;
    pub const FALL: f64 = 0.35;
    pub const RINGOUT: f64 = 0.22;
    pub const STALL: f64 = -0.32;
    pub const FLEE: f64 = -0.3;
    pub const YIELD_EARLY: f64 = -0.45;
    pub const YIELD: f64 = -0.12;
    pub const TIMEOUT: f64 = -0.25;
    pub const MISS: f64 = -0.01;
    pub const HIT_HATED: f64 = -0.08;
}
/// `FAVOUR_PUSH`: what each event does to a fighter's favour.
pub mod favour_push {
    #![allow(missing_docs)]
    pub const HIT: f64 = 0.02;
    pub const CRIT: f64 = 0.08;
    pub const KNOCKDOWN: f64 = 0.06;
    pub const COMEBACK: f64 = 0.35;
    pub const FLEE: f64 = -0.28;
    pub const YIELD_EARLY: f64 = -0.4;
    pub const YIELD: f64 = -0.1;
    pub const FALL: f64 = 0.05;
    pub const RINGOUT: f64 = -0.15;
    pub const STALL: f64 = -0.06;
}
/// `YIELD_EARLY_SHARE`.
pub const YIELD_EARLY_SHARE: f64 = 0.1;
/// `HOME_FAVOUR`.
pub const HOME_FAVOUR: f64 = 0.3;
/// `BEAST_BASE`.
pub const BEAST_BASE: f64 = -0.15;
/// `BARK_GAP_MS`.
pub const BARK_GAP_MS: f64 = 2600.0;
/// `HATED_AT`.
pub const HATED_AT: f64 = -0.3;
/// `FLIP_FPS`.
pub const FLIP_FPS: f64 = 5.0;
/// `FLIP_ROAR_X`.
pub const FLIP_ROAR_X: f64 = 2.4;
/// `HOP_M`.
pub const HOP_M: f64 = 0.22;
/// `HOP_MS`.
pub const HOP_MS: f64 = 650.0;

#[allow(clippy::manual_clamp)] // JS's ternaries, kept as written
fn clamp(x: f64) -> f64 {
    if x < -1.0 {
        -1.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

/// An id-keyed map kept in JS's object key order (array-index keys ascending first, then insertion order).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdMap<T>(pub Vec<(String, T)>);
impl<T: Clone> IdMap<T> {
    /// The value at `id`.
    pub fn get(&self, id: &str) -> Option<&T> {
        self.0.iter().find(|(k, _)| k == id).map(|(_, v)| v)
    }
    /// Set `id` (a new key at the end).
    pub fn set(&mut self, id: &str, v: T) {
        match self.0.iter_mut().find(|(k, _)| k == id) {
            Some(e) => e.1 = v,
            None => self.0.push((id.to_string(), v)),
        }
    }
    /// The entries in JS's `Object.entries` order.
    pub fn entries(&self) -> Vec<(String, T)> {
        let index = |k: &str| -> Option<u32> {
            (k == "0" || (!k.starts_with('0') && !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit())))
                .then(|| k.parse::<u32>().ok())
                .flatten()
                .filter(|&n| n != u32::MAX)
        };
        let mut ints: Vec<(u32, String, T)> =
            self.0.iter().filter_map(|(k, v)| index(k).map(|n| (n, k.clone(), v.clone()))).collect();
        ints.sort_by_key(|e| e.0);
        let mut out: Vec<(String, T)> = ints.into_iter().map(|(_, k, v)| (k, v)).collect();
        out.extend(self.0.iter().filter(|(k, _)| index(k).is_none()).cloned());
        out
    }
}
impl<T: Serialize + Clone> Serialize for IdMap<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in self.entries() {
            m.serialize_entry(&k, &v)?;
        }
        m.end()
    }
}

/// The crowd of a bout (`newCrowd`'s state).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Crowd {
    /// -1 (booing) to 1 (roaring).
    pub mood: f64,
    /// What the mood settles to.
    pub base: f64,
    /// Each fighter's favour, -1 (villain) to 1 (darling).
    pub favour: IdMap<f64>,
    /// Each fighter's home.
    pub homes: IdMap<String>,
    /// The highest the mood went.
    pub peak: f64,
    /// When the last bark was.
    pub last_bark_at: f64,
    /// The last bark.
    pub last_bark: String,
    /// When the tiers last hopped.
    pub hop_at: f64,
    /// How high.
    pub hop_amp: f64,
    /// The beast tier's crowd.
    pub beasts: bool,
}
/// A fighter as the crowd knows it.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct CrowdFighter {
    /// Its id.
    pub id: String,
    /// Its home.
    pub home: Option<String>,
    /// `false` for the player.
    pub ai: Option<bool>,
}
/// `newCrowd({ fighters, beasts, base })`.
pub fn new_crowd(fighters: &[CrowdFighter], beasts: bool, base: f64) -> Crowd {
    let mut favour = IdMap::default();
    for f in fighters {
        favour.set(&f.id, if f.home.as_deref() == Some("Daggerfall") { HOME_FAVOUR } else { 0.0 });
    }
    if beasts {
        for f in fighters {
            if f.ai == Some(false) {
                let v = favour.get(&f.id).copied().unwrap_or(0.0) + 0.2;
                favour.set(&f.id, v);
            }
        }
    }
    let mut homes = IdMap::default();
    for f in fighters {
        homes.set(&f.id, f.home.clone().unwrap_or_default());
    }
    let b0 = clamp(base + if beasts { BEAST_BASE } else { 0.0 });
    Crowd {
        mood: b0,
        base: b0,
        favour,
        homes,
        peak: b0,
        last_bark_at: f64::NEG_INFINITY,
        last_bark: String::new(),
        hop_at: f64::NEG_INFINITY,
        hop_amp: 0.0,
        beasts,
    }
}

/// `moodBand(mood)`: 'boo', 'jeer', 'murmur', 'cheer' or 'roar'.
pub fn mood_band(mood: f64) -> &'static str {
    if mood <= -0.5 {
        "boo"
    } else if mood < -0.15 {
        "jeer"
    } else if mood <= 0.15 {
        "murmur"
    } else if mood < 0.6 {
        "cheer"
    } else {
        "roar"
    }
}

/// A sound cue the host plays: `s` the cue, `v` its volume 0..1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    /// 'cheer', 'boo', 'roar', 'gasp', 'groan', 'drums', 'drumsCall', 'bell', 'fanfare', 'title', 'applause'.
    pub s: String,
    /// Its volume.
    pub v: f64,
}
fn cue(s: &str, v: f64) -> Cue {
    Cue { s: s.into(), v }
}

/// `SHOUT_PUSH`.
pub const SHOUT_PUSH: f64 = 0.05;
/// `SHOUT_MAX`.
pub const SHOUT_MAX: f64 = 0.3;
/// `crowdShout(c, dir, n, now)`: the stands' cheer (1) or boo (-1), `n` together.
pub fn crowd_shout(c: &mut Crowd, dir: i64, n: f64, now: f64) -> Vec<Cue> {
    if dir != 1 && dir != -1 {
        return Vec::new();
    }
    let k = SHOUT_MAX.min(SHOUT_PUSH * jsmath::max(1.0, n));
    push(c, dir as f64 * k);
    if dir > 0 && n >= 5.0 {
        c.hop_at = now;
        c.hop_amp = HOP_M * 0.6;
    }
    vec![cue(if dir > 0 { "cheer" } else { "boo" }, 1f64.min(0.35 + 0.08 * n))]
}

/// `crowdTick(c, dt)`: the mood settles toward its base over `dt` seconds.
pub fn crowd_tick(c: &mut Crowd, dt: f64) {
    if dt.is_nan() || dt <= 0.0 {
        return;
    }
    let k = 1.0 - jsmath::exp(-dt / MOOD_SETTLE_S);
    c.mood += (c.base - c.mood) * k;
}

fn push(c: &mut Crowd, d: f64) {
    c.mood = clamp(c.mood + d);
    if c.mood > c.peak {
        c.peak = c.mood;
    }
}
fn fav(c: &mut Crowd, id: Option<&str>, d: f64) {
    if let Some(id) = id {
        if let Some(v) = c.favour.get(id).copied() {
            c.favour.set(id, clamp(v + d));
        }
    }
}
fn favour_of(c: &Crowd, id: Option<&str>) -> f64 {
    id.and_then(|i| c.favour.get(i)).copied().unwrap_or(0.0)
}

/// `crowdHear(c, e, { share, title, now })`: the crowd hears an event - mood and favour moved, the cues answered.
pub fn crowd_hear(c: &mut Crowd, e: &BoutEvent, share: &dyn Fn(&str) -> f64, title: bool, now: f64) -> Vec<Cue> {
    use favour_push as fp;
    use mood_push as mp;
    let mut cues = Vec::new();
    let a = e.a.as_deref();
    match e.k.as_str() {
        "call" => {
            push(c, mp::CALL);
            cues.extend([cue("drumsCall", 0.9), cue("cheer", 0.5)]);
        }
        "crier" => cues.push(cue("cheer", 0.35 + 0.3 * 0f64.max(favour_of(c, a)))),
        "walk" => cues.push(cue("drums", 0.8)),
        "fight" => {
            push(c, mp::FIGHT);
            cues.extend([cue("bell", 1.0), cue("roar", 0.7)]);
        }
        "hit" => {
            if favour_of(c, a) <= HATED_AT {
                push(c, mp::HIT_HATED);
                cues.push(cue("boo", 0.45));
            } else {
                push(c, mp::HIT);
                if c.mood > 0.15 {
                    cues.push(cue("cheer", 0.25 + 0.3 * c.mood));
                }
            }
            fav(c, a, fp::HIT);
        }
        "crit" => {
            push(c, mp::CRIT);
            fav(c, a, fp::CRIT);
            c.hop_at = now;
            c.hop_amp = HOP_M;
            cues.extend([cue("gasp", 0.9), cue("roar", 0.6)]);
        }
        "knockdown" => {
            push(c, mp::KNOCKDOWN);
            fav(c, a, fp::KNOCKDOWN);
            cues.extend([cue("groan", 0.9), cue("roar", 0.55)]);
        }
        "comeback" => {
            push(c, mp::COMEBACK);
            fav(c, a, fp::COMEBACK);
            cues.push(cue("roar", 1.0));
        }
        "stall" => {
            push(c, mp::STALL);
            for (id, _) in c.favour.entries() {
                fav(c, Some(&id), fp::STALL);
            }
            cues.push(cue("boo", 0.8));
        }
        "flee" => {
            push(c, mp::FLEE);
            fav(c, a, fp::FLEE);
            cues.push(cue("boo", 0.85));
        }
        "yield" => {
            let early = share(a.unwrap_or("")) > YIELD_EARLY_SHARE;
            push(c, if early { mp::YIELD_EARLY } else { mp::YIELD });
            fav(c, a, if early { fp::YIELD_EARLY } else { fp::YIELD });
            cues.push(cue("boo", if early { 1.0 } else { 0.6 }));
        }
        "fall" => {
            push(c, mp::FALL);
            fav(c, a, fp::FALL);
            c.hop_at = now;
            c.hop_amp = HOP_M * 1.4;
            cues.extend([cue("groan", 0.7), cue("roar", 1.0)]);
        }
        "ringout" => {
            push(c, mp::RINGOUT);
            fav(c, a, fp::RINGOUT);
            cues.push(cue("roar", 0.8));
        }
        "timeout" => {
            push(c, mp::TIMEOUT);
            cues.extend([cue("bell", 1.0), cue("boo", 0.5)]);
        }
        "verdict" => cues.extend([cue("roar", 0.9), cue(if title { "title" } else { "fanfare" }, 1.0)]),
        "miss" => push(c, mp::MISS),
        _ => {}
    }
    cues
}

/// `darlingOf(c)`: the most favoured fighter at 0.25 or better, or `None`.
pub fn darling_of(c: &Crowd) -> Option<String> {
    let mut best = None;
    let mut v = 0.25;
    for (id, f) in c.favour.entries() {
        if f >= v {
            v = f;
            best = Some(id);
        }
    }
    best
}
/// `villainOf(c)`: the least favoured fighter at -0.25 or worse, or `None`.
pub fn villain_of(c: &Crowd) -> Option<String> {
    let mut worst = None;
    let mut v = -0.25;
    for (id, f) in c.favour.entries() {
        if f <= v {
            v = f;
            worst = Some(id);
        }
    }
    worst
}

/// `crowdBark(c, e, now, rng)`: the bark for an event, or `None` (none for it, or one too soon).
pub fn crowd_bark(c: &mut Crowd, e: &BoutEvent, now: f64, rng: &mut dyn FnMut() -> f64) -> Option<String> {
    if now - c.last_bark_at < BARK_GAP_MS {
        return None;
    }
    let lines: Option<&[&str]> = match e.k.as_str() {
        "hit" => {
            if favour_of(c, e.a.as_deref()) <= HATED_AT {
                Some(barks::HIT_HATED)
            } else if rng() < 0.35 {
                Some(barks::HIT)
            } else {
                None
            }
        }
        "crit" => Some(barks::CRIT),
        "knockdown" => Some(barks::KNOCKDOWN),
        "stall" => Some(barks::STALL),
        "flee" => Some(barks::FLEE),
        "comeback" => Some(barks::COMEBACK),
        "yield" => Some(barks::YIELD),
        "fall" => Some(barks::FALL),
        "ringout" => Some(barks::RINGOUT),
        "timeout" => Some(barks::TIMEOUT),
        "fight" => Some(if c.beasts { barks::BEAST } else { barks::ROAR }),
        _ => None,
    };
    let lines = lines.filter(|l| !l.is_empty())?;
    let darling = darling_of(c);
    let home = darling.as_deref().and_then(|d| c.homes.get(d)).filter(|h| !h.is_empty()).cloned();
    let line = if (e.k == "crit" || e.k == "comeback") && home.is_some() && rng() < 0.4 {
        text::chant(&home.unwrap_or_default())
    } else {
        let pool: Vec<&str> = if lines.len() > 1 {
            lines.iter().copied().filter(|l| *l != c.last_bark).collect()
        } else {
            lines.to_vec()
        };
        let i = ((rng() * pool.len() as f64).floor() as usize) % pool.len().max(1);
        pool.get(i).copied().unwrap_or("").to_string()
    };
    c.last_bark = line.clone();
    c.last_bark_at = now;
    Some(line)
}

/// `CROWD_MAX`.
pub const CROWD_MAX: i64 = 420;
/// `crowdCount({ kind, tier, champion, grand })`: how many stand in the tiers.
pub fn crowd_count(kind: &str, tier: f64, champion: bool, grand: bool) -> i64 {
    if grand {
        return CROWD_MAX;
    }
    let t = i64::from(super::ladder::to_i32(tier)).clamp(0, 9);
    let base = if kind == "exhibition" { 140 } else { 90 + t * 26 };
    CROWD_MAX.min(base + if champion { 90 } else { 0 })
}
/// `crowdFlipFps(mood)`: the gesturers' frames a second.
pub fn crowd_flip_fps(mood: f64) -> f64 {
    FLIP_FPS * (1.0 + jsmath::max(0.0, mood) * (FLIP_ROAR_X - 1.0))
}
/// `crowdHop(c, now)`: the tiers' hop now, metres.
pub fn crowd_hop(c: &Crowd, now: f64) -> f64 {
    let t = now - c.hop_at;
    if !(0.0..HOP_MS).contains(&t) {
        return 0.0;
    }
    c.hop_amp * jsmath::sin(std::f64::consts::PI * (t / HOP_MS))
}
/// What is thrown at the verdict.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Throws {
    /// Flowers for a winner it likes.
    pub flowers: i64,
    /// Refuse for one it does not, and for the beaten villain.
    pub refuse: i64,
}
/// `verdictThrows(c, winnerIds, loserIds)`.
pub fn verdict_throws(c: &Crowd, winners: &[String], losers: &[String]) -> Throws {
    let loud = 0.5 + 0f64.max(c.mood);
    let sum = |ids: &[String]| ids.iter().fold(0.0, |s, id| s + c.favour.get(id).copied().unwrap_or(0.0));
    let fw = sum(winners) / (winners.len().max(1)) as f64;
    let fl = sum(losers) / (losers.len().max(1)) as f64;
    let flowers = if winners.is_empty() { 0.0 } else { super::js::round(0f64.max(0.4 + fw) * 10.0 * loud) };
    let refuse = super::js::round(0f64.max(-fw) * 10.0 * loud + 0f64.max(-fl) * 6.0 * loud);
    Throws { flowers: (flowers.min(16.0)) as i64, refuse: (refuse.min(16.0)) as i64 }
}
/// `THROWN_FLOWERS`: TEXTURE.254's flowers.
pub const THROWN_FLOWERS: [[i64; 2]; 5] = [[254, 26], [254, 27], [254, 11], [254, 12], [254, 29]];
/// `THROWN_REFUSE`: TEXTURE.254's teeth and bones.
pub const THROWN_REFUSE: [[i64; 2]; 3] = [[254, 57], [254, 58], [254, 59]];

/// `CROWD_PEOPLE.gesturer`.
pub const GESTURER: &[[i64; 2]] = &[[182, 0]];
/// `CROWD_PEOPLE.entertainers`.
pub const ENTERTAINERS: &[[i64; 2]] = &[[182, 47], [182, 48], [182, 49], [182, 50], [182, 51], [182, 52], [182, 53]];
/// `CROWD_PEOPLE.courtiers`.
pub const COURTIERS: &[[i64; 2]] = &[[180, 1], [180, 2], [180, 3]];
/// `CROWD_PEOPLE.nobles`.
pub const NOBLES: &[[i64; 2]] =
    &[[183, 0], [183, 1], [183, 4], [185, 0], [185, 1], [185, 5], [185, 6], [185, 7], [185, 8]];
/// `CROWD_PEOPLE.commoners`.
pub const COMMONERS: &[[i64; 2]] = &[
    [182, 1],
    [182, 2],
    [182, 3],
    [182, 4],
    [182, 5],
    [182, 6],
    [182, 7],
    [182, 8],
    [182, 9],
    [182, 10],
    [182, 11],
    [182, 12],
    [182, 13],
    [182, 14],
    [182, 15],
    [182, 16],
    [182, 17],
    [182, 18],
    [182, 19],
    [182, 20],
    [184, 0],
    [184, 1],
    [184, 2],
    [184, 3],
    [184, 4],
    [184, 5],
    [184, 6],
    [184, 7],
];

/// `CROWD_WASH`: the wash each banner gives its half of the tiers, [r, g, b].
pub fn crowd_wash(banner: &str) -> Option<[f64; 3]> {
    match banner {
        "red" => Some([1.0, 0.8, 0.74]),
        "blue" => Some([0.78, 0.86, 1.0]),
        _ => None,
    }
}
/// `crowdHalfOf(x)`: 0 the west half, 1 the east.
pub fn crowd_half_of(x: f64) -> i64 {
    if x < 0.0 {
        0
    } else {
        1
    }
}
/// A fighter and its side, for the halves.
#[derive(Clone, Debug, Deserialize)]
pub struct SideOf {
    /// Its id.
    pub id: String,
    /// Its side.
    pub side: f64,
}
/// `crowdHalves(fighters, teams)`: each half's banner, `[west, east]`.
pub fn crowd_halves(fighters: &[SideOf], teams: &dyn Fn(&str) -> Option<String>) -> [Option<String>; 2] {
    let mut out: [Option<String>; 2] = [None, None];
    for f in fighters {
        let b = teams(&f.id);
        if (f.side == 0.0 || f.side == 1.0) && out[f.side as usize].is_none() {
            if let Some(b) = b.filter(|b| b == "red" || b == "blue") {
                out[f.side as usize] = Some(b);
            }
        }
    }
    out
}

/// A seat in the tiers.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[allow(missing_docs)]
pub struct Seat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    #[serde(default)]
    pub best: bool,
}
/// A seat with who sits in it.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[allow(missing_docs)]
pub struct SeatPerson {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub best: bool,
    pub archive: i64,
    pub record: i64,
    pub phase: f64,
}
/// `seatPeople(seats, rng)`: who sits where.
pub fn seat_people(seats: &[Seat], rng: &mut dyn FnMut() -> f64) -> Vec<SeatPerson> {
    seats
        .iter()
        .map(|s| {
            let r = rng();
            let list = if s.best && r < 0.55 {
                if r < 0.25 {
                    COURTIERS
                } else {
                    NOBLES
                }
            } else if r < 0.34 {
                GESTURER
            } else if r < 0.42 {
                ENTERTAINERS
            } else {
                COMMONERS
            };
            let i = ((rng() * list.len() as f64).floor() as usize) % list.len();
            let [archive, record] = list[i];
            SeatPerson { x: s.x, y: s.y, z: s.z, best: s.best, archive, record, phase: rng() }
        })
        .collect()
}
