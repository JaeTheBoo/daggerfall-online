//! The classic skins' quick-loot pick (src/ui/worldPlaque.js `worldHoverFrame`, src/systems/classicLootFrame.js): the
//! body under the crosshair, whose pile the classic loot panel (ui/classicLootPanel.js) shows and whose lit row the
//! activate key takes.
//!
//! The bodies are the encounter pool's (`hosts::combat::foes`); their lists are the game server's (`hosts::gs::body`).

/// src/player/activate.js CORPSE_ACTIVATION_DISTANCE: how near a body must be to be searched, metres.
pub const REACH_M: f64 = 3.75;
/// A body's middle above its feet, metres: what the crosshair's ray aims at.
const BODY_MID_M: f64 = 0.3;
/// The ray's slack about a body's middle, metres.
// CLIENT-DECIDES: the JS casts the crosshair's ray at the body's collider; here a body is the sphere about its middle,
// since the client holds no collider for another's foe.
const BODY_RADIUS_M: f64 = 0.6;

/// The body (`key`, feet) the ray from `eye` along `dir` (unit) meets first within reach, or None.
pub fn pile_under(eye: [f64; 3], dir: [f64; 3], bodies: &[(u64, [f64; 3])]) -> Option<u64> {
    let mut best: Option<(f64, u64)> = None;
    for &(key, feet) in bodies {
        let c = [feet[0] - eye[0], feet[1] + BODY_MID_M - eye[1], feet[2] - eye[2]];
        let along = c[0] * dir[0] + c[1] * dir[1] + c[2] * dir[2];
        if along <= 0.0 || along > REACH_M + BODY_RADIUS_M {
            continue;
        }
        let off = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2] - along * along).max(0.0).sqrt();
        if off <= BODY_RADIUS_M && best.is_none_or(|b| along < b.0) {
            best = Some((along, key));
        }
    }
    best.map(|b| b.1)
}

/// classicLootFrame's frame for the body under the crosshair: its key and its rows, once the server's list is on it
/// and it may be searched; None for no body, or a body with nothing to show.
pub fn pile_frame(
    bodies: &crate::hosts::gs::body::Bodies,
    pool: &crate::hosts::combat::foes::FoePool,
    cam: &dfo_render::camera::Camera,
) -> Option<(u64, dfo_ui_cards::loot_panel::LootFrame)> {
    use crate::hosts::combat::foes::BodyWord;
    let lying: Vec<(u64, [f64; 3])> = pool
        .keys()
        .into_iter()
        .filter_map(|k| pool.get(k).filter(|f| f.dead && f.body != BodyWord::Unset).map(|f| (k, f.feet)))
        .collect();
    let key = pile_under(cam.eye.map(f64::from), cam.forward().map(f64::from), &lying)?;
    let b = bodies.of(key).filter(|b| b.filled && !b.shut && !b.list.is_empty())?;
    let rules = crate::hosts::gather::haul::rules();
    let rows = b
        .list
        .iter()
        .filter_map(dfo_items::Item::from_value)
        .map(|it| dfo_ui_cards::loot_panel::LootRow {
            name: rules.item_long_name(&it, Default::default()),
            stack: it.get("stackCount").and_then(serde_json::Value::as_f64).unwrap_or(1.0).max(1.0) as u32,
            mine: false,
        })
        .collect();
    Some((key, dfo_ui_cards::loot_panel::LootFrame { title: "Body".into(), rows, above: 0, rest: 0 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crosshair_finds_the_nearest_body_on_its_ray() {
        let eye = [0.0, 1.7, 0.0];
        let down = {
            let (x, y, z) = (0.0, -1.4f64, 2.0f64);
            let l = (x * x + y * y + z * z).sqrt();
            [x / l, y / l, z / l]
        };
        let bodies = [(1, [0.0, 0.0, 2.0]), (2, [0.0, 0.0, 3.4]), (3, [2.0, 0.0, 2.0])];
        assert_eq!(pile_under(eye, down, &bodies), Some(1));
        assert_eq!(pile_under(eye, [0.0, 0.0, -1.0], &bodies), None, "behind the eye");
        assert_eq!(pile_under(eye, down, &[(9, [0.0, 0.0, 9.0])]), None, "out of reach");
    }
}
