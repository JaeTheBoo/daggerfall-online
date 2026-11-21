// The film's sky (introShaders.js SKY over COMMON): the sky's colour by the sun, the stars at night, the two moons and
// the high cirrus, tone-mapped for display. One full-screen triangle.

struct Sky {
    // xyz the sun's direction, w the night
    sun: vec4<f32>,
    // xyz the sun's colour, w the clock (seconds)
    sun_col: vec4<f32>,
    // xyz the sky's ambient, w the cirrus cover
    sky_amb: vec4<f32>,
    // the target's size, then the half extents of the view at depth 1
    res_half: vec4<f32>,
    // the view's rotation: right, up, forward
    basis0: vec4<f32>,
    basis1: vec4<f32>,
    basis2: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: Sky;

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn hash12(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash12(i), hash12(i + vec2<f32>(1.0, 0.0)), f.x),
        mix(hash12(i + vec2<f32>(0.0, 1.0)), hash12(i + vec2<f32>(1.0, 1.0)), f.x),
        f.y,
    );
}

const ROT: mat2x2<f32> = mat2x2<f32>(vec2<f32>(1.6, -1.2), vec2<f32>(1.2, 1.6));

fn fbm_n(p0: vec2<f32>, n: i32) -> f32 {
    var a = 0.5;
    var v = 0.0;
    var p = p0;
    for (var i = 0; i < n; i = i + 1) {
        v = v + a * vnoise(p);
        p = ROT * p + 3.1;
        a = a * 0.5;
    }
    return v;
}

fn display(c0: vec3<f32>) -> vec3<f32> {
    let c = max(c0, vec3<f32>(0.0));
    let t = c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14);
    return pow(clamp(t, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
}

fn sky_colour(ray: vec3<f32>) -> vec3<f32> {
    let sun = u.sun.xyz;
    let s = sun.y;
    let day = smoothstep(-0.14, 0.32, s);
    let up = max(ray.y, 0.0);
    let zenith = mix(vec3<f32>(0.004, 0.007, 0.022), vec3<f32>(0.055, 0.13, 0.32), day);
    let horizon = mix(vec3<f32>(0.018, 0.022, 0.05), vec3<f32>(0.42, 0.46, 0.52), day);
    let rh = normalize(ray.xz + 1e-5);
    let sh = normalize(sun.xz + 1e-5);
    let toward = max(0.0, dot(rh, sh));
    let dawn = smoothstep(-0.2, 0.0, s) * (1.0 - smoothstep(0.12, 0.5, s));
    let hz = exp(-up * 5.5);
    var c = mix(zenith, horizon, hz);
    c = c + (vec3<f32>(1.0, 0.34, 0.09) * pow(toward, 8.0) * 1.3 + vec3<f32>(0.5, 0.26, 0.2) * pow(toward, 2.5) * 0.18)
        * dawn * hz * hz;
    c = c + vec3<f32>(0.16, 0.07, 0.12) * dawn * exp(-up * 3.0) * 0.18;
    if (ray.y < 0.0) {
        c = mix(c, horizon * 0.55, 1.0 - smoothstep(-0.25, 0.0, ray.y));
    }
    let cos_s = dot(ray, sun);
    c = c + u.sun_col.xyz * (smoothstep(0.99972, 0.99992, cos_s) * 7.0 + pow(max(cos_s, 0.0), 380.0) * 1.1
        + pow(max(cos_s, 0.0), 22.0) * 0.16);
    return c;
}

fn stars(ray: vec3<f32>) -> vec3<f32> {
    if (ray.y < -0.02) {
        return vec3<f32>(0.0);
    }
    let g = vec2<f32>(atan2(ray.z, ray.x), asin(clamp(ray.y, -1.0, 1.0))) * vec2<f32>(160.0, 160.0);
    let i = floor(g);
    let f = fract(g) - 0.5;
    let h = hash12(i);
    if (h < 0.991) {
        return vec3<f32>(0.0);
    }
    let tw = 0.65 + 0.35 * sin(u.sun_col.w * (2.0 + h * 9.0) + h * 40.0);
    let r = exp(-dot(f, f) * 30.0);
    return mix(vec3<f32>(0.7, 0.8, 1.0), vec3<f32>(1.0, 0.85, 0.7), hash12(i + 7.0)) * r * tw * (h - 0.991) * 200.0
        * smoothstep(0.02, 0.3, ray.y);
}

fn moon(ray: vec3<f32>, at: vec3<f32>, size: f32, tint: vec3<f32>) -> vec3<f32> {
    let a = normalize(at);
    let c = dot(ray, a);
    if (c < cos(size * 4.0)) {
        return vec3<f32>(0.0);
    }
    let disc = smoothstep(cos(size), cos(size * 0.92), c);
    let t1 = normalize(cross(a, vec3<f32>(0.0, 1.0, 0.0)));
    let t2 = cross(t1, a);
    let q = vec2<f32>(dot(ray - a, t1), dot(ray - a, t2)) / size;
    let lit = smoothstep(-0.25, 0.35, dot(q, normalize(vec2<f32>(-0.8, -0.35))) + 0.55);
    let mare = 0.75 + 0.25 * fbm_n(q * 3.0 + at.xy * 10.0, 3);
    return tint * disc * (0.12 + 0.88 * lit) * mare + tint * pow(max(c, 0.0), 900.0) * 0.08;
}

@fragment
fn fs_main(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    // GL's fragment y runs up the screen; WebGPU's runs down
    let res = u.res_half.xy;
    let q = vec2<f32>(frag.x / res.x * 2.0 - 1.0, 1.0 - frag.y / res.y * 2.0);
    let basis = mat3x3<f32>(u.basis0.xyz, u.basis1.xyz, u.basis2.xyz);
    let ray = normalize(basis * vec3<f32>(q.x * u.res_half.z, q.y * u.res_half.w, 1.0));
    var c = sky_colour(ray);
    let night = u.sun.w;
    c = c + stars(ray) * night * night;
    c = c + (moon(ray, vec3<f32>(0.62, 0.30, -0.72), 0.075, vec3<f32>(0.62, 0.42, 0.36))
        + moon(ray, vec3<f32>(0.80, 0.40, -0.44), 0.032, vec3<f32>(0.55, 0.57, 0.62))) * (0.25 + 0.75 * night);
    if (ray.y > 0.0) {
        let sun = u.sun.xyz;
        let p = ray.xz / (ray.y + 0.12) * 1.6 + vec2<f32>(u.sun_col.w * 0.008, 0.0);
        let k = smoothstep(0.6, 0.9, fbm_n(p * vec2<f32>(1.0, 3.2), 5)) * smoothstep(0.0, 0.18, ray.y) * u.sky_amb.w;
        let toward = pow(max(0.0, dot(normalize(ray.xz + 1e-5), normalize(sun.xz + 1e-5))), 3.0);
        let lit = mix(vec3<f32>(0.8, 0.34, 0.24), vec3<f32>(1.0, 0.86, 0.66), smoothstep(0.0, 0.3, sun.y))
            * (0.15 + 0.7 * toward) * smoothstep(-0.11, 0.04, sun.y);
        c = mix(c, lit + u.sky_amb.xyz * 0.4, k * 0.45);
    }
    return vec4<f32>(display(c), 1.0);
}
