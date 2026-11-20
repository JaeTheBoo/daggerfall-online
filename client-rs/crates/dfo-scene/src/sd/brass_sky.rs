//! src/world/superDungeon/sdBrassSky.js: the brass air's grade for the land's haze and the sky over it: one ramp, in Rust for the fog and as
//! the GLSL every sky pass includes, generated from the same stops.

/// SD_BRASS_RAMP: the stops (luminance, colour).
pub const SD_BRASS_RAMP: [(f64, [f64; 3]); 3] =
    [(0.0, [0.16, 0.1, 0.04]), (0.45, [0.62, 0.42, 0.16]), (0.9, [1.0, 0.8, 0.42])];
const LUMA: [f64; 3] = [0.2126, 0.7152, 0.0722];

fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// sdBrassGrade: `rgb` graded toward the brass by `w`.
pub fn sd_brass_grade(rgb: [f64; 3], w: f64) -> [f64; 3] {
    let k = clamp01(if w.is_nan() { 0.0 } else { w });
    if k == 0.0 {
        return rgb;
    }
    let l = LUMA[0] * rgb[0] + LUMA[1] * rgb[1] + LUMA[2] * rgb[2];
    let [s0, s1, s2] = SD_BRASS_RAMP;
    let (a, b, f) = if l < s1.0 {
        (s0.1, s1.1, clamp01((l - s0.0) / (s1.0 - s0.0)))
    } else {
        (s1.1, s2.1, clamp01((l - s1.0) / (s2.0 - s1.0)))
    };
    std::array::from_fn(|i| rgb[i] + (a[i] + (b[i] - a[i]) * f - rgb[i]) * k)
}

fn glsl_vec(c: [f64; 3]) -> String {
    format!("vec3({:.4}, {:.4}, {:.4})", c[0], c[1], c[2])
}

/// SD_BRASS_GLSL: `vec3 brassGrade(vec3 c, float w)`, generated from the stops.
pub fn sd_brass_glsl() -> String {
    let [s0, s1, s2] = SD_BRASS_RAMP;
    let f = |v: f64| format!("{v:.4}");
    format!(
        "
vec3 brassGrade(vec3 c, float w) {{
  if (w <= 0.0) return c;
  float l = dot(c, vec3({}, {}, {}));
  vec3 g = l < {} ? mix({}, {}, clamp((l - {}) / {}, 0.0, 1.0))
                       : mix({}, {}, clamp((l - {}) / {}, 0.0, 1.0));
  return mix(c, g, clamp(w, 0.0, 1.0));
}}
",
        f(LUMA[0]),
        f(LUMA[1]),
        f(LUMA[2]),
        f(s1.0),
        glsl_vec(s0.1),
        glsl_vec(s1.1),
        f(s0.0),
        f(s1.0 - s0.0),
        glsl_vec(s1.1),
        glsl_vec(s2.1),
        f(s1.0),
        f(s2.0 - s1.0),
    )
}
