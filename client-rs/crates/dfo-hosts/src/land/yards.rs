//! A town's merchant yards as they stand (src/scenes/merchantYardsHost.js): each yard's frame in the scene, its keeper's
//! and its horses' flats, its wagons on show, the eye's boxes and their names, the Overworld marks and the joinery's
//! workbench reach. The timber is dfo-scene's `merchant` models; where a yard stands is the site law's
//! (src/world/merchantYards/merchantYardSites.js) and comes in as a site. A press only names the trade the host's window opens: the stock, the
//! prices and the mend's cost are the server's.

use dfo_scene::merchant::models::{sign_box_of, yard_points, FOOT_CARPENTER, FOOT_STABLE, FOOT_TRANSPORT};

use crate::cart::{horse_orientation, horse_view};

/// The ground under a yard is read again every this many frames.
pub const YARD_GROUND_EVERY: u32 = 30;
/// The press reaches a yard's parts as it reaches a static NPC (StaticNPCActivationDistance).
pub const YARD_REACH: f64 = 6.4;
/// A keeper's body: half its side and its height (m).
pub const KEEPER_HALF: f64 = 0.3;
pub const KEEPER_HEIGHT: f64 = 1.85;
/// How far over or under a joinery's floor the feet may stand and still be at its workbench (m).
pub const YARD_BENCH_RISE: f64 = 2.0;
/// How far over a yard's ground its Overworld mark stands (m).
pub const YARD_MARK_LIFT: f64 = 4.0;
/// src/systems/horse/horseCartLaw.js HORSE_BOX_SIZE.
pub const HORSE_BOX_SIZE: [f64; 3] = [1.1, 2.2, 2.6];

/// WAGON_SHOW_LINE: what a wagon on show says it carries.
pub fn wagon_show_line(kind: &str) -> &'static str {
    match kind {
        "cart" => "Carries 750 kg",
        "openWagon" => "Carries 1,500 kg and seats four in the back",
        "caravan" => "Carries 2,000 kg, with a room to live in",
        _ => "",
    }
}

/// yardToScene: a point of a yard's frame in the scene; `at` its middle on the ground, `yaw` its turn in degrees.
pub fn yard_to_scene(at: [f64; 3], yaw: f64, x: f64, y: f64, z: f64) -> [f64; 3] {
    let a = yaw.to_radians();
    let (c, s) = (a.cos(), a.sin());
    [at[0] + x * c + z * s, at[1] + y, at[2] - x * s + z * c]
}

/// yardBoxToScene: the scene's box [min, max] round a box of a yard's frame [x0, y0, z0, x1, y1, z1].
pub fn yard_box_to_scene(at: [f64; 3], yaw: f64, b: [f64; 6]) -> ([f64; 3], [f64; 3]) {
    let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for x in [b[0], b[3]] {
        for z in [b[2], b[5]] {
            for y in [b[1], b[4]] {
                let p = yard_to_scene(at, yaw, x, y, z);
                for i in 0..3 {
                    min[i] = min[i].min(p[i]);
                    max[i] = max[i].max(p[i]);
                }
            }
        }
    }
    (min, max)
}

/// YARD_FOOT: a yard's half sides [hx, hz] by kind.
pub fn yard_foot(kind: &str) -> Option<[f64; 2]> {
    match kind {
        "stable" => Some(FOOT_STABLE),
        "transport" => Some(FOOT_TRANSPORT),
        "carpenter" => Some(FOOT_CARPENTER),
        _ => None,
    }
}

/// feetInYard: whether the feet stand on a yard's ground, its footprint from below its sunk posts to above its roofs.
/// The host holds a yard's collider back while they do as it first rises.
pub fn feet_in_yard(kind: &str, yaw: f64, at: [f64; 3], f: [f64; 3]) -> bool {
    let Some([hx, hz]) = yard_foot(kind) else { return false };
    let a = (-yaw).to_radians();
    let (c, s) = (a.cos(), a.sin());
    let (dx, dz) = (f[0] - at[0], f[2] - at[2]);
    let (x, z) = (dx * c + dz * s, -dx * s + dz * c);
    x.abs() <= hx && z.abs() <= hz && f[1] < at[1] + 4.0 && f[1] + 1.8 > at[1] - 0.5
}

/// One of a yard's boxes for the eye: its key (`yard:<site>|keeper`, `|sign`, `|bench`, `|horse.<i>`, `|wagon.<i>`)
/// and its scene box.
#[derive(Clone, Debug, PartialEq)]
pub struct YardTarget {
    pub key: String,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// tendWagons: a wagon on show's own origin and box in the yard's frame: its box's middle on its place `(x, z)`, its
/// wheels on the ground. `b` is the wagon model's box in its own frame.
pub fn wagon_on_show(x: f64, z: f64, b: [f64; 6]) -> ([f64; 3], [f64; 6]) {
    let (ox, oz, oy) = (x - (b[0] + b[3]) / 2.0, z - (b[2] + b[5]) / 2.0, -b[1]);
    ([ox, oy, oz], [b[0] + ox, b[1] + oy, b[2] + oz, b[3] + ox, b[4] + oy, b[5] + oz])
}

/// targetsOf: a standing yard's boxes for the eye: its keeper, its signboard, a joinery's workbench, its horses and
/// its wagons on show (`wagon_boxes`, each in the yard's frame once its model is up).
pub fn yard_targets(
    site_key: &str,
    kind: &str,
    at: [f64; 3],
    yaw: f64,
    wagon_boxes: &[Option<[f64; 6]>],
) -> Vec<YardTarget> {
    let p = yard_points(kind);
    let k = p.keeper;
    let mut out = Vec::new();
    let mut add = |what: String, b: [f64; 6]| {
        let (min, max) = yard_box_to_scene(at, yaw, b);
        out.push(YardTarget { key: format!("yard:{site_key}|{what}"), min, max });
    };
    add(
        "keeper".into(),
        [k[0] - KEEPER_HALF, 0.0, k[1] - KEEPER_HALF, k[0] + KEEPER_HALF, KEEPER_HEIGHT, k[1] + KEEPER_HALF],
    );
    add("sign".into(), sign_box_of(kind));
    if let Some(b) = p.bench {
        add("bench".into(), b);
    }
    let r = HORSE_BOX_SIZE[0].max(HORSE_BOX_SIZE[2]) / 2.0;
    for (i, h) in p.horses.iter().enumerate() {
        add(format!("horse.{i}"), [h[0] - r, 0.0, h[1] - r, h[0] + r, HORSE_BOX_SIZE[1], h[1] + r]);
    }
    for (i, b) in wagon_boxes.iter().enumerate() {
        if let Some(b) = b {
            add(format!("wagon.{i}"), *b);
        }
    }
    out
}

/// partOf: what of a yard a key names: its site key, the part ("keeper", "sign", "bench", "horse", "wagon") and index.
pub fn yard_part(key: &str) -> Option<(&str, &str, usize)> {
    let rest = key.strip_prefix("yard:")?;
    let cut = rest.rfind('|')?;
    let (site, part) = (&rest[..cut], &rest[cut + 1..]);
    let (what, n) = part.split_once('.').unwrap_or((part, ""));
    Some((site, what, n.parse().unwrap_or(0)))
}

/// A stable horse as it stands this frame: its place, its forward and the drawn view (the "hcc" standing horse's
/// record and whether it is mirrored).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct YardHorse {
    pub pos: [f64; 3],
    pub fwd: [f64; 3],
    pub view: Option<(u32, bool)>,
}

/// poseHorses: each of a yard's horses at its place, turned with the yard, and its view toward the camera (the
/// horse's own place when there is no camera).
pub fn pose_horses(kind: &str, at: [f64; 3], yaw: f64, cam: Option<[f64; 3]>) -> Vec<YardHorse> {
    let a = yaw.to_radians();
    let (c, s) = (a.cos(), a.sin());
    yard_points(kind)
        .horses
        .iter()
        .map(|h| {
            let pos = yard_to_scene(at, yaw, h[0], 0.0, h[1]);
            let fwd = [h[2] * c + h[3] * s, 0.0, -h[2] * s + h[3] * c];
            YardHorse { pos, fwd, view: horse_view(horse_orientation(cam.unwrap_or(pos), pos, fwd)) }
        })
        .collect()
}

/// poseKeeper: where the keeper stands and the idle frame shown `t_ms` into the clock (PERSON_IDLE_FPS over
/// `frames`, the record's count). The archive is dfo-mobiles' `person_archive` for the keeper's race, sex and variant.
pub fn pose_keeper(kind: &str, at: [f64; 3], yaw: f64, t_ms: f64, frames: u32) -> ([f64; 3], u32) {
    let k = yard_points(kind).keeper;
    let frame = ((t_ms / 1000.0) * dfo_mobiles::person::PERSON_IDLE_FPS).floor() as u64 % frames.max(1) as u64;
    (yard_to_scene(at, yaw, k[0], 0.0, k[1]), frame as u32)
}

/// overworldMarks: a standing yard's Overworld mark: where it stands over the ground and its look's kind
/// (`yard stable`, `yard transport`, `yard carpenter`).
pub fn overworld_mark(at: [f64; 3], kind: &str) -> ([f64; 3], String) {
    ([at[0], at[1] + YARD_MARK_LIFT, at[2]], format!("yard {kind}"))
}

/// workbenchNear: whether the feet stand at a joinery's workbench: within YARD_BENCH_RISE of its floor and within
/// YARD_REACH across the ground of the nearest point of any of its boxes (its doors).
pub fn at_workbench(kind: &str, at: [f64; 3], targets: &[YardTarget], f: [f64; 3]) -> bool {
    if yard_points(kind).bench.is_none() || (f[1] - at[1]).abs() > YARD_BENCH_RISE {
        return false;
    }
    targets.iter().any(|b| {
        let dx = (b.min[0] - f[0]).max(0.0).max(f[0] - b.max[0]);
        let dz = (b.min[2] - f[2]).max(0.0).max(f[2] - b.max[2]);
        dx * dx + dz * dz <= YARD_REACH * YARD_REACH
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: [f64; 3], b: [f64; 3]) {
        assert!((0..3).all(|k| (a[k] - b[k]).abs() < 1e-9), "{a:?} {b:?}");
    }

    #[test]
    fn frames_match_js() {
        near(yard_to_scene([10.0, 2.0, 30.0], 90.0, 1.0, 0.5, 2.0), [12.0, 2.5, 29.0]);
        near(yard_to_scene([0.0; 3], 180.0, 3.0, 0.0, -1.0), [-3.0, 0.0, 1.0]);
        let (min, max) = yard_box_to_scene([5.0, 1.0, 5.0], 270.0, [-1.0, 0.0, -2.0, 1.0, 3.0, 2.0]);
        near(min, [3.0, 1.0, 4.0]);
        near(max, [7.0, 4.0, 6.0]);
        assert!(feet_in_yard("stable", 90.0, [0.0; 3], [5.0, 0.0, 6.9]));
        assert!(!feet_in_yard("stable", 90.0, [0.0; 3], [6.0, 0.0, 5.0]));
        assert!(!feet_in_yard("mill", 0.0, [0.0; 3], [0.0; 3]));
    }

    #[test]
    fn targets_parts_and_bench() {
        let t = yard_targets("t7#1", "stable", [0.0; 3], 0.0, &[]);
        let keys: Vec<_> = t.iter().map(|t| t.key.as_str()).collect();
        assert_eq!(
            keys,
            ["yard:t7#1|keeper", "yard:t7#1|sign", "yard:t7#1|horse.0", "yard:t7#1|horse.1", "yard:t7#1|horse.2"]
        );
        assert_eq!(yard_part("yard:t7#1|horse.2"), Some(("t7#1", "horse", 2)));
        assert_eq!(yard_part("yard:a|b|keeper"), Some(("a|b", "keeper", 0)));
        assert_eq!(yard_part("door:3"), None);
        let (o, b) = wagon_on_show(-5.6, 0.4, [-1.0, -0.2, -2.0, 1.0, 2.0, 3.0]);
        assert_eq!(o, [-5.6, 0.2, 0.4 - 0.5]);
        assert_eq!(b[1], 0.0);
        let w = yard_targets("w", "transport", [0.0; 3], 0.0, &[None, Some(b)]);
        assert_eq!(w.last().unwrap().key, "yard:w|wagon.1");
        // The joinery: the carpenter's box answers for the bench (FB1020c BENCH-DOORS), a stable never does.
        let at = [100.0, 5.0, 100.0];
        let c = yard_targets("c", "carpenter", at, 0.0, &[]);
        let k = yard_to_scene(at, 0.0, -2.6, 0.0, 3.1);
        assert!(at_workbench("carpenter", at, &c, [k[0], 5.5, k[2] + 6.0]));
        assert!(!at_workbench("carpenter", at, &c, [k[0], 8.0, k[2]]));
        assert!(!at_workbench("stable", at, &t, at));
    }

    #[test]
    fn horses_and_keeper_pose() {
        let h = pose_horses("stable", [0.0; 3], 0.0, Some([0.0, 0.0, 50.0]));
        assert_eq!(h.len(), 3);
        near(h[0].pos, [-3.8, 0.0, 1.0]);
        assert!(h.iter().all(|h| h.view.is_some()));
        assert!(pose_horses("transport", [0.0; 3], 0.0, None).is_empty());
        let (p, f) = pose_keeper("transport", [1.0, 2.0, 3.0], 0.0, 7500.0, 4);
        near(p, [-4.2, 2.0, 8.7]);
        assert_eq!(f, 3);
        assert_eq!(overworld_mark([1.0, 2.0, 3.0], "stable"), ([1.0, 6.0, 3.0], "yard stable".to_string()));
        assert_eq!(wagon_show_line("cart"), "Carries 750 kg");
    }
}
