//! The world frame's online rows (dfo-net `scene_feed::SceneRows`, through `WorldSource::scene_rows`) laid on the
//! [`WorldScene`]: the foes' tells keyed by owner and number, the Gate's court floor, the siege's fighters and the
//! camps, the Rocket's stage and the Elite circle. A source that hears no relay answers no rows, and the scene keeps
//! what it had (the offline viewer's sample).

use dfo_net::scene_feed::SceneRows;
use dfo_terrain::stream::{map_pixel_to_world_coords, SCENE_MAP_RATIO};

use super::frame::{EliteCircle, FoeTells, Rocket, WorldScene};
use super::sections::CampRow;
use super::telegraph::GateFloor;

/// world.js campToScene: a camp's native world point (the wire's frame) in the scene whose origin is pixel `origin`'s
/// corner. The JS adds the floating origin's compensation; the native scene does not recentre, so it has none.
pub fn camp_to_scene(p: [f64; 3], origin: (i32, i32)) -> [f64; 3] {
    let (cx, cz) = map_pixel_to_world_coords(origin.0, origin.1);
    [(p[0] - cx) / SCENE_MAP_RATIO, p[1], (p[2] - cz) / SCENE_MAP_RATIO]
}

/// `rows` onto `scene`. `eg_hall`: the place is an Elite Gate hall (only there is the circle drawn). `origin`: the
/// pixel whose corner is the scene's origin, None off the world's ground (no camp stands there).
pub fn lay_rows(scene: &mut WorldScene, mut rows: SceneRows, eg_hall: bool, origin: Option<(i32, i32)>) {
    // the owners' wound-up blows on their ground (puppetBlows.js applyBlowRecord): a record's `wo` is the place's own
    // frame inside, and the wire's world metres outdoors, brought onto the scene as a camp is (world.js campToWire's
    // inverse; exteriorFoes.js projects a record's points so)
    scene.blows = rows
        .foes
        .iter()
        .filter_map(|f| f.blow.clone().map(|b| (b, f.blow_phase)))
        .map(|(mut blow, held)| {
            if let Some(o) = origin {
                blow.origin = camp_to_scene(blow.origin, o);
            }
            super::telegraph::SceneBlow { blow, held }
        })
        .collect();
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
            bg: f.bg,
            site: f.site, // pkg-winrows-relayfeeds
        })
        .collect();
    // the court rows' own list (COURTS under the night's plan) is the floor's constant here
    scene.gate = rows.gate.map(|g| GateFloor { centre: g.centre, shapes: g.shapes });
    scene.sections.siege = rows.siege;
    scene.sections.camps = match origin {
        Some(o) => rows.camps.into_iter().map(|c| CampRow { pos: camp_to_scene(c.pos, o), lit: c.lit }).collect(),
        None => Vec::new(),
    };
    // the Rocket's mounds stand in the world: the anchor is the scene origin's place there, metres (rocketHost.js
    // anchor); a NaN stage is none
    let anchor = origin.map_or([0.0; 2], |o| {
        let (cx, cz) = map_pixel_to_world_coords(o.0, o.1);
        [cx / SCENE_MAP_RATIO, cz / SCENE_MAP_RATIO]
    });
    scene.rocket = rows.scene.rocket_at().filter(|at| at.is_finite()).map(|at_ms| Rocket { at_ms, anchor });
    scene.elite = if eg_hall {
        rows.scene.elite().map(|r| {
            let lamps = super::eg_lamps::eg_circle_lights(&r.specs);
            EliteCircle { seed: r.seed, c: r.c, geo: r.geo, specs: r.specs, lamps }
        })
    } else {
        None
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_net::foe_feed::FoeTell;

    #[test]
    fn a_camp_stands_in_the_scene_of_its_pixel_on_the_bay_and_past_it() {
        for origin in [(207, 213), (1210, -40)] {
            let (cx, cz) = map_pixel_to_world_coords(origin.0, origin.1);
            let p = camp_to_scene([cx + 400.0, 3.5, cz + 800.0], origin);
            assert_eq!(p, [10.0, 3.5, 20.0], "pixel {origin:?}");
        }
    }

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
            bg: 0,
            blow: None,
            blow_phase: None,
            site: None,
        };
        let rows = SceneRows {
            scene: Default::default(),
            foes: vec![tell("a"), tell("b")],
            gate: None,
            siege: Vec::new(),
            camps: Vec::new(),
        };
        lay_rows(&mut scene, rows, false, None);
        assert_eq!(scene.foes.iter().map(|f| (f.owner.as_str(), f.id)).collect::<Vec<_>>(), [("a", 4), ("b", 4)]);
        assert!(scene.rocket.is_none() && scene.elite.is_none() && scene.gate.is_none());
    }

    #[test]
    fn an_outdoor_blow_stands_where_its_camp_would() {
        let (cx, cz) = map_pixel_to_world_coords(100, 200);
        let at = [cx + 400.0, 3.5, cz + 800.0];
        let blow = dfo_actors::ai::foe_blows::make_blow("slam", at, 0.0, 0.0, None, "poise", None);
        let tell = FoeTell {
            owner: "a".into(),
            id: 1,
            kind: None,
            health: None,
            max: None,
            dead: false,
            elite: false,
            staff_boss: false,
            phase: 0.0,
            glint: None,
            bg: 0,
            blow,
            blow_phase: None,
            site: None,
        };
        let rows =
            SceneRows { scene: Default::default(), foes: vec![tell], gate: None, siege: Vec::new(), camps: Vec::new() };
        let mut scene = WorldScene::default();
        lay_rows(&mut scene, rows, false, Some((100, 200)));
        assert_eq!(scene.blows[0].blow.origin, camp_to_scene(at, (100, 200)));
    }
}
