// Port of src/render/wetGlsl.js RAIN_WET_GLSL and RAIN_GROUND_GLSL: the wet world's chunk (the ground darkens and
// shines, puddles stand on the flat, drops ring them while it rains, the sun glints in them). A library chunk, no
// entry point: wet_gpu.rs fills the UPPER_CASE dials. The GLSL's uniforms come in as arguments: `wet` is uWet (x the
// ground's wetness, y the puddles' fill, z the ripples' clock in seconds, w the rain now). The including program
// gives `wet_fresnel(vdoth: f32) -> f32` (the lane's) and, for wet_ground, `snow_noise(lt, cell, salt) -> f32`
// (the snow cover's lattice noise in the ecotone's frame).

fn wet_hash(c: vec2<f32>) -> f32 {
    return fract(sin(dot(c, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

// one drop a cell; each remake picks centre, size and width
fn wet_ripple(m: vec2<f32>, wet: vec4<f32>) -> vec2<f32> {
    let q = m / RIPPLE_CELL_M;
    let c = floor(q);
    let h = wet_hash(c);
    if (h > wet.w) {
        return vec2<f32>(0.0);
    }
    let phase = wet.z * RIPPLE_RATE + h * 7.0;
    let age = fract(phase);
    let tick = floor(phase);
    let d = q - (c + 0.25 + 0.5 * vec2<f32>(wet_hash(c + vec2<f32>(tick, 19.0)), wet_hash(c + vec2<f32>(23.0, tick))));
    let r = length(d);
    let sz = mix(0.5, 1.55, wet_hash(c + vec2<f32>(tick, 41.0)));
    let wid = RIPPLE_WIDTH * mix(0.6, 1.45, wet_hash(c + vec2<f32>(13.0, tick)));
    let amp = mix(0.55, 1.3, wet_hash(c + vec2<f32>(tick, 7.0)));
    let rad = (RIPPLE_GROW0 + RIPPLE_GROW1 * age) * sz;
    let x = (r - rad) / max(wid, 1e-3);
    // fade only in the last quarter of life, so the wave spreads first
    let ring = sin(x * 3.14159) * exp(-x * x * 0.5) * (1.0 - smoothstep(0.78, 1.0, age)) * amp;
    return select(vec2<f32>(0.0), d / r * ring, r > 1e-4);
}

fn wet_albedo(a: vec3<f32>, w: vec2<f32>, dark: f32) -> vec3<f32> {
    return a * mix(1.0, dark, w.x) * mix(1.0, PUDDLE_DARK, w.y);
}

// a wall takes half the rain a roof does, and stands no puddle
fn wet_wall(n: vec3<f32>, wet: vec4<f32>) -> vec2<f32> {
    return vec2<f32>(wet.x * mix(0.5, 1.0, max(n.y, 0.0)), 0.0);
}

fn wet_gloss(w: vec2<f32>) -> f32 {
    return max(w.x * WET_SHEEN, w.y);
}

// the ground mirrors only in a road or paving puddle
fn wet_gloss_ground(w: vec2<f32>, road: f32) -> f32 {
    return w.y * road;
}

// a puddle's face is level, and rings where drops fall near the eye
fn wet_normal(n: vec3<f32>, w: vec2<f32>, m: vec2<f32>, dist: f32, wet: vec4<f32>) -> vec3<f32> {
    if (w.y <= 0.0) {
        return n;
    }
    let near = 1.0 - smoothstep(RIPPLE_NEAR_FROM_M, RIPPLE_NEAR_M, dist);
    var r = vec2<f32>(0.0);
    if (wet.w > 0.0 && near > 0.001) {
        r = wet_ripple(m, wet) * (wet.w * near);
    }
    return normalize(mix(n, normalize(vec3<f32>(-r.x * RIPPLE_SLOPE, 1.0, -r.y * RIPPLE_SLOPE)), w.y));
}

// the sun in the wet, v toward the eye: a lobe that tightens from a sheen's to a puddle's, normalised
fn wet_sun_glint(n: vec3<f32>, v: vec3<f32>, sun_vis: f32, gloss: f32, light_dir: vec3<f32>, sun_color: vec3<f32>, sun_scale: f32) -> vec3<f32> {
    if (gloss <= 0.0 || sun_vis <= 0.0 || sun_scale <= 0.0) {
        return vec3<f32>(0.0);
    }
    let h = normalize(light_dir + v);
    let s = mix(24.0, 256.0, gloss);
    return sun_color * (sun_scale * sun_vis * gloss * pow(max(dot(n, h), 0.0), s) * (s + 2.0) / 8.0 * wet_fresnel(dot(v, h)));
}

// water running down a roof and off its low edge while it rains; a flat roof takes one fixed heading, a wall none
fn roof_runoff(a: vec3<f32>, n: vec3<f32>, wp: vec3<f32>, wet: vec4<f32>) -> vec3<f32> {
    let roof = smoothstep(0.4, 0.72, n.y) * wet.w;
    if (roof <= 0.001) {
        return a;
    }
    let xz = -n.xz;
    let down = normalize(vec3<f32>(select(vec2<f32>(1.0, 0.15), xz, length(xz) > 0.08), 0.0));
    let across = dot(wp.xz, vec2<f32>(down.z, -down.x));
    let along = dot(wp, down);
    let lane = smoothstep(0.78, 0.96, fract(across * 1.6));
    let bead = smoothstep(0.2, 0.85, fract(along * 0.45 - wet.z * 1.1));
    return mix(a, a * 0.5 + vec3<f32>(0.55, 0.62, 0.7), roof * lane * bead);
}

// the sky in the wet, on the finished display colour; fog alone is black at night, so the ambient rides with it
fn wet_sky(col: vec3<f32>, n: vec3<f32>, v: vec3<f32>, gloss: f32, fog_color: vec3<f32>, ambient: vec3<f32>) -> vec3<f32> {
    if (gloss <= 0.0) {
        return col;
    }
    let mir = max(fog_color, ambient * WET_SKY_AMBIENT);
    return mix(col, mir, min(wet_fresnel(dot(n, v)) * gloss, WET_SKY_MAX));
}

// the ground's half: x the wetness, y the puddle at pixel-local metres `local`, under snow `snow`, at `fw` tiles a
// screen pixel; puddles stand only where `road` (0..1) says paving
fn wet_ground(local: vec2<f32>, n: vec3<f32>, snow: f32, fw: f32, road: f32, wet: vec4<f32>) -> vec2<f32> {
    // wet and puddle dry on their own clocks
    let w = wet.x * (1.0 - snow);
    var pud = 0.0;
    if (wet.y > 0.0 && road > 0.001 && snow < 1.0) {
        let lt = local / SNOW_TILE_M;
        let a = clamp(2.0 - 2.0 * fw, 0.0, 1.0);
        let p = mix(0.5, 0.6 * snow_noise(lt, 1, PUDDLE_SALTu) + 0.4 * snow_noise(lt, 4, PUDDLE_SALT_1u), a);
        let th = 1.0 - PUDDLE_SPREAD * wet.y;
        pud = smoothstep(th - PUDDLE_EDGE * 0.35, th + PUDDLE_EDGE, p) * smoothstep(PUDDLE_FLAT_0, PUDDLE_FLAT_1, n.y) * (1.0 - snow);
        // soil and verge: wet dark, no puddle mirror
        pud *= smoothstep(0.2, 0.55, road);
    }
    return vec2<f32>(w, pud);
}
