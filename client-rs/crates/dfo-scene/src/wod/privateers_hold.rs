//! Port of src/world/worldOfDaggerfall/wodPrivateersHold.js: the camp World of Daggerfall builds over Privateer's
//! Hold's exterior block (PrivateersHold.cs Start) - its 33 models and 17 flats in the block's frame, the five fire
//! flats' lights, and the seven foes' rolls (each on Range(0, 30) > 20, its gender then its facing). The host stands
//! it. The client shows, the server decides: online the foes are the server's; the rolls stand them offline.

use super::objects::rotation_columns_f64;
use super::spawner::{create_foe_gender, mobile, range_int, Gender};
use crate::makers::js::{cos, sin, PI};

/// The block DungeonExterior finds by name.
pub const PRIVATEERS_HOLD_BLOCK: &str = "CUSTAA30.RMB";

/// The C#'s float literals.
fn f(x: f64) -> f64 {
    x as f32 as f64
}
fn at(x: f64, y: f64, z: f64) -> [f64; 3] {
    [f(x), f(y), f(z)]
}

/// A model in the block's frame: its id, place and yaw (degrees, a float).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldModel {
    pub model_id: u32,
    pub pos: [f64; 3],
    pub yaw_deg: f64,
}
/// A flat, at its centre; `fire_light` it carries a FireLight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldFlat {
    pub archive: u32,
    pub record: u32,
    pub pos: [f64; 3],
    pub fire_light: bool,
}

const MODELS: [(u32, [f64; 3], f64); 33] = [
    (43508, [95.87001, 0.8100098, 5.839978], 104.997),
    (43509, [45.55, 4.71, 5.41], -210.0),
    (43506, [66.7, 1.6, 21.5], -89.99001),
    (43506, [98.47, 1.61, 14.74], -89.978),
    (43502, [80.03, 2.75, 9.24], -89.96201),
    (43506, [55.12, 1.609995, 5.689998], 0.0),
    (43513, [74.6, 1.1, 64.1], 0.0),
    (43512, [65.7, 1.1, 82.1], 0.0),
    (43509, [91.8, 4.699997, 84.99999], 0.0),
    (43509, [45.8, 4.7, 84.2], -95.994),
    (43514, [49.16428, 1.339999, 67.65283], -90.00001),
    (43506, [42.5, 1.6, 49.6], -89.978),
    (43506, [85.8, 1.599994, 51.77939], 0.0),
    (43506, [66.97934, 1.599994, 87.0], -179.99),
    (41731, [66.1, 3.099442e-6, 34.2], -179.99),
    (41732, [75.95, 0.0, 47.85], -179.99),
    (41717, [54.4, 0.0, 44.3], -179.99),
    (41716, [79.8, -0.1, 26.2], -179.99),
    (41713, [95.8, -0.1, 65.8], -179.99),
    (42560, [77.89, 3.41, 10.95], -89.99001),
    (41606, [49.26, 0.7300018, 23.581], 31.751),
    (41606, [81.16119, 0.7300018, 70.47822], -43.755),
    (41606, [82.32, 0.73, 35.23], 0.0),
    (41606, [82.56, 0.73, 45.26], 0.0),
    (41607, [84.37, 1.33, 58.86], 0.0),
    (41607, [50.84, 1.329993, 13.68979], -30.578),
    (41610, [89.94, 2.45, 41.31], 90.00001),
    (41834, [45.12, 0.7999939, 4.83], 39.961),
    (41834, [90.05, 0.8, 37.8], 0.0),
    (41834, [92.65, 0.8, 62.82], 0.0),
    (41832, [89.9, 2.1, 37.84], 0.0),
    (41832, [92.26, 0.8, 37.14], 0.0),
    (41214, [90.97985, 1.010001, 32.9853], -49.868),
];

const FLATS: [(u32, u32, [f64; 3], bool); 17] = [
    (201, 0, [52.6, 1.309998, 23.8], false),
    (201, 0, [87.98, 1.309998, 45.02], false),
    (201, 1, [90.46, 1.309998, 45.43], false),
    (201, 1, [86.12, 1.309998, 47.58], false),
    (205, 0, [80.4, 0.61, 33.67], false),
    (205, 0, [91.12, 0.6, 68.49], false),
    (205, 0, [91.95, 0.6, 67.45999], false),
    (205, 0, [92.07, 0.5999908, 68.26999], false),
    (211, 20, [95.33, 1.309998, 15.51], false),
    (211, 20, [95.38, 1.309998, 19.10001], false),
    (207, 14, [82.25, 0.51, 43.41], false),
    (207, 15, [84.24, 0.25, 43.77], false),
    (210, 1, [84.04, 0.76, 40.92], true),
    (210, 17, [50.57, 2.044, 67.112], true),
    (210, 17, [77.889, 2.88, 8.46], true),
    (210, 1, [84.04, 0.76, 65.5], true),
    (210, 1, [47.3, 0.76, 18.84], true),
];

/// HOLD_MODELS: Start's models in its order.
pub fn hold_models() -> Vec<HoldModel> {
    MODELS.iter().map(|&(model_id, p, y)| HoldModel { model_id, pos: at(p[0], p[1], p[2]), yaw_deg: f(y) }).collect()
}
/// HOLD_FLATS: Start's flats, each at its centre.
pub fn hold_flats() -> Vec<HoldFlat> {
    FLATS
        .iter()
        .map(|&(archive, record, p, fire_light)| HoldFlat { archive, record, pos: at(p[0], p[1], p[2]), fire_light })
        .collect()
}

/// HOLD_FIRE_LIGHT: a Unity point light one unit over each fire flat's centre.
pub const HOLD_FIRE_LIFT: f64 = 1.0;
pub const HOLD_FIRE_RANGE: f64 = 20.0;
pub const HOLD_FIRE_INTENSITY: f64 = 1.0;
pub fn hold_fire_color() -> [f64; 3] {
    [f(0.95), f(0.91), f(0.63)]
}

/// HOLD_FOES: the seven foes, each at its sprite's centre one unit over the floor.
pub fn hold_foes() -> [(i64, [f64; 3]); 7] {
    [
        (mobile::THIEF, at(83.2, 1.0, 38.0)),
        (mobile::ASSASSIN, at(81.2, 1.0, 43.0)),
        (mobile::THIEF, at(90.2, 1.0, 67.0)),
        (mobile::THIEF, at(45.2, 1.0, 18.0)),
        (mobile::ROGUE, at(49.2, 1.0, 21.0)),
        (mobile::THIEF, at(85.2, 1.0, 15.0)),
        (mobile::ROGUE, at(88.2, 1.0, 35.0)),
    ]
}

/// holdModelMatrix: the model at its place turned Rotate(0, deg, 0), column-major f32.
pub fn hold_model_matrix(m: &HoldModel) -> [f32; 16] {
    let half = (m.yaw_deg * PI) / 360.0;
    let [c0, c1, c2] = rotation_columns_f64([0.0, sin(half), 0.0, cos(half)]);
    [c0[0], c0[1], c0[2], 0.0, c1[0], c1[1], c1[2], 0.0, c2[0], c2[1], c2[2], 0.0, m.pos[0], m.pos[1], m.pos[2], 1.0]
        .map(|v| v as f32)
}

/// A fire light in the block's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldLight {
    pub pos: [f64; 3],
    pub range: f64,
    pub color: [f64; 3],
}

/// holdFireLights: in Start's order.
pub fn hold_fire_lights() -> Vec<HoldLight> {
    let c = hold_fire_color();
    let color = [c[0] * HOLD_FIRE_INTENSITY, c[1] * HOLD_FIRE_INTENSITY, c[2] * HOLD_FIRE_INTENSITY];
    hold_flats()
        .into_iter()
        .filter(|h| h.fire_light)
        .map(|h| HoldLight { pos: [h.pos[0], h.pos[1] + HOLD_FIRE_LIFT, h.pos[2]], range: HOLD_FIRE_RANGE, color })
        .collect()
}

/// A foe that stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldFoe {
    pub mobile_type: i64,
    pub pos: [f64; 3],
    pub gender: Gender,
    pub yaw_deg: i64,
}

/// rollHoldFoes: Start's seven rolls in the C#'s order.
pub fn roll_hold_foes(rolls: &mut dyn FnMut() -> f64) -> Vec<HoldFoe> {
    let mut out = Vec::new();
    for (mobile_type, pos) in hold_foes() {
        let chance = range_int(0, 30, rolls);
        if chance <= 20 {
            continue;
        }
        let gender = create_foe_gender(rolls);
        let yaw_deg = range_int(0, 180, rolls);
        out.push(HoldFoe { mobile_type, pos, gender, yaw_deg });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camp() {
        assert_eq!(hold_models().len(), 33);
        let lights = hold_fire_lights();
        assert_eq!(lights.len(), 5);
        assert_eq!(lights[0].pos[1], f(0.76) + 1.0);
        let m = hold_model_matrix(&HoldModel { model_id: 0, pos: [1.0, 2.0, 3.0], yaw_deg: 90.0 });
        assert!((m[2] + 1.0).abs() < 1e-6 && (m[8] - 1.0).abs() < 1e-6, "Unity's yaw: +x to -z");
        assert_eq!(&m[12..15], &[1.0, 2.0, 3.0]);
        let all = roll_hold_foes(&mut || 0.9);
        assert_eq!(all.len(), 7);
        assert_eq!(all[1].mobile_type, mobile::ASSASSIN);
        assert!(roll_hold_foes(&mut || 0.5).is_empty(), "15 is no more than 20");
    }
}
