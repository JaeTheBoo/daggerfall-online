//! The pure reads of `src/scenes/superDungeon/sdRemnant.js`: where the Remnant and its Echoes stand and how, which
//! of their blows show their tells, the back-dial's hand, the rib lamps, and whether the Remnant or its Hearts take a
//! blow. The fight state is the page's (dfo-events `super_dungeon::fight`); the bodies' draws are not here.

use dfo_events::super_dungeon::fight::{sd_body_at, sd_hearts_of, sd_hour_over, SdBody, SdFightState};
use dfo_events::super_dungeon::remnant::{
    atk_windup, blow_shape, sd_blow, sd_blow_of, sd_fight_profile, SdAtk, SdBlow, SD_BODY_GOLD, SD_BODY_REMNANT,
    SD_BREAK_MS, SD_ECHO, SD_HEARTS_CLOSE_MS, SD_REM, SD_REM_START, SD_STUN_MS,
};

use crate::js::jsmath;

/// src/scenes/superDungeon/sdRemnant.js `SD_KNEEL_M`, `SD_REM_SINK_MS`, `SD_KNEEL_EASE_MS`, `SD_ECHO_SINK_MS`.
pub const SD_KNEEL_M: f64 = 1.6;
pub const SD_REM_SINK_MS: f64 = 4000.0;
pub const SD_KNEEL_EASE_MS: f64 = 400.0;
pub const SD_ECHO_SINK_MS: f64 = 1500.0;
/// `SD_TELLS`, `SD_TELL_HEAT`, `SD_TELL_AFTER_MS` (stomp, pulse).
pub const SD_TELLS: [&str; 5] = ["stomp", "hand", "volley", "pulse", "reset"];
pub const SD_TELL_HEAT: [f64; 2] = [0.1, 0.6];
pub const SD_TELL_AFTER_STOMP_MS: f64 = 300.0;
pub const SD_TELL_AFTER_PULSE_MS: f64 = 600.0;
/// `SD_DIAL_LOOK` and `SD_DIAL_TURNS` (hand, reset).
pub const SD_DIAL_LOOK: [&str; 5] = ["cold", "ember", "gold", "silver", "white"];
pub const SD_DIAL_TURNS_HAND: f64 = 4.0;
pub const SD_DIAL_TURNS_RESET: f64 = 3.0;
/// src/scenes/superDungeon/sdRemnantRig.js `SD_GEAR_FLIGHT_MS` and `SD_GEAR_FLIGHT_SHARE`.
pub const SD_GEAR_FLIGHT_MS: f64 = 900.0;
pub const SD_GEAR_FLIGHT_SHARE: f64 = 0.45;
/// src/world/superDungeon/sdLook.js `SD_TICK_EASE_S`; src/world/superDungeon/sdRemnantArt.js `SD_REMNANT_LAMP_RECORD`'s length.
pub const SD_TICK_EASE_S: f64 = 0.25;
pub const SD_LAMP_RECORDS: usize = 9;
const TAU: f64 = std::f64::consts::PI * 2.0;

/// A body's pose: where it stands, which way it faces, how far under the floor, whether it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SdPose {
    pub x: f64,
    pub z: f64,
    pub yw: f64,
    pub sink: f64,
    pub shown: bool,
}
const fn posed(x: f64, z: f64, yw: f64, sink: f64, shown: bool) -> SdPose {
    SdPose { x, z, yw, sink, shown }
}

/// Whether a fight is one to fight: heard, not lost.
fn live(s: &SdFightState) -> bool {
    s.fi > 0.0 && (s.lost == 0.0 || s.lost.is_nan())
}
fn is(a: Option<&SdBlow>, key: &str) -> bool {
    a.is_some_and(|a| a.key == key)
}
/// The body `who` names: -1 the Remnant, 0 or 1 an Echo.
fn body_of(s: &SdFightState, who: i32) -> Option<(&SdBody, f64)> {
    if who < 0 {
        return Some((&s.rem, f64::NAN));
    }
    s.ec.as_ref()?.get(usize::try_from(who).ok()?).map(|e| (&e.body, e.h))
}
fn body_code(who: i32) -> f64 {
    if who >= 0 {
        SD_BODY_GOLD + f64::from(who)
    } else {
        SD_BODY_REMNANT
    }
}

/// src/world/superDungeon/sdLook.js `sdTick`: the escapement's second, eased over its first quarter.
pub fn sd_tick(t: f64) -> f64 {
    let s = t.floor();
    let e = jsmath::min(1.0, (t - s) / SD_TICK_EASE_S);
    s + e * e * (3.0 - 2.0 * e)
}
/// src/world/superDungeon/sdLook.js `handToTwelve`: how far round a countdown's hand stands, 1 at the start and 0 at twelve.
pub fn hand_to_twelve(remaining: f64, total: f64) -> f64 {
    if total > 0.0 {
        jsmath::max(0.0, jsmath::min(1.0, remaining / total))
    } else {
        0.0
    }
}
/// src/scenes/superDungeon/sdRemnantRig.js `gearFlightOf`: how long the Volley's gears fly for wind-up `w`.
pub fn gear_flight_of(w: f64) -> f64 {
    jsmath::min(SD_GEAR_FLIGHT_MS, w * SD_GEAR_FLIGHT_SHARE)
}
fn active_of(a: &SdAtk) -> f64 {
    blow_shape(a).map_or(f64::NAN, |b| b.active)
}

/// src/scenes/superDungeon/sdRemnant.js `sdTellsAt`: body `who`'s tells at `t` by SD_TELLS, each a heat (0 off, 1 mid, 2 hot).
pub fn sd_tells_at(s: &SdFightState, who: i32, t: f64) -> [u8; 5] {
    let mut k = [-1.0f64; 5];
    if live(s) && s.fell.is_none() {
        if let Some((bd, _)) = body_of(s, who).filter(|&(_, h)| if who < 0 { s.ph != 2.0 } else { h > 0.0 }) {
            if let Some(c) = s.clk.as_ref().filter(|c| c.a == sd_blow("pulse").id && c.at.is_finite()) {
                let w = sd_blow("pulse").windup;
                k[3] = if t < c.at {
                    if t >= c.at - w {
                        (t - (c.at - w)) / w
                    } else {
                        -1.0
                    }
                } else if t < c.at + SD_TELL_AFTER_PULSE_MS {
                    1.0
                } else {
                    -1.0
                };
            }
            if let Some(a) = bd.atk.as_ref() {
                let blow = sd_blow_of(a.a);
                if let Some(b) = blow.filter(|_| a.at.is_finite() && !(who < 0 && t < s.su)) {
                    let w = atk_windup(Some(a), b, s.ph, body_code(who));
                    let t0 = a.at - w;
                    let f = if t < t0 {
                        -1.0
                    } else if w > 0.0 {
                        (t - t0) / w
                    } else {
                        1.0
                    };
                    let after = |span: f64| if t < a.at + span { 1.0 } else { -1.0 };
                    match b.key {
                        "stomp" => k[0] = if t < a.at { f } else { after(SD_TELL_AFTER_STOMP_MS) },
                        "hand" => k[1] = if t < a.at { f } else { after(active_of(a)) },
                        "volley" => {
                            let go = a.at - gear_flight_of(w);
                            k[2] = if t < t0 || t >= go { -1.0 } else { (t - t0) / jsmath::max(1.0, go - t0) };
                        }
                        "reset" => k[4] = if t < a.at { f } else { -1.0 },
                        _ => {}
                    }
                }
            }
        }
    }
    k.map(|v| {
        if v >= SD_TELL_HEAT[1] {
            2
        } else if v >= SD_TELL_HEAT[0] {
            1
        } else {
            0
        }
    })
}

/// src/scenes/superDungeon/sdRemnant.js `sdDialHandAt`: where body `who`'s back-dial hand stands at `t` (turn clockwise from XII as seen from
/// behind) and its look (SD_DIAL_LOOK's index).
pub fn sd_dial_hand_at(s: &SdFightState, who: i32, t: f64) -> [f64; 2] {
    let tk = match s.fell.as_ref() {
        Some(fell) if who < 0 && fell.at < t => sd_tick(fell.at / 1000.0),
        _ => sd_tick(t / 1000.0),
    };
    let mut out = [(-TAU / 60.0) * (tk % 60.0), 0.0];
    if !live(s) || (who < 0 && s.fell.is_some()) {
        return out;
    }
    let Some((bd, h)) = body_of(s, who) else { return out };
    if who < 0 && t < s.su {
        return [TAU * hand_to_twelve(s.su - t, SD_STUN_MS), 1.0];
    }
    let a = bd.atk.as_ref();
    let blow = a.and_then(|a| sd_blow_of(a.a));
    let w = blow.map_or(0.0, |b| atk_windup(a, b, s.ph, body_code(who)));
    if let Some(a) = a.filter(|_| is(blow, "reset")) {
        if t >= a.at - w && t < a.at {
            return [TAU * SD_DIAL_TURNS_RESET * hand_to_twelve(a.at - t, w), 4.0];
        }
    }
    if who >= 0 && h > 0.0 {
        let p = s.ec.as_ref().and_then(|ec| ec.get(usize::try_from(1 - who).ok()?));
        if let Some(p) = p {
            let marks: Option<Vec<&str>> = s.mk.as_ref().map(|m| m.iter().map(String::as_str).collect());
            let ms = sd_fight_profile(marks.as_deref()).pair_ms;
            if !(p.h > 0.0) && p.dn > 0.0 && t < p.dn + ms {
                return [TAU * hand_to_twelve(p.dn + ms - t, ms), if who == 0 { 3.0 } else { 2.0 }];
            }
        }
    }
    if let Some(a) = a.filter(|a| is(blow, "hand") && a.at.is_finite()) {
        let span = w + active_of(a);
        let k = (t - (a.at - w)) / span;
        if k > 0.0 && k < 1.0 {
            out[0] -= TAU * SD_DIAL_TURNS_HAND * k * k;
        }
    }
    out
}

/// src/scenes/superDungeon/sdRemnant.js `sdRibLampsLit`: one lamp for each Heart standing while the Reset winds up.
pub fn sd_rib_lamps_lit(s: &SdFightState, t: f64) -> usize {
    let cx = if live(s) && s.fell.is_none() { sd_hearts_of(s, t) } else { None };
    cx.map_or(0, |cx| cx.c.iter().filter(|c| c[2] > 0.0).count().min(SD_LAMP_RECORDS - 1))
}

/// src/scenes/superDungeon/sdRemnant.js `heartsOpenAt`: whether the Reset's Hearts take blows at `now`.
pub fn hearts_open_at(s: &SdFightState, now: f64) -> bool {
    live(s)
        && s.fell.is_none()
        && sd_hearts_of(s, now).is_some()
        && s.rem.atk.as_ref().is_some_and(|a| now < a.at - SD_HEARTS_CLOSE_MS)
}
/// src/scenes/superDungeon/sdRemnant.js `remnantOpenAt`: whether the Remnant takes a blow at `now`.
pub fn remnant_open_at(s: &SdFightState, now: f64) -> bool {
    live(s) && s.fell.is_none() && !sd_hour_over(Some(s), now) && now >= s.op && s.ph != 2.0 && now >= s.ou
}

/// src/scenes/superDungeon/sdRemnant.js `remnantPose`: where the Remnant stands at `now` and how.
pub fn remnant_pose(s: &SdFightState, now: f64) -> SdPose {
    let (rem_h, pi) = (SD_REM.1, std::f64::consts::PI);
    if s.fi > 0.0 && s.lost > 0.0 && s.fell.is_none() {
        let since = jsmath::max(0.0, now - s.lost);
        if since < SD_REM_SINK_MS {
            let [x, z] = sd_body_at(Some(&s.rem), s.lost);
            return posed(x, z, s.rem.yw, (since / SD_REM_SINK_MS) * rem_h, s.ph != 2.0);
        }
        let up = since - SD_REM_SINK_MS;
        let sink = if up < SD_BREAK_MS { (1.0 - up / SD_BREAK_MS) * rem_h } else { 0.0 };
        return posed(SD_REM_START[0], SD_REM_START[1], pi, sink, true);
    }
    if !live(s) {
        return posed(SD_REM_START[0], SD_REM_START[1], pi, 0.0, true);
    }
    let b = &s.rem;
    if let Some(fell) = &s.fell {
        let sink = (jsmath::max(0.0, now - fell.at) / SD_REM_SINK_MS) * rem_h;
        return posed(b.x, b.z, b.yw, jsmath::min(rem_h, sink), sink < rem_h);
    }
    if s.ph == 2.0 {
        return posed(b.x, b.z, b.yw, 0.0, false);
    }
    let [x, z] = sd_body_at(Some(b), now);
    let rising = if now < s.ou { jsmath::min(1.0, (s.ou - now) / SD_BREAK_MS) * rem_h } else { 0.0 };
    let kneel = if now < s.su {
        let k = jsmath::min(
            jsmath::min(1.0, (now - (s.su - SD_STUN_MS)) / SD_KNEEL_EASE_MS),
            (s.su - now) / SD_KNEEL_EASE_MS,
        );
        SD_KNEEL_M * jsmath::max(0.0, k)
    } else {
        0.0
    };
    posed(x, z, b.yw, jsmath::max(rising, kneel), true)
}

/// src/scenes/superDungeon/sdRemnant.js `echoPose`: where Echo `e` stands at `now`, rising at its spot and sinking where it fell.
pub fn echo_pose(s: &SdFightState, e: usize, now: f64) -> SdPose {
    let echo_h = SD_ECHO.1;
    let echo = || s.ec.as_ref().and_then(|ec| ec.get(e));
    let lost_one = if s.fi > 0.0 && s.lost > 0.0 && s.fell.is_none() && s.ph == 2.0 { echo() } else { None };
    if let Some(l) = lost_one.filter(|l| l.h > 0.0) {
        let sink = (jsmath::max(0.0, now - s.lost) / SD_ECHO_SINK_MS) * echo_h;
        let [x, z] = sd_body_at(Some(&l.body), s.lost);
        return posed(x, z, l.body.yw, jsmath::min(echo_h, sink), sink < echo_h);
    }
    let Some(en) = (if live(s) && s.fell.is_none() && s.ph == 2.0 { echo() } else { None }) else {
        return posed(0.0, 0.0, 0.0, echo_h, false);
    };
    let b = &en.body;
    if !(en.h > 0.0) {
        let sink = if en.dn > 0.0 { (jsmath::max(0.0, now - en.dn) / SD_ECHO_SINK_MS) * echo_h } else { echo_h };
        return posed(b.x, b.z, b.yw, jsmath::min(echo_h, sink), sink < echo_h);
    }
    let [x, z] = sd_body_at(Some(b), now);
    let sink = if now < en.up { jsmath::min(1.0, (en.up - now) / SD_BREAK_MS) * echo_h } else { 0.0 };
    posed(x, z, b.yw, sink, true)
}
