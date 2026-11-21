//! What one World of Daggerfall prefab object becomes (`src/world/worldOfDaggerfall/wodLocationObjects.js`):
//! LocationHelper.LoadObject's decision (a model, or a flat that may be a light, an animal, a treasure or a spawn
//! marker), AddLight's two switches, and the object's transform. Data the host stands, never how.

use super::data::{Quat, Vec3};
use crate::mesh::js_hypot;

pub const WOD_LIGHTS_ARCHIVE: i32 = 210;
pub const WOD_ANIMALS_ARCHIVE: i32 = 201;
pub const WOD_TREASURE_ARCHIVE: i32 = 216;
/// FlatTypes.Editor: DaggerfallBillboard.Start disables the renderer.
pub const WOD_EDITOR_ARCHIVE: i32 = 199;
/// The shrub model the camps ring their sites with.
pub const WOD_BUSH_MODEL: u32 = 60610;
/// The instance names whose layouts are built of rock.
pub const WOD_ROCK_SITES: [&str; 2] = ["Rocks", "Mountains"];
/// How far under the lowest ground beneath it a rock field's piece is set, metres.
pub const WOD_ROCK_SEAT_M: f64 = 0.5;

/// Is this piece the camps' shrub (stood on the drawn ground), never a rock field's boulder?
pub fn is_wod_shrub(model_id: u32, site_name: &str) -> bool {
    model_id == WOD_BUSH_MODEL && !WOD_ROCK_SITES.contains(&site_name)
}

/// How far to lower a rock field's piece whose lowest point is `bottom` over ground whose lowest is `ground`: zero for
/// a piece already in the ground, never positive.
pub fn rock_seat_drop(ground: f64, bottom: f64) -> f64 {
    if ground.is_finite() && bottom.is_finite() && bottom > ground - WOD_ROCK_SEAT_M {
        ground - WOD_ROCK_SEAT_M - bottom
    } else {
        0.0
    }
}

/// LocationEnemySpawner.SpawnType.
pub mod spawn_type {
    pub const QUEST: i32 = 0;
    pub const BILLBOARD_PERSON: i32 = 1;
    pub const ENEMY: i32 = 2;
    pub const LOOT: i32 = 3;
    pub const GOOD: i32 = 4;
}
/// LocationEnemySpawner.enemyID.
pub mod enemy_id {
    pub const BANDITS: i32 = 1;
    pub const BEARS: i32 = 2;
    pub const WARRIORS: i32 = 3;
}

/// One spawn marker's component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spawner {
    pub spawn_type: i32,
    pub enemy_id: i32,
    pub quest_id: i32,
}

/// LoadObject's decision for one object (type and name already through ValidateValue).
#[derive(Clone, Debug, PartialEq)]
pub enum Classified {
    /// A classic model; None where uint.Parse throws (a negative name).
    Model {
        model_id: Option<u32>,
    },
    Flat {
        archive: f64,
        record: f64,
        visible: bool,
        light: bool,
        animal: bool,
        treasure: bool,
        spawners: Vec<Spawner>,
    },
}

/// JS `Number(s)` over a name ValidateValue accepted (an Int32 shape): its value.
fn number(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(f64::NAN)
}

/// LoadObject's decision for one prefab object.
pub fn classify_object(kind: i32, name: &str) -> Classified {
    use spawn_type::*;
    if kind == 0 {
        let n = number(name);
        let ok = n.is_finite() && n.fract() == 0.0 && n >= 0.0;
        return Classified::Model { model_id: ok.then_some(n as u32) };
    }
    let arg: Vec<&str> = name.split('.').collect();
    let a0 = arg[0];
    let a1 = arg.get(1).copied().unwrap_or("");
    let treasure = a0 == "216";
    let s = |spawn_type, enemy_id| Spawner { spawn_type, enemy_id, quest_id: 0 };
    let mut spawners = Vec::new();
    if treasure {
        spawners.push(s(LOOT, 0));
    }
    if a0 == "479" {
        spawners.push(s(ENEMY, enemy_id::BANDITS));
    }
    if a0 == "483" {
        spawners.push(s(GOOD, enemy_id::BANDITS));
    }
    if a0 == "457" {
        spawners.push(s(ENEMY, enemy_id::BEARS));
    }
    // a second AddLootSpawn on a container never acts (the first deactivates it): one spawner
    if a0 == "357" && a1 == "6" {
        spawners.push(s(QUEST, 0));
    }
    if a0 == "478" {
        spawners.push(s(ENEMY, enemy_id::WARRIORS));
    }
    let archive = number(a0);
    Classified::Flat {
        archive,
        record: number(a1),
        // every Add*Spawn blanks the flat; an editor flat is hidden by its own billboard
        visible: spawners.is_empty() && archive != WOD_EDITOR_ARCHIVE as f64,
        light: a0 == "210",
        animal: a0 == "201",
        treasure,
        spawners,
    }
}

/// A light's local lift above its flat's centre (AddLight's first switch).
#[derive(Clone, Copy)]
enum Lift {
    By(f64),
    Half,
    Fifth,
}
fn light_lift(record: i32) -> Option<Lift> {
    use Lift::*;
    Some(match record {
        0 => By(-0.1),
        2 | 3 => By(0.1),
        5 => By(0.15),
        6 | 20 => By(0.6),
        9 => By(0.4),
        11 => By(-0.4),
        13 => By(-0.35),
        14 | 15 | 29 => Half,
        17 => By(0.2),
        21 => Fifth,
        22 => By(-0.5),
        24 => By(-1.85),
        25 => By(-1.0),
        27 => By(-0.02),
        _ => return None,
    })
}

/// A light's range, intensity and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightProps {
    pub range: f64,
    pub intensity: f64,
    pub color: [f64; 3],
}

/// AddLight's properties for a record: the mod's second switch, arm for arm, over the interior light prefab's.
pub fn wod_light_properties(record: i32) -> LightProps {
    let l =
        |range, intensity, color: Option<[f64; 3]>| LightProps { range, intensity, color: color.unwrap_or([1.0; 3]) };
    let fire = Some([1.0, 147.0 / 255.0, 41.0 / 255.0]);
    let warm = Some([1.0, 0.98, 0.64]);
    match record {
        0 => l(15.0, 1.2, fire),
        2 => l(15.0 / 3.0, 0.6, Some([1.0, 0.99, 0.82])),
        3 | 4 => l(15.0 / 3.0, 1.0, None),
        5 => l(7.5, 0.33, Some([1.0, 0.89, 0.61])),
        6 => l(15.0, 0.75, Some([1.0, 0.93, 0.62])),
        8 => l(15.0, 1.0, Some([0.68, 1.0, 0.94])),
        9 => l(15.0, 0.65, Some([1.0, 0.92, 0.6])),
        11 => l(5.0, 0.5, None),
        13 => l(15.0 * 1.2, 1.1, Some([0.93, 0.84, 0.49])),
        17 => l(15.0, 0.8, Some([1.0, 0.97, 0.87])),
        20 => l(12.0, 0.75, Some([1.0, 0.92, 0.72])),
        21 => l(15.0 / 3.0, 0.5, Some([1.0, 0.95, 0.67])),
        22 => l(15.0, 1.5, Some([1.0, 0.95, 0.78])),
        24..=27 => l(15.0, 1.4, warm),
        r if (0..=29).contains(&r) => l(15.0, 1.0, None),
        // the mod's default arm: what record 0 wears, past 29 (DFU's switch has none)
        _ => l(15.0, 1.2, fire),
    }
}

/// Where a light sits, tile-local: the sprite's centre plus the lift, both scaled by the flat's Y scale. `size_h` is
/// GetScaledBillboardSize(210, record)'s height.
pub fn wod_light_position(base: [f64; 3], record: i32, size_h: f64, scale_y: f64) -> [f64; 3] {
    let l = match light_lift(record) {
        Some(Lift::Half) => size_h / 2.0,
        Some(Lift::Fifth) => size_h / 2.4,
        Some(Lift::By(v)) => v,
        None => 0.0,
    };
    [base[0], base[1] + (size_h / 2.0 + l) * scale_y, base[2]]
}

/// A unit quaternion's rotation columns, Unity's component order (normalised as Unity normalises one it is handed).
fn rotation_columns(q: Quat) -> [[f64; 3]; 3] {
    rotation_columns_f64([q.x as f64, q.y as f64, q.z as f64, q.w as f64])
}

/// The same from a quaternion in doubles (one the port makes, as Privateer's Hold's yaw).
pub(crate) fn rotation_columns_f64([mut x, mut y, mut z, mut w]: [f64; 4]) -> [[f64; 3]; 3] {
    let n = js_hypot(&[x, y, z, w]);
    if n > 0.0 {
        x /= n;
        y /= n;
        z /= n;
        w /= n;
    } else {
        (x, y, z, w) = (0.0, 0.0, 0.0, 1.0);
    }
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
    [
        [1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy)],
        [2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx)],
        [2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy)],
    ]
}

/// The matrix a scaled object's normals take (R * S^-1, column-major, f32); None for a uniform or degenerate scale.
pub fn object_normal_matrix(rot: Quat, scale: Vec3) -> Option<[f32; 16]> {
    if scale.x == scale.y && scale.y == scale.z {
        return None;
    }
    if scale.x == 0.0 || scale.y == 0.0 || scale.z == 0.0 || scale.x.is_nan() || scale.y.is_nan() || scale.z.is_nan() {
        return None;
    }
    let [c0, c1, c2] = rotation_columns(rot);
    let (sx, sy, sz) = (scale.x as f64, scale.y as f64, scale.z as f64);
    Some(
        [
            c0[0] / sx,
            c0[1] / sx,
            c0[2] / sx,
            0.0,
            c1[0] / sy,
            c1[1] / sy,
            c1[2] / sy,
            0.0,
            c2[0] / sz,
            c2[1] / sz,
            c2[2] / sz,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
        ]
        .map(|v| v as f32),
    )
}

/// LoadObject's transform: T * R(q) * S, column-major (f32), in the tile's own frame.
pub fn object_matrix(pos: [f32; 3], rot: Quat, scale: Vec3) -> [f32; 16] {
    let [c0, c1, c2] = rotation_columns(rot);
    let (sx, sy, sz) = (scale.x as f64, scale.y as f64, scale.z as f64);
    [
        c0[0] * sx,
        c0[1] * sx,
        c0[2] * sx,
        0.0,
        c1[0] * sy,
        c1[1] * sy,
        c1[2] * sy,
        0.0,
        c2[0] * sz,
        c2[1] * sz,
        c2[2] * sz,
        0.0,
        pos[0] as f64,
        pos[1] as f64,
        pos[2] as f64,
        1.0,
    ]
    .map(|v| v as f32)
}
