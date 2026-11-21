//! The arena watches the Remnant (src/scenes/superDungeon/sdArenaWatch.js): what each pillar's clock hands point at
//! (watchAt: the Remnant's heart, outside time the nearest Echo standing, once it fell the way home), the marks under
//! the bodies standing, and the Reset's dimming of the arena's lamps, which this host lays on the realm's lamp lights.
//!
//! The hands are drawn by the pillars' pass (src/render/superDungeon/sdPillarPass.js) and the marks by the gate's
//! telegraph pass, neither of which dfo-render stands yet: both are held here for them.

use dfo_events::super_dungeon::fight::SdFightState;
use dfo_hosts::halls::sd_fx::{clear_of_pillars, SD_PILLAR_CLEAR_M};
use dfo_hosts::sd::arena_watch::{
    arena_at, sd_arena_marks, sd_pillar_hands_at, BodyPose, Mark, Watch, SD_WATCH_HOME_Y,
};
use dfo_render::PointLight;
use dfo_scene::sd::remnant::{remnant_scale, HEART_Y};
use dfo_scenerules::scenes::super_dungeon::sd_remnant::{echo_pose, remnant_pose, SdPose};

fn body(p: SdPose) -> BodyPose {
    BodyPose { x: p.x, z: p.z, yw: p.yw, sink: p.sink, shown: p.shown }
}
fn lost(s: &SdFightState) -> bool {
    s.lost > 0.0
}

/// watchAt: what the arena watches at `tau` of the fight `s` (the dungeon's frame).
pub fn watch_at(s: &SdFightState, tau: f64) -> Watch {
    let a = arena_at();
    if s.fi > 0.0 && s.fell.is_some() && !lost(s) {
        let [x, z] = clear_of_pillars(s.rem.x, s.rem.z, SD_PILLAR_CLEAR_M);
        return Watch::One([a[0] + x, a[1] + SD_WATCH_HOME_Y, a[2] + z]);
    }
    let p = remnant_pose(s, tau);
    if p.shown {
        return Watch::One([a[0] + p.x, a[1] + HEART_Y - p.sink, a[2] + p.z]);
    }
    let echo = |e| {
        let q = echo_pose(s, e, tau);
        q.shown.then(|| [a[0] + q.x, a[1] + HEART_Y * remnant_scale(true) - q.sink, a[2] + q.z])
    };
    match [echo(0), echo(1)] {
        [None, None] => Watch::Nothing,
        e => Watch::Echoes(e),
    }
}

/// sdArenaMarksAt: the marks under the bodies standing at `t`.
pub fn marks_at(s: &SdFightState, t: f64) -> Vec<Mark> {
    let ended = s.fell.is_some() || (s.fi > 0.0 && lost(s));
    let echo =
        |e: usize| s.ec.as_ref().and_then(|ec| ec.get(e)).filter(|q| q.h > 0.0).map(|_| body(echo_pose(s, e, t)));
    sd_arena_marks(ended, body(remnant_pose(s, t)), [echo(0), echo(1)])
}

/// The pillars' sixteen hands at `t` of the fight `s`.
pub fn hands_at(s: &SdFightState, t: f64) -> [f64; 16] {
    sd_pillar_hands_at(t, |tau| watch_at(s, tau))
}

/// The Reset's dimming laid on the realm's lamps among `points` (those standing within a centimetre of one of `lamps`).
pub fn dim_lamps(points: &mut [PointLight], lamps: &[[f64; 3]], dim: f64) {
    if dim >= 1.0 {
        return;
    }
    let near = |p: &PointLight| lamps.iter().any(|l| (0..3).all(|i| (f64::from(p.pos[i]) - l[i]).abs() < 0.01));
    for p in points.iter_mut().filter(|p| near(p)) {
        p.color = p.color.map(|c| c * dim as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::super_dungeon::fight::sd_fight_empty;

    #[test]
    fn the_pillars_watch_the_waiting_remnant_and_mark_it() {
        let s = sd_fight_empty();
        assert!(matches!(watch_at(&s, 0.0), Watch::One(_)));
        assert_eq!(marks_at(&s, 0.0).len(), 1, "a mark under the Remnant standing");
        assert!(hands_at(&s, 5000.0).iter().all(|h| h.is_finite()));
    }

    #[test]
    fn the_reset_dims_the_lamps_alone() {
        let l = PointLight { pos: [1.0, 2.0, 3.0], range: 1.0, color: [1.0; 3] };
        let other = PointLight { pos: [9.0, 2.0, 3.0], ..l };
        let mut pts = [l, other];
        dim_lamps(&mut pts, &[[1.0, 2.0, 3.0]], 0.4);
        assert_eq!(pts[0].color, [0.4; 3]);
        assert_eq!(pts[1].color, [1.0; 3]);
    }
}
