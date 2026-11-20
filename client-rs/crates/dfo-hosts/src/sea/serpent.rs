//! The sea serpent as it is shown (the display half of src/scenes/serpentHost.js): each attack's sound as it is begun,
//! its spray and sound as it lands, its telegraph laid on the sea while it winds up, and the boss bar's attack row.
//! The fight itself (its body, blows, coil, venom and wrecks) is dfo-events' serpent law and the relay's; the host
//! hands in the scene points.

use dfo_events::serpent::brain::{Attack, MAEL_R};

/// A sound to play: its key, where, and its volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    pub sound: &'static str,
    pub at: [f64; 3],
    pub vol: f64,
}

/// An attack's sound as it is begun: a roar or a cry from its head up high, a hiss as it spits or coils, the sea's
/// bubbling where a breach, a ram or the maelstrom will land. `head` and `target` are scene [x, z].
pub fn begun_cue(a: &Attack, head: [f64; 2], target: [f64; 2], sea_y: f64) -> Option<Cue> {
    let at = |p: [f64; 2], up: f64| [p[0], sea_y + up, p[1]];
    match a.key {
        "roar" | "cry" => Some(Cue { sound: "roar", at: at(head, 18.0), vol: 1.0 }),
        "spit" | "coil" => Some(Cue { sound: "hiss", at: at(head, 10.0), vol: 0.9 }),
        "breach" | "ram" | "mael" => Some(Cue { sound: "bubbles", at: at(target, 0.0), vol: 0.8 }),
        _ => None,
    }
}

/// A spray on the sea: its kind and scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spray {
    pub kind: &'static str,
    pub scale: f64,
}

/// An attack's landing, for every screen: the spray and the sound at `at` (a scene point on the sea).
pub fn landed_cue(a: &Attack, at: [f64; 3]) -> (Option<Spray>, Option<Cue>) {
    let fx = |kind, scale| Some(Spray { kind, scale });
    let snd = |sound, vol| Some(Cue { sound, at, vol });
    match a.key {
        "breach" => (fx("breach", 1.6), snd("breach", 1.0)),
        "lash" => (fx("lash", 1.3), snd("lash", 1.0)),
        "spit" => (fx("venom", 1.0), snd("splash", 0.7)),
        "roar" => (fx("roar", 1.0), None),
        "coil" => (fx("breach", 1.1), None),
        _ => (None, None),
    }
}

/// A turn of the fight said once: its words.
pub fn phase_line(boss: &str, phase_name: &str) -> String {
    format!("{boss}: {phase_name}")
}
pub fn coil_broke_line(who: &str, boss: &str) -> String {
    format!("{who} breaks the coil! {boss} reels, stunned. Strike its head!")
}
pub fn coil_crush_line(mine: bool) -> String {
    format!("The coil crushes {}!", if mine { "your ship" } else { "a ship" })
}

/// A telegraph laid on the sea: the attack's shape and its numbers, its centre and end (scene [x, z]), how far through
/// its wind-up (`k`), whether it has landed and whether it is laid on my ship.
#[derive(Debug, Clone, PartialEq)]
pub struct Tele {
    pub shape: &'static str,
    pub key: &'static str,
    pub c: [f64; 2],
    pub e: Option<[f64; 2]>,
    pub r: f64,
    pub r0: f64,
    pub r1: f64,
    pub width: f64,
    pub arc: f64,
    pub yw: f64,
    pub k: f64,
    pub landed: bool,
    pub mine: bool,
}

/// How far through its wind-up an attack landing at `at` is at `t`, its word first drawn at `seen` (the wind-up's
/// start where it was not seen).
pub fn windup_share(a: &Attack, at: f64, seen: Option<f64>, t: f64) -> f64 {
    let from = seen.unwrap_or(at - a.windup);
    ((t - from) / (at - from).max(1.0)).clamp(0.0, 1.0)
}

/// The telegraph of the attack in flight at `t`, or None: its shape while it winds up and plays, the maelstrom's waters
/// (a disc of MAEL_R about its eye) while it winds up and no maelstrom turns yet.
#[allow(clippy::too_many_arguments)]
pub fn telegraph(
    a: &Attack,
    at: f64,
    seen: Option<f64>,
    t: f64,
    c: [f64; 2],
    e: Option<[f64; 2]>,
    yw: f64,
    mine: bool,
    mael_live: bool,
) -> Option<Tele> {
    let k = windup_share(a, at, seen, t);
    if a.shape != "none" && t <= at + a.active.max(400.0) {
        return Some(Tele {
            shape: a.shape,
            key: a.key,
            c,
            e,
            r: a.r.unwrap_or(0.0),
            r0: a.r0.unwrap_or(0.0),
            r1: a.r1.unwrap_or(0.0),
            width: a.width.unwrap_or(0.0),
            arc: a.arc.unwrap_or(0.0),
            yw,
            k,
            landed: t >= at,
            mine,
        });
    }
    if a.key == "mael" && t < at && !mael_live {
        return Some(Tele {
            shape: "disc",
            key: a.key,
            c,
            e: None,
            r: MAEL_R,
            r0: 0.0,
            r1: 0.0,
            width: 0.0,
            arc: 0.0,
            yw: 0.0,
            k,
            landed: false,
            mine: false,
        });
    }
    None
}

/// The boss bar's attack row: the attack being wound up, its name, its wind-up's share and whether it is aimed at my
/// ship (`aimed`, the strike law's answer). A cry or the maelstrom shows its name before it lands.
#[derive(Debug, Clone, PartialEq)]
pub struct BarAttack {
    pub key: &'static str,
    pub name: &'static str,
    pub t: f64,
    pub aimed: bool,
}

pub fn bar_attack(a: &Attack, at: f64, seen: Option<f64>, t: f64, aimed: bool) -> Option<BarAttack> {
    if a.shape != "none" && t <= at + a.active.max(400.0) {
        return Some(BarAttack { key: a.key, name: a.name, t: windup_share(a, at, seen, t), aimed });
    }
    if matches!(a.key, "cry" | "mael") && t < at {
        return Some(BarAttack { key: a.key, name: a.name, t: 0.0, aimed: false });
    }
    None
}

/// The maelstrom's fade as the serpent dies (1 while it lives).
pub fn mael_fade(fell_at: Option<f64>, t: f64) -> f64 {
    fell_at.map_or(1.0, |f| (1.0 - (t - f) / dfo_events::serpent::law::SERPENT_DIVE_MS).max(0.0))
}

/// A venom pool's fade over its last two seconds.
pub fn venom_fade(until: f64, t: f64) -> f64 {
    ((until - t) / 2000.0).min(1.0)
}

/// The ward's shine over its last SERPENT_SHIELD_MS.
pub fn shield_share(warded_until: f64, t: f64) -> f64 {
    if t < warded_until {
        ((warded_until - t) / dfo_events::serpent::brain::SERPENT_SHIELD_MS).min(1.0)
    } else {
        0.0
    }
}

/// src/scenes/serpentHost.js WAKE_MS: a dash's wake splashes at most this often (the fight's clock).
pub const WAKE_MS: f64 = 150.0;

/// Whether a wake's splash is due at `t`, the last at `last`.
pub fn wake_due(last: f64, t: f64) -> bool {
    !(t >= last && t - last < WAKE_MS)
}
