//! The Starfall host's display side (scenes/starfall/starfallHost.js): whether the event stands on this screen, the
//! stone's glow and the landing's flash light, the beacon's strength as the star's light fails or it is held, the
//! compass mark, the hum near a fallen star, and which star sound a ledger's move plays. The crater and the stone are
//! dfo-scene's `starfall`; the sky's omen, streak, rings and beacons are render/starfall's pass (not ported yet).
//!
//! Left to the rules (dfo-scenerules): the night's sites, standing and defending the coven, the master's hand-on, the
//! ledgers, the blows' store, the spoils and the rewards (starRewards.js).

use dfo_events::starfall::law::{starfall_runs, STAR_AFTER_MS, STAR_LIFE_MS};
use dfo_scene::starfall::model::STAR_STONE_H;

pub const STAR_BUILD_M: f64 = 1500.0;
pub const STAR_FLASH_LIGHT_M: f64 = 400.0;
pub const STAR_GLOW_RANGE: f64 = 14.0;
pub const STAR_GLOW_REACH_M: f64 = 90.0;
pub const STAR_HELD_FADE_MS: f64 = 60_000.0;
pub const STAR_BEACON_DIM: f64 = 0.3;
pub const STAR_HUM_MS: f64 = 7000.0;
/// The hum plays for a player this near a fallen star.
pub const STAR_HUM_M: f64 = 40.0;
pub const STAR_GROUND_EVERY: u32 = 20;
pub const STAR_GROUND_TOL: f64 = 0.01;
pub const STAR_COARSE_EVERY: u32 = 600;
/// The crater's floor is drawn this far toward the eye (polygon offset factor and units).
pub const STAR_FLOOR_OFFSET: [f32; 2] = [-1.0, -4.0];
/// render/starfall/starfallPass.js STAR_FLASH_MS; net/starfall/starfallLaw.js STAR_LIGHT; starfallClient.js
/// STAR_HUD_M and STAR_SHAKE_M.
pub const STAR_FLASH_MS: f64 = 1600.0;
pub const STAR_LIGHT: f64 = 100.0;
pub const STAR_HUD_M: f64 = 400.0;
pub const STAR_SHAKE_M: f64 = 300.0;
pub fn star_bucket(key: &str) -> String {
    format!("star:{key}")
}

/// starfallStands: the festival open, or a star landed inside it still standing.
pub fn starfall_stands(now_ms: f64) -> bool {
    starfall_runs(now_ms) || starfall_runs(now_ms - STAR_LIFE_MS - STAR_AFTER_MS)
}

fn flat_dist(a: [f64; 3], f: [f64; 3]) -> f64 {
    (a[0] - f[0]).hypot(a[2] - f[2])
}

/// The stone's glow for a player near the nearest standing star (not lost): (position, range).
pub fn star_glow(heart: [f64; 3], feet: [f64; 3], lost: bool) -> Option<([f64; 3], f64)> {
    (flat_dist(heart, feet) <= STAR_GLOW_REACH_M && !lost)
        .then_some(([heart[0], heart[1] + STAR_STONE_H * 0.6, heart[2]], STAR_GLOW_RANGE))
}

/// The landing's flash light while it burns near (`since` ms after the fall): (position, range).
pub fn star_flash(heart: [f64; 3], feet: [f64; 3], since: f64) -> Option<([f64; 3], f64)> {
    ((0.0..STAR_FLASH_MS).contains(&since) && flat_dist(heart, feet) <= STAR_FLASH_LIGHT_M * 4.0)
        .then_some(([heart[0], heart[1] + 20.0, heart[2]], STAR_FLASH_LIGHT_M * (1.0 - since / STAR_FLASH_MS)))
}

/// The beacon's fade: held, it thins over STAR_HELD_FADE_MS from its hold; lost, none; standing, it comes up over
/// three seconds and dims with the star's light (`lt`, the cell's word).
pub fn beacon_fade(since_fall: f64, lt: Option<f64>, held_at: Option<f64>, lost: bool, now: f64) -> f64 {
    if let Some(h) = held_at {
        return (1.0 - (now - h) / STAR_HELD_FADE_MS).max(0.0);
    }
    if lost {
        return 0.0;
    }
    let dim = lt
        .filter(|l| l.is_finite())
        .map_or(1.0, |l| STAR_BEACON_DIM + (1.0 - STAR_BEACON_DIM) * (l / STAR_LIGHT).clamp(0.0, 1.0));
    (since_fall / 3000.0).min(1.0) * dim
}

/// The compass's mark: the nearest of the stars in this player's region (each its heart), as the scene's [x, z].
pub fn compass_mark(hearts: &[[f64; 3]], feet: [f64; 3]) -> Option<[f64; 2]> {
    hearts.iter().min_by(|a, b| flat_dist(**a, feet).total_cmp(&flat_dist(**b, feet))).map(|h| [h[0], h[2]])
}

/// Whether the hum plays now: a fallen star near, its last hum STAR_HUM_MS ago.
pub fn hum_due(fallen: bool, d: f64, t: f64, hum_at: f64) -> bool {
    fallen && d <= STAR_HUM_M && t - hum_at >= STAR_HUM_MS
}

/// The fall's sound, louder the nearer (`d` m to the heart).
pub fn fall_volume(d: f64) -> f64 {
    0.5 + 0.5 * (1.0 - d / 8000.0).max(0.0)
}

/// The ground shakes for a player this near a landing, by this much.
pub fn landing_shake(d: f64) -> Option<f64> {
    (d <= STAR_SHAKE_M).then(|| 4.0 * (1.0 - d / STAR_SHAKE_M))
}

/// A ledger's phase, as the star sounds read its moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StarPhase {
    Wave,
    Breath,
    Master,
    Held,
    Lost,
    Other,
}

/// The star sounds (systems/starfall/starSounds.js keys) a ledger's move plays at the star, and their volume.
pub fn ledger_sounds(now: StarPhase, was: StarPhase, light_fell: bool, own: bool) -> Vec<(&'static str, f64)> {
    let mut out = Vec::new();
    let entered = |p| now == p && was != p;
    if entered(StarPhase::Master) {
        out.push(("master", 1.0));
    }
    if entered(StarPhase::Held) {
        out.push(("held", 1.0));
    }
    if entered(StarPhase::Lost) {
        out.push(("dark", 1.0));
    }
    if light_fell && !own {
        out.push(("blow", 0.6));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lights_beacon_and_marks() {
        let h = [0.0, 10.0, 0.0];
        assert_eq!(star_glow(h, [50.0, 0.0, 0.0], false), Some(([0.0, 11.5, 0.0], STAR_GLOW_RANGE)));
        assert!(star_glow(h, [100.0, 0.0, 0.0], false).is_none() && star_glow(h, [0.0; 3], true).is_none());
        assert_eq!(star_flash(h, [0.0; 3], 800.0), Some(([0.0, 30.0, 0.0], 200.0)));
        assert!(star_flash(h, [0.0; 3], 1600.0).is_none());
        assert_eq!(beacon_fade(1500.0, None, None, false, 0.0), 0.5);
        assert!((beacon_fade(6000.0, Some(0.0), None, false, 0.0) - 0.3).abs() < 1e-12);
        assert_eq!(beacon_fade(6000.0, Some(50.0), Some(0.0), false, 30_000.0), 0.5);
        assert_eq!(beacon_fade(6000.0, None, None, true, 0.0), 0.0);
        assert_eq!(compass_mark(&[[5.0, 0.0, 5.0], [1.0, 0.0, 1.0]], [0.0; 3]), Some([1.0, 1.0]));
        assert!(hum_due(true, 30.0, 8000.0, 0.0) && !hum_due(true, 30.0, 6000.0, 0.0));
        assert_eq!(landing_shake(150.0), Some(2.0));
        assert_eq!(ledger_sounds(StarPhase::Held, StarPhase::Wave, true, false), vec![("held", 1.0), ("blow", 0.6)]);
        assert!(ledger_sounds(StarPhase::Held, StarPhase::Held, true, true).is_empty());
    }
}
