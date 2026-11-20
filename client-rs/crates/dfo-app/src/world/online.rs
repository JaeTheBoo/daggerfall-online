//! The world frame's online rows (dfo-net `scene_feed::SceneRows`, through `WorldSource::scene_rows`) laid on the
//! [`WorldScene`]: the foes' tells keyed by owner and number, the Gate's court floor, the siege's fighters and the
//! camps, the Rocket's stage and the Elite circle. A source that hears no relay answers no rows, and the scene keeps
//! what it had (the offline viewer's sample).

use dfo_net::scene_feed::SceneRows;

use super::frame::{EliteCircle, FoeTells, Rocket, WorldScene};
use super::sections::CampRow;
use super::telegraph::GateFloor;

/// `rows` onto `scene`. `eg_hall`: the place is an Elite Gate hall (only there is the circle drawn).
pub fn lay_rows(scene: &mut WorldScene, mut rows: SceneRows, eg_hall: bool) {
    scene.foes = rows
        .foes
        .into_iter()
        .map(|f| FoeTells {
            owner: f.owner,
            id: f.id,
            health: f.health,
            elite: f.elite,
            staff_boss: f.staff_boss,
            phase: f.phase,
            glint: f.glint,
        })
        .collect();
    // the court rows' own list (COURTS under the night's plan) is the floor's constant here
    scene.gate = rows.gate.map(|g| GateFloor { centre: g.centre, shapes: g.shapes });
    scene.sections.siege = rows.siege;
    // shortcut: the camps keep the wire's world frame; apply campToScene when the app has a scene origin per cell.
    scene.sections.camps = rows.camps.into_iter().map(|c| CampRow { pos: c.pos, lit: c.lit }).collect();
    // the Rocket's mounds stand round the scene's origin (src/scenes/rocketHost.js anchor); a NaN stage is none
    scene.rocket = rows.scene.rocket_at().filter(|at| at.is_finite()).map(|at_ms| Rocket { at_ms, anchor: [0.0; 2] });
    scene.elite = if eg_hall {
        // shortcut: egCircleLights is not ported, so the circle stands unlit; add its lamps when it is.
        rows.scene.elite().map(|r| EliteCircle { seed: r.seed, c: r.c, geo: r.geo, specs: r.specs, lamps: Vec::new() })
    } else {
        None
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_net::foe_feed::FoeTell;

    #[test]
    fn foes_keep_their_owner_and_no_rows_clear_the_rest() {
        let mut scene = WorldScene::default();
        let tell = |owner: &str| FoeTell {
            owner: owner.into(),
            id: 4,
            kind: None,
            health: Some(3.0),
            max: None,
            dead: false,
            elite: true,
            staff_boss: false,
            phase: 1.0,
            glint: None,
        };
        let rows = SceneRows {
            scene: Default::default(),
            foes: vec![tell("a"), tell("b")],
            gate: None,
            siege: Vec::new(),
            camps: Vec::new(),
        };
        lay_rows(&mut scene, rows, false);
        assert_eq!(scene.foes.iter().map(|f| (f.owner.as_str(), f.id)).collect::<Vec<_>>(), [("a", 4), ("b", 4)]);
        assert!(scene.rocket.is_none() && scene.elite.is_none() && scene.gate.is_none());
    }
}
