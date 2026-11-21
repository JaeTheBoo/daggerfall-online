//! The farms' windmills (src/world/windmills.js), the rule half: how fast the sails turn in the sky's wind (still at
//! the stall, the fair day's 13 degrees a second, never past the furl), each mill's own phase, the rotor's angle carried
//! frame to frame, where the rotor and the machinery's moving parts hang under the mill, where the sound sits, and the
//! body's climate skin. The meshes are dfo-scene `windmill`'s; the pack's switch (windmillsOn) is the settings'.

use dfo_motor::jsmath::{hypot2, sin};
use dfo_scene::mat::{multiply, trs, Mat4};
use dfo_scene::windmill::{CLIMATE_SKINS, SKIN_ROOF, SKIN_WALLS};

/// The axis the rotor turns about, and which way.
pub const ROTOR_AXIS: char = 'z';
pub const ROTOR_SIGN: f64 = -1.0;
/// Where the sail hangs on model 41600, in its own space.
pub const ROTOR_HUB: [f64; 3] = [3.96, 6.01, -5.5];
/// MILL_SOUND: its clip (soundClips.js SOUND.ArenaFireDaemon), volume, reference and greatest distance, inverse.
pub const MILL_SOUND_CLIP: u32 = 11;
pub const MILL_SOUND_VOLUME: f64 = 1.0;
pub const MILL_SOUND_REF: f64 = 1.0;
pub const MILL_SOUND_MAX: f64 = 500.0;
/// Fair weather's turn, degrees a second.
pub const CALM_ROTOR_DEG_PER_SEC: f64 = 13.0;
/// The stall (src/systems/wind/wind.js WIND_ROW_CALM) and the furl, degrees a second.
pub const STALL_WIND: f64 = 0.0046;
pub const FURL_DEG_PER_SEC: f64 = 40.0;
/// src/systems/wind/wind.js WIND_ROW_FAIR: the model's mean strength with no front up.
pub const WIND_ROW_FAIR: f64 = 0.0115037;
/// Degrees a second per unit of wind above the stall.
pub const ROTOR_GAIN: f64 = CALM_ROTOR_DEG_PER_SEC / (WIND_ROW_FAIR - STALL_WIND);

/// The machinery's moving parts as the law reads them: name, position and Unity quaternion (x, y, z, w) under the
/// machinery's root (the JS's own numbers, not the mesh bake's f32s), axis and rate.
pub struct MachineryLaw {
    pub name: &'static str,
    pub position: [f64; 3],
    pub rotation: [f64; 4],
    pub axis: char,
    pub deg_per_sec: f64,
}
/// src/world/windmillMesh.js MACHINERY_CHILDREN.
// the JS's own 0.7071068, not 1/sqrt(2): the stand's matrix is made from it
#[allow(clippy::approx_constant)]
pub const MACHINERY: [MachineryLaw; 2] = [
    MachineryLaw {
        name: "Plank_Gear",
        position: [11.02, 4.49, -2.28],
        rotation: [0.5, 0.5, -0.5, 0.5],
        axis: 'z',
        deg_per_sec: -13.0,
    },
    MachineryLaw {
        name: "Roller",
        position: [9.64, -7.14, -2.21],
        rotation: [-0.7071068, 0.0, 0.0, 0.7071068],
        axis: 'x',
        deg_per_sec: 13.0,
    },
];

/// src/world/mat4.js transformPoint: (x, y, z, 1) under m.
pub fn transform_point(m: &Mat4, x: f64, y: f64, z: f64) -> [f64; 3] {
    let e = |i: usize| f64::from(m[i]);
    [
        e(0) * x + e(4) * y + e(8) * z + e(12),
        e(1) * x + e(5) * y + e(9) * z + e(13),
        e(2) * x + e(6) * y + e(10) * z + e(14),
    ]
}

/// millSoundPosition: the hub under the mill's placement.
pub fn mill_sound_position(model: &Mat4) -> [f64; 3] {
    transform_point(model, ROTOR_HUB[0], ROTOR_HUB[1], ROTOR_HUB[2])
}

/// windSpeed: a sky wind row's length.
pub fn wind_speed(wind: Option<[f64; 2]>) -> f64 {
    wind.map_or(0.0, |w| hypot2(w[0], w[1]))
}

/// rotorRate: degrees a second from the eased sky wind; none at the stall, never past the furl.
pub fn rotor_rate(wind: Option<[f64; 2]>) -> f64 {
    let over = wind_speed(wind) - STALL_WIND;
    if over <= 0.0 {
        return 0.0;
    }
    (over * ROTOR_GAIN).min(FURL_DEG_PER_SEC)
}

/// rotorPhase: a site's own phase, degrees, off its map position.
pub fn rotor_phase(x: f64, z: f64) -> f64 {
    let h = sin(x * 12.9898 + z * 78.233) * 43758.5453;
    (h - h.floor()) * 360.0
}

/// advanceRotor: the angle carried on by a frame (degrees, wrapped to [0, 360)); a dt that is no number moves nothing.
pub fn advance_rotor(angle: &mut f64, dt: f64, wind: Option<[f64; 2]>) -> f64 {
    let dt = if dt.is_nan() { 0.0 } else { dt };
    let step = rotor_rate(wind) * dt.max(0.0);
    let next = (*angle + step) % 360.0;
    *angle = if next < 0.0 { next + 360.0 } else { next };
    *angle
}

fn spin(axis: char, a: f64) -> Mat4 {
    match axis {
        'x' => trs([0.0; 3], a, 0.0, 0.0, [1.0; 3]),
        'y' => trs([0.0; 3], 0.0, a, 0.0, [1.0; 3]),
        _ => trs([0.0; 3], 0.0, 0.0, a, [1.0; 3]),
    }
}

/// mountRotor: the rotor's model matrix, a mesh whose origin is the hub, turned `angle_deg` about its axis.
pub fn mount_rotor(model: &Mat4, hub: [f64; 3], angle_deg: f64, axis: char) -> Mat4 {
    let rot = spin(axis, ROTOR_SIGN * angle_deg);
    multiply(model, &multiply(&trs(hub, 0.0, 0.0, 0.0, [1.0; 3]), &rot))
}

/// rotorMatrix: the same turn for a mesh in the mill's own space (about the hub).
pub fn rotor_matrix(model: &Mat4, hub: [f64; 3], angle_deg: f64, axis: char) -> Mat4 {
    let rot = spin(axis, ROTOR_SIGN * angle_deg);
    let s = multiply(
        &trs(hub, 0.0, 0.0, 0.0, [1.0; 3]),
        &multiply(&rot, &trs([-hub[0], -hub[1], -hub[2]], 0.0, 0.0, 0.0, [1.0; 3])),
    );
    multiply(model, &s)
}

/// src/world/mat4.js quatToMat4: each element made in f64 and stored as an f32.
fn quat_to_mat4([x, y, z, w]: [f64; 4]) -> Mat4 {
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
    #[rustfmt::skip]
    let m = [
        1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy), 0.0,
        2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx), 0.0,
        2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy), 0.0,
        0.0, 0.0, 0.0, 1.0,
    ];
    m.map(|v: f64| v as f32)
}

/// mountMachineryChild: a moving part's matrix under the machinery's, stood at its place and turned about its axis.
pub fn mount_machinery_child(parent: &Mat4, child: &MachineryLaw, angle_deg: f64) -> Mat4 {
    let rot = spin(child.axis, angle_deg);
    let mut stand = quat_to_mat4(child.rotation);
    stand[12] = child.position[0] as f32;
    stand[13] = child.position[1] as f32;
    stand[14] = child.position[2] as f32;
    multiply(parent, &multiply(&stand, &rot))
}

/// machineryChildPos: a moving part's place in the world (its sound's).
pub fn machinery_child_pos(parent: &Mat4, child: &MachineryLaw) -> [f64; 3] {
    transform_point(parent, child.position[0], child.position[1], child.position[2])
}

/// advanceMachinery: a moving part's angle carried on by a frame, wrapped to [0, 360).
pub fn advance_machinery(angle: &mut f64, dt: f64, child: &MachineryLaw) -> f64 {
    *angle = (((*angle + child.deg_per_sec * dt) % 360.0) + 360.0) % 360.0;
    *angle
}

/// skinnedBody: the body's pictures for a climate (each sub-mesh's (archive, record)), its walls and roof the climate's
/// own (winter's in winter); `body` the bake's own pictures. A climate with no skin keeps the bake's.
pub fn skinned_body(body: &[[u32; 2]], climate_base: u32, is_winter: bool) -> Vec<[u32; 2]> {
    let Some(skin) = CLIMATE_SKINS.iter().find(|s| s.base == climate_base) else { return body.to_vec() };
    let walls = if is_winter { skin.winter_walls } else { skin.walls };
    let roof = if is_winter { skin.winter_roof } else { skin.roof };
    body.iter()
        .enumerate()
        .map(|(i, p)| match i {
            SKIN_WALLS => walls,
            SKIN_ROOF => roof,
            _ => *p,
        })
        .collect()
}
