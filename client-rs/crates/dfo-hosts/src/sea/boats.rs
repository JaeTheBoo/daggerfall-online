//! The Come Sail Away boats' drawn side (src/scenes/comeSailAway/comeSailAwayPool.js, src/scenes/comeSailAway/deckFittingsHost.js and
//! src/scenes/comeSailAway/shipFigurehead.js's pure parts): a boat's root pose, her lanterns' switch and reach, the night twins of her stern
//! glass, the box of a classic model, where her deck fittings stand in her tree, and the carving's mount on her stem.
//! The boat's tree, its batching and its bakes are the pool's engine work and stay in dfo-app's wiring.

/// DungeonLightHandler.CheckLight's reach: UnscaledBlockRange (2060) times MeshReader.GlobalScale (0.025).
pub const LANTERN_HANDLER_REACH: f64 = 2060.0 * 0.025;
/// DungeonLightHandler.UpdateInSeconds.
pub const LANTERN_UPDATE_S: f32 = 0.4;
/// How many of the boats' lit lanterns reach the host's light list: the nearest.
pub const CSA_LIGHTS_MAX: usize = 8;
/// The hull whose flag a flagless sea ship is given (the Small Ship).
pub const FLAG_DONOR_HULL: u32 = 2;
/// Under this share of a fading ship, her flats (her crew, her lanterns) stand down.
pub const FADE_FLATS: f64 = 0.5;
/// A boat's mesh narrower on the screen than this (pixels) is not drawn.
pub const CULL_DETAIL_PX: f64 = 1.0;
/// The fewest still parts a boat's batch is made of, and how many frames a part's chain reads the same before it is
/// merged.
pub const STILL_MIN: usize = 2;
pub const STILL_FRAMES: u32 = 20;
/// How far an every-frame holder's bone may stand from its last bake and the bake still stand (metres).
pub const RIG_STILL_M: f64 = 0.001;

/// A boat's root pose as SetBoatPositionAndDirection leaves it (`boatRootMatrix`): her place and a heading about Y,
/// column-major, as the JS's Float32Array holds it.
pub fn boat_root_matrix(position: [f64; 3], yaw: f64) -> [f32; 16] {
    let q = [0.0, (yaw / 2.0).sin(), 0.0, (yaw / 2.0).cos()];
    let m = quat_matrix(q);
    let mut out = m.map(|v| v as f32);
    out[12] = position[0] as f32;
    out[13] = position[1] as f32;
    out[14] = position[2] as f32;
    out
}

/// src/world/mat4.js quatToMat4's numbers in f64 (the caller stores them as f32).
fn quat_matrix(q: [f64; 4]) -> [f64; 16] {
    let [x, y, z, w] = q;
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
    [
        1.0 - 2.0 * (yy + zz),
        2.0 * (xy + wz),
        2.0 * (xz - wy),
        0.0,
        2.0 * (xy - wz),
        1.0 - 2.0 * (xx + zz),
        2.0 * (yz + wx),
        0.0,
        2.0 * (xz + wy),
        2.0 * (yz - wx),
        1.0 - 2.0 * (xx + yy),
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

/// The box of a classic model's vertices (`vertexBox`: Mesh.bounds), or None for none.
pub fn vertex_box(positions: &[f32]) -> Option<([f32; 3], [f32; 3])> {
    if positions.is_empty() {
        return None;
    }
    let (mut min, mut max) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for p in positions.chunks_exact(3) {
        for d in 0..3 {
            min[d] = min[d].min(p[d]);
            max[d] = max[d].max(p[d]);
        }
    }
    Some((min, max))
}

/// One lantern's switch, as DaggerfallLight and DungeonLightHandler keep it (`lanternLightUpdate`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lantern {
    /// The light shines.
    pub enabled: bool,
    /// The lantern's object is active in her tree.
    pub active: bool,
    /// A DaggerfallLight on it: switched by the city lights unless it is an interior light.
    pub city_light: Option<CityLight>,
    /// A DungeonLightHandler on it: its timer (f32, as Unity keeps it), switched off past the reach.
    pub handler_timer: Option<f32>,
    /// The lantern's place in the scene.
    pub position: [f64; 3],
}

/// A DaggerfallLight's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CityLight {
    pub interior: bool,
    /// The flag it last saw (None: ReadyCheck has not run).
    pub last_flag: Option<bool>,
}

/// One frame of a lantern (`lanternLightUpdate`): the city lights' switch first, then the handler's reach test every
/// [`LANTERN_UPDATE_S`].
pub fn lantern_light_update(l: &mut Lantern, dt: f64, city_lights_on: bool, player: [f64; 3]) {
    if !l.active {
        return;
    }
    if let Some(c) = l.city_light.as_mut() {
        let last = *c.last_flag.get_or_insert(!city_lights_on);
        if !c.interior && last != city_lights_on {
            l.enabled = city_lights_on;
            c.last_flag = Some(city_lights_on);
        }
    }
    if let Some(t) = l.handler_timer.as_mut() {
        *t += dt as f32;
        if *t > LANTERN_UPDATE_S {
            let p = l.position;
            l.enabled = (p[0] - player[0]).hypot(p[2] - player[2]) <= LANTERN_HANDLER_REACH;
            *t = 0.0;
        }
    }
}

/// The night twin key of a see-through record (`NIGHT_REMAP`): `archive_record` drawn as `archive_night`. `night` is the
/// ship art's table (dfo-scene galleon_art and carrack_art: the stern windows, each with its twin). A host's own remap
/// wins over the twin (`nightRemapOf`).
pub fn night_key(archive: u32, record: u32, night: &[(u32, u32)], host: Option<&str>) -> Option<String> {
    if let Some(k) = host {
        return Some(k.to_string());
    }
    night.iter().find(|(r, _)| *r == record).map(|(_, n)| format!("{archive}_{n}"))
}

/// Where a deck fitting stands in her tree (`standFittings`): the node's place on her deck (`deck_y` her deck's height
/// there), its turn in degrees about Y, and the model's offset under the node (its box centred, its foot on the deck).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FittingPose {
    pub position: [f64; 3],
    pub yaw_deg: f64,
    pub mesh_offset: [f64; 3],
}

/// A fitting's pose, or None where her deck has no height there (it stands nowhere).
pub fn fitting_pose(x: f64, z: f64, yaw_deg: f64, deck_y: f64, min: [f64; 3], max: [f64; 3]) -> Option<FittingPose> {
    deck_y.is_finite().then(|| FittingPose {
        position: [x, deck_y, z],
        yaw_deg,
        mesh_offset: [-(min[0] + max[0]) / 2.0, -min[1], -(min[2] + max[2]) / 2.0],
    })
}

/// A carving's size: this share of her length, between the least and the most (metres a unit).
pub const FIGURE_SHARE: f64 = 0.05;
pub const FIGURE_MIN: f64 = 0.5;
pub const FIGURE_MAX: f64 = 2.8;

/// A carving's size on a hull from her bow's and her stern's z (`figureSizeOf`).
pub fn figure_size_of(bow_z: f64, aft_z: f64) -> f64 {
    (FIGURE_SHARE * (bow_z - aft_z)).clamp(FIGURE_MIN, FIGURE_MAX)
}

/// A carving's mount (`mountMatrix`): stood at `at` in her mesh's frame, leant `lean` forward, `s` its size.
pub fn mount_matrix(at: [f64; 3], lean: f64, s: f64) -> [f32; 16] {
    let (c, n) = (lean.cos() * s, lean.sin() * s);
    [s, 0.0, 0.0, 0.0, 0.0, c, n, 0.0, 0.0, -n, c, 0.0, at[0], at[1], at[2], 1.0].map(|v| v as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_matrix_turns_about_y() {
        // Pinned from Node: boatRootMatrix([1, 2, 3], Math.PI / 2).
        let m = boat_root_matrix([1.0, 2.0, 3.0], std::f64::consts::FRAC_PI_2);
        let want: [f32; 16] =
            [2.220446e-16, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 2.220446e-16, 0.0, 1.0, 2.0, 3.0, 1.0];
        for (a, b) in m.iter().zip(want) {
            assert!((a - b).abs() < 1e-6, "{m:?}");
        }
    }

    #[test]
    fn lanterns_follow_the_city_lights_and_the_reach() {
        let mut l = Lantern {
            enabled: true,
            active: true,
            city_light: Some(CityLight { interior: false, last_flag: None }),
            handler_timer: Some(0.0),
            position: [60.0, 0.0, 0.0],
        };
        // ReadyCheck forces the first update: lights off by day
        lantern_light_update(&mut l, 0.1, false, [0.0; 3]);
        assert!(!l.enabled);
        lantern_light_update(&mut l, 0.1, true, [0.0; 3]);
        assert!(l.enabled);
        // past 0.4 s the handler reads the reach (51.5 m): 60 m out is dark
        lantern_light_update(&mut l, 0.25, true, [0.0; 3]);
        assert!(!l.enabled);
        assert_eq!(l.handler_timer, Some(0.0));
    }

    #[test]
    fn night_twins_and_host_keys() {
        let night = [(3, 103), (4, 104)];
        assert_eq!(night_key(38131, 3, &night, None).as_deref(), Some("38131_103"));
        assert_eq!(night_key(38131, 5, &night, None), None);
        assert_eq!(night_key(38131, 3, &night, Some("1_1")).as_deref(), Some("1_1"));
    }

    #[test]
    fn fittings_stand_on_her_deck() {
        let p = fitting_pose(1.0, -2.0, 90.0, 3.5, [-0.5, 0.2, -1.0], [1.5, 2.0, 1.0]).unwrap();
        assert_eq!(p.position, [1.0, 3.5, -2.0]);
        assert_eq!(p.mesh_offset, [-0.5, -0.2, -0.0]);
        assert_eq!(fitting_pose(0.0, 0.0, 0.0, f64::NAN, [0.0; 3], [0.0; 3]), None);
        assert_eq!(vertex_box(&[1.0, 2.0, 3.0, -1.0, 5.0, 0.0]), Some(([-1.0, 2.0, 0.0], [1.0, 5.0, 3.0])));
        assert_eq!(vertex_box(&[]), None);
    }

    #[test]
    fn carvings_size_and_mount() {
        assert_eq!(figure_size_of(10.0, -10.0), 1.0);
        assert_eq!(figure_size_of(3.0, 0.0), FIGURE_MIN);
        assert_eq!(figure_size_of(100.0, -100.0), FIGURE_MAX);
        let m = mount_matrix([0.0, 2.0, 5.0], 0.0, 1.5);
        assert_eq!(m, [1.5, 0.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, -0.0, 1.5, 0.0, 0.0, 2.0, 5.0, 1.0]);
    }
}
