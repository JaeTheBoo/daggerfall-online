//! The faithful's rite at a breach's circle (src/scenes/riteHost.js), its display side: the rite's words, the flames on
//! the braziers, the altar and the camp's fire (three batches a share of the cycle apart, so the ring never flickers
//! as one), the circle's two lights, the pillar of smoke from the omen until the breach opens, and the sigil drawn
//! only for an eye near it. The stone is dfo-scene's `gate::rite`.
//!
//! Left to the rules (dfo-scenerules): who springs the faithful and when, their tending and waking, the hub's broken
//! and cleared words, the casket's seeding and opening, the rite's memory and the words' resend law.

use dfo_scene::gate::rite::{RITE_ALTAR, RITE_BRAZIER_H, RITE_BRAZIER_R};

pub mod text {
    /// src/net/wire.js GATE_TOP_MAX: the breakers named at most.
    pub const GATE_TOP_MAX: usize = 3;
    fn list_of(xs: &[String]) -> String {
        match xs {
            [] => String::new(),
            [one] => one.clone(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        }
    }
    /// The hub's word of the circle's rite broken, near `near`, by its breakers (`n` all of them).
    pub fn broken(near: &str, by: &[&str], n: usize) -> String {
        let names: Vec<String> =
            by.iter().filter(|b| !b.is_empty()).take(GATE_TOP_MAX).map(|s| s.to_string()).collect();
        let others = n.saturating_sub(names.len());
        let by_words = if names.is_empty() {
            String::new()
        } else {
            let mut all = names;
            if others > 0 {
                all.push(format!("{others} other{}", if others == 1 { "" } else { "s" }));
            }
            format!(", by {}", list_of(&all))
        };
        format!("The faithful's rite is broken near {near}{by_words}.")
    }
    pub const PASS: &str = "The faithful pass into the breach.";
    pub const SEALED: &str = "Sealed by the faithful's rite.";
    pub const CHEST: &str = "The Faithful's Chest";
    pub const SEALED_SUB: &str = "Sealed";
    pub const OPENED_SUB: &str = "Opened";
    pub const SUMMONER: &str = "the Summoner";
    pub const FAITHFUL: &str = "Dagon's Faithful";
    /// Their mark on the Overworld, and the attack's question.
    pub fn mark(n: u32) -> String {
        if n == 1 {
            FAITHFUL.to_string()
        } else {
            format!("{FAITHFUL}, {n}")
        }
    }
    pub fn mark_ask(n: u32) -> String {
        if n == 1 {
            FAITHFUL.to_string()
        } else {
            format!("{FAITHFUL} ({n})")
        }
    }
}

pub const RITE_SPRING_M: f64 = 100.0;
pub const RITE_SIGHT_M: f64 = 12.0;
pub const RITE_ALERT_M: f64 = 30.0;
pub const RITE_TEND_M: f64 = 200.0;
pub const RITE_CHEST_SEED_M: f64 = 40.0;
/// The circle's lights reach a player this near.
pub const RITE_LIGHT_REACH_M: f64 = 70.0;
pub const RITE_GLOW_RANGE: f64 = RITE_BRAZIER_R + 6.0;
/// src/systems/survival/camp.js FIRE_FLAT and FIRE_LIGHT_RANGE: the camp fire's flat and its light.
pub const FIRE_FLAT: (u32, u32) = (210, 1);
pub const FIRE_LIGHT_RANGE: f64 = 12.0;
pub const RITE_SMOKE_IN_MS: f64 = 8000.0;
pub const RITE_SMOKE_OUT_MS: f64 = 30_000.0;
/// src/render/riteSmoke.js SMOKE_FADE_MIN: under this the smoke is not drawn.
pub const SMOKE_FADE_MIN: f64 = 0.001;
pub const RITE_GROUND_EVERY: u32 = 15;
pub const RITE_GROUND_TOL: f64 = 0.01;
/// The burned earth no grass grows on, from the heart.
pub const RITE_BARE_R: f64 = RITE_BRAZIER_R + 1.0;
pub const RITE_BUCKET: &str = "wb:rite";
pub const RITE_SIGIL_DRAW_M: f64 = 250.0;
pub const RITE_FLAME_SCALE: f64 = 0.8;
pub const RITE_FLAME_PHASES: u32 = 3;

/// The smoke's strength at `t`: fading in from the omen (`from`), thinning after the opening (`to`); 0 under the
/// pass's own threshold.
pub fn smoke_fade(from: f64, to: f64, t: f64) -> f64 {
    let v = ((t - from) / RITE_SMOKE_IN_MS).clamp(0.0, 1.0).min((1.0 - (t - to) / RITE_SMOKE_OUT_MS).max(0.0));
    if v > SMOKE_FADE_MIN {
        v
    } else {
        0.0
    }
}

/// The circle's flames in their three batches: the even braziers and the altar, the odd braziers, the camp's fire.
/// `tops` each brazier's foot (scene), `heart` the altar's foot, `camp` the fire's foot; `fire` the camp fire's
/// size (m). Answers each batch's flame size and its flames' feet.
pub fn flame_sets(
    tops: &[[f64; 3]],
    heart: [f64; 3],
    camp: [f64; 3],
    fire: [f64; 2],
) -> [([f64; 2], Vec<[f64; 3]>); 3] {
    let up = |p: [f64; 3], h: f64| [p[0], p[1] + h, p[2]];
    let small = [fire[0] * RITE_FLAME_SCALE, fire[1] * RITE_FLAME_SCALE];
    let ring: Vec<_> = tops.iter().map(|&p| up(p, RITE_BRAZIER_H)).collect();
    let mut even: Vec<_> = ring.iter().step_by(2).copied().collect();
    even.push(up(heart, RITE_ALTAR[2]));
    let odd: Vec<_> = ring.iter().skip(1).step_by(2).copied().collect();
    [(small, even), (small, odd), (fire, vec![camp])]
}

/// The flames' frame in batch `i`, a share of the cycle on from the last (`f` the shared clock's frame).
pub fn flame_frame(f: u32, i: u32, count: u32) -> u32 {
    (f + ((i * count) as f64 / RITE_FLAME_PHASES as f64).round() as u32) % count
}

/// The circle's two lights for a player within reach: the braziers' glow over the heart and the camp's fire. Each
/// is (position, range); the host gives them its fire colour.
pub fn rite_lights(heart: [f64; 3], camp: [f64; 3], feet: Option<[f64; 3]>) -> Vec<([f64; 3], f64)> {
    match feet {
        Some(f) if (f[0] - heart[0]).hypot(f[2] - heart[2]) <= RITE_LIGHT_REACH_M => vec![
            ([heart[0], heart[1] + RITE_BRAZIER_H + 0.4, heart[2]], RITE_GLOW_RANGE),
            ([camp[0], camp[1] + 0.6, camp[2]], FIRE_LIGHT_RANGE),
        ],
        _ => Vec::new(),
    }
}

/// Whether the sigil draws for an eye at `eye` (no eye: drawn).
pub fn sigil_drawn(heart: [f64; 3], eye: Option<[f64; 3]>) -> bool {
    eye.is_none_or(|e| (e[0] - heart[0]).hypot(e[1] - heart[1]).hypot(e[2] - heart[2]) <= RITE_SIGIL_DRAW_M)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_match_the_js() {
        assert_eq!(text::broken("Daggerfall", &[], 0), "The faithful's rite is broken near Daggerfall.");
        assert_eq!(
            text::broken("Wayrest", &["Ann", "", "Bo", "Cy", "Di"], 6),
            "The faithful's rite is broken near Wayrest, by Ann, Bo, Cy and 3 others."
        );
        assert_eq!(text::broken("X", &["Ann"], 2), "The faithful's rite is broken near X, by Ann and 1 other.");
        assert_eq!(text::mark(1), "Dagon's Faithful");
        assert_eq!(text::mark_ask(4), "Dagon's Faithful (4)");
    }

    #[test]
    fn smoke_flames_and_lights() {
        assert_eq!(smoke_fade(0.0, 100_000.0, 4000.0), 0.5);
        assert_eq!(smoke_fade(0.0, 100_000.0, 50_000.0), 1.0);
        assert_eq!(smoke_fade(0.0, 100_000.0, 115_000.0), 0.5);
        assert_eq!(smoke_fade(0.0, 100_000.0, 130_000.0), 0.0);
        let tops: Vec<[f64; 3]> = (0..7).map(|i| [i as f64, 0.0, 0.0]).collect();
        let s = flame_sets(&tops, [0.0; 3], [5.0, 0.0, 5.0], [1.0, 2.0]);
        assert_eq!((s[0].1.len(), s[1].1.len(), s[2].1.len()), (5, 3, 1));
        assert_eq!(s[0].1[4], [0.0, 0.95, 0.0]);
        assert_eq!(s[1].0, [0.8, 1.6]);
        assert_eq!([0, 1, 2].map(|i| flame_frame(0, i, 6)), [0, 2, 4]);
        assert_eq!(rite_lights([0.0; 3], [1.0, 0.0, 1.0], Some([60.0, 0.0, 0.0])).len(), 2);
        assert!(rite_lights([0.0; 3], [1.0, 0.0, 1.0], Some([80.0, 0.0, 0.0])).is_empty());
        assert!(!sigil_drawn([0.0; 3], Some([0.0, 300.0, 0.0])));
    }
}
