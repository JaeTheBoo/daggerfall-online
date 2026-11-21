//! The gate's omen on this screen: the lines said at its moments, the map's mark and card, the sky it burns, and
//! where it stands. Ports `src/systems/gate/gateOmen.js`; `GateOmen` is `createGateOmen`, its host's hooks a trait.

use dfo_motor::jsmath;

use super::law::{
    countdown_text, countdown_words, gate_at, gate_base_minute, gate_boss_of, gate_countdown, gate_marked,
    gate_mods_of, gate_phase, gate_portents_of, gate_stands, marks_line, portents_line, rise_line, wrath_line,
    GateBoss, GateTimes, GATE_COLLAPSE_MS, GATE_OPEN_MINUTE, GATE_SEAL_MINUTE, GATE_WRATH_MINUTE, PIXEL_M,
};
use super::mods::{gate_mods_words, gate_portents_words, Word};
use super::rite::{cage_stands, RITE_OMEN_LINE};
use super::site::{GateSite, GATE_TOWN_MAX_PX};
use crate::js::JsMath;

/// `omenTimeLine`: where, and when it opens - local time.
pub fn omen_time_line(place: &str, at: &str) -> String {
    format!("The sky burns near {place}. Dagon's faithful open a breach at {at} your time.")
}
/// `openTimeLine`.
pub fn open_time_line(near: &str, at: &str) -> String {
    format!("Dagon's Breach near {near} is open. The Covenant seals it at {at} your time.")
}
/// `sealTimeLine`.
pub fn seal_time_line(near: &str, at: &str) -> String {
    format!("The Covenant has sealed Dagon's Breach near {near}. It collapses at {at} your time.")
}
/// A map mark's ring (map pixels).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
}
/// `insideGateRing`: is map pixel (px, py) within the ring, give or take `slack`?
pub fn inside_gate_ring(mark: Option<&Ring>, px: f64, py: f64, slack: f64) -> bool {
    mark.is_some_and(|m| jsmath::hypot2(px + 0.5 - m.cx, py + 0.5 - m.cy) <= m.r + slack)
}
/// `gateSceneXZ`: the gate's spot in the scene's x/z - the pixel's translation `t` plus the spot.
pub fn gate_scene_xz(spot: [f64; 2], t: [f64; 3]) -> [f64; 2] {
    [t[0] + spot[0], t[2] + spot[1]]
}
/// `riteOmenLine`.
pub fn rite_omen_line() -> &'static str {
    RITE_OMEN_LINE
}

pub const GATE_SKY_KINDLE: f64 = 0.35;
pub const GATE_SKY_KINDLE_MS: f64 = 30_000.0;
pub const GATE_SKY_OMEN: f64 = 0.6;
pub const GATE_SKY_RISEN: f64 = 0.85;
/// `GATE_SKY_FULL_M`: `ceil((GATE_TOWN_MAX_PX + 1) * PIXEL_M)`.
pub fn gate_sky_full_m() -> f64 {
    ((GATE_TOWN_MAX_PX as f64 + 1.0) * PIXEL_M).ceil()
}
pub const GATE_SKY_EDGE_M: f64 = 12_000.0;
/// The gate's storm: its schedule's salt and its reach round the gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StormRing {
    pub salt: u32,
    pub near: f64,
    pub split: f64,
    pub far: f64,
    pub near_share: f64,
}
/// `GATE_STORM_RING`.
pub const GATE_STORM_RING: StormRing =
    StormRing { salt: 0x6a7e_5b1d, near: 120.0, split: 1400.0, far: 4500.0, near_share: 0.55 };

fn smooth01(x: f64) -> f64 {
    let k = 0f64.js_max(1f64.js_min(x));
    k * k * (3.0 - 2.0 * k)
}
/// `gateSkyPhaseWeight`: how much the sky burns over a gate at `now`, 0..1.
pub fn gate_sky_phase_weight(t: Option<&GateTimes>, now: f64, fell_at: Option<f64>) -> f64 {
    let Some(t) = t else { return 0.0 };
    if !now.is_finite() || now < t.omen_at {
        return 0.0;
    }
    if now < t.rise_at {
        return GATE_SKY_KINDLE * smooth01((now - t.omen_at) / GATE_SKY_KINDLE_MS)
            + (GATE_SKY_OMEN - GATE_SKY_KINDLE) * smooth01((now - t.omen_at) / (t.rise_at - t.omen_at));
    }
    if now < t.open_at {
        return GATE_SKY_OMEN
            + (GATE_SKY_RISEN - GATE_SKY_OMEN) * smooth01((now - t.rise_at) / (t.open_at - t.rise_at));
    }
    let end = match fell_at.filter(|f| f.is_finite()) {
        Some(f) if f >= t.open_at => f.js_min(t.wrath_at),
        _ => t.wrath_at,
    };
    let whole = GATE_SKY_RISEN + (1.0 - GATE_SKY_RISEN) * smooth01((now - t.open_at) / GATE_SKY_KINDLE_MS);
    if now < end {
        return whole;
    }
    whole * (1.0 - smooth01((now - end) / GATE_COLLAPSE_MS))
}
/// `gateSkyNear`: how much of a gate's sky reaches an eye `dist_m` off.
pub fn gate_sky_near(dist_m: f64) -> f64 {
    if !dist_m.is_finite() {
        return 0.0;
    }
    let full = gate_sky_full_m();
    1.0 - smooth01((dist_m - full) / (GATE_SKY_EDGE_M - full))
}
/// `gateSkyWeight`.
pub fn gate_sky_weight(t: Option<&GateTimes>, now: f64, fell_at: Option<f64>, dist_m: f64) -> f64 {
    gate_sky_phase_weight(t, now, fell_at) * gate_sky_near(dist_m)
}
/// How long past the seal its line waits for the night's word.
pub const SEAL_SAY_HOLD_MS: f64 = 6_000.0;

fn and_list(top: &[&str]) -> String {
    if top.len() > 1 {
        format!("{} and {}", top[..top.len() - 1].join(", "), top[top.len() - 1])
    } else {
        top.first().map_or(String::new(), |s| (*s).to_string())
    }
}
/// `fellLine`: the kill, said to everyone online. `near` `None` (or empty) for "in the wilds".
pub fn fell_line(near: Option<&str>, boss: &str, top: Option<&[&str]>) -> String {
    let at = match near.filter(|n| !n.is_empty()) {
        Some(n) => format!("near {n}"),
        None => "in the wilds".to_string(),
    };
    let by = match top.filter(|t| !t.is_empty()) {
        Some(t) => format!(", struck down by {}", and_list(t)),
        None => String::new(),
    };
    format!("{boss} has fallen at Dagon's Breach {at}{by}. The breach collapses.")
}
/// `courtFellLine`: a court's kill, by its number (the first is 1). English.
pub fn court_fell_line(near: Option<&str>, boss: &str, top: Option<&[&str]>, c: f64) -> String {
    let court = crate::js::num_str(c + 1.0);
    let by = match top.filter(|t| !t.is_empty()) {
        Some(t) => format!(", struck down by {}", t.join(", ")),
        None => String::new(),
    };
    match near.filter(|n| !n.is_empty()) {
        Some(n) => format!("{boss} has fallen in court {court} of Dagon's Breach near {n}{by}."),
        None => format!("{boss} has fallen in court {court} of Dagon's Breach in the wilds{by}."),
    }
}

/// A map card: its title and lines.
#[derive(Debug, Clone, PartialEq)]
pub struct Tip {
    pub title: &'static str,
    pub lines: Vec<String>,
}
fn marks_line_of(day: f64) -> String {
    let marks = gate_mods_words(Some(gate_mods_of(day)));
    let mut c = marks.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
/// `gateTip`: the gate's card on the held map. `place` the site's, `phase` the gate's, `fell` the kill's word.
pub fn gate_tip(
    place: &str,
    phase: &str,
    day: f64,
    cd: Option<&super::law::Countdown>,
    fell: Option<f64>,
    boss: &GateBoss,
) -> Tip {
    let when = match cd {
        Some(cd) if cd.to == "open" => Some(format!("Opens in {}", countdown_text(cd.ms))),
        Some(cd) if cd.to == "seal" => Some(format!("Open. Seals in {}", countdown_text(cd.ms))),
        Some(cd) => Some(format!("Sealed. Collapses in {}", countdown_text(cd.ms))),
        None if phase == "collapsing" => Some("Collapsing".to_string()),
        None => None,
    };
    let pt_ids = gate_portents_of(day);
    let words: Option<Vec<Word>> = pt_ids.as_ref().map(|v| v.iter().map(|s| Word::Str(s)).collect());
    let pt = gate_portents_words(words.as_deref().map(Some));
    let mut lines = vec![format!("Near {place}")];
    lines.extend(when);
    if fell.is_some_and(f64::is_finite) {
        lines.push(format!("{} has fallen", boss.name));
    } else {
        lines.push(format!("{}, {}", boss.name, boss.title));
        lines.push(marks_line_of(day));
        if !pt.is_empty() {
            lines.push(pt);
        }
    }
    Tip { title: "Dagon's Breach", lines }
}

/// How long the omen holds its peace once its host is ready.
pub const OMEN_SETTLE_MS: f64 = 1500.0;

/// What the omen's host gives it: the relay's clock, the day's site, the chat, and the words it waits on.
pub trait OmenHost {
    fn now(&self) -> f64;
    /// The day's site, or `None` when there is no map data.
    fn site(&mut self, day: f64) -> Option<GateSite>;
    /// A line said to every screen, with its gate's number.
    fn say(&mut self, text: &str, day: f64);
    /// The local time a classic minute falls at on this machine ("14:32").
    fn local_time(&self, _classic_minutes: f64) -> Option<String> {
        None
    }
    /// The relay's word of the kill.
    fn fell_at(&self, _day: f64) -> Option<f64> {
        None
    }
    /// Whether the host knows the relay's clock and has heard the hub.
    fn ready(&self) -> bool {
        true
    }
    fn rite_broken(&self, _day: f64, _site: &GateSite) -> bool {
        false
    }
    fn rite_ready(&self) -> bool {
        true
    }
}

/// The gate as the last frame saw it.
#[derive(Debug, Clone, PartialEq)]
pub struct OmenCurrent {
    pub t: GateTimes,
    pub phase: &'static str,
    pub site: Option<GateSite>,
}
/// The map's mark while the omen stands.
#[derive(Debug, Clone, PartialEq)]
pub struct MapMark {
    pub day: f64,
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub label: String,
    pub phase: &'static str,
    pub tip: Tip,
}
/// Where the gate stands while it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
    pub day: f64,
    pub px: f64,
    pub py: f64,
    pub spot: [f64; 2],
    pub phase: &'static str,
    pub t: GateTimes,
    pub fell_at: Option<f64>,
    pub near: String,
}
/// The sky a gate burns over an eye.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    pub weight: f64,
    pub x: f64,
    pub z: f64,
}

const LINE_ORDER: [&str; 5] = ["omen", "rise", "open", "seal", "wrath"];
fn says(phase: &str) -> Option<&'static str> {
    match phase {
        "omen" => Some("omen"),
        "rising" | "sealed" => Some("rise"),
        "open" => Some("open"),
        "closed" => Some("seal"),
        "collapsing" => Some("wrath"),
        _ => None,
    }
}

/// `createGateOmen`: one lane's omen.
#[derive(Debug, Clone)]
pub struct GateOmen {
    settle_ms: f64,
    lane: f64,
    said_day: Option<f64>,
    said_rank: i32,
    marks_day: Option<f64>,
    rite_day: Option<f64>,
    ready_at: Option<f64>,
    settled: bool,
    cache: Option<(f64, Option<GateSite>)>,
    current: Option<OmenCurrent>,
}

impl GateOmen {
    /// `settle_ms` how long past ready the omen holds (OMEN_SETTLE_MS in the game); `lane` the theatre's.
    pub fn new(settle_ms: f64, lane: f64) -> Self {
        GateOmen {
            settle_ms,
            lane,
            said_day: None,
            said_rank: -1,
            marks_day: None,
            rite_day: None,
            ready_at: None,
            settled: false,
            cache: None,
            current: None,
        }
    }
    fn site_of(&mut self, host: &mut dyn OmenHost, day: f64) -> Option<GateSite> {
        if self.cache.as_ref().is_none_or(|c| c.0 != day) {
            self.cache = Some((day, host.site(day)));
        }
        self.cache.as_ref().and_then(|c| c.1.clone())
    }
    /// One frame: the gate's state now, its line said if a new one is due.
    pub fn frame(&mut self, host: &mut dyn OmenHost) -> Option<&OmenCurrent> {
        if !host.ready() {
            self.ready_at = None;
            self.settled = false;
            self.current = None;
            return None;
        }
        if !self.settled {
            let now = host.now();
            if self.ready_at.is_none_or(|r| now < r) {
                self.ready_at = Some(now);
            }
            if host.now() - self.ready_at.unwrap_or(now) < self.settle_ms {
                self.current = None;
                return None;
            }
            self.settled = true;
        }
        let now = host.now();
        let t = gate_at(now, self.lane);
        let fell = host.fell_at(t.day);
        let phase = gate_phase(Some(&t), now, fell);
        if phase == "quiet" || phase == "gone" {
            self.current = Some(OmenCurrent { t, phase, site: None });
            return self.current.as_ref();
        }
        let s = self.site_of(host, t.day);
        self.current = Some(OmenCurrent { t, phase, site: s.clone() });
        let Some(s) = s else { return self.current.as_ref() };
        let line = says(phase);
        if line == Some("seal") && now - t.seal_at < SEAL_SAY_HOLD_MS {
            return self.current.as_ref();
        }
        if let Some(line) = line {
            let rank = LINE_ORDER.iter().position(|l| *l == line).map_or(-1, |r| r as i32);
            let fresh = self.said_day != Some(t.day) || rank > self.said_rank;
            if fresh && !(line == "wrath" && fell.is_some_and(f64::is_finite)) {
                self.said_day = Some(t.day);
                self.said_rank = rank;
                let boss = gate_boss_of(t.day).name;
                let day = t.day;
                let at =
                    |h: &dyn OmenHost, m: f64| h.local_time(gate_base_minute(day) + m).unwrap_or_else(|| "?".into());
                match line {
                    "omen" => {
                        let l = omen_time_line(&s.place, &at(&*host, GATE_OPEN_MINUTE));
                        host.say(&l, t.day);
                    }
                    "rise" => host.say(&rise_line(&s.near, &countdown_text(t.open_at - host.now())), t.day),
                    "open" => {
                        let l = open_time_line(&s.near, &at(&*host, GATE_SEAL_MINUTE));
                        host.say(&l, t.day);
                    }
                    _ => {}
                }
                if (line == "omen" || line == "rise") && self.rite_day != Some(t.day) {
                    self.rite_day = Some(t.day);
                    if host.rite_ready() && !host.rite_broken(t.day, &s) {
                        host.say(rite_omen_line(), t.day);
                    }
                }
                if (line == "omen" || line == "rise" || line == "open") && self.marks_day != Some(t.day) {
                    self.marks_day = Some(t.day);
                    host.say(&marks_line(boss, Some(gate_mods_of(t.day))), t.day);
                    let ids = gate_portents_of(t.day);
                    let words: Option<Vec<Word>> = ids.as_ref().map(|v| v.iter().map(|s| Word::Str(s)).collect());
                    let pt = portents_line(words.as_deref().map(Some));
                    if !pt.is_empty() {
                        host.say(&pt, t.day);
                    }
                } else if line == "seal" {
                    let l = seal_time_line(&s.near, &at(&*host, GATE_WRATH_MINUTE));
                    host.say(&l, t.day);
                } else if line == "wrath" {
                    host.say(&wrath_line(&s.near, boss), t.day);
                }
            }
        }
        self.current.as_ref()
    }
    /// The gate as the last frame saw it.
    pub fn current(&self) -> Option<&OmenCurrent> {
        self.current.as_ref()
    }
    /// The map's mark while the omen stands.
    pub fn map_mark(&self, host: &dyn OmenHost) -> Option<MapMark> {
        let c = self.current.as_ref()?;
        let site = c.site.as_ref()?;
        if !gate_marked(c.phase) {
            return None;
        }
        let cd = gate_countdown(Some(&c.t), host.now(), c.phase);
        let label = match &cd {
            Some(cd) => format!(
                "Dagon's Breach - {}{}",
                if cd.to == "collapse" { "sealed, " } else { "" },
                countdown_words(Some(cd)).unwrap_or_default()
            ),
            None => "Dagon's Breach".to_string(),
        };
        Some(MapMark {
            day: c.t.day,
            cx: site.ring.cx,
            cy: site.ring.cy,
            r: site.ring.r,
            label,
            phase: c.phase,
            tip: gate_tip(&site.place, c.phase, c.t.day, cd.as_ref(), host.fell_at(c.t.day), gate_boss_of(c.t.day)),
        })
    }
    /// The sky the gate burns over an eye at `eye` (scene metres); `pixel_translation` the streaming host's.
    pub fn sky(
        &self,
        host: &dyn OmenHost,
        eye: [f64; 3],
        pixel_translation: &dyn Fn(f64, f64) -> [f64; 3],
    ) -> Option<Sky> {
        let c = self.current.as_ref()?;
        let s = c.site.as_ref()?;
        let [x, z] = gate_scene_xz(s.spot, pixel_translation(s.px, s.py));
        let weight =
            gate_sky_weight(Some(&c.t), host.now(), host.fell_at(c.t.day), jsmath::hypot2(eye[0] - x, eye[2] - z));
        (weight > 0.0).then_some(Sky { weight, x, z })
    }
    /// The Broker's site, from the omen to the Wrath's midnight: `(day, px, py)`.
    pub fn cage_site(&mut self, host: &mut dyn OmenHost) -> Option<(f64, f64, f64)> {
        let c = self.current.clone()?;
        if !cage_stands(c.t.day, host.now()) {
            return None;
        }
        let s = match c.site {
            Some(s) => s,
            None => self.site_of(host, c.t.day)?,
        };
        Some((c.t.day, s.px, s.py))
    }
    /// Where the gate stands, while it stands.
    pub fn standing(&self, host: &dyn OmenHost) -> Option<Standing> {
        let c = self.current.as_ref()?;
        let s = c.site.as_ref()?;
        gate_stands(c.phase).then(|| Standing {
            day: c.t.day,
            px: s.px,
            py: s.py,
            spot: s.spot,
            phase: c.phase,
            t: c.t,
            fell_at: host.fell_at(c.t.day),
            near: s.near.clone(),
        })
    }
}
