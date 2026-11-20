//! The dungeon's light model, as scenes/dungeon.js sets it each frame: the flat dungeon ambient
//! (world/dungeon/dungeonLights.js, DFU's PlayerAmbientLight), no sun, the black exponential dungeon fog
//! (render/underwaterFog.js DUNGEON_FOG), and the point lights: the RDB block's lights inside the block range on XZ,
//! the nearest 16 of them (world/city/cityLights.js nearestLights), with the player's torch in the first slot
//! (scenes/magicCandle.js withPlayerLights, systems/playerTorch.js playerTorchLight).
//!
//! It only turns plain data into a [`Lighting`]; which lights exist, the torch's range and its guttering are the
//! caller's (the server's state).

use crate::renderer::{Fog, Lighting, PointLight, MAX_POINT_LIGHTS};

/// PlayerAmbientLight's DungeonAmbientLight.
pub const DUNGEON_AMBIENT: [f32; 3] = [0.12, 0.12, 0.12];
/// CastleAmbientLight and SpecialAreaLight (the Daggerfall treasure room).
pub const CASTLE_AMBIENT: [f32; 3] = [0.58, 0.58, 0.58];
/// The DaggerfallLight [Dungeon] prefab's intensity, white: every dungeon light's colour.
pub const DUNGEON_LIGHT_INTENSITY: f32 = 0.8;
/// DungeonLightHandler: a light farther than this on XZ alone is off (2060 DF units, through GLOBAL_SCALE).
pub const DUNGEON_LIGHT_BLOCK_RANGE: f32 = 2060.0 * 0.025;
/// WeatherManager.DungeonFogSettings: exponential, density 0.005, black.
pub const DUNGEON_FOG_DENSITY: f32 = 0.005;
/// EnablePlayerTorch's offset in the player's space: 0.3 left, 1.2 up, 0.2 forward of the feet.
pub const TORCH_OFFSET: TorchOffset = TorchOffset {
    left: 0.3,
    up: 1.2,
    forward: 0.2,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TorchOffset {
    pub left: f32,
    pub up: f32,
    pub forward: f32,
}

/// The ambient for where the player stands (dungeonLights.js dungeonAmbientFor): the castle block first, then the
/// special area, else the dungeon's own, scaled by the DungeonAmbientLightScale setting (0..1).
pub fn dungeon_ambient(in_castle: bool, in_special_area: bool, scale: f32) -> [f32; 3] {
    if in_castle || in_special_area {
        return CASTLE_AMBIENT;
    }
    DUNGEON_AMBIENT.map(|v| v * scale.clamp(0.0, 1.0))
}

/// RDBLayout.AddLight's range for a light record: its radius (DF units) x GLOBAL_SCALE x 3.
pub fn dungeon_light_range(radius: f32) -> f32 {
    radius * 0.025 * 3.0
}

/// cityLights.js nearestLights: the `max` lights nearest `pos` (3D distance), nearest first, ties keeping the
/// earlier light. With `xz_range` > 0 a light farther than it on XZ is no candidate (a light exactly at it stays).
pub fn nearest_lights(
    lights: &[PointLight],
    pos: [f32; 3],
    max: usize,
    xz_range: f32,
) -> Vec<PointLight> {
    let mut picked: Vec<(f32, usize)> = Vec::with_capacity(max + 1);
    for (i, l) in lights.iter().enumerate() {
        let (dx, dy, dz) = (l.pos[0] - pos[0], l.pos[1] - pos[1], l.pos[2] - pos[2]);
        if xz_range > 0.0 && dx * dx + dz * dz > xz_range * xz_range {
            continue;
        }
        let d = dx * dx + dy * dy + dz * dz;
        if picked.len() >= max && picked.last().is_none_or(|&(last, _)| d >= last) {
            continue;
        }
        // After every light of the same distance: ties keep the earlier one.
        let at = picked.partition_point(|&(pd, _)| pd <= d);
        picked.insert(at, (d, i));
        picked.truncate(max);
    }
    picked.into_iter().map(|(_, i)| lights[i]).collect()
}

/// playerTorch.js playerTorchLight: the torch at the offset from the feet, turned by yaw only (a torch in the hand
/// does not swing up when the camera looks up). `None` when the range is 0 (no lit torch).
pub fn player_torch_light(
    feet: [f32; 3],
    yaw: f32,
    range: f32,
    offset: TorchOffset,
    color: [f32; 3],
) -> Option<PointLight> {
    if range.is_nan() || range <= 0.0 {
        return None;
    }
    let (sy, cy) = yaw.sin_cos();
    let (f, r) = ([sy, 0.0, cy], [cy, 0.0, -sy]);
    Some(PointLight {
        pos: [
            feet[0] - r[0] * offset.left + f[0] * offset.forward,
            feet[1] + offset.up,
            feet[2] - r[2] * offset.left + f[2] * offset.forward,
        ],
        range,
        color,
    })
}

/// One dungeon frame's light: `ambient` (from [`dungeon_ambient`]), the block lights picked round `cam_pos`, and the
/// player's own lights (torch, candle) first. Every block light takes the dungeon lights' colour; the flats take the
/// ambient as their tint (BB_FS uTint = ambient + half the moon, and a dungeon has none).
pub fn dungeon_lighting(
    ambient: [f32; 3],
    block_lights: &[PointLight],
    cam_pos: [f32; 3],
    player_lights: &[PointLight],
) -> Lighting {
    let near = nearest_lights(
        block_lights,
        cam_pos,
        MAX_POINT_LIGHTS,
        DUNGEON_LIGHT_BLOCK_RANGE,
    );
    let mut points: Vec<PointLight> = player_lights.to_vec();
    // The cap cuts the farthest block lights, the player's own sitting first.
    points.extend(near);
    points.truncate(MAX_POINT_LIGHTS);
    Lighting {
        light_dir: [0.0, 1.0, 0.0],
        sun_scale: 0.0,
        ambient,
        fog: Fog::Exp {
            density: DUNGEON_FOG_DENSITY,
        },
        fog_color: [0.0; 3],
        points,
        flat_tint: ambient,
        flat_sun: [0.0; 3],
        ..Lighting::default()
    }
}

/// A dungeon light record placed in the scene (dungeonLights.js collectDungeonLights): at the record's (x, -y, z) x
/// GLOBAL_SCALE plus the block's origin, its range from the radius, the dungeon lights' colour.
pub fn dungeon_light(block_origin: [f32; 3], x: i32, y: i32, z: i32, radius: f32) -> PointLight {
    PointLight {
        pos: [
            block_origin[0] + x as f32 * 0.025,
            block_origin[1] - y as f32 * 0.025,
            block_origin[2] + z as f32 * 0.025,
        ],
        range: dungeon_light_range(radius),
        color: [DUNGEON_LIGHT_INTENSITY; 3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, z: f32) -> PointLight {
        PointLight {
            pos: [x, 0.0, z],
            range: 5.0,
            color: [1.0; 3],
        }
    }

    #[test]
    fn nearest_keeps_the_closest_and_the_earlier_tie() {
        let ls = [
            at(5.0, 0.0),
            at(1.0, 0.0),
            at(-1.0, 0.0),
            at(3.0, 0.0),
            at(60.0, 0.0),
        ];
        let got = nearest_lights(&ls, [0.0; 3], 3, DUNGEON_LIGHT_BLOCK_RANGE);
        assert_eq!(
            got.iter().map(|l| l.pos[0]).collect::<Vec<_>>(),
            [1.0, -1.0, 3.0]
        );
        // 60 m is past the 51.5 m block range on XZ: not a candidate at any cap
        assert_eq!(
            nearest_lights(&ls, [0.0; 3], 16, DUNGEON_LIGHT_BLOCK_RANGE).len(),
            4
        );
        assert_eq!(nearest_lights(&ls, [0.0; 3], 16, 0.0).len(), 5);
    }

    #[test]
    fn torch_sits_left_of_the_feet_and_first() {
        let t = player_torch_light([0.0; 3], 0.0, 4.0, TORCH_OFFSET, [0.8; 3]).unwrap();
        // yaw 0 faces +z, right is +x: the torch is 0.3 to the left (-x), 0.2 ahead, 1.2 up
        assert_eq!(t.pos, [-0.3, 1.2, 0.2]);
        assert!(player_torch_light([0.0; 3], 0.0, 0.0, TORCH_OFFSET, [1.0; 3]).is_none());
        let many: Vec<_> = (0..20).map(|i| at(i as f32, 0.0)).collect();
        let l = dungeon_lighting(DUNGEON_AMBIENT, &many, [0.0; 3], &[t]);
        assert_eq!(l.points.len(), MAX_POINT_LIGHTS);
        assert_eq!(l.points[0], t);
        assert_eq!(
            l.points[15].pos[0], 14.0,
            "the farthest block lights are cut"
        );
        assert_eq!(l.fog, Fog::Exp { density: 0.005 });
    }

    #[test]
    fn ambient_precedence() {
        assert_eq!(dungeon_ambient(true, false, 0.5), CASTLE_AMBIENT);
        assert_eq!(dungeon_ambient(false, true, 0.5), CASTLE_AMBIENT);
        assert_eq!(dungeon_ambient(false, false, 0.5), [0.06; 3]);
    }
}
