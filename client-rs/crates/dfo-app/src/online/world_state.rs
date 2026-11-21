//! The online client's scene state for the window rows (pkg-winrows-wsscene): what src/scenes/world.js keeps in its
//! modes for the place the player stands in (interiorContext.js `doors`, dungeonContext.js `exitDoors`, the room's
//! foes), read off the same builders the offline client stands its places with (hosts/interior/doors.rs over
//! dfo-scene and places.rs). Fed once a frame from the online source; [`crate::hosts::windows::net_rows::NetRows`]
//! reads it.

use std::path::Path;

use dfo_actors::player::doors::{closest_door_to, Door};
use dfo_intent::{MobileAnim, MobileKind, Place, WorldView};
use serde_json::{json, Value};

/// The scene of the place stood in, as the window rows read it.
#[derive(Debug, Default)]
pub struct SceneState {
    /// The place the doors were read for.
    place: Option<Place>,
    /// The place's exit doors in its own frame (a room's doors, a dungeon's exits), none elsewhere.
    exits: Vec<Door>,
    /// The player's feet this frame.
    feet: Option<[f64; 3]>,
    /// The room's foes as encounters.js reads them, this frame.
    foes: Vec<Value>,
}

impl SceneState {
    /// The frame's view read: the exits read again when the place changed, the feet and the foes each frame.
    pub fn feed(&mut self, arena2: Option<&Path>, view: &WorldView) {
        if view.place != self.place {
            self.place = view.place.clone();
            self.exits = match (arena2, &self.place) {
                // interiorContext.js `doors`: the room's doors, laid as the offline landing lays the room
                (Some(a), Some(Place::Interior { block, record })) => {
                    crate::hosts::interior::doors::room_of(a, block, *record).map(|r| r.doors).unwrap_or_default()
                }
                // dungeonContext.js `exitDoors`: the dungeon's exits at the online world's size
                (Some(a), Some(p @ Place::Dungeon { .. })) => {
                    crate::hosts::interior::doors::dungeon_exits(a, p).unwrap_or_default()
                }
                _ => Vec::new(),
            };
        }
        let e = view.pose.eye.map(f64::from);
        let feet = [e[0], e[1] - dfo_motor::motor::EYE_HEIGHT, e[2]];
        self.feet = view.place.is_some().then_some(feet);
        let inside = matches!(view.place, Some(Place::Dungeon { .. } | Place::Interior { .. }));
        self.foes = view.mobiles.iter().filter_map(|m| foe_of(m, feet, inside)).collect();
    }

    /// src/scenes/doorTokenHost.js `exitDistance`: the nearest exit door's distance, m, None with none.
    pub fn exit_distance(&self) -> Option<f64> {
        let pos = self.feet?;
        let near = closest_door_to(pos, &self.exits)?;
        let c = near.pos;
        Some(((c[0] - pos[0]).powi(2) + (c[1] - pos[1]).powi(2) + (c[2] - pos[2]).powi(2)).sqrt())
    }

    /// src/systems/encounters.js `areEnemiesNearby(foes)` over the room's foes.
    pub fn fighting(&self) -> bool {
        dfo_sysa::encounters::are_enemies_nearby(&self.foes, false, false)
    }
}

/// A monster mobile as encounters.js reads a foe: hostile, and its `ai` senses as the server's mobile shows them.
// shortcut: the online mobile carries no senses; one striking (attack, ranged, cast) is taken as seeing me, and its
// spawn band is measured off its feet (enemyMotor.js wouldBeSpawnedInClassic, distance type 0). Read the foe record's
// own `g` target when the mobiles carry it.
fn foe_of(m: &dfo_intent::Mobile, feet: [f64; 3], inside: bool) -> Option<Value> {
    if !matches!(m.kind, MobileKind::Monster { .. }) {
        return None;
    }
    let f = m.feet.map(f64::from);
    let (dx, dy, dz) = (f[0] - feet[0], f[1] - feet[1], f[2] - feet[2]);
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    let striking = matches!(m.anim, MobileAnim::Attack { .. } | MobileAnim::Ranged | MobileAnim::Cast);
    let band = dfo_rulesd::ai::enemy_motor::would_be_spawned_in_classic(dist, dy, false, 0.0, inside);
    Some(json!({ "ai": { "detected": striking, "inSight": striking, "wouldBeSpawned": band, "_dist": dist } }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::{Mobile, Pose};

    fn view(mobiles: Vec<Mobile>) -> WorldView {
        WorldView {
            place: Some(Place::Interior { block: "X".into(), record: 0 }),
            pose: Pose { eye: [0.0, dfo_motor::motor::EYE_HEIGHT as f32, 0.0], yaw: 0.0, pitch: 0.0 },
            mobiles,
            ..Default::default()
        }
    }

    fn monster(at: f32, anim: MobileAnim) -> Mobile {
        Mobile {
            id: 1,
            kind: MobileKind::Monster { mobile_type: 0, female: false },
            anim,
            feet: [at, 0.0, 0.0],
            yaw: 0.0,
        }
    }

    #[test]
    fn no_arena2_no_exits_and_a_striking_monster_is_a_fight() {
        let mut s = SceneState::default();
        s.feed(None, &view(vec![monster(3.0, MobileAnim::Attack { roll: 1 })]));
        assert_eq!(s.exit_distance(), None);
        assert!(s.fighting());
        s.feed(None, &view(vec![monster(500.0, MobileAnim::Idle)]));
        assert!(!s.fighting());
    }

    #[test]
    fn exit_distance_is_the_nearest_door() {
        let mut s = SceneState::default();
        s.feed(None, &view(Vec::new()));
        let mut m = [0.0; 16];
        (m[0], m[5], m[10], m[15], m[12]) = (1.0, 1.0, 1.0, 1.0, 4.0);
        s.exits = vec![Door { matrix: m, centre: [0.0; 3], normal: [0.0; 3], size: [1.0; 3] }];
        let d = s.exit_distance().unwrap();
        assert!((d - 4.0).abs() < 1e-6, "{d}");
    }
}
