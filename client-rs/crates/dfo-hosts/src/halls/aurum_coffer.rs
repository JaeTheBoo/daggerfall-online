//! src/scenes/aurumCacheHost.js, its look and its press: where the dungeon's Aurum coffer stands beside a treasure pile
//! (the same on every client), its facing and model, its press box and name, its words and the coin sound. The place
//! key, the account service's claim and the week's record are the rule thread's (see the report's flagged list).

use super::sd_end::RAY_DISTANCE;
use super::spoils_floor::TREASURE_ACTIVATION_DISTANCE;
use dfo_scene::makers::chest::{AURUM_COFFER_OPEN, AURUM_COFFER_SHUT};
use dfo_scene::mat::{trs, Mat4};
use std::f64::consts::PI;

/// The coffer's activation key.
pub const AURUM_CACHE_KEY: &str = "aurum:cache";
/// Its room (m): clear of its pile's box, the way to it clear past its foot, no wall this near at shin or knee height,
/// its foot within a step of the pile's floor.
pub const AURUM_CACHE_GAP_M: f64 = 0.15;
pub const AURUM_CACHE_CLEAR_M: f64 = 0.6;
pub const AURUM_CACHE_SIDE_M: f64 = 0.45;
pub const AURUM_CACHE_SHIN_M: f64 = 0.15;
pub const AURUM_CACHE_KNEE_M: f64 = 0.5;
pub const AURUM_CACHE_STEP_M: f64 = 0.3;
/// The shut coffer's half-width and height (src/world/aurumCofferArt.js AURUM_COFFER_SIZE.shut, 33 x 24 texels) (m).
pub const COFFER_HW: f64 = 33.0 * 0.025 / 2.0;
pub const COFFER_H: f64 = 24.0 * 0.025;
/// The coin sound as it opens: over its foot this high, heard this far (SOUND.GoldPieces).
pub const AURUM_COIN_UP_M: f64 = 0.3;
pub const AURUM_COIN_REACH_M: f64 = 16.0;

/// The coffer's words.
pub const AURUM_NAME: &str = "Aurum Coffer";
pub const AURUM_EMPTY_NAME: &str = "Aurum Coffer (empty)";
pub const AURUM_HERE: &str = "An Aurum coffer is hidden in this dungeon.";
pub const AURUM_EMPTY: &str = "The coffer is empty. It fills again on Monday.";
/// The found line (`+{n, number} Aurum`, the number grouped as the page's locale does; here en's).
pub fn aurum_found(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("+{}{out} Aurum", if n < 0 { "-" } else { "" })
}
/// The name under the crosshair.
pub fn aurum_name(open: bool) -> &'static str {
    if open {
        AURUM_EMPTY_NAME
    } else {
        AURUM_NAME
    }
}

type V3 = [f64; 3];
/// A box, min and max corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: V3,
    pub max: V3,
}
/// A treasure pile as the dungeon's loot list holds it: where, its half size from the archive, fixed or random.
#[derive(Clone, Copy, Debug)]
pub struct Pile {
    pub pos: V3,
    pub law_half: [f64; 2],
    pub fixed: bool,
}
/// The dungeon as the coffer's placing asks it.
pub trait CofferWorld {
    /// The first face along a ray within `len`: its distance and whether it is the dungeon's own mesh.
    fn hit(&self, from: V3, dir: V3, len: f64) -> Option<(f64, bool)>;
    /// The dungeon's own mesh alone: the first face's distance within `len`.
    fn mesh(&self, from: V3, dir: V3, len: f64) -> Option<f64>;
    /// Every other box in the level (doors, movers).
    fn others(&self) -> Vec<Aabb>;
}

fn meets(a: &Aabb, b: &Aabb, gap: f64) -> bool {
    (0..3).all(|k| a.min[k] < b.max[k] + gap && b.min[k] < a.max[k] + gap)
}
/// The coffer's press box on its foot.
pub fn coffer_box(f: V3) -> Aabb {
    Aabb { min: [f[0] - COFFER_HW, f[1], f[2] - COFFER_HW], max: [f[0] + COFFER_HW, f[1] + COFFER_H, f[2] + COFFER_HW] }
}
/// A treasure pile's press box (src/scenes/dungeonContext.js lootTargets's).
pub fn pile_box(p: &Pile) -> Aabb {
    let [hx, hy] = p.law_half;
    Aabb { min: [p.pos[0] - hx, p.pos[1], p.pos[2] - hx], max: [p.pos[0] + hx, p.pos[1] + hy * 2.0, p.pos[2] + hx] }
}

/// aurumCacheFoot: beside the random pile `spot_pile` (0..1) picks, else the next with room, from the first of eight
/// ways from `bearing` with room. None where no pile has room: no coffer stands.
pub fn aurum_cache_foot(piles: &[Pile], spot_pile: f64, bearing: f64, w: &dyn CofferWorld) -> Option<V3> {
    let random: Vec<&Pile> = piles.iter().filter(|p| !p.fixed).collect();
    let list: Vec<&Pile> = if random.is_empty() { piles.iter().collect() } else { random };
    if list.is_empty() {
        return None;
    }
    let boxes: Vec<Aabb> = piles.iter().map(pile_box).collect();
    let others = std::cell::OnceCell::new();
    let clear = |foot: V3| {
        let b = coffer_box(foot);
        let gap = AURUM_CACHE_GAP_M / 2.0;
        !boxes.iter().any(|x| meets(&b, x, gap)) && !others.get_or_init(|| w.others()).iter().any(|x| meets(&b, x, gap))
    };
    let first = (list.len() - 1).min((spot_pile * list.len() as f64).floor().max(0.0) as usize);
    (0..list.len()).find_map(|n| foot_beside(list[(first + n) % list.len()], bearing, w, &clear))
}
fn foot_beside(pile: &Pile, bearing: f64, w: &dyn CofferWorld, clear: &dyn Fn(V3) -> bool) -> Option<V3> {
    let g = pile.pos;
    let (d, mesh) =
        w.hit([g[0], g[1] + AURUM_CACHE_KNEE_M, g[2]], [0.0, -1.0, 0.0], AURUM_CACHE_KNEE_M + AURUM_CACHE_STEP_M)?;
    if !mesh {
        return None; // a pile on a mover, a door or no floor
    }
    let floor = g[1] + AURUM_CACHE_KNEE_M - d;
    let reach = pile.law_half[0] + COFFER_HW + AURUM_CACHE_GAP_M;
    for k in 0..8 {
        let a = bearing + (k as f64 * PI) / 4.0;
        let dir = [a.sin(), 0.0, a.cos()];
        let off = reach / dir[0].abs().max(dir[2].abs());
        let from = [g[0], floor + AURUM_CACHE_KNEE_M, g[2]];
        if w.mesh(from, dir, off + AURUM_CACHE_CLEAR_M).is_some() {
            continue;
        }
        let at = [from[0] + dir[0] * off, from[1], from[2] + dir[2] * off];
        let Some(down) = w.mesh(at, [0.0, -1.0, 0.0], AURUM_CACHE_KNEE_M + AURUM_CACHE_STEP_M) else { continue };
        if (at[1] - down - floor).abs() > AURUM_CACHE_STEP_M {
            continue;
        }
        let foot = [at[0], at[1] - down, at[2]];
        if !walled(w, foot) && clear(foot) {
            return Some(foot);
        }
    }
    None
}
/// A ceiling under the coffer's height, or a wall this near any eighth round at shin or knee height: either cuts it.
fn walled(w: &dyn CofferWorld, f: V3) -> bool {
    w.mesh([f[0], f[1] + 0.02, f[2]], [0.0, 1.0, 0.0], COFFER_H).is_some()
        || [AURUM_CACHE_SHIN_M, AURUM_CACHE_KNEE_M].iter().any(|h| {
            (0..8).any(|k| {
                let a = (k as f64 * PI) / 4.0;
                w.mesh([f[0], f[1] + h, f[2]], [a.sin(), 0.0, a.cos()], AURUM_CACHE_SIDE_M).is_some()
            })
        })
}
/// aurumCofferYaw: its facing (degrees), its front away from the nearest pile.
pub fn aurum_coffer_yaw(piles: &[Pile], foot: V3) -> f64 {
    let d = |p: &&Pile| (p.pos[0] - foot[0]).powi(2) + (p.pos[2] - foot[2]).powi(2);
    // the first nearest, as the JS's strict `<` keeps it
    let near = piles.iter().fold(None::<&Pile>, |b, p| if b.is_none_or(|b| d(&p) < d(&b)) { Some(p) } else { b });
    near.map_or(0.0, |p| (foot[0] - p.pos[0]).atan2(foot[2] - p.pos[2]) * 180.0 / PI)
}
/// The coffer's model (src/world/chestModel.js AURUM_COFFER_MODELS) and where it stands.
pub fn aurum_coffer_draw(foot: V3, yaw: f64, open: bool) -> (u32, Mat4) {
    (if open { AURUM_COFFER_OPEN } else { AURUM_COFFER_SHUT }, trs(foot, 0.0, yaw, 0.0, [1.0, 1.0, 1.0]))
}
/// Its press target: key, box, the ray's reach and the treasure's.
pub fn aurum_coffer_target(foot: V3) -> (&'static str, Aabb, f64, f64) {
    (AURUM_CACHE_KEY, coffer_box(foot), RAY_DISTANCE, TREASURE_ACTIVATION_DISTANCE)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// testdata/aurum_coffer.mjs's world: a floor at y 0 (a step to y 0.2 past z 6), a wall at x 2, a door's box.
    struct Room;
    fn plane(from: V3, dir: V3, len: f64, axis: usize, at: f64) -> Option<f64> {
        if dir[axis] == 0.0 {
            return None;
        }
        let d = (at - from[axis]) / dir[axis];
        (d >= 0.0 && d <= len).then_some(d)
    }
    impl CofferWorld for Room {
        fn hit(&self, from: V3, dir: V3, len: f64) -> Option<(f64, bool)> {
            self.mesh(from, dir, len).map(|d| (d, true))
        }
        fn mesh(&self, from: V3, dir: V3, len: f64) -> Option<f64> {
            let fy = |z: f64| if z > 6.0 { 0.2 } else { 0.0 };
            [plane(from, dir, len, 1, fy(from[2])), plane(from, dir, len, 0, 2.0)]
                .into_iter()
                .flatten()
                .reduce(f64::min)
        }
        fn others(&self) -> Vec<Aabb> {
            vec![Aabb { min: [-1.6, 0.0, -0.4], max: [-0.9, 2.0, 0.4] }]
        }
    }

    /// Pinned from a Node run of src/scenes/aurumCacheHost.js's aurumCacheFoot and aurumCofferYaw over the same room.
    #[test]
    fn foot_and_yaw_match_the_js() {
        let doc: serde_json::Value = serde_json::from_str(include_str!("testdata/aurum_coffer.json")).unwrap();
        let pile = |v: &serde_json::Value| Pile {
            pos: [0, 1, 2].map(|k| v["pos"][k].as_f64().unwrap()),
            law_half: [0, 1].map(|k| v["lawHalf"][k].as_f64().unwrap()),
            fixed: v["isFixed"].as_bool().unwrap_or(false),
        };
        let piles: Vec<Pile> = doc["piles"].as_array().unwrap().iter().map(pile).collect();
        for c in doc["cases"].as_array().unwrap() {
            let got = aurum_cache_foot(&piles, c["pile"].as_f64().unwrap(), c["bearing"].as_f64().unwrap(), &Room);
            match (got, c["foot"].as_array()) {
                (None, None) => {}
                (Some(f), Some(w)) => {
                    for k in 0..3 {
                        assert!((f[k] - w[k].as_f64().unwrap()).abs() < 1e-9, "{c}");
                    }
                    assert!((aurum_coffer_yaw(&piles, f) - c["yaw"].as_f64().unwrap()).abs() < 1e-9, "{c}");
                }
                _ => panic!("{c} got {got:?}"),
            }
        }
        assert_eq!(aurum_found(12500), "+12,500 Aurum");
        assert_eq!(aurum_found(40), "+40 Aurum");
        assert_eq!(aurum_name(true), "Aurum Coffer (empty)");
        assert_eq!(aurum_coffer_draw([0.0; 3], 0.0, true).0, AURUM_COFFER_OPEN);
    }
}
