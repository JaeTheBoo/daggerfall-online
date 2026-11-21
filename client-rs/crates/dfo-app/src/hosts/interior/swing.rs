//! A room's swinging doors: src/world/actionSystem.js addDoor, activate's open, _tickDoor and _settleDoorBucket over
//! the meshes dfo-scene's load_interior laid for the room's action doors (`Built::door_meshes`). A door's collider
//! bucket is the scene mesh's own (`m{mesh}`, dungeon::collider_of's key): taken away when it opens (MakeTrigger),
//! and stood again at its base once the close completes. The look of the swing is dfo_hosts::doors.

use dfo_hosts::doors::{door_matrix, Tween, TweenState};
use dfo_render::movers::{MeshView, ViewOf};
use dfo_render::MeshData;

/// A change to the collider's door buckets, for the client to apply to the place's collider.
#[derive(Clone, Debug, PartialEq)]
pub enum Bucket {
    /// The bucket taken away (an opening door is no wall).
    Remove(String),
    /// The bucket stood again at its mesh's base (a closed door).
    Stand { key: String, mesh: usize },
}

/// One action door's mesh and its hinge.
#[derive(Clone, Debug, PartialEq)]
pub struct Swing {
    pub mesh: usize,
    pub base: [f32; 16],
    pub tween: Tween,
}

/// The room's swinging doors, in the room's action doors' order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Swings {
    pub doors: Vec<Swing>,
    /// The bucket changes not yet applied.
    pub buckets: Vec<Bucket>,
}

/// The bucket key of scene mesh `i`.
pub fn key_of(mesh: usize) -> String {
    format!("m{mesh}")
}

impl Swings {
    /// The doors of a room laid: `door_meshes` the scene's action-door meshes, one a door.
    pub fn of(meshes: &[MeshData], door_meshes: &[usize]) -> Swings {
        let doors = door_meshes
            .iter()
            .filter_map(|&i| meshes.get(i).map(|m| Swing { mesh: i, base: m.model, tween: Tween::door() }))
            .collect();
        Swings { doors, buckets: Vec::new() }
    }

    /// activate / close: door `i` set swinging open or shut. An opening door's bucket goes at once.
    pub fn play(&mut self, i: usize, open: bool) {
        let Some(d) = self.doors.get_mut(i) else { return };
        if open && d.tween.state == TweenState::Start {
            self.buckets.push(Bucket::Remove(key_of(d.mesh)));
        }
        d.tween.play(open);
    }

    /// _tickDoor over every door: the indices whose close completed this step (their sound is played then), each
    /// bucket stood again at its base.
    pub fn step(&mut self, dt: f32) -> Vec<usize> {
        let mut closed = Vec::new();
        for (i, d) in self.doors.iter_mut().enumerate() {
            if d.tween.step(dt) == Some(TweenState::Start) {
                self.buckets.push(Bucket::Stand { key: key_of(d.mesh), mesh: d.mesh });
                closed.push(i);
            }
        }
        closed
    }

    /// The doors off their base this frame, as mesh views at their live pose.
    pub fn views(&self) -> Vec<MeshView> {
        self.doors
            .iter()
            .filter(|d| d.tween.t > 0.0)
            .map(|d| MeshView {
                mesh: ViewOf::Scene(d.mesh),
                model: Some(door_matrix(&d.base, d.tween.t, None)),
                ranges: None,
                keep: 1.0,
            })
            .collect()
    }

    /// The bucket changes taken, applied to `c` with the scene's meshes.
    pub fn apply(&mut self, c: &mut dfo_motor::collider::Collider, meshes: &[MeshData]) {
        for b in self.buckets.drain(..) {
            match b {
                Bucket::Remove(key) => c.remove_bucket(&key),
                Bucket::Stand { key, mesh } => {
                    let Some(m) = meshes.get(mesh) else { continue };
                    let p: Vec<f64> = m.positions.iter().map(|&v| f64::from(v)).collect();
                    let ix: Vec<usize> = m.indices.iter().map(|&v| v as usize).collect();
                    c.restand(&key, &p, &ix, Some(&m.model.map(f64::from)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> MeshData {
        MeshData {
            positions: vec![-1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 2.0, 0.0, -1.0, 2.0, 0.0],
            normals: [0.0, 0.0, 1.0].repeat(4),
            uvs: vec![0.0; 8],
            indices: vec![0, 1, 2, 0, 2, 3],
            draws: Vec::new(),
            model: dfo_motor::movers::IDENTITY,
        }
    }

    #[test]
    fn a_door_opens_through_its_bucket_and_is_solid_once_shut() {
        let meshes = vec![wall(), wall()];
        let mut c = dfo_motor::collider::Collider::new();
        for (i, m) in meshes.iter().enumerate() {
            let p: Vec<f64> = m.positions.iter().map(|&v| f64::from(v)).collect();
            c.add_mesh(&key_of(i), &p, &[0, 1, 2, 0, 2, 3], &m.model.map(f64::from), None);
        }
        let ray = |c: &dfo_motor::collider::Collider| c.raycast([0.0, 1.0, 2.0], [0.0, 0.0, -1.0], 5.0, false);
        let mut s = Swings::of(&meshes, &[1]);
        assert_eq!(s.doors.len(), 1);
        s.play(0, true);
        s.apply(&mut c, &meshes);
        assert!(ray(&c).is_finite(), "the other wall still stands");
        assert!(c.bucket_of("m1").is_none(), "the opening door is no wall");
        assert_eq!(s.step(0.75), Vec::<usize>::new());
        assert_eq!(s.views().len(), 1, "a door half open is drawn at its swing");
        s.step(1.0);
        s.play(0, false);
        assert_eq!(s.step(2.0), vec![0], "the close completes");
        s.apply(&mut c, &meshes);
        assert!(c.bucket_of("m1").is_some() && s.views().is_empty());
    }
}
