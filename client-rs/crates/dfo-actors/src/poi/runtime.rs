//! `src/poi/poiRuntime.js`, its pure arithmetic: a material's look (what its drawn texture depends on, so two
//! materials that look alike share one), its sampler and whether it glows, the book of looks, and the matrices that
//! stand a POI in its pixel's frame with its parts' boxes and its lights. The texture bakes and the GPU models are
//! the renderer's.
//!
//! Matrices are column-major `[f32; 16]`, as the JS's `Float32Array`s: each product sums in f64, then rounds.

use super::js::{self, get, stringify};
use crate::shared::{js_round, jsmath};
use serde_json::Value;

/// The texture archive every POI picture is uploaded under.
pub const POI_TEXTURE_ARCHIVE: u32 = 600_000;
/// The texels (or faces) a bake step does before it yields.
pub const POI_STEP_UNITS: usize = 65_536;

/// A column-major 4x4 matrix as the renderer holds it.
pub type Mat4 = [f32; 16];

/// `r255`: a 0..1 channel as a byte, `Number(v) || 0` clamped.
fn r255(v: f64) -> f64 {
    let x = if v.is_nan() { 0.0 } else { v };
    js_round(jsmath::min(jsmath::max(x, 0.0), 1.0) * 255.0)
}

/// A material's sampler: `{ wrapS, wrapT, filter }`, each as the material says or the default.
#[derive(Clone, Debug, PartialEq)]
pub struct Sampler {
    pub wrap_s: Value,
    pub wrap_t: Value,
    pub filter: Value,
}

/// `samplerOf`.
pub fn sampler_of(m: &Value) -> Sampler {
    let wrap = get(Some(m), "wrap");
    let at = |i: usize| match wrap {
        Some(Value::Array(a)) => a.get(i).filter(|v| !v.is_null()).cloned(),
        _ => None,
    };
    let filter = get(Some(m), "filter").filter(|v| !v.is_null()).cloned();
    Sampler {
        wrap_s: at(0).unwrap_or_else(|| "repeat".into()),
        wrap_t: at(1).unwrap_or_else(|| "repeat".into()),
        filter: filter.unwrap_or_else(|| "linear".into()),
    }
}

fn nums(v: Option<&Value>, default: &[f64]) -> Vec<f64> {
    match v {
        None | Some(Value::Null) => default.to_vec(),
        Some(Value::Array(a)) => a.iter().map(|x| js::to_number(Some(x))).collect(),
        _ => Vec::new(),
    }
}

fn or_null(v: Option<&Value>) -> String {
    stringify(v.unwrap_or(&Value::Null))
}

/// `materialLook`: a stable string of everything a material's drawn texture depends on, and nothing else.
pub fn material_look(m: &Value) -> String {
    let f = |k| get(Some(m), k);
    let list = |xs: Vec<f64>| xs.iter().map(|x| js::num_str(*x)).collect::<Vec<_>>().join(",");
    let color = list(nums(f("color"), &[1.0, 1.0, 1.0, 1.0]).into_iter().map(r255).collect());
    let alpha = f("alpha").filter(|a| !a.is_null()).map_or("\"opaque\"".into(), stringify);
    let cut = if js::string(f("alpha")) == Some("cutout") {
        js::num_str(r255(js::to_number(Some(f("cutoff").filter(|c| !c.is_null()).unwrap_or(&Value::from(0.5))))))
    } else {
        "null".into()
    };
    let s = sampler_of(m);
    let sampler = format!(
        "{{\"wrapS\":{},\"wrapT\":{},\"filter\":{}}}",
        stringify(&s.wrap_s),
        stringify(&s.wrap_t),
        stringify(&s.filter)
    );
    let glow =
        list(nums(f("emissiveColor"), &[0.0, 0.0, 0.0]).into_iter().map(|c| r255(jsmath::min(c, 1.0))).collect());
    let texture = or_null(f("texture").filter(|v| !v.is_null()));
    let emissive = or_null(f("emissive").filter(|v| !v.is_null()));
    format!("[{texture},[{color}],{alpha},{cut},{sampler},{emissive},[{glow}]]")
}

/// `emits`: does the material draw any light of its own?
pub fn emits(m: &Value) -> bool {
    js::truthy(get(Some(m), "emissive"))
        || nums(get(Some(m), "emissiveColor"), &[0.0, 0.0, 0.0]).iter().any(|&c| c > 0.0)
}

/// `createTextureBook`: the record each look's texture is uploaded under, the same for the same look.
#[derive(Clone, Debug, Default)]
pub struct TextureBook {
    looks: Vec<String>,
}

impl TextureBook {
    pub fn record_of(&mut self, look: &str) -> usize {
        match self.looks.iter().position(|l| l == look) {
            Some(i) => i,
            None => {
                self.looks.push(look.to_string());
                self.looks.len() - 1
            }
        }
    }

    pub fn size(&self) -> usize {
        self.looks.len()
    }
}

/// `quatToMat4` (src/world/mat4.js).
pub fn quat_to_mat4(q: [f64; 4]) -> Mat4 {
    let [x, y, z, w] = q;
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
    [
        (1.0 - 2.0 * (yy + zz)) as f32,
        (2.0 * (xy + wz)) as f32,
        (2.0 * (xz - wy)) as f32,
        0.0,
        (2.0 * (xy - wz)) as f32,
        (1.0 - 2.0 * (xx + zz)) as f32,
        (2.0 * (yz + wx)) as f32,
        0.0,
        (2.0 * (xz + wy)) as f32,
        (2.0 * (yz - wx)) as f32,
        (1.0 - 2.0 * (xx + yy)) as f32,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

/// `mat4FromQuatPosScale` (src/world/quat.js): Unity's T * R(q) * S.
pub fn mat4_from_quat_pos_scale(q: [f64; 4], p: [f64; 3], s: [f64; 3]) -> Mat4 {
    let mut m = quat_to_mat4(q);
    for c in 0..3 {
        for r in 0..3 {
            m[c * 4 + r] = (f64::from(m[c * 4 + r]) * s[c]) as f32;
        }
    }
    m[12] = p[0] as f32;
    m[13] = p[1] as f32;
    m[14] = p[2] as f32;
    m
}

/// `multiply` (src/world/mat4.js): a * b.
pub fn multiply(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0f64;
            for k in 0..4 {
                sum += f64::from(a[k * 4 + row]) * f64::from(b[col * 4 + k]);
            }
            r[col * 4 + row] = sum as f32;
        }
    }
    r
}

/// `det3`: the upper 3x3's determinant, negative where it mirrors.
pub fn det3(m: &Mat4) -> f64 {
    let g = |i: usize| f64::from(m[i]);
    g(0) * (g(5) * g(10) - g(9) * g(6)) - g(4) * (g(1) * g(10) - g(9) * g(2)) + g(8) * (g(1) * g(6) - g(5) * g(2))
}

/// `xform`: a point through a matrix.
pub fn xform(m: &Mat4, p: [f64; 3]) -> [f64; 3] {
    let g = |i: usize| f64::from(m[i]);
    [
        g(0) * p[0] + g(4) * p[1] + g(8) * p[2] + g(12),
        g(1) * p[0] + g(5) * p[1] + g(9) * p[2] + g(13),
        g(2) * p[0] + g(6) * p[1] + g(10) * p[2] + g(14),
    ]
}

fn arr<const N: usize>(v: Option<&Value>) -> [f64; N] {
    std::array::from_fn(|i| match v {
        Some(Value::Array(a)) => js::to_number(a.get(i)),
        _ => f64::NAN,
    })
}

/// `placeMatrix`: the place's matrix in its pixel's frame, standing at height `y` (resolved by the host).
pub fn place_matrix(place: &Value, y: f64) -> Mat4 {
    let n = |k| js::to_number(get(Some(place), k));
    let s = n("s");
    mat4_from_quat_pos_scale(arr(get(Some(place), "r")), [n("x"), y, n("z")], [s, s, s])
}

/// `partMatrix`: the place's matrix, then the part's own.
pub fn part_matrix(place: &Mat4, part: &Value) -> Mat4 {
    let p = Some(part);
    multiply(place, &mat4_from_quat_pos_scale(arr(get(p, "r")), arr(get(p, "t")), arr(get(p, "s"))))
}

/// `boxThrough`: the bounds of a box's eight corners through a matrix, `(min, max)`.
pub fn box_through(m: &Mat4, min: [f64; 3], max: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for i in 0..8 {
        let c = [
            if i & 1 != 0 { max[0] } else { min[0] },
            if i & 2 != 0 { max[1] } else { min[1] },
            if i & 4 != 0 { max[2] } else { min[2] },
        ];
        let p = xform(m, c);
        for k in 0..3 {
            lo[k] = jsmath::min(lo[k], p[k]);
            hi[k] = jsmath::max(hi[k], p[k]);
        }
    }
    (lo, hi)
}

/// A light as the renderer takes it.
#[derive(Clone, Debug, PartialEq)]
pub struct PoiLight {
    /// Its spot through the place's matrix.
    pub at: [f64; 3],
    /// Its radius scaled with the place.
    pub range: f64,
    /// Its colour times its intensity.
    pub color: Vec<f64>,
    pub intensity: f64,
    pub flicker: Value,
}

/// `lightsOf`: the document's lights in the pixel's frame.
pub fn lights_of(doc: &Value, place: &Mat4) -> Vec<PoiLight> {
    let d = Some(doc);
    let s = js::to_number(get(get(d, "place"), "s"));
    let lights: &[Value] = match get(d, "lights") {
        Some(Value::Array(a)) => a,
        _ => &[],
    };
    lights
        .iter()
        .map(|l| {
            let l = Some(l);
            let intensity = js::to_number(get(l, "intensity"));
            PoiLight {
                at: xform(place, arr(get(l, "t"))),
                range: js::to_number(get(l, "radius")) * s,
                color: nums(get(l, "color"), &[]).iter().map(|c| c * intensity).collect(),
                intensity,
                flicker: get(l, "flicker").cloned().unwrap_or(Value::Null),
            }
        })
        .collect()
}
