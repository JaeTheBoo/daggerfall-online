//! src/scenes/oceanHolesAbyss.js, its look: while the player is in the bound abyss, the water's fog darker and denser, the
//! dungeon's ambient darker, the sun's indirect bounce off, the Light spell's candle at half and the torch out. The
//! pit's entry, the borrowed dungeon, its flooding, its foes, the recall binding and the save data are the rule
//! thread's (see the report's flagged list).

use dfo_terrain::ocean_holes::{
    get_midpoint_color, get_scaled_slider_value, ABYSS_AMBIENT_LIGHT, ABYSS_FOG_BLEND_AT_MIDPOINT, ABYSS_FOG_COLOR,
    ABYSS_FOG_DENSITY_AT_MIDPOINT, ABYSS_MAGIC_LIGHT_SCALE,
};

fn f32r(x: f64) -> f64 {
    x as f32 as f64
}
fn widen(c: [f32; 4]) -> [f64; 4] {
    c.map(f64::from)
}
/// src/systems/mathf.js colorLerp: Color.Lerp in floats, t clamped.
fn color_lerp(a: [f64; 4], b: [f64; 4], t: f64) -> [f64; 4] {
    let k = if t < 0.0 {
        0.0
    } else if t > 1.0 {
        1.0
    } else {
        f32r(t)
    };
    std::array::from_fn(|i| f32r(a[i] + f32r(f32r(b[i] - a[i]) * k)))
}

/// The abyss's presentation for one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct AbyssLook {
    pub fog_color: [f64; 4],
    pub fog_density_max: f64,
    pub dungeon_ambient: [f64; 4],
    pub render_ambient: [f64; 4],
    /// The sun's indirect light (always off).
    pub indirect: f64,
    pub magic_light_scale: f64,
    pub torch_off: bool,
}
/// presentation: the abyss's look over the dungeon's own `fog_color` and `dungeon_ambient`, by the Enhanced Features'
/// dungeon darkness and intensity sliders and DungeonAmbientLightScale. The host asks it only in the bound abyss.
pub fn abyss_presentation(
    fog_color: [f64; 4],
    dungeon_ambient: [f64; 4],
    darkness: f64,
    intensity: f64,
    ambient_scale: f64,
) -> AbyssLook {
    const BLACK: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
    let midpoint = color_lerp(fog_color, widen(ABYSS_FOG_COLOR), f64::from(ABYSS_FOG_BLEND_AT_MIDPOINT));
    let ambient = get_midpoint_color(darkness, dungeon_ambient, widen(ABYSS_AMBIENT_LIGHT), BLACK);
    AbyssLook {
        fog_color: get_midpoint_color(darkness, fog_color, midpoint, BLACK),
        fog_density_max: get_scaled_slider_value(intensity, ABYSS_FOG_DENSITY_AT_MIDPOINT),
        dungeon_ambient: ambient,
        render_ambient: ambient.map(|v| f32r(v * ambient_scale)),
        indirect: 0.0,
        magic_light_scale: ABYSS_MAGIC_LIGHT_SCALE,
        torch_off: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pinned from a Node run of the JS's presentation sums (testdata/ocean_abyss.mjs).
    #[test]
    fn matches_the_js() {
        let doc: serde_json::Value = serde_json::from_str(include_str!("testdata/ocean_abyss.json")).unwrap();
        let v4 = |v: &serde_json::Value| -> [f64; 4] { std::array::from_fn(|i| v[i].as_f64().unwrap()) };
        for c in doc.as_array().unwrap() {
            let n = |k: &str| c[k].as_f64().unwrap();
            let got = abyss_presentation(v4(&c["fog"]), v4(&c["amb"]), n("dark"), n("intensity"), n("scale"));
            let w = &c["want"];
            assert_eq!(got.fog_color, v4(&w["fogColor"]), "{c}");
            assert_eq!(got.dungeon_ambient, v4(&w["dungeonAmbient"]), "{c}");
            assert_eq!(got.render_ambient, v4(&w["renderAmbient"]), "{c}");
            assert_eq!(got.fog_density_max, w["fogDensityMax"].as_f64().unwrap(), "{c}");
        }
    }
}
