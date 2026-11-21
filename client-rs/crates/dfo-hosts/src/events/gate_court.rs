//! The Burning Court's display side (src/scenes/gate/gateCourt.js): the words the fight says and how long they stand,
//! the phase cards, his mark's ember, the court's lights (his fall's white flash, the Wrath's reddening, each crystal
//! of Oblivion breathing, a landing's glow), and the ground view's peril: the blow still to land on my feet and the
//! nearest way out as the screen turns it.
//!
//! The fight's laws (the attacks, their shapes, the courts) are dfo-events `gate`'s; the boss's look constants of
//! src/world/gate/gateBoss.js and render/gate/*.js the court reads are restated here.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

use dfo_events::gate::brain::{
    attack, attack_by_id, host_blow, host_blow_under, is_dagons, nearest_court, windup_of, AtkWord, Attack, Profile,
    COURTS, COURT_CENTRE, COURT_R, PHASE_NAMES,
};
use dfo_events::gate::strike::{charge_head, in_attack, segment_distance, wheel_strikes};
use dfo_render::PointLight;
use std::f64::consts::PI;

// ── src/world/gate/gateBoss.js and render/gate/*.js, restated ──
/// His ember (src/world/gate/gateBoss.js EMBER_COLOR) and each aspect's own (ASPECT_COLORS' `ember`).
pub const EMBER_COLOR: [f64; 3] = [0.9, 0.32, 0.1];
/// src/world/gate/gateBoss.js emberColor: the ember under aspect `id` (the Burning's is his own).
pub fn ember_color(aspect: Option<&str>) -> [f64; 3] {
    match aspect {
        Some("rime") => [0.34, 0.6, 0.95],
        Some("storm") => [0.6, 0.42, 0.95],
        Some("venom") => [0.36, 0.8, 0.16],
        _ => EMBER_COLOR,
    }
}
/// src/world/gate/gateBoss.js FALL_MS, THUD_AT_MS, FALL_SINK_M, CORPSE_SCALE: his fall's length, when his body meets the floor, how far
/// it sinks, his corpse's scale.
pub const FALL_MS: f64 = 2400.0;
pub const THUD_AT_MS: f64 = 1500.0;
pub const FALL_SINK_M: f64 = 1.5;
pub const CORPSE_SCALE: f64 = 3.0;
/// src/world/gate/gateBoss.js BOSS_LOOKS.ruhn: the Warden's mobile and scale.
pub const WARDEN_MOBILE: u32 = 31;
pub const WARDEN_SCALE: f64 = 3.0;
/// src/world/gate/gateBoss.js GLOW_UP_SHARE, FALL_GLOW_K, GLOW_RANGE.landing, LANDING_LIGHT_Y.
pub const GLOW_UP_SHARE: f64 = 0.55;
pub const FALL_GLOW_K: f64 = 2.2;
pub const GLOW_RANGE_LANDING: f64 = 18.0;
pub const LANDING_LIGHT_Y: f64 = 0.6;
/// A boss cue: its clip, pitch, volume and reach (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BossCue {
    pub clip: u32,
    pub pitch: f64,
    pub volume: f64,
    pub reach: f64,
}
/// src/world/gate/gateBoss.js BOSS_CUES.fall (the Warden's bark, low) and .thud.
pub const CUE_FALL: BossCue = BossCue { clip: 208, pitch: 0.4, volume: 1.8, reach: 60.0 };
pub const CUE_THUD: BossCue = BossCue { clip: 15, pitch: 0.26, volume: 2.0, reach: 90.0 };
/// src/render/gate/gateFx.js FX_LIGHT_MS: a landing's light fades over this.
pub const FX_LIGHT_MS: f64 = 450.0;
/// src/render/gate/gateTelegraph.js: the danger line's colours and its last moment.
pub const TELEGRAPH_EDGE: [f64; 3] = [1.0, 0.36, 0.05];
pub const TELEGRAPH_EDGE_DAGON: [f64; 3] = [1.0, 0.24, 0.28];
pub const TELEGRAPH_NOW_MS: f64 = 180.0;
/// telegraphEdge: Dagon's own blows wear his colour.
pub fn telegraph_edge(a: Option<&Attack>) -> [f64; 3] {
    if a.is_some_and(is_dagons) {
        TELEGRAPH_EDGE_DAGON
    } else {
        TELEGRAPH_EDGE
    }
}
/// src/world/gate/gateArena.js courtToDungeon.
pub fn court_to_dungeon(x: f64, y: f64, z: f64) -> [f64; 3] {
    [COURT_CENTRE[0] + x, COURT_CENTRE[1] + y, COURT_CENTRE[2] + z]
}

// ── the words ──
pub mod text {
    pub fn resisted(name: &str) -> String {
        format!("{name} resisted.")
    }
    pub const NO_SPOILS: &str = "No spoils. Your part in the fight was too small.";
    pub const SPILLED: &str = "Your spoils spill across the floor.";
    pub const SPILLED_RITE: &str = "Your ember from the broken rite falls to the floor.";
    pub const BURNING: &str = "burning ground";
    pub const WRATH_MINUTE: &str = "Dagon's Wrath in 1:00. Bring him down!";
    pub const WRATH_WINDUP: &str = "Dagon's Wrath!";
    pub const SUNDER: &str = "The Sundering";
    pub const SUNDER_SUB: &str = "Bring both halves down together.";
    pub const REJOIN_SUB: &str = "Back to the first court.";
    /// COURT_TITHE_TEXT.mine: the gem with its article (the classic eight's vowels: Amber and Emerald).
    pub fn tithe(gold: i64, gem: &str) -> String {
        let g = match gem {
            "Amber" => "an Amber".to_string(),
            "Emerald" => "an Emerald".to_string(),
            _ => format!("a {gem}"),
        };
        format!("You take its tithe of {} gold and {g}.", group(gold))
    }
    /// ICU's `{gold, number}`: grouped by threes.
    fn group(n: i64) -> String {
        let s = n.unsigned_abs().to_string();
        let mut out = String::new();
        for (i, c) in s.chars().enumerate() {
            if i > 0 && (s.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        if n < 0 {
            format!("-{out}")
        } else {
            out
        }
    }
    /// COURT_RECKON_TEXT.
    pub fn reckon_call(n: u32) -> String {
        format!("Dagon's Reckoning! Shatter all {n} crystals!")
    }
    pub fn shattered(who: &str, left: u32) -> String {
        let who = if who.is_empty() { "A challenger" } else { who };
        match left {
            0 => format!("{who} shatters the last crystal!"),
            1 => format!("{who} shatters a crystal. 1 remains."),
            n => format!("{who} shatters a crystal. {n} remain."),
        }
    }
    pub const RECKON_BROKEN: &str = "The Reckoning breaks! Strike now!";
    /// COURT_MARKS_TEXT.fed: a Soul-Hungry Warden's feeding.
    pub fn fed(boss: &str, names: &[&str]) -> String {
        let ns: Vec<_> = names.iter().filter(|n| !n.is_empty()).collect();
        match ns.as_slice() {
            [] => format!("{boss} feeds on a fallen challenger's soul."),
            [one] => format!("{boss} feeds on {one}'s soul."),
            [rest @ .., last] => {
                let r: Vec<_> = rest.iter().map(|s| s.to_string()).collect();
                format!("{boss} feeds on the souls of {} and {last}.", r.join(", "))
            }
        }
    }
}

/// A line over the middle of the screen stands for its length: its words at COURT_READ_WPS a second, between these.
pub const COURT_READ_WPS: f64 = 3.5;
pub const COURT_READ_S: [f64; 2] = [1.5, 6.0];
/// courtSaySeconds.
pub fn court_say_seconds(text: &str) -> f64 {
    let words = text.split_whitespace().count() as f64;
    COURT_READ_S[0].max(COURT_READ_S[1].min(words / COURT_READ_WPS))
}

pub const WRATH_WARN_AT_MS: f64 = 60_000.0;
pub const ROAR_AFTER_MS: f64 = 600.0;
pub const FALL_FLASH_MS: f64 = 400.0;
pub const FALL_SHAKE: f64 = 4.0;
pub const COLUMN_BURSTS: u32 = 3;
pub const COLUMN_STEP_MS: f64 = 250.0;
pub const FALL_CARD_MS: f64 = 3000.0;
pub const WAKE_LATE_MS: f64 = 1000.0;
pub const FALL_BURST_UP: f64 = 0.5;
pub const FALL_FLASH_Y: f64 = 3.0;
pub const FALL_FLASH_K: f64 = 4.0;
pub const FALL_FLASH_RANGE: f64 = 40.0;
pub const FALL_NEWS_MS: f64 = 1000.0;
pub const SPUTTER_EVERY_MS: f64 = 500.0;
pub const WRATH_LIGHT_Y: f64 = 6.0;
pub const WRATH_LIGHT_RANGE: f64 = 60.0;
pub const WHITE: [f64; 3] = [1.0, 0.96, 0.9];
const WRATH_RED: [f64; 3] = [1.0, 0.08, 0.04];
pub const RECKON_LATE_MS: f64 = 2000.0;
pub const CRYSTAL_STRIKE_GROWN: f64 = 0.5;
pub const CRYSTAL_LIGHT_RANGE: f64 = 9.0;
pub const CRYSTAL_LIGHT_Y: f64 = 1.6;
/// A magic round on the shared world's clock (ms): one game minute.
pub const COURT_ROUND_MS: f64 = 5000.0;
pub const SPEW_RIM_M: f64 = 2.0;
pub const SPOILS_BURST_COLOR: [f64; 3] = [1.0, 0.78, 0.28];
pub const SPEW_AT_MS: f64 = 1700.0;
pub const RECEIPT_WAIT_MS: f64 = 4000.0;
pub const FALL_CRY_LATE_MS: f64 = 1500.0;
pub const FED_LATE_MS: f64 = 2000.0;
pub const HEAL_SEND_MS: f64 = 1000.0;
pub const WHEEL_PERIL_MS: f64 = 1000.0;

/// markColorOf: his mark's ember, a little brighter than his glow's.
pub fn mark_color_of(ember: [f64; 3]) -> [f64; 3] {
    ember.map(|c| (c * 1.1).min(1.0))
}

/// A title card's three lines: its numeral, its name and its one order.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseCard {
    pub kicker: &'static str,
    pub main: &'static str,
    pub sub: &'static str,
}
pub const PHASE_NUMERALS: [&str; 3] = ["I", "II", "III"];
/// courtPhaseOrder.
pub fn court_phase_order(n: u32) -> Option<&'static str> {
    match n {
        2 => Some("Follow him over the walkway."),
        3 => Some("Follow him to the last court."),
        _ => None,
    }
}
/// courtPhaseCard: phase `n`'s card, a Sundering night's (`sunder`) its own.
pub fn court_phase_card(n: u32, sunder: bool) -> Option<PhaseCard> {
    if sunder && (n == 2 || n == 3) {
        let (main, sub) = if n == 2 { (text::SUNDER, text::SUNDER_SUB) } else { (PHASE_NAMES[2], text::REJOIN_SUB) };
        return Some(PhaseCard { kicker: PHASE_NUMERALS[n as usize - 1], main, sub });
    }
    let sub = court_phase_order(n)?;
    Some(PhaseCard { kicker: PHASE_NUMERALS[n as usize - 1], main: PHASE_NAMES[n as usize - 1], sub })
}

/// spoilsKeep: the court floor his spoils rest on (the court he fell in, SPEW_RIM_M in from its edge).
pub fn spoils_keep(x: f64, z: f64) -> ([f64; 3], f64, f64) {
    let c = COURTS[nearest_court(x, z)];
    let centre = court_to_dungeon(c[0], 0.0, c[1]);
    (centre, COURT_R - SPEW_RIM_M, centre[1])
}

/// The way out of a blow is sought along this many bearings, in these steps, this far, never nearer the rim than this.
pub const PERIL_BEARINGS: u32 = 24;
pub const PERIL_STEP_M: f64 = 0.25;
pub const PERIL_REACH_M: f64 = 20.0;
pub const PERIL_RIM_M: f64 = 0.4;

/// The nearest way out: a unit bearing [dx, dz] and how far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayOut {
    pub dir: [f64; 2],
    pub m: f64,
}

/// wayOut: the nearest way out of `inside` from my feet over court `court`'s floor, or None in reach.
pub fn way_out(inside: &dyn Fn(f64, f64) -> bool, fx: f64, fz: f64, court: usize) -> Option<WayOut> {
    let c = COURTS.get(court).unwrap_or(&COURTS[0]);
    let r = COURT_R - PERIL_RIM_M;
    let mut best: Option<WayOut> = None;
    for b in 0..PERIL_BEARINGS {
        let a = (b as f64 / PERIL_BEARINGS as f64) * PI * 2.0;
        let (dx, dz) = (a.sin(), a.cos());
        let mut m = PERIL_STEP_M;
        while m <= PERIL_REACH_M && best.is_none_or(|w| m < w.m) {
            let (x, z) = (fx + dx * m, fz + dz * m);
            if (x - c[0]).hypot(z - c[1]) > r {
                break;
            }
            if !inside(x, z) {
                best = Some(WayOut { dir: [dx, dz], m });
                break;
            }
            m += PERIL_STEP_M;
        }
    }
    best
}

/// screenBearing: a court-frame bearing as the screen turns it (degrees, 0 ahead, 90 right) for camera `yaw`.
pub fn screen_bearing(dir: [f64; 2], yaw: f64) -> f64 {
    (dir[0] * yaw.cos() - dir[1] * yaw.sin()).atan2(dir[0] * yaw.sin() + dir[1] * yaw.cos()) * 180.0 / PI
}

/// A host body's blow in flight (the relay's `lg.ads` row): its kind and when and where it lands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostAd {
    pub k: f64,
    pub at: f64,
    pub x: f64,
    pub z: f64,
}

/// What the peril reads of the court's state.
#[derive(Clone, Debug, Default)]
pub struct CourtView {
    pub day: Option<f64>,
    pub fell: bool,
    pub wrath: Option<f64>,
    pub phase: f64,
    pub atk: Option<AtkWord>,
    pub ads: Vec<HostAd>,
}

/// The peril on my feet: its name, its wind-up's share, its last moment, its line's colour, the way out as the
/// screen turns it (degrees) and the way itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Peril {
    pub name: &'static str,
    pub t: f64,
    pub now: bool,
    pub color: [f64; 3],
    pub arrow: Option<f64>,
    pub way: Option<WayOut>,
}

/// perilAt: the blow landing soonest on my feet (fx, fz in the court's frame) at `t`, his or his host's, or None.
pub fn peril_at(s: &CourtView, t: f64, p: &Profile, fx: f64, fz: f64, yaw: Option<f64>) -> Option<Peril> {
    if s.day.is_none() || s.fell || s.wrath.is_some() || !fx.is_finite() || !fz.is_finite() {
        return None;
    }
    let mut best: Option<(f64, &'static str, f64, [f64; 3])> = None;
    let mut inside: Option<Box<dyn Fn(f64, f64) -> bool + '_>> = None;
    if let Some(atk) = &s.atk {
        if let Some(a) = attack_by_id(atk.a).filter(|a| a.shape != "all" && atk.at.is_finite()) {
            let (charge, wheel) = (attack("charge"), attack("wheel"));
            let w = windup_of(a, s.phase);
            let run = if a.id == charge.id || a.id == wheel.id { a.active.max(1.0) } else { 0.0 };
            if t >= atk.at - w && t < atk.at + run {
                let head = (a.id == charge.id && t >= atk.at).then(|| charge_head(atk, t)).flatten();
                let from = t.max(atk.at);
                let soon = move |x: f64, z: f64| wheel_strikes(atk, x, z, from + WHEEL_PERIL_MS, from);
                let on = if a.id == wheel.id {
                    soon(fx, fz)
                } else if let (Some(h), Some(e)) = (head, atk.tg.first()) {
                    segment_distance(fx, fz, h[0], h[1], e[0], e[1])
                        <= (charge.width.unwrap_or(0.0) / 2.0).max(p.boss_r)
                } else {
                    in_attack(atk, fx, fz, p)
                };
                if on {
                    let share = if w > 0.0 { ((t - (atk.at - w)) / w).clamp(0.0, 1.0) } else { 1.0 };
                    let at = if a.id == wheel.id { from } else { atk.at };
                    best = Some((at, p.line(a).name, share, telegraph_edge(Some(a))));
                    inside = Some(if a.id == wheel.id {
                        Box::new(soon)
                    } else {
                        Box::new(move |x, z| in_attack(atk, x, z, p))
                    });
                }
            }
        }
    }
    for h in &s.ads {
        let Some(b) = host_blow(h.k) else { continue };
        if !h.at.is_finite() || !(t < h.at) || t < h.at - b.windup || best.is_some_and(|x| x.0 <= h.at) {
            continue;
        }
        if (fx - h.x).hypot(fz - h.z) > b.r {
            continue;
        }
        let name = host_blow_under(h.k, p).map_or(b.name, |u| u.name);
        best = Some((h.at, name, ((t - (h.at - b.windup)) / b.windup).clamp(0.0, 1.0), TELEGRAPH_EDGE));
        let (hx, hz, r) = (h.x, h.z, b.r);
        inside = Some(Box::new(move |x: f64, z: f64| (x - hx).hypot(z - hz) <= r));
    }
    let (at, name, share, color) = best?;
    let way = yaw.filter(|y| y.is_finite()).and_then(|_| way_out(inside.as_deref()?, fx, fz, nearest_court(fx, fz)));
    Some(Peril {
        name,
        t: share,
        now: at - t <= TELEGRAPH_NOW_MS,
        color,
        arrow: way.zip(yaw).map(|(w, y)| screen_bearing(w.dir, y)),
        way,
    })
}

/// An order of the arsenal's as the ground view's peril (src/scenes/gate/gateArsenal.js order).
#[derive(Clone, Debug, PartialEq)]
pub struct OrderPeril {
    pub name: String,
    pub t: f64,
    pub now: bool,
    pub color: [f64; 3],
    pub order: String,
    pub arrow: Option<f64>,
}
/// orderPeril: the order's way as the screen turns it, when it has one.
pub fn order_peril(
    name: &str,
    t: f64,
    now: bool,
    color: Option<[f64; 3]>,
    order: &str,
    dir: Option<[f64; 2]>,
    yaw: Option<f64>,
) -> OrderPeril {
    let dir = dir.filter(|d| d[0].hypot(d[1]) > 1e-6);
    OrderPeril {
        name: name.to_string(),
        t,
        now,
        color: color.unwrap_or(TELEGRAPH_EDGE),
        order: order.to_string(),
        arrow: dir.zip(yaw.filter(|y| y.is_finite())).map(|(d, y)| screen_bearing(d, y)),
    }
}

fn light(at: [f64; 3], c: [f64; 3], k: f64, range: f64) -> PointLight {
    PointLight { pos: at.map(|v| v as f32), range: range as f32, color: c.map(|v| (v * k) as f32) }
}

/// A crystal of Oblivion as drawn: its foot, its growth, its health's share, its seed, its hit flash, broken or not.
#[derive(Clone, Copy, Debug, Default)]
pub struct CrystalDraw {
    pub at: [f64; 3],
    pub grow: f64,
    pub hp: f64,
    pub seed: f64,
    pub flash: f64,
    pub broken: bool,
    pub color: [f64; 3],
}
/// A landing away from him (a meteor's, a hellfire's): where, when, its colour and its light's strength and reach.
#[derive(Clone, Copy, Debug)]
pub struct Landing {
    pub at: [f64; 3],
    pub at0: f64,
    pub color: [f64; 3],
    pub light: [f64; 2],
}

/// What the court's lights read: his place (the court's frame), when he fell, the Wrath in flight, his phase.
#[derive(Clone, Debug, Default)]
pub struct CourtLightState {
    pub standing: bool,
    pub boss_at: [f64; 2],
    pub fall_flash_at: Option<f64>,
    pub wrath_at: Option<f64>,
    pub phase: f64,
}

/// The court's lights (src/scenes/gate/gateCourt.js `lights`, after his own glow, which [`super::gate_boss::boss_glow`] gives): his
/// fall's white flash, the Wrath reddening then white as it lands, each standing crystal breathing, each landing.
pub fn court_lights(s: &CourtLightState, t: f64, crystals: &[CrystalDraw], landings: &[Landing]) -> Vec<PointLight> {
    let mut out = Vec::new();
    if s.standing {
        let [hx, hz] = s.boss_at;
        if let Some(f) = s.fall_flash_at.filter(|&f| t >= f && t - f < FALL_FLASH_MS) {
            out.push(light(
                court_to_dungeon(hx, FALL_FLASH_Y, hz),
                WHITE,
                FALL_FLASH_K * (1.0 - (t - f) / FALL_FLASH_MS),
                FALL_FLASH_RANGE,
            ));
        }
        if let Some(at) = s.wrath_at {
            let c = COURTS[nearest_court(hx, hz)];
            let w = windup_of(attack("wrath"), s.phase);
            let k = (t - (at - w)) / w;
            let pos = court_to_dungeon(c[0], WRATH_LIGHT_Y, c[1]);
            if (0.0..1.0).contains(&k) {
                out.push(light(pos, WRATH_RED, 3.0 * k * k, WRATH_LIGHT_RANGE));
            } else if k >= 1.0 && t - at < FALL_FLASH_MS {
                out.push(light(pos, WHITE, 5.0 * (1.0 - (t - at) / FALL_FLASH_MS), WRATH_LIGHT_RANGE));
            }
        }
    }
    for d in crystals {
        if d.broken || !(d.grow > 0.05) {
            continue;
        }
        let kk = d.grow * (0.55 + 0.45 * d.hp) * (1.1 + 0.25 * (t / 240.0 + d.seed * 6.0).sin() + 0.8 * d.flash);
        out.push(light([d.at[0], d.at[1] + CRYSTAL_LIGHT_Y, d.at[2]], d.color, kk, CRYSTAL_LIGHT_RANGE));
    }
    for b in landings {
        let age = t - b.at0;
        if !(age >= 0.0) || age >= FX_LIGHT_MS {
            continue;
        }
        let kk = b.light[0] * (1.0 - age / FX_LIGHT_MS);
        out.push(light([b.at[0], b.at[1] + LANDING_LIGHT_Y, b.at[2]], b.color, kk, b.light[1]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::gate::brain::profile_of;

    // Pinned from a Node run of src/scenes/gate/gateCourt.js.
    #[test]
    fn words_and_cards_match_the_js() {
        assert_eq!(court_say_seconds("a b c"), 1.5);
        assert!(
            (court_say_seconds("one two three four five six seven eight nine ten eleven") - 3.142857142857143).abs()
                < 1e-15
        );
        assert_eq!(court_say_seconds(""), 1.5);
        let m = mark_color_of(EMBER_COLOR);
        assert!((m[0] - 0.99).abs() < 1e-12 && (m[1] - 0.352).abs() < 1e-12 && (m[2] - 0.11).abs() < 1e-12);
        assert_eq!(court_phase_card(1, false), None);
        assert_eq!(
            court_phase_card(2, false),
            Some(PhaseCard { kicker: "II", main: "The Burning Court", sub: "Follow him over the walkway." })
        );
        assert_eq!(court_phase_card(3, false).unwrap().sub, "Follow him to the last court.");
        assert_eq!(court_phase_card(2, true).unwrap().main, "The Sundering");
        assert_eq!(
            court_phase_card(3, true).unwrap(),
            PhaseCard { kicker: "III", main: "Dagon's Champion", sub: text::REJOIN_SUB }
        );
        assert_eq!(text::tithe(1250, "Amber"), "You take its tithe of 1,250 gold and an Amber.");
        assert_eq!(text::shattered("", 1), "A challenger shatters a crystal. 1 remains.");
        assert_eq!(text::fed("Ruhn", &["A", "B", "C"]), "Ruhn feeds on the souls of A, B and C.");
        assert_eq!(spoils_keep(0.0, 0.0), ([25.6, 0.0, 25.6], 22.0, 0.0));
    }

    #[test]
    fn bearings_and_ways_match_the_js() {
        assert!((screen_bearing([1.0, 0.0], 0.0) - 90.0).abs() < 1e-12);
        assert!((screen_bearing([0.0, 1.0], 0.5) + 28.64788975654116).abs() < 1e-12);
        assert!((screen_bearing([0.6, -0.8], 2.0) - 28.538543327991338).abs() < 1e-12);
        let w = way_out(&|x, z| (x - 0.5).hypot(z) < 3.0, 0.0, 0.0, 0).unwrap();
        assert_eq!((w.dir[0], w.m), (-1.0, 2.5));
        assert!(way_out(&|_, _| true, 0.0, 0.0, 0).is_none());
    }

    #[test]
    fn peril_matches_the_js() {
        let p = profile_of(None, None, false);
        let cleave = attack("cleave");
        let s = CourtView {
            day: Some(1.0),
            phase: 1.0,
            atk: Some(AtkWord {
                i: 3.0,
                a: cleave.id as f64,
                at: 5000.0,
                x: 0.0,
                z: 0.0,
                yw: 0.0,
                tg: vec![[0.0, 3.0]],
                pk: None,
            }),
            ..Default::default()
        };
        let a = peril_at(&s, 4500.0, &p, 0.0, 1.0, Some(0.3)).unwrap();
        assert_eq!((a.name, a.now, a.color), ("Cleave", false, TELEGRAPH_EDGE));
        assert!((a.t - 0.6428571428571429).abs() < 1e-12);
        assert!((a.arrow.unwrap() - 72.81126614607531).abs() < 1e-9);
        assert_eq!(a.way.unwrap().m, 1.5);
        let b = peril_at(&s, 4990.0, &p, 0.0, 1.0, None).unwrap();
        assert!(b.now && b.arrow.is_none() && b.way.is_none());
        assert!(peril_at(&s, 4500.0, &p, 0.0, -5.0, Some(0.0)).is_none());
        assert!(peril_at(&s, 6000.0, &p, 0.0, 1.0, Some(0.0)).is_none());
        let h = CourtView {
            day: Some(1.0),
            phase: 1.0,
            ads: vec![HostAd { k: 0.0, at: 3000.0, x: 2.0, z: 2.0 }],
            ..Default::default()
        };
        let c = peril_at(&h, 2900.0, &p, 2.2, 2.0, Some(1.0)).unwrap();
        assert_eq!((c.name, c.now), ("Bite", true));
        assert!((c.t - 0.8888888888888888).abs() < 1e-12);
        assert!((c.arrow.unwrap() + 57.29577951308232).abs() < 1e-9);
        assert_eq!(c.way.unwrap(), WayOut { dir: [0.0, 1.0], m: 2.0 });
        let o = order_peril("Gaze", 0.4, true, None, "Look away", Some([0.0, 1.0]), Some(0.5));
        assert!((o.arrow.unwrap() + 28.64788975654116).abs() < 1e-12);
    }

    #[test]
    fn lights_flash_redden_and_fade() {
        let s = CourtLightState { standing: true, fall_flash_at: Some(1000.0), ..Default::default() };
        let l = court_lights(&s, 1100.0, &[], &[]);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].pos, [25.6, 3.0, 25.6]);
        assert!((l[0].color[0] - 3.0).abs() < 1e-6);
        assert!(court_lights(&s, 1400.0, &[], &[]).is_empty());
        let w = windup_of(attack("wrath"), 1.0);
        let s = CourtLightState { standing: true, wrath_at: Some(10_000.0), phase: 1.0, ..Default::default() };
        let mid = court_lights(&s, 10_000.0 - w / 2.0, &[], &[]);
        assert!((mid[0].color[0] - 0.75).abs() < 1e-6 && mid[0].pos[1] == 6.0);
        let land = court_lights(&s, 10_100.0, &[], &[]);
        assert!((land[0].color[0] - 3.75).abs() < 1e-6);
        let c = CrystalDraw { grow: 1.0, hp: 1.0, color: [1.0, 0.0, 0.0], ..Default::default() };
        let broken = CrystalDraw { broken: true, ..c };
        assert_eq!(court_lights(&CourtLightState::default(), 0.0, &[c, broken], &[]).len(), 1);
        let land = Landing { at: [0.0; 3], at0: 0.0, color: [1.0; 3], light: [2.0, 10.0] };
        let l = court_lights(&CourtLightState::default(), 225.0, &[], &[land]);
        assert!((l[0].color[0] - 1.0).abs() < 1e-6 && l[0].range == 10.0);
    }
}
