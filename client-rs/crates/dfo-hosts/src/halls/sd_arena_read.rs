//! src/scenes/superDungeon/sdArenaRead.js: what the Hour tells a fighter. A blow still to land on my feet (its name, its
//! wind-up's share, its colour, the nearest way out and the arrow to it, or the Stomp's ring "jump!"), and the fight's
//! turns on the Hour's title card. The arena's frame throughout (x, z from its centre). The ground view's model itself
//! (sdGroundModel over src/ui/gate/gateGroundView.js) is dfo-app's: it feeds `Peril` and `sd_ground_of` to dfo-ui-world.

use crate::events::gate_court::{screen_bearing, TELEGRAPH_NOW_MS};
use dfo_events::super_dungeon::brain::{SD_ARENA, SD_PILLAR_W};
use dfo_events::super_dungeon::fight::SdFightState;
use dfo_events::super_dungeon::marks::sd_ending_of;
use dfo_events::super_dungeon::remnant::{
    atk_windup, blow_shape, sd_blow, sd_blow_of, sd_fight_profile, sd_pillars, stomp_front_at, SdAtk, SdBlow,
    SD_BODY_GOLD, SD_BODY_REMNANT, SD_ECHO_PAIR_MS,
};
use std::f64::consts::PI;

/// The way out: this many bearings, stepped this fine, this far at most, kept this far inside the arena's rim (m).
pub const SD_PERIL_BEARINGS: usize = 24;
pub const SD_PERIL_STEP_M: f64 = 0.25;
pub const SD_PERIL_REACH_M: f64 = 20.0;
pub const SD_PERIL_RIM_M: f64 = 1.0;
/// The Stomp's ring is called this far before its front reaches me (m).
pub const SD_JUMP_CALL_M: f64 = 3.0;
/// A turn is shown this late at most (ms).
pub const SD_BEAT_LATE_MS: f64 = 1500.0;
/// The Hour's last minute (ms).
pub const SD_BEAT_LAST_MS: f64 = 60_000.0;
/// src/ui/gate/gateTitleCard.js TITLE_IN_MS, TITLE_HOLD_MS, TITLE_OUT_MS: how long a card stands, whole.
pub const SD_BEAT_SHOW_MS: f64 = 300.0 + 2600.0 + 600.0;
/// The burning brass's name under the crosshair, and its colour (src/scenes/superDungeon/sdRemnantBlows.js SD_POOL_COLOR).
pub const SD_BURNING_GROUND: &str = "Burning brass";
pub const SD_POOL_COLOR: [f64; 3] = [1.0, 0.45, 0.16];
/// How far a blow's own colour leans to its Ending's element.
pub const SD_TINT_LEAN: f64 = 0.35;

/// src/scenes/superDungeon/sdRemnantBlows.js SD_BLOW_COLOR: a blow's own colour on the floor (an unknown key: the Stomp's).
pub fn sd_blow_color(key: &str) -> [f64; 3] {
    match key {
        "hand" => [1.0, 0.86, 0.5],
        "volley" => [1.0, 0.52, 0.26],
        "pulse" => [0.45, 1.0, 0.6],
        "reset" => [0.6, 1.0, 0.82],
        "end" => [1.0, 0.32, 0.26],
        _ => [1.0, 0.7, 0.26],
    }
}
/// SD_ELEMENT_COLOR: an Ending's element on the floor, or None.
pub fn sd_element_color(el: &str) -> Option<[f64; 3]> {
    Some(match el {
        "fire" => SD_POOL_COLOR,
        "frost" => [0.5, 0.82, 1.0],
        "shock" => [0.7, 0.76, 1.0],
        "poison" => [0.5, 0.95, 0.25],
        "magic" => [0.78, 0.5, 1.0],
        _ => return None,
    })
}
/// SD_ELEMENT_GROUND: the brass's name in an element, or None.
pub fn sd_element_ground(el: &str) -> Option<&'static str> {
    Some(match el {
        "fire" => "Burning brass",
        "frost" => "Rimed brass",
        "shock" => "Charged brass",
        "poison" => "Venomed brass",
        "magic" => "Soul-lit brass",
        _ => return None,
    })
}
/// sdTint: a blow's colour leaning to element `el` (none or unknown: its own).
pub fn sd_tint(key: &str, el: Option<&str>) -> [f64; 3] {
    let base = sd_blow_color(key);
    match el.and_then(sd_element_color) {
        Some(e) => [0, 1, 2].map(|i| base[i] + (e[i] - base[i]) * SD_TINT_LEAN),
        None => base,
    }
}
/// The burning ground's name and colour in the Hollow's element (sdGroundModel's ground and color).
pub fn sd_ground_of(el: Option<&str>) -> (&'static str, [f64; 3]) {
    (
        el.and_then(sd_element_ground).unwrap_or(SD_BURNING_GROUND),
        el.and_then(sd_element_color).unwrap_or(SD_POOL_COLOR),
    )
}
/// The words under the crosshair for the Stomp's ring.
pub fn sd_jump_text(name: &str) -> String {
    format!("{name} - jump!")
}

/// The nearest way out: its bearing in the arena's frame and how far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub dir: [f64; 2],
    pub m: f64,
}
/// sdWayOut: the nearest way out of `inside` from my feet over the arena's floor, or None in reach.
pub fn sd_way_out(inside: impl Fn(f64, f64) -> bool, fx: f64, fz: f64) -> Option<Way> {
    let r2 = (SD_ARENA.r - SD_PERIL_RIM_M).powi(2);
    let steps = (SD_PERIL_REACH_M / SD_PERIL_STEP_M + 1e-9).floor() as usize;
    let mut best: Option<Way> = None;
    for b in 0..SD_PERIL_BEARINGS {
        let a = (b as f64 / SD_PERIL_BEARINGS as f64) * PI * 2.0;
        let (dx, dz) = (a.sin(), a.cos());
        for k in 1..=steps {
            let m = k as f64 * SD_PERIL_STEP_M;
            if best.is_some_and(|w| m >= w.m) {
                break;
            }
            let (x, z) = (fx + dx * m, fz + dz * m);
            if x * x + z * z > r2 {
                break;
            }
            if !inside(x, z) {
                best = Some(Way { dir: [dx, dz], m });
                break;
            }
        }
    }
    best
}

/// The Hour-Hand's ground from `t` on (handSweepOf), in plain numbers.
#[derive(Clone, Copy, Debug)]
pub struct HandSweep {
    pub ax: f64,
    pub az: f64,
    pub yw: f64,
    pub sw: f64,
    pub len: f64,
    pub w2: f64,
    pub arc: f64,
    pub a0: f64,
    pub a1: f64,
    pub over: bool,
}
/// handSweepOf: the sweep still to come of Hand blow `atk` (`s` its shape) at `t`; `over` my feet over the pillars.
pub fn hand_sweep_of(atk: &SdAtk, s: &SdBlow, t: f64, over: bool) -> HandSweep {
    let (t0, t1) = (t.max(atk.at), atk.at + s.active);
    let arc = s.arc.unwrap_or(f64::NAN);
    HandSweep {
        ax: atk.x,
        az: atk.z,
        yw: atk.yw,
        sw: atk.sw.unwrap_or(1.0),
        len: s.len.unwrap_or(f64::NAN),
        w2: s.width.unwrap_or(f64::NAN) / 2.0,
        arc,
        a0: arc * 0f64.max((t0 - atk.at) / s.active),
        a1: arc * 1f64.min((t1 - atk.at) / s.active),
        over,
    }
}
/// handSweepHas: whether (x, z) is in the sweep, a pillar's shade aside unless it stands `over` them.
pub fn hand_sweep_has(h: &HandSweep, x: f64, z: f64) -> bool {
    let (dx, dz) = (x - h.ax, z - h.az);
    let d = (dx * dx + dz * dz).sqrt();
    if d > h.len || !(h.a1 >= h.a0) {
        return false;
    }
    let half = if d > h.w2 { (h.w2 / d).asin() } else { PI };
    let mut r = (dx.atan2(dz) - h.yw + PI) % (2.0 * PI);
    if r < 0.0 {
        r += 2.0 * PI;
    }
    let u = h.sw * (r - PI) + h.arc / 2.0;
    if !(u + half >= h.a0 && u - half <= h.a1) {
        return false;
    }
    h.over || !sd_pillars().iter().any(|p| shaded(h.ax, h.az, dx, dz, p))
}
/// behindPillar's slab test: the segment from the hand's root by (dx, dz) meets pillar `p`'s square short of its end.
fn shaded(ax: f64, az: f64, dx: f64, dz: f64, p: &[f64; 2]) -> bool {
    let w = SD_PILLAR_W / 2.0;
    let (mut t0, mut t1) = (0f64, 1f64);
    for (a, d, c) in [(ax, dx, p[0]), (az, dz, p[1])] {
        if d.abs() < 1e-9 {
            if a < c - w || a > c + w {
                return false;
            }
        } else {
            let (p, q) = ((c - w - a) / d, (c + w - a) / d);
            t0 = t0.max(p.min(q));
            t1 = t1.min(p.max(q));
            if t0 > t1 {
                return false;
            }
        }
    }
    t0 < 1.0
}

fn is_place(a: &SdBlow) -> bool {
    matches!(a.key, "stomp" | "hand" | "volley")
}
fn in_disc(x: f64, z: f64, cx: f64, cz: f64, r: f64) -> bool {
    (x - cx).powi(2) + (z - cz).powi(2) <= r * r
}
/// insideAt: whether (x, z) is in blow `atk`'s ground still to strike at `t`.
fn inside_at(a: &SdBlow, atk: &SdAtk, s: &SdBlow, t: f64, over: bool, x: f64, z: f64) -> bool {
    let r = s.r.unwrap_or(f64::NAN);
    match a.key {
        "stomp" => in_disc(x, z, atk.x, atk.z, r),
        "hand" => hand_sweep_has(&hand_sweep_of(atk, s, t, over), x, z),
        _ => atk.targets().iter().any(|q| in_disc(x, z, q[0], q[1], r)),
    }
}
/// wayOutOf: the way out of a blow's own ground (a Hand already swept through: none).
fn way_out_of(a: &SdBlow, atk: &SdAtk, s: &SdBlow, t: f64, over: bool, fx: f64, fz: f64) -> Option<Way> {
    if a.key == "hand" {
        let h = hand_sweep_of(atk, s, t, over);
        if !(h.a1 >= h.a0) {
            return None;
        }
        return sd_way_out(|x, z| hand_sweep_has(&h, x, z), fx, fz);
    }
    let marks = atk.targets();
    let r = s.r.unwrap_or(f64::NAN);
    if a.key == "stomp" {
        return sd_way_out(|x, z| in_disc(x, z, atk.x, atk.z, r), fx, fz);
    }
    sd_way_out(|x, z| marks.iter().any(|q| in_disc(x, z, q[0], q[1], r)), fx, fz)
}

/// A blow still to come on my feet, as the ground view draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct Peril {
    pub name: &'static str,
    /// Its wind-up's share, 0..1.
    pub t: f64,
    /// In its last moment.
    pub now: bool,
    pub color: [f64; 3],
    /// The way out's bearing on the screen (radians), when a yaw was given and a way found.
    pub arrow: Option<f64>,
    pub way: Option<Way>,
    /// The Stomp's ring rolling at me: jumped, not run from.
    pub jump: bool,
}
/// sdPerilAt: the soonest Remnant's or Echo's blow whose ground I stand in at `t` (fx, fz my feet; `yaw` the camera's,
/// for the arrow; `over` my feet on a pillar's top), else the Stomp's ring within SD_JUMP_CALL_M, else None.
pub fn sd_peril_at(s: Option<&SdFightState>, t: f64, fx: f64, fz: f64, yaw: Option<f64>, over: bool) -> Option<Peril> {
    let s = s?;
    if !(s.fi > 0.0) || s.fell.is_some() || (s.lost != 0.0 && !s.lost.is_nan()) || s.ended > 0.0 {
        return None;
    }
    if !fx.is_finite() || !fz.is_finite() {
        return None;
    }
    let echoes = s.ec.as_deref().unwrap_or(&[]);
    let mut best: Option<(&SdAtk, &SdBlow, f64)> = None;
    let mut jump: Option<&SdAtk> = None;
    let blows = std::iter::once((s.rem.atk.as_ref(), SD_BODY_REMNANT)).chain(
        echoes
            .iter()
            .enumerate()
            .map(|(i, e)| ((e.h > 0.0).then_some(e.body.atk.as_ref()).flatten(), SD_BODY_GOLD + i as f64)),
    );
    for (atk, body) in blows {
        let Some(atk) = atk else { continue };
        let Some(a) = sd_blow_of(atk.a) else { continue };
        if !atk.at.is_finite() {
            continue;
        }
        let sh = blow_shape(atk).unwrap_or_else(|| a.clone());
        let w = atk_windup(Some(atk), a, s.ph, body);
        let end = atk.at + sh.active.max(0.0);
        if a.key == "stomp" && t >= atk.at && t <= end {
            let d = ((fx - atk.x).powi(2) + (fz - atk.z).powi(2)).sqrt();
            let front = stomp_front_at(atk, t);
            if d > front && d - front <= SD_JUMP_CALL_M && jump.is_none_or(|j| atk.at < j.at) {
                jump = Some(atk);
            }
            continue;
        }
        let live = if a.key == "hand" { t < end } else { t < atk.at };
        if !live
            || t < atk.at - w
            || best.is_some_and(|(b, _, _)| b.at <= atk.at)
            || !is_place(a)
            || !inside_at(a, atk, &sh, t, over, fx, fz)
        {
            continue;
        }
        best = Some((atk, a, w));
    }
    if let Some((atk, a, w)) = best {
        let sh = blow_shape(atk).unwrap_or_else(|| a.clone());
        let way = yaw.filter(|y| y.is_finite()).and_then(|_| way_out_of(a, atk, &sh, t, over, fx, fz));
        let tt = if w > 0.0 { ((t - (atk.at - w)) / w).clamp(0.0, 1.0) } else { 1.0 };
        return Some(Peril {
            name: a.name,
            t: tt,
            now: atk.at - t <= TELEGRAPH_NOW_MS,
            color: sd_tint(a.key, sh.el.as_deref()),
            arrow: way.zip(yaw).map(|(w, y)| screen_bearing(w.dir, y)),
            way,
            jump: false,
        });
    }
    jump.map(|j| Peril {
        name: sd_blow("stomp").name,
        t: 1.0,
        now: true,
        color: sd_tint("stomp", blow_shape(j).and_then(|b| b.el).as_deref()),
        arrow: None,
        way: None,
        jump: true,
    })
}

/// sdBreakSub: the Dragon Break's charge by the window its pair falls in.
pub fn sd_break_sub(ms: f64) -> String {
    format!("Fell Gold and Silver within {} seconds of each other", (ms / 1000.0 + 0.5).floor())
}
/// A card's words.
#[derive(Clone, Debug, PartialEq)]
pub struct BeatText {
    pub kicker: String,
    pub main: String,
    pub sub: String,
}
fn words(kicker: &str, main: &str, sub: &str) -> BeatText {
    BeatText { kicker: kicker.into(), main: main.into(), sub: sub.into() }
}
/// SD_BEAT_TEXT: the words on each card (`break` with the table's own window).
pub fn sd_beat_text(kind: &str) -> BeatText {
    match kind {
        "break" => words("II", "The Dragon Break", &sd_break_sub(SD_ECHO_PAIR_MS)),
        "moment" => words("III", "The Last Moment", "Break its Hearts before the Reset lands"),
        "last" => words("The Hour", "Ends in 1 minute", ""),
        "fell" => words("The Brass Remnant", "Undone", ""),
        _ => words("The Shattered Hour", "The Brass Remnant", "What the Warp kept of the Numidium"),
    }
}
/// sdWakeText: the wake's words by its Hollow's Ending (its signature and the Ending it keeps).
pub fn sd_wake_text(mk: &[&str]) -> BeatText {
    let w = sd_beat_text("wake");
    match sd_ending_of(mk) {
        Some(e) => BeatText { sub: format!("{} - the Ending of {}", e.sig, e.stone), ..w },
        None => w,
    }
}

/// The card standing now, on the fight's clock.
#[derive(Clone, Debug, PartialEq)]
pub struct Beat {
    pub kind: &'static str,
    pub at: f64,
    pub until: f64,
    pub text: BeatText,
    /// The card's colour (None: its own).
    pub color: Option<&'static str>,
}
struct Kept {
    fi: f64,
    awake: bool,
    ph: f64,
    last: bool,
    fell: bool,
}
/// createSdBeats: the fight's turns as one page sees them, each once a fight and only as it happens.
#[derive(Default)]
pub struct SdBeats {
    k: Option<Kept>,
    beat: Option<Beat>,
}
impl SdBeats {
    fn show(&mut self, kind: &'static str, at: f64, text: BeatText, color: Option<&'static str>) {
        self.beat = Some(Beat { kind, at, until: at + SD_BEAT_SHOW_MS, text, color });
    }
    /// The card standing at `t`, or None.
    pub fn frame(&mut self, s: Option<&SdFightState>, t: f64) -> Option<&Beat> {
        let Some(s) = s.filter(|s| s.fi > 0.0 && t.is_finite()) else {
            self.leave();
            return None;
        };
        let ends_soon = s.ends.is_finite() && s.ends - t <= SD_BEAT_LAST_MS;
        let Some(k) = self.k.as_mut().filter(|k| k.fi == s.fi) else {
            self.k = Some(Kept { fi: s.fi, awake: t >= s.op, ph: s.ph, last: ends_soon, fell: s.fell.is_some() });
            self.beat = None;
            return None;
        };
        let mk: Vec<&str> = s.mk.iter().flatten().map(String::as_str).collect();
        let awake = t >= s.op;
        let woke = awake && !k.awake && t - s.op < SD_BEAT_LATE_MS;
        k.awake = awake;
        let turned = (s.ph != k.ph).then_some(s.ph);
        k.ph = s.ph;
        let lost = s.lost != 0.0 && !s.lost.is_nan();
        let last = ends_soon && t < s.ends && s.fell.is_none() && !lost;
        let last_now = last && !k.last;
        k.last = k.last || last;
        let fell_at = s.fell.as_ref().filter(|_| !k.fell).map(|f| f.at);
        if fell_at.is_some() {
            k.fell = true;
        }
        if woke {
            self.show("wake", s.op, sd_wake_text(&mk), None);
        }
        if turned == Some(2.0) {
            let pair = sd_fight_profile(Some(&mk)).pair_ms;
            self.show("break", t, BeatText { sub: sd_break_sub(pair), ..sd_beat_text("break") }, Some("#e8c060"));
        } else if turned == Some(3.0) {
            self.show("moment", t, sd_beat_text("moment"), Some("#9cffc8"));
        }
        if last_now {
            self.show("last", t, sd_beat_text("last"), Some("#ff6a5a"));
        }
        if let Some(at) = fell_at.filter(|at| t - at < SD_BEAT_LATE_MS) {
            self.show("fell", at, sd_beat_text("fell"), None);
        }
        if self.beat.as_ref().is_some_and(|b| t >= b.until) {
            self.beat = None;
        }
        self.beat.as_ref()
    }
    /// Out of the Hour: forgotten.
    pub fn leave(&mut self) {
        self.k = None;
        self.beat = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9 || (a.is_nan() && b.is_nan())
    }

    /// Pinned from a Node run of src/scenes/superDungeon/sdArenaRead.js (testdata/sd_arena_read.mjs): perils over a grid of feet and moments,
    /// and the beats a scripted fight shows.
    #[test]
    fn matches_the_js() {
        let doc: serde_json::Value = serde_json::from_str(include_str!("testdata/sd_arena_read.json")).unwrap();
        let fights: Vec<SdFightState> = serde_json::from_value(doc["fights"].clone()).unwrap();
        for c in doc["perils"].as_array().unwrap() {
            let s = usize::try_from(c["f"].as_i64().unwrap()).ok().map(|i| &fights[i]);
            let n = |k: &str| c[k].as_f64().unwrap();
            let got = sd_peril_at(s, n("t"), n("fx"), n("fz"), c["yaw"].as_f64(), c["over"].as_bool().unwrap());
            let want = &c["want"];
            let at = format!("{c}");
            match got {
                None => assert!(want.is_null(), "{at}"),
                Some(p) => {
                    assert_eq!(p.name, want["name"].as_str().unwrap(), "{at}");
                    assert!(close(p.t, want["t"].as_f64().unwrap()), "{at}");
                    assert_eq!(p.now, want["now"].as_bool().unwrap(), "{at}");
                    assert_eq!(p.jump, want["jump"].as_bool().unwrap(), "{at}");
                    for i in 0..3 {
                        assert!(close(p.color[i], want["color"][i].as_f64().unwrap()), "{at}");
                    }
                    assert_eq!(p.arrow.is_some(), !want["arrow"].is_null(), "{at}");
                    if let Some(a) = p.arrow {
                        assert!((a - want["arrow"].as_f64().unwrap()).abs() < 1e-9, "{at}");
                    }
                    match p.way {
                        None => assert!(want["way"].is_null(), "{at}"),
                        Some(w) => {
                            assert!(close(w.m, want["way"]["m"].as_f64().unwrap()), "{at}");
                            assert!(close(w.dir[0], want["way"]["dir"][0].as_f64().unwrap()), "{at}");
                            assert!(close(w.dir[1], want["way"]["dir"][1].as_f64().unwrap()), "{at}");
                        }
                    }
                }
            }
        }
        let mut beats = SdBeats::default();
        for f in doc["beats"].as_array().unwrap() {
            let s: Option<SdFightState> = serde_json::from_value(f["s"].clone()).ok();
            let got = beats.frame(s.as_ref(), f["t"].as_f64().unwrap()).map(|b| {
                format!(
                    "{}|{}|{}|{}|{}|{}|{}",
                    b.kind,
                    b.at,
                    b.until,
                    b.text.kicker,
                    b.text.main,
                    b.text.sub,
                    b.color.unwrap_or("")
                )
            });
            assert_eq!(got.as_deref(), f["beat"].as_str(), "t {}", f["t"]);
        }
        assert_eq!(sd_ground_of(Some("frost")), ("Rimed brass", [0.5, 0.82, 1.0]));
        assert_eq!(sd_ground_of(None).0, SD_BURNING_GROUND);
        assert_eq!(sd_jump_text("Brass Stomp"), "Brass Stomp - jump!");
    }
}
