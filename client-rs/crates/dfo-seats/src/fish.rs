//! Fishing with the net: the act (`src/systems/fishAct.js` - wind, fly, wait, tug, haul) and the cast's rules in the
//! streaming world (`src/scenes/fishHost.js`: where the cast stands, whether it is over water, which school it lands
//! in, the prompt's plan and the haul's words). The service counts the haul (professions.js netOf) off the act's
//! report; the client plays the act and shows it.

use dfo_motor::jsmath::{atan2, hypot2};

use crate::js::{clamp, max, min, num_str};

/// `src/net/professionLaw.js` FISH_ACT.
pub mod act {
    pub const WIND_MIN_S: f64 = 0.3;
    pub const WIND_MAX_S: f64 = 1.5;
    pub const THROW_MIN_M: f64 = 3.0;
    pub const THROW_MAX_M: f64 = 12.0;
    pub const WAIT_MIN_S: f64 = 5.0;
    pub const WAIT_MAX_S: f64 = 30.0;
    pub const TUG_S: f64 = 0.6;
    pub const ANGLER: f64 = 1.4;
    pub const BAND_LO: f64 = 0.2;
    pub const BAND_HI: f64 = 0.3;
    pub const HAUL_S: f64 = 20.0;
    pub const SLIP_S: f64 = 2.0;
    pub const FILL_S: f64 = 6.0;
    pub const RISE: f64 = 0.9;
    pub const FALL: f64 = 0.7;
    pub const DRIFT: f64 = 0.35;
}
/// `src/net/professionLaw.js` PROF_RANK_MAX.
pub const PROF_RANK_MAX: f64 = 100.0;
/// `fishBand`: the tension band's width at a rank - 20% at Novice, 30% at Master.
pub fn fish_band(rank: f64) -> f64 {
    act::BAND_LO + (act::BAND_HI - act::BAND_LO) * clamp(rank / PROF_RANK_MAX, 0.0, 1.0)
}
/// `tugWindow`: the tug's window, seconds (an Angler's +40%).
pub fn tug_window(angler: bool) -> f64 {
    act::TUG_S * if angler { act::ANGLER } else { 1.0 }
}
/// `waitMult`: the first and last daylight hours halve the wait, a storm doubles it.
pub fn wait_mult(hour: f64, storm: bool) -> f64 {
    (if hour == 7.0 || hour == 17.0 { 0.5 } else { 1.0 }) * if storm { 2.0 } else { 1.0 }
}
/// `throwM`: the throw for a wind held `s` seconds - 3 m at 0.3 s, 12 m at 1.5 s.
pub fn throw_m(s: f64) -> f64 {
    let t = clamp((s - act::WIND_MIN_S) / (act::WIND_MAX_S - act::WIND_MIN_S), 0.0, 1.0);
    act::THROW_MIN_M + t * (act::THROW_MAX_M - act::THROW_MIN_M)
}

/// `FLY_S`: the net's time in the air.
pub const FLY_S: f64 = 0.6;
/// `WIND_HOLD_S`: a wind held past this is thrown at its longest.
pub const WIND_HOLD_S: f64 = 4.0;

/// The act's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FishPhase {
    Wind,
    Fly,
    Wait,
    Tug,
    Haul,
}
impl FishPhase {
    /// The phase's name as the meter reads it.
    pub fn word(self) -> &'static str {
        match self {
            FishPhase::Wind => "wind",
            FishPhase::Fly => "fly",
            FishPhase::Wait => "wait",
            FishPhase::Tug => "tug",
            FishPhase::Haul => "haul",
        }
    }
}
/// Why a net came in plain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FishWhy {
    Missed,
    Slipped,
    Slow,
}
impl FishWhy {
    pub fn word(self) -> &'static str {
        match self {
            FishWhy::Missed => "missed",
            FishWhy::Slipped => "slipped",
            FishWhy::Slow => "slow",
        }
    }
}
/// What the act is made with (`createFishAct`'s options).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FishActOpts {
    pub rank: f64,
    /// The attribute band's widening (professionLaw actBand).
    pub band: f64,
    pub angler: bool,
    /// The game clock's hour at the cast.
    pub hour: f64,
    pub storm: bool,
    /// Gentle acts: no moment at all.
    pub gentle: bool,
    /// The Firmament's patient line (src/systems/firmamentLive.js firmActMult('fishing')).
    pub firm: f64,
}
impl Default for FishActOpts {
    fn default() -> Self {
        FishActOpts { rank: 0.0, band: 1.0, angler: false, hour: 12.0, storm: false, gentle: false, firm: 1.0 }
    }
}
/// The act's state, as the meter reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct FishState {
    pub phase: FishPhase,
    pub t: f64,
    pub done: bool,
    pub cancelled: bool,
    pub wind: f64,
    pub wind_s: f64,
    pub throw_m: f64,
    pub wait_s: f64,
    pub wait_left: f64,
    pub tug_s: f64,
    pub tug_left: f64,
    pub tugged: bool,
    pub weight: f64,
    pub speed: f64,
    pub band_at: f64,
    pub band_w: f64,
    pub fill: f64,
    pub slip: f64,
    pub haul_s: f64,
    pub slipped: bool,
    /// The school the cast landed in.
    pub school: Option<u8>,
    pub was_held: bool,
    pub clean: bool,
    pub why: Option<FishWhy>,
}
/// The report a finished act's harvest carries.
#[derive(Debug, Clone, PartialEq)]
pub struct FishReport {
    pub clean: bool,
    pub tugged: bool,
    pub slipped: bool,
    pub why: Option<FishWhy>,
    pub school: Option<u8>,
    pub throw_m: f64,
}

/// `createFishAct`: the net's act. `rng` the act's draws (the wait, the weight's drift); `school_at(m)` which of the
/// day's schools a cast of `m` metres lands in.
pub struct FishAct {
    pub state: FishState,
    width: f64,
    gentle: bool,
    hour: f64,
    storm: bool,
    rng: Box<dyn FnMut() -> f64>,
    school_at: Option<Box<dyn Fn(f64) -> Option<u8>>>,
}
impl FishAct {
    pub fn new(
        o: FishActOpts,
        rng: Box<dyn FnMut() -> f64>,
        school_at: Option<Box<dyn Fn(f64) -> Option<u8>>>,
    ) -> Self {
        let width = min(0.9, fish_band(o.rank) * o.band);
        FishAct {
            state: FishState {
                phase: FishPhase::Wind,
                t: 0.0,
                done: false,
                cancelled: false,
                wind: 0.0,
                wind_s: 0.0,
                throw_m: 0.0,
                wait_s: 0.0,
                wait_left: 0.0,
                tug_s: tug_window(o.angler) * o.firm * o.band,
                tug_left: 0.0,
                tugged: false,
                weight: 0.5,
                speed: 0.0,
                band_at: 0.2,
                band_w: width,
                fill: 0.0,
                slip: 0.0,
                haul_s: 0.0,
                slipped: false,
                school: None,
                was_held: true,
                clean: false,
                why: None,
            },
            width,
            gentle: o.gentle,
            hour: o.hour,
            storm: o.storm,
            rng,
            school_at,
        }
    }
    fn land(&mut self, clean: bool, why: Option<FishWhy>) {
        self.state.done = true;
        self.state.clean = clean;
        self.state.why = why;
    }
    /// How far the act has come, 0 to 1 - the phase's own share.
    pub fn progress(&self) -> f64 {
        let s = &self.state;
        match s.phase {
            FishPhase::Wind => s.wind,
            FishPhase::Wait if s.wait_s != 0.0 => 1.0 - s.wait_left / s.wait_s,
            FishPhase::Tug if s.tug_s != 0.0 => 1.0 - s.tug_left / s.tug_s,
            FishPhase::Haul => s.fill,
            _ => 0.0,
        }
    }
    /// One frame: `held` Interact held, `attack` pressed this frame. Answers whether the floats dipped this frame (the
    /// host's buzz).
    pub fn tick(&mut self, dt: f64, held: bool, attack: bool) -> bool {
        if self.state.done || self.state.cancelled {
            return false;
        }
        let step = clamp(crate::js::or_zero(dt), 0.0, 0.25);
        let pressed = attack || (held && !self.state.was_held);
        self.state.was_held = held;
        let st = &mut self.state;
        match st.phase {
            FishPhase::Wind => {
                if held && st.wind_s < WIND_HOLD_S {
                    st.wind_s += step;
                    st.wind = clamp((st.wind_s - act::WIND_MIN_S) / (act::WIND_MAX_S - act::WIND_MIN_S), 0.0, 1.0);
                } else {
                    st.throw_m = throw_m(st.wind_s);
                    st.school = self.school_at.as_ref().and_then(|f| f(st.throw_m));
                    st.phase = FishPhase::Fly;
                    st.t = 0.0;
                }
                false
            }
            FishPhase::Fly => {
                st.t += step;
                if st.t >= FLY_S {
                    st.phase = FishPhase::Wait;
                    let r = (self.rng)();
                    let st = &mut self.state;
                    st.wait_s =
                        (act::WAIT_MIN_S + r * (act::WAIT_MAX_S - act::WAIT_MIN_S)) * wait_mult(self.hour, self.storm);
                    st.wait_left = st.wait_s;
                }
                false
            }
            FishPhase::Wait => {
                st.wait_left -= step;
                if st.wait_left <= 0.0 {
                    if self.gentle {
                        self.land(false, None);
                        return false;
                    }
                    st.phase = FishPhase::Tug;
                    st.tug_left = st.tug_s;
                    return true;
                }
                false
            }
            FishPhase::Tug => {
                if pressed {
                    st.tugged = true;
                    st.phase = FishPhase::Haul;
                    st.band_at = max(0.0, st.weight - self.width / 2.0);
                    return false;
                }
                st.tug_left -= step;
                if st.tug_left <= 0.0 {
                    self.land(false, Some(FishWhy::Missed));
                }
                false
            }
            FishPhase::Haul => {
                st.haul_s += step;
                let r = (self.rng)();
                let width = self.width;
                let st = &mut self.state;
                st.speed += (r * 2.0 - 1.0) * act::DRIFT * 4.0 * step;
                st.speed = clamp(st.speed, -act::DRIFT, act::DRIFT);
                st.weight += st.speed * step;
                if st.weight < 0.0 {
                    st.weight = 0.0;
                    st.speed = st.speed.abs();
                }
                if st.weight > 1.0 {
                    st.weight = 1.0;
                    st.speed = -st.speed.abs();
                }
                st.band_at += (if held { act::RISE } else { -act::FALL }) * step;
                st.band_at = clamp(st.band_at, 0.0, 1.0 - width);
                let inside = st.weight >= st.band_at && st.weight <= st.band_at + width;
                if inside {
                    st.fill = min(1.0, st.fill + step / act::FILL_S);
                } else {
                    st.slip = min(1.0, st.slip + step / act::SLIP_S);
                }
                if st.fill >= 1.0 {
                    self.land(true, None);
                } else if st.slip >= 1.0 {
                    st.slipped = true;
                    self.land(false, Some(FishWhy::Slipped));
                } else if st.haul_s >= act::HAUL_S {
                    self.land(false, Some(FishWhy::Slow));
                }
                false
            }
        }
    }
    /// Esc: the act ends with nothing lost.
    pub fn cancel(&mut self) {
        if !self.state.done {
            self.state.cancelled = true;
        }
    }
    /// The report a finished act's harvest carries, or None before the end or after a cancel.
    pub fn report(&self) -> Option<FishReport> {
        let s = &self.state;
        if !s.done || s.cancelled {
            return None;
        }
        Some(FishReport {
            clean: !self.gentle && s.clean,
            tugged: s.tugged,
            slipped: s.slipped,
            why: s.why,
            school: s.school,
            throw_m: dfo_items::js::round(s.throw_m * 10.0) / 10.0,
        })
    }
}

/// `CAST_AHEAD_M`, `CAST_REACH_M`, `CAST_RISE_M`, `CAST_OVER_WATER_M`.
pub const CAST_AHEAD_M: f64 = 3.0;
pub const CAST_REACH_M: f64 = 6.0;
pub const CAST_RISE_M: f64 = 4.5;
pub const CAST_OVER_WATER_M: f64 = 5.5;
/// `castOverWater`: the cast's point stands too high over the water's surface under it (None unknown, not refused).
pub fn cast_over_water(at: [f64; 3], surface_y: Option<f64>) -> bool {
    surface_y.is_some_and(|y| y.is_finite() && at[1] - y > CAST_OVER_WATER_M)
}
/// `SCHOOL_SAID_M`, `SCHOOL_FLATS`, `SCHOOL_SCALE`, `SCHOOL_MARK`, `SCHOOL_PICTURE`.
pub const SCHOOL_SAID_M: f64 = 40.0;
pub const SCHOOL_FLATS: usize = 3;
pub const SCHOOL_SCALE: f64 = 0.5;
pub const SCHOOL_MARK: (f64, f64) = (4.4, 0.8);
pub const SCHOOL_PICTURE: (u32, u32) = (211, 9);
/// `src/net/nodeLaw.js` SCHOOL_R: a cast within this of a school is its haul.
pub const SCHOOL_R: f64 = 10.0;
/// `NET_WHERE_WORDS`: the net's words where the ground refuses the cast.
pub fn net_where_words(w: &str) -> Option<&'static str> {
    match w {
        "inside" => Some("not in here"),
        "town" => Some("not in a settlement"),
        _ => None,
    }
}
/// `NET_TIRED_SHARE`, `NET_TIRED_WORDS`.
pub const NET_TIRED_SHARE: f64 = 0.25;
pub const NET_TIRED_WORDS: &str = "too tired to fish in the water: get out and rest";
/// `tooTiredForTheWater`: a swimmer on the last quarter of the fatigue pool.
pub fn too_tired_for_the_water(swimming: bool, fatigue: f64, max_fatigue: f64) -> bool {
    swimming && fatigue < max_fatigue * NET_TIRED_SHARE
}
/// `haulId`: twelve hex digits for a haul's key.
pub fn haul_id(mut rand: impl FnMut() -> f64) -> String {
    (0..12).map(|_| char::from_digit((rand() * 16.0).floor() as u32, 16).unwrap_or('0')).collect()
}
/// `src/net/nodeLaw.js` haulKey: `haul:<x>:<y>:<day>:<id>`.
pub fn haul_key(x: f64, y: f64, day: f64, id: &str) -> String {
    format!("haul:{}:{}:{}:{id}", num_str(x), num_str(y), num_str(day))
}
/// What E does at the water (`fishPlan`): its verb, what is missing or the rank's words, and whether it is ready.
#[derive(Debug, Clone, PartialEq)]
pub struct FishPlan {
    pub harvest: &'static str,
    pub verb: &'static str,
    pub rest: String,
    pub ready: bool,
}
/// `fishPlan`. `fish_label2` Raw Fish's name for two (materialCountLabel(FISH_KEY, 2)).
#[allow(clippy::too_many_arguments)]
pub fn fish_plan(
    taken: bool,
    counting: bool,
    rank: f64,
    stores_full: bool,
    place: Option<&str>,
    school: &str,
    full_words: &str,
    fish_label2: &str,
) -> FishPlan {
    let plan = |rest: String, ready: bool| FishPlan { harvest: "fish", verb: "Cast the net", rest, ready };
    if taken || counting {
        return plan("being counted".into(), false);
    }
    if let Some(w) = place.filter(|w| !w.is_empty()) {
        return plan(w.into(), false);
    }
    if stores_full {
        return plan(format!("{full_words} - {fish_label2}"), false);
    }
    let s = if school.is_empty() { String::new() } else { format!(" - {school}") };
    plan(format!("Fishing {}{s}", num_str(rank)), true)
}
/// `castAt`: where the cast stands for an eye - CAST_AHEAD_M ahead along the look's bearing, at the height the look
/// crosses there, held within CAST_RISE_M of the eye.
pub fn cast_at(pos: [f64; 3], dir: [f64; 3]) -> [f64; 3] {
    let l = hypot2(dir[0], dir[2]);
    if l.is_nan() || l <= 1e-6 {
        return [pos[0], pos[1] + if dir[1] > 0.0 { CAST_RISE_M } else { -CAST_RISE_M }, pos[2]];
    }
    let rise = clamp((dir[1] / l) * CAST_AHEAD_M, -CAST_RISE_M, CAST_RISE_M);
    [pos[0] + (dir[0] / l) * CAST_AHEAD_M, pos[1] + rise, pos[2] + (dir[2] / l) * CAST_AHEAD_M]
}
/// `src/systems/compassWords.js` COMPASS_WORDS.
pub const COMPASS_WORDS: [&str; 8] =
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];
/// `bearingWord` (`sceneCompassWord`): a bearing's word, scene XZ (+x east, +z north).
pub fn bearing_word(dx: f64, dz: f64) -> &'static str {
    let r = dfo_items::js::round((atan2(dx, dz) * 180.0) / std::f64::consts::PI / 45.0);
    COMPASS_WORDS[(((r % 8.0) + 8.0) % 8.0) as usize]
}
/// A school where it stands now (scene XZ) and which of the day's two it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SchoolPlace {
    pub k: u8,
    pub x: f64,
    pub z: f64,
}
/// `schoolAt`: which school a cast of `m` metres along the look lands in.
pub fn school_at(pos: [f64; 3], dir: [f64; 3], m: f64, schools: &[SchoolPlace]) -> Option<u8> {
    let l = hypot2(dir[0], dir[2]);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    let at = [pos[0] + (dir[0] / l) * m, pos[2] + (dir[2] / l) * m];
    schools.iter().find(|s| hypot2(s.x - at[0], s.z - at[1]) <= SCHOOL_R).map(|s| s.k)
}
/// `schoolWords`: where a school rises near the angler, in words, or ''.
pub fn school_words(feet: [f64; 3], schools: &[SchoolPlace]) -> String {
    let mut best: Option<&SchoolPlace> = None;
    let mut best_d = SCHOOL_SAID_M;
    for s in schools {
        let d = hypot2(s.x - feet[0], s.z - feet[2]);
        if d <= best_d {
            best_d = d;
            best = Some(s);
        }
    }
    match best {
        Some(s) => format!(
            "a school rises {} m {}",
            num_str(dfo_items::js::round(best_d)),
            bearing_word(s.x - feet[0], s.z - feet[2])
        ),
        None => String::new(),
    }
}
/// A school's flats' centres (`goneFlatsOf`): its three a metre apart about its first fish.
pub fn school_flat_centres(local: [f64; 3], k: u8) -> Vec<[f64; 3]> {
    (0..SCHOOL_FLATS)
        .map(|i| {
            let (i, a) = (i as f64, i as f64 * 2.1 + k as f64);
            [local[0] + dfo_motor::jsmath::cos(a) * i, local[1] + 0.3, local[2] + dfo_motor::jsmath::sin(a) * i]
        })
        .collect()
}
/// `actNote`: the toast's words for a finished act's report.
pub fn act_note(rep: Option<&FishReport>) -> &'static str {
    match rep {
        None => "",
        Some(r) if r.clean => " (a full net)",
        Some(r) => match r.why {
            Some(FishWhy::Missed) => " (the tug missed: a plain haul)",
            Some(FishWhy::Slipped) => " (the net slipped: a plain haul)",
            Some(FishWhy::Slow) => " (hauled in slowly: a plain haul)",
            None => "",
        },
    }
}
/// `src/net/professionLaw.js` FISH_KEY and PEARL's key.
pub const FISH_KEY: &str = "food:fish";
pub const PEARL_KEY: &str = "gem:pearl";
/// A haul's goods as the service answers them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HaulGoods {
    pub qty: f64,
    pub gem: Option<String>,
    pub extra: Option<String>,
    pub extra_qty: f64,
}
/// `haulLine`: a haul's goods in one line - "+2 Largemouth Bass, as Raw Fish, a Pearl and Slaughterfish Scales to your
/// Stores". `species` the species' item name; `label(key, n)` a material's name for a count; `where_` the bag's words.
pub fn haul_line(d: &HaulGoods, species: Option<&str>, label: impl Fn(&str, f64) -> String, where_: &str) -> String {
    let n = if crate::js::or_zero(d.qty) == 0.0 { 1.0 } else { d.qty };
    let fish = match species {
        Some(s) => format!("{} {s}, as {}", num_str(n), label(FISH_KEY, n)),
        None => format!("{} {}", num_str(n), label(FISH_KEY, n)),
    };
    let mut goods = vec![fish];
    if let Some(g) = d.gem.as_deref().filter(|g| !g.is_empty()) {
        goods.push(if g == PEARL_KEY { "a Pearl".into() } else { format!("a {}", label(g, 1.0)) });
    }
    if let Some(e) = d.extra.as_deref().filter(|e| !e.is_empty()) {
        goods.push(label(e, if crate::js::or_zero(d.extra_qty) == 0.0 { 1.0 } else { d.extra_qty }));
    }
    let said = if goods.len() > 1 {
        let last = goods.pop().unwrap_or_default();
        format!("{} and {last}", goods.join(", "))
    } else {
        goods.pop().unwrap_or_default()
    };
    format!("+{said} {where_}")
}
