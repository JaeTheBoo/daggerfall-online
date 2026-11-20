// The film's scene passes (introShaders.js): the sky, the continent, the sea, the city's ground and lake, the
// landmarks, the houses, the trees, the birds, the cloud deck and the shadow map's depth. One uniform block for every
// pass (`Film`); each draw writes its own copy. GL's y-up screen derivatives and fragment y are flipped where they are
// read; the shadow map is looked up with GL's matrix and its v flipped.

struct Film {
    vp: mat4x4<f32>,
    shadow_vp: mat4x4<f32>,
    eye: vec4<f32>,        // w: night
    sun: vec4<f32>,        // w: mist
    sun_col: vec4<f32>,    // w: time
    sky_amb: vec4<f32>,    // w: fog_a
    ground_amb: vec4<f32>, // w: fog_h
    a: vec4<f32>,          // shadow_on, clouds, altitude, half_size
    b: vec4<f32>,          // units.xy, ic.xy
    c: vec4<f32>,          // unit_m, byte_m, exag, shore
    d: vec4<f32>,          // borders, marker, river_count, city_count
    e: vec4<f32>,          // span, cell_m, cells, rim
    far: vec4<f32>,        // far ground rgb, has_field
    f: vec4<f32>,          // part, cover, cirrus, 0
    g: vec4<f32>,          // res.xy, half.xy (the sky)
    basis0: vec4<f32>,
    basis1: vec4<f32>,
    basis2: vec4<f32>,
    roofs: array<vec4<f32>, 6>,
    rivers: array<vec4<f32>, 32>,
    cities: array<vec4<f32>, 40>,
};

@group(0) @binding(0) var<uniform> u: Film;
@group(0) @binding(1) var field_t: texture_2d<f32>;
@group(0) @binding(2) var border_t: texture_2d<f32>;
@group(0) @binding(3) var ground_t: texture_2d<f32>;
@group(0) @binding(4) var plan_t: texture_2d<f32>;
@group(0) @binding(5) var shadow_t: texture_depth_2d;
@group(0) @binding(6) var lin: sampler;
@group(0) @binding(7) var nearest: sampler;
@group(0) @binding(8) var cmp: sampler_comparison;

fn eye() -> vec3<f32> { return u.eye.xyz; }
fn sun() -> vec3<f32> { return u.sun.xyz; }
fn sun_col() -> vec3<f32> { return u.sun_col.xyz; }
fn sky_amb() -> vec3<f32> { return u.sky_amb.xyz; }
fn time() -> f32 { return u.sun_col.w; }

// ── COMMON

fn hash12(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}
fn hash13(p0: vec3<f32>) -> f32 {
    var p = fract(p0 * 0.1031);
    p = p + dot(p, p.zyx + 31.32);
    return fract((p.x + p.y) * p.z);
}
fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash12(i), hash12(i + vec2<f32>(1.0, 0.0)), f.x),
        mix(hash12(i + vec2<f32>(0.0, 1.0)), hash12(i + vec2<f32>(1.0, 1.0)), f.x), f.y);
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
fn fbm(p: vec2<f32>) -> f32 { return fbm_n(p, 5); }
fn fbm3(p: vec2<f32>) -> f32 { return fbm_n(p, 3); }
fn to_linear(c: vec3<f32>) -> vec3<f32> { return pow(c, vec3<f32>(2.2)); }
fn display(c0: vec3<f32>) -> vec3<f32> {
    let c = max(c0, vec3<f32>(0.0));
    let t = c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14);
    return pow(clamp(t, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
}

fn sky_colour(ray: vec3<f32>) -> vec3<f32> {
    let s = u.sun.y;
    let day = smoothstep(-0.14, 0.32, s);
    let up = max(ray.y, 0.0);
    let zenith = mix(vec3<f32>(0.004, 0.007, 0.022), vec3<f32>(0.055, 0.13, 0.32), day);
    let horizon = mix(vec3<f32>(0.018, 0.022, 0.05), vec3<f32>(0.42, 0.46, 0.52), day);
    let rh = normalize(ray.xz + 1e-5);
    let sh = normalize(u.sun.xz + 1e-5);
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
    let cos_s = dot(ray, sun());
    c = c + sun_col() * (smoothstep(0.99972, 0.99992, cos_s) * 7.0 + pow(max(cos_s, 0.0), 380.0) * 1.1
        + pow(max(cos_s, 0.0), 22.0) * 0.16);
    return c;
}

fn height_fog(a: f32, b: f32, y0: f32, y1: f32, len: f32) -> f32 {
    let e0 = exp(-max(y0, -50.0) * b);
    let e1 = exp(-max(y1, -50.0) * b);
    let dy = (y1 - y0) * b;
    return select(a * len * (e0 - e1) / dy, a * len * e0, abs(dy) < 1e-3);
}
fn aerial(col: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
    let d = p - eye();
    let len = length(d);
    let rd = d / max(len, 1e-3);
    let fog = height_fog(u.sky_amb.w, 1.0 / u.ground_amb.w, u.eye.y, p.y, len);
    let mist = height_fog(0.0011 * u.sun.w, 1.0 / 26.0, max(u.eye.y, 0.0), max(p.y, 0.0), len)
        * (0.55 + 0.9 * vnoise(p.xz * 0.0035 + vec2<f32>(time() * 0.03, time() * 0.01)));
    let sky = sky_colour(rd);
    let mist_col = sky_amb() * 1.5 + sun_col() * 0.12 + sky * 0.25;
    let c = mix(col, sky * 0.95, 1.0 - exp(-fog));
    return mix(c, mist_col, 1.0 - exp(-mist));
}
fn shade(albedo: vec3<f32>, n: vec3<f32>, ao: f32, lit: f32) -> vec3<f32> {
    let ndl = max(dot(n, sun()), 0.0);
    let amb = mix(u.ground_amb.xyz, sky_amb(), n.y * 0.5 + 0.5);
    return albedo * (amb * ao + sun_col() * ndl * lit);
}

// ── SHADOW

fn sunlit(w: vec3<f32>, n: vec3<f32>) -> f32 {
    if (u.a.x < 0.5 || u.sun.y <= 0.0) {
        return select(0.0, 1.0, u.sun.y > 0.0);
    }
    let s = u.shadow_vp * vec4<f32>(w + n * 2.5, 1.0);
    let q = s.xyz / s.w * 0.5 + 0.5;
    if (q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0 || q.z > 1.0) {
        return 1.0;
    }
    let tx = vec2<f32>(1.0 / 2048.0);
    let uv = vec2<f32>(q.x, 1.0 - q.y);
    var v = 0.0;
    v = v + textureSampleCompareLevel(shadow_t, cmp, uv + vec2<f32>(-0.5, 0.5) * tx, q.z - 0.0008);
    v = v + textureSampleCompareLevel(shadow_t, cmp, uv + vec2<f32>(0.5, 0.5) * tx, q.z - 0.0008);
    v = v + textureSampleCompareLevel(shadow_t, cmp, uv + vec2<f32>(-0.5, -0.5) * tx, q.z - 0.0008);
    v = v + textureSampleCompareLevel(shadow_t, cmp, uv + vec2<f32>(0.5, -0.5) * tx, q.z - 0.0008);
    return v * 0.25;
}

// ── CLOUD_PAINT

fn cloud_cover(p: vec2<f32>) -> f32 {
    let q = p / 210000.0 + vec2<f32>(time() * 0.004, -time() * 0.002);
    return smoothstep(0.58, 0.8, fbm(q) * 0.82 + vnoise(q * 9.0) * 0.18) * u.a.y;
}
fn land_detail(p: vec2<f32>) -> f32 {
    return fbm(p / 9000.0) * 0.5 + fbm(p / 1800.0) * 0.32 + vnoise(p / 520.0) * 0.18;
}
fn paint_clouds(c0: vec3<f32>, p: vec2<f32>) -> vec3<f32> {
    let cv = cloud_cover(p);
    let sh = cloud_cover(p - u.sun.xz / max(u.sun.y, 0.2) * 9000.0);
    let c = c0 * (1.0 - 0.45 * sh);
    let white = (sun_col() * max(u.sun.y, 0.1) * 1.6 + sky_amb() * 1.2) * 0.9;
    return mix(c, white, cv * 0.88);
}

fn clip(w: vec3<f32>) -> vec4<f32> { return u.vp * vec4<f32>(w - eye(), 1.0); }

// ── FULLSCREEN + SKY

@vertex
fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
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
    let tw = 0.65 + 0.35 * sin(time() * (2.0 + h * 9.0) + h * 40.0);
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
    let mare = 0.75 + 0.25 * fbm3(q * 3.0 + at.xy * 10.0);
    return tint * disc * (0.12 + 0.88 * lit) * mare + tint * pow(max(c, 0.0), 900.0) * 0.08;
}

@fragment
fn fs_sky(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let res = u.g.xy;
    let q = vec2<f32>(frag.x / res.x * 2.0 - 1.0, 1.0 - frag.y / res.y * 2.0);
    let basis = mat3x3<f32>(u.basis0.xyz, u.basis1.xyz, u.basis2.xyz);
    let ray = normalize(basis * vec3<f32>(q.x * u.g.z, q.y * u.g.w, 1.0));
    var c = sky_colour(ray);
    let night = u.eye.w;
    c = c + stars(ray) * night * night;
    c = c + (moon(ray, vec3<f32>(0.62, 0.30, -0.72), 0.075, vec3<f32>(0.62, 0.42, 0.36))
        + moon(ray, vec3<f32>(0.80, 0.40, -0.44), 0.032, vec3<f32>(0.55, 0.57, 0.62))) * (0.25 + 0.75 * night);
    if (ray.y > 0.0) {
        let p = ray.xz / (ray.y + 0.12) * 1.6 + vec2<f32>(time() * 0.008, 0.0);
        let k = smoothstep(0.6, 0.9, fbm(p * vec2<f32>(1.0, 3.2))) * smoothstep(0.0, 0.18, ray.y) * u.f.z;
        let toward = pow(max(0.0, dot(normalize(ray.xz + 1e-5), normalize(u.sun.xz + 1e-5))), 3.0);
        let lit = mix(vec3<f32>(0.8, 0.34, 0.24), vec3<f32>(1.0, 0.86, 0.66), smoothstep(0.0, 0.3, u.sun.y))
            * (0.15 + 0.7 * toward) * smoothstep(-0.11, 0.04, u.sun.y);
        c = mix(c, lit + sky_amb() * 0.4, k * 0.45);
    }
    return vec4<f32>(display(c), 1.0);
}

// ── CONTINENT

struct WorldUv {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) w: vec3<f32>,
};

@vertex
fn vs_continent(@location(0) uv: vec2<f32>) -> WorldUv {
    let h = textureSampleLevel(field_t, lin, uv, 0.0).a * 255.0;
    let exag = u.c.z;
    let y = select(-60.0 * exag, (h - u.c.w) * u.c.y * exag, h > 0.5);
    let pic = uv * u.b.xy;
    var o: WorldUv;
    o.uv = uv;
    o.w = vec3<f32>((pic.x - u.b.z) * u.c.x, y, (pic.y - u.b.w) * u.c.x);
    o.pos = clip(o.w);
    return o;
}

fn seg_dist(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
    return length(p - a - ab * t);
}

@fragment
fn fs_continent(i: WorldUv) -> @location(0) vec4<f32> {
    let f = textureSample(field_t, lin, i.uv);
    let tx = 1.0 / vec2<f32>(textureDimensions(field_t, 0));
    let hl = textureSample(field_t, lin, i.uv - vec2<f32>(tx.x, 0.0)).a;
    let hr = textureSample(field_t, lin, i.uv + vec2<f32>(tx.x, 0.0)).a;
    let hd = textureSample(field_t, lin, i.uv - vec2<f32>(0.0, tx.y)).a;
    let hu = textureSample(field_t, lin, i.uv + vec2<f32>(0.0, tx.y)).a;
    let ink_t = textureSample(border_t, lin, i.uv).r;
    let pic = i.uv * u.b.xy;
    let px = length(fwidth(pic));
    if (f.a * 255.0 < 2.5) {
        discard;
    }
    let k = 255.0 * u.c.y * u.c.z;
    let sx = (hr - hl) * k / (2.0 * tx.x * u.b.x * u.c.x);
    let sz = (hu - hd) * k / (2.0 * tx.y * u.b.y * u.c.x);
    var n = normalize(vec3<f32>(-sx, 1.0, -sz));
    var alb = to_linear(f.rgb);
    let dl = land_detail(i.w.xz);
    alb = alb * (0.78 + 0.44 * dl);
    n = normalize(n + vec3<f32>(vnoise(i.w.xz / 7000.0) - 0.5, 0.0, vnoise(i.w.zx / 7000.0 + 5.0) - 0.5) * 0.35
        * (1.0 - smoothstep(4e5, 2e6, u.eye.y)));
    var c = shade(alb, n, 1.0, 1.0);
    c = paint_clouds(c, i.w.xz);
    let wob = (vec2<f32>(fbm3(pic * 0.9), fbm3(pic * 0.9 + 7.0)) - 0.5) * 0.7;
    var rd = 1e9;
    let q = pic + wob;
    let rivers = i32(u.d.z);
    for (var r = 0; r < 32; r = r + 1) {
        if (r >= rivers) {
            break;
        }
        let sg = u.rivers[r];
        if (q.x < min(sg.x, sg.z) - 0.5 || q.x > max(sg.x, sg.z) + 0.5 || q.y < min(sg.y, sg.w) - 0.5
            || q.y > max(sg.y, sg.w) + 0.5) {
            continue;
        }
        rd = min(rd, seg_dist(q, sg.xy, sg.zw));
    }
    let river = 1.0 - smoothstep(0.07, 0.07 + max(px, 0.02), rd);
    c = mix(c, (sky_amb() * 0.9 + sun_col() * max(u.sun.y, 0.0) * 0.25) * to_linear(vec3<f32>(0.16, 0.3, 0.38)) * 2.0,
        river * 0.92);
    var town = 0.0;
    let speck = max(0.1, px * 1.6);
    let cities = i32(u.d.w);
    for (var ci = 0; ci < 80; ci = ci + 1) {
        if (ci >= cities) {
            break;
        }
        let pair = u.cities[ci / 2];
        let at = select(pair.xy, pair.zw, (ci & 1) == 1);
        town = max(town, 1.0 - smoothstep(speck, speck + max(px, 0.02), length(pic - at)));
    }
    c = mix(c, to_linear(vec3<f32>(0.58, 0.5, 0.42)) * (sky_amb() + sun_col() * max(u.sun.y, 0.0) * 0.6), town * 0.85);
    let ink = ink_t * u.d.x;
    c = mix(c, vec3<f32>(1.0, 0.74, 0.34) * (sun_col() * 0.25 + 0.5), ink * 0.9);
    let dm = length(pic - u.b.zw);
    c = c + vec3<f32>(1.0, 0.78, 0.4) * u.d.y * (exp(-dm * dm * 8.0) * 1.6 + exp(-dm * 1.4) * 0.12)
        * (0.85 + 0.15 * sin(time() * 3.0));
    return vec4<f32>(display(aerial(c, i.w)), 0.0);
}

// ── PLANE (the sea, the deck)

struct World {
    @builtin(position) pos: vec4<f32>,
    @location(0) w: vec3<f32>,
};

@vertex
fn vs_plane(@builtin(vertex_index) i: u32) -> World {
    var corners = array<vec2<f32>, 6>(vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0),
        vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0));
    let c = corners[i] * u.a.w;
    var o: World;
    o.w = vec3<f32>(u.eye.x + c.x, u.a.z, u.eye.z + c.y);
    o.pos = clip(o.w);
    return o;
}

@fragment
fn fs_ocean(i: World) -> @location(0) vec4<f32> {
    let uv = (i.w.xz / u.c.x + u.b.zw) / u.b.xy;
    let fld = textureSample(field_t, lin, uv);
    var sea = to_linear(vec3<f32>(18.0, 46.0, 70.0) / 255.0) * 0.7;
    if (all(uv > vec2<f32>(0.0)) && all(uv < vec2<f32>(1.0))) {
        sea = to_linear(fld.rgb) * 0.7;
    }
    let dist = length(i.w - eye());
    let s = max(1.0, dist / 4000.0);
    let p = i.w.xz / s;
    let w1 = vnoise(p * 0.02 + time() * 0.05);
    let w2 = vnoise(p * 0.07 - time() * 0.08);
    let n = normalize(vec3<f32>((w1 - 0.5) * 0.12 + (w2 - 0.5) * 0.06, 1.0, (w2 - 0.5) * 0.1));
    let v = normalize(eye() - i.w);
    let fres = 0.02 + 0.98 * pow(1.0 - max(dot(v, n), 0.0), 5.0);
    let refl = sky_colour(reflect(-v, n));
    var c = mix(sea * (sky_amb() * 1.2 + sun_col() * max(u.sun.y, 0.0) * 0.5), refl, fres);
    c = c + sun_col() * pow(max(dot(reflect(-sun(), n), v), 0.0), 220.0) * 2.5;
    c = paint_clouds(c, i.w.xz);
    return vec4<f32>(display(aerial(c, i.w)), 0.0);
}

@fragment
fn fs_deck(i: World) -> @location(0) vec4<f32> {
    let p = i.w.xz / 2600.0 + vec2<f32>(time() * 0.02, time() * 0.008) + i.w.y * 0.001;
    var d = smoothstep(0.5, 0.8, fbm(p) * 0.85 + vnoise(p * 7.0) * 0.15) * u.f.y;
    let r = length(i.w.xz);
    d = d * (1.0 - smoothstep(26000.0, 34000.0, r));
    if (d < 0.01) {
        discard;
    }
    let above = step(i.w.y, u.eye.y);
    let c = mix(sky_amb() * 0.9 + sun_col() * 0.15, sun_col() * max(u.sun.y, 0.05) * 1.6 + sky_amb() * 1.3,
        above * 0.7 + 0.3 * fbm3(p * 3.0));
    let a = d * 0.72;
    return vec4<f32>(display(aerial(c, i.w)) * a, a);
}

// ── GROUND

fn hills(p: vec2<f32>) -> f32 {
    let r = length(p);
    let k = smoothstep(3100.0, 9000.0, r);
    return k * (fbm3(p * 0.00022) * 300.0 + fbm3(p * 0.0012) * 45.0 - 60.0);
}

@vertex
fn vs_ground(@location(0) xz: vec2<f32>) -> World {
    var o: World;
    o.w = vec3<f32>(xz.x, hills(xz), xz.y);
    o.pos = clip(o.w);
    return o;
}

fn tower_r(y: f32) -> f32 {
    if (y < 44.0) {
        return 172.0;
    }
    if (y < 940.0) {
        return mix(112.0, 76.0, (y - 44.0) / 896.0);
    }
    if (y < 988.0) {
        return 124.0;
    }
    if (y < 1096.0) {
        return mix(72.0, 54.0, (y - 988.0) / 108.0);
    }
    return mix(54.0, 0.0, clamp((y - 1096.0) / 264.0, 0.0, 1.0));
}

fn reflection(p: vec3<f32>, r: vec3<f32>) -> vec3<f32> {
    let sky = sky_colour(r);
    if (r.y <= 0.0) {
        return sky;
    }
    let o = p.xz;
    let dxz = r.xz;
    let dd = dot(dxz, dxz);
    let b = dot(o, dxz);
    let c0 = dot(o, o) - 1950.0 * 1950.0;
    let disc = b * b - dd * c0;
    if (disc > 0.0) {
        let t = (-b - sqrt(disc)) / dd;
        if (t > 0.0 && p.y + r.y * t < 30.0) {
            let nn = -o - dxz * t;
            return mix(shade(to_linear(vec3<f32>(0.6, 0.56, 0.48)), normalize(vec3<f32>(nn.x, 0.0, nn.y)), 0.8, 1.0),
                sky, 0.15);
        }
    }
    let t = -b / max(dd, 1e-6);
    if (t > 0.0) {
        let q = o + dxz * t;
        let y = p.y + r.y * t;
        if (y < 1360.0 && length(q) < tower_r(y)) {
            let n = normalize(vec3<f32>(-dxz.x, 0.0, -dxz.y));
            let marble = to_linear(select(vec3<f32>(0.86, 0.84, 0.78), vec3<f32>(0.86, 0.66, 0.28), y > 1096.0));
            return mix(shade(marble, n, 1.0, 1.0), sky, 0.18);
        }
    }
    return sky;
}

@fragment
fn fs_ground(i: World) -> @location(0) vec4<f32> {
    let p = i.w.xz;
    let r = length(p);
    let fx = dpdx(i.w);
    let fy = -dpdy(i.w);
    var n = normalize(cross(fy, fx));
    if (n.y < 0.0) {
        n = -n;
    }
    let far_field = textureSample(field_t, lin, (p / u.c.x + u.b.zw) / u.b.xy).rgb;
    var wgt = vec4<f32>(0.0);
    var open = 1.0;
    let span = u.e.x;
    let guv = (p + span * 0.5) / span;
    if (all(guv > vec2<f32>(0.0)) && all(guv < vec2<f32>(1.0))) {
        let jit = (vec2<f32>(vnoise(p * 0.08), vnoise(p * 0.08 + 9.0)) - 0.5) * 0.9
            / vec2<f32>(textureDimensions(ground_t, 0));
        wgt = textureSampleLevel(ground_t, lin, guv + jit, 0.0);
        open = clamp(1.0 - wgt.r - wgt.g - wgt.b - wgt.a, 0.0, 1.0);
    }
    let water = smoothstep(0.42, 0.58, wgt.r);
    let g = fbm3(p * 0.05);
    let slab = fract(p / vec2<f32>(2.4, 1.6) + vec2<f32>(floor(p.y / 1.6) * 0.37, 0.0));
    let joint = (1.0 - smoothstep(0.0, 0.05, min(min(slab.x, 1.0 - slab.x), min(slab.y, 1.0 - slab.y))))
        * (1.0 - smoothstep(60.0, 400.0, length(i.w - eye())));
    let stone = vec3<f32>(0.6, 0.57, 0.5) * (0.88 + 0.2 * g) * (1.0 - joint * 0.3);
    let grass = mix(vec3<f32>(0.27, 0.36, 0.16), vec3<f32>(0.36, 0.42, 0.2), g);
    let sand = vec3<f32>(0.68, 0.62, 0.47) * (0.9 + 0.15 * g);
    let wood = smoothstep(0.48, 0.62, fbm3(p * 0.0011 + 4.0));
    let meadow = mix(mix(vec3<f32>(0.33, 0.42, 0.2), vec3<f32>(0.4, 0.45, 0.24), fbm3(p * 0.004)),
        vec3<f32>(0.2, 0.3, 0.14), wood * 0.8);
    let far_lin = to_linear(select(u.far.xyz, far_field, u.far.w > 0.5)) * (0.78 + 0.44 * land_detail(p));
    let wsum = wgt.g + wgt.b + wgt.a + open + 1e-4;
    var land = (sand * wgt.g + grass * wgt.b + stone * wgt.a + meadow * open) / wsum;
    let cells = u.e.z;
    let cell = (p / u.e.y) + cells * 0.5;
    let code = textureSampleLevel(plan_t, nearest, (floor(cell) + 0.5) / cells, 0.0).r * 255.0;
    if (abs(code - 3.0) < 0.5) {
        land = land * (0.86 + 0.08 * vnoise(p * 0.3));
    }
    let alb = mix(to_linear(land), far_lin, smoothstep(3200.0, 9000.0, r) * open);
    let lit = sunlit(i.w, n);
    var c = shade(alb, n, 1.0, lit);
    if (water > 0.0) {
        let v = normalize(eye() - i.w);
        let dist = length(eye() - i.w);
        let s = max(1.0, dist / 300.0);
        let a = vnoise(p / s * 0.9 + vec2<f32>(time() * 0.35, 0.0));
        let b = vnoise(p / s * 2.3 - vec2<f32>(0.0, time() * 0.5));
        let wn = normalize(vec3<f32>((a - 0.5) * 0.06 + (b - 0.5) * 0.03, 1.0, (b - 0.5) * 0.06));
        let fres = 0.03 + 0.97 * pow(1.0 - max(dot(v, wn), 0.0), 5.0);
        let deep = to_linear(vec3<f32>(0.05, 0.11, 0.13)) * (sky_amb() + sun_col() * max(u.sun.y, 0.0) * 0.4);
        var wc = mix(deep, reflection(i.w, reflect(-v, wn)), fres);
        wc = wc + sun_col() * pow(max(dot(reflect(-sun(), wn), v), 0.0), 300.0) * 3.0 * lit;
        c = mix(c, wc, water);
    }
    if (r > 8000.0) {
        c = mix(c, paint_clouds(c, p), smoothstep(8000.0, 20000.0, r));
    }
    let rim = 1.0 - smoothstep(u.e.w * 0.6, u.e.w * 0.95, r);
    return vec4<f32>(display(aerial(c, i.w)) * rim, rim);
}

// ── LANDMARKS

struct Mark {
    @builtin(position) pos: vec4<f32>,
    @location(0) w: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) mat: i32,
};

@vertex
fn vs_landmark(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) uv: vec2<f32>,
    @location(3) mat: f32) -> Mark {
    var o: Mark;
    o.w = p;
    o.n = n;
    o.uv = uv;
    o.mat = i32(mat + 0.5);
    o.pos = clip(p);
    return o;
}

fn courses(w: vec3<f32>, n: vec3<f32>, h: f32, l: f32) -> f32 {
    let along = select(w.x, w.z, abs(n.x) > abs(n.z));
    let row = floor(w.y / h);
    let q = vec2<f32>(fract(along / l + row * 0.5), fract(w.y / h));
    let j = 1.0 - smoothstep(0.0, 0.035, min(min(q.x, 1.0 - q.x) * l / h, min(q.y, 1.0 - q.y)));
    return j * 0.4 + (hash12(vec2<f32>(floor(along / l + row * 0.5), row)) - 0.5) * 0.18;
}

@fragment
fn fs_landmark(i: Mark, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let n = normalize(select(-i.n, i.n, front));
    var alb: vec3<f32>;
    var spec = 0.0;
    var rough = 60.0;
    let w = i.w;
    let near = 1.0 - smoothstep(120.0, 900.0, length(w - eye()));
    let m = i.mat;
    if (m == 0) {
        let v = abs(fbm3(w.xz * 0.025 + w.y * 0.012) - 0.5);
        alb = vec3<f32>(0.74, 0.72, 0.67) * (0.95 + 0.08 * vnoise(w.xy * 0.05 + w.zy * 0.05))
            * (1.0 - select(0.0, 0.12, v < 0.02) * near);
        spec = 0.25;
        rough = 40.0;
    } else if (m == 1) {
        alb = vec3<f32>(0.86, 0.66, 0.28);
        spec = 1.4;
        rough = 24.0;
    } else if (m == 2) {
        alb = vec3<f32>(0.64, 0.6, 0.52) * (1.0 - courses(w, n, 0.9, 1.7) * near);
    } else if (m == 3) {
        alb = vec3<f32>(0.3, 0.33, 0.38) * (0.85 + 0.25 * step(0.5, fract(w.y / 0.5)) * near);
    } else if (m == 4) {
        alb = vec3<f32>(0.56, 0.53, 0.47) * (1.0 - courses(w, n, 1.2, 2.4) * near);
    } else if (m == 5) {
        alb = vec3<f32>(0.05, 0.045, 0.04);
    } else if (m == 7) {
        alb = vec3<f32>(0.25, 0.34, 0.52) * (0.85 + 0.25 * step(0.5, fract(w.y / 0.45)) * near);
        spec = 0.2;
    } else if (m == 8) {
        alb = vec3<f32>(0.44, 0.31, 0.2) * (0.85 + 0.2 * vnoise(w.xz * 2.0 + w.y));
    } else if (m == 10) {
        alb = vec3<f32>(0.8, 0.64, 0.42);
    } else if (m == 11) {
        let pt = smoothstep(0.45, 0.7, fbm3(w.xz * 0.3 + w.y * 0.2));
        alb = mix(vec3<f32>(0.52, 0.38, 0.2), vec3<f32>(0.32, 0.52, 0.44), pt);
        spec = 0.8 * (1.0 - pt);
    } else if (m == 16) {
        alb = vec3<f32>(0.84, 0.72, 0.52) * (1.0 - courses(w, n, 1.1, 2.2) * near * 0.7);
    } else {
        alb = vec3<f32>(0.62, 0.6, 0.56);
    }
    var a = to_linear(alb);
    let ao = 0.55 + 0.45 * smoothstep(0.0, 14.0, w.y);
    let lit = sunlit(w, n);
    var c = shade(a, n, ao, lit);
    let axis = length(w.xz);
    if (m == 0 && axis < 180.0 && w.y > 60.0 && w.y < 1090.0 && abs(n.y) < 0.4) {
        let col = atan2(w.z, w.x) * 56.0 / 6.2831853;
        let row = w.y / 11.0;
        let f = fract(vec2<f32>(col, row));
        let slit = step(0.42, f.x) * step(f.x, 0.58) * step(0.25, f.y) * step(f.y, 0.75);
        let on = step(0.5, hash12(floor(vec2<f32>(col, row))));
        c = c + vec3<f32>(1.0, 0.66, 0.3) * slit * on * u.eye.w * 2.2;
    }
    if (m == 1) {
        a = a * (0.82 + 0.3 * smoothstep(0.3, 0.5, abs(fract(atan2(w.z, w.x) * 16.0 / 6.2831853) - 0.5)) * near);
    }
    let v = normalize(eye() - w);
    c = c + sun_col() * spec * pow(max(dot(reflect(-sun(), n), v), 0.0), rough) * lit
        * select(vec3<f32>(0.6), to_linear(alb) * 2.0, m == 1);
    if (m == 1 || m == 11) {
        let env = sky_colour(reflect(-v, n));
        c = mix(c, env * to_linear(alb) * 1.4, select(0.2, 0.55, m == 1));
    }
    return vec4<f32>(display(aerial(c, w)), 0.0);
}

// ── HOUSES

struct House {
    @builtin(position) pos: vec4<f32>,
    @location(0) w: vec3<f32>,
    @location(1) wall: vec3<f32>,
    @location(2) @interpolate(flat) seed: f32,
    @location(3) @interpolate(flat) roof: f32,
    @location(4) @interpolate(flat) kind: f32,
    @location(5) h: f32,
    @location(6) local_y: f32,
};

fn house_world(pos: vec3<f32>, ia: vec4<f32>, ib: vec4<f32>, id: vec2<f32>) -> vec3<f32> {
    let w = ia.z;
    let d = ia.w;
    let h = ib.x;
    let roof_h = ib.y;
    let kind = id.x;
    var p: vec3<f32>;
    if (u.f.x < 0.5) {
        p = vec3<f32>(pos.x * w, pos.y * h, pos.z * d);
    } else {
        let k = select(select(1.0, 0.0, kind < 1.5), 1.0, kind < 0.5);
        let rh = select(roof_h, 1.2, kind > 1.5);
        let ox = w + 1.2;
        let oz = d + 1.2;
        let x = select(pos.x, pos.x * k, pos.y > 0.5);
        p = vec3<f32>(x * ox, h + pos.y * rh, pos.z * select(oz, 0.0, pos.y > 0.5));
        if (kind > 1.5) {
            p = vec3<f32>(pos.x * w, h + pos.y * rh, pos.z * d);
        }
    }
    let a = ib.z * 1.5707963;
    p = vec3<f32>(p.x * cos(a) - p.z * sin(a), p.y, p.x * sin(a) + p.z * cos(a));
    return p;
}

@vertex
fn vs_house(@location(0) pos: vec3<f32>, @location(1) ia: vec4<f32>, @location(2) ib: vec4<f32>,
    @location(3) ic: vec4<f32>, @location(4) id: vec2<f32>) -> House {
    let p = house_world(pos, ia, ib, id);
    var o: House;
    o.w = p + vec3<f32>(ia.x, 0.0, ia.y);
    o.wall = ic.rgb;
    o.seed = ib.w;
    o.roof = ic.a;
    o.kind = id.y;
    o.h = ib.x;
    o.local_y = p.y;
    o.pos = clip(o.w);
    return o;
}

@fragment
fn fs_house(i: House) -> @location(0) vec4<f32> {
    var n = normalize(cross(dpdx(i.w), -dpdy(i.w)));
    if (dot(n, eye() - i.w) < 0.0) {
        n = -n;
    }
    let dist = length(eye() - i.w);
    var alb: vec3<f32>;
    var glow = vec3<f32>(0.0);
    if (u.f.x > 0.5) {
        alb = u.roofs[i32(i.roof + 0.5)].xyz * (0.8 + 0.3 * i.seed);
        let rows = step(0.5, fract(i.w.y / 0.42));
        alb = alb * (1.0 - 0.12 * rows * (1.0 - smoothstep(60.0, 300.0, dist)));
    } else {
        alb = i.wall * (0.86 + 0.22 * i.seed);
        let along = select(i.w.x, i.w.z, abs(n.x) > abs(n.z));
        let y = i.local_y;
        if (y < 1.2) {
            alb = alb * 0.72;
        }
        if (i.kind < 0.5 && i.seed > 0.66 && y > 3.4) {
            let beam = step(fract(along / 1.5), 0.12) + step(fract((y - 3.4) / 2.9), 0.1);
            alb = mix(vec3<f32>(0.9, 0.86, 0.76), vec3<f32>(0.24, 0.16, 0.1), clamp(beam, 0.0, 1.0));
        }
        let cell = vec2<f32>(along / 2.8, (y - 2.0) / 3.2);
        let f = fract(cell);
        let win = step(0.36, f.x) * step(f.x, 0.64) * step(0.3, f.y) * step(f.y, 0.74) * step(1.0, cell.y)
            * step(y, i.h - 1.0) * (1.0 - smoothstep(200.0, 700.0, dist));
        let on = step(0.6, hash13(vec3<f32>(floor(cell), i.seed * 97.0)));
        alb = mix(alb, vec3<f32>(0.1, 0.11, 0.13), win);
        glow = vec3<f32>(1.0, 0.62, 0.28) * win * on * u.eye.w * 2.4;
        let far = smoothstep(500.0, 2200.0, dist) * step(0.7, hash13(vec3<f32>(floor(i.w.xz / 6.0), floor(y / 3.2))))
            * step(2.0, y) * step(y, i.h - 1.0);
        glow = glow + vec3<f32>(1.0, 0.6, 0.25) * far * u.eye.w * 1.2;
    }
    let a = to_linear(alb);
    let ao = 0.6 + 0.4 * smoothstep(0.0, 6.0, i.local_y);
    let c = shade(a, n, ao, sunlit(i.w, n)) + glow;
    return vec4<f32>(display(aerial(c, i.w)), 0.0);
}

// ── TREES

struct Tree {
    @builtin(position) pos: vec4<f32>,
    @location(0) w: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) @interpolate(flat) seed: f32,
    @location(3) y: f32,
};

@vertex
fn vs_tree(@location(0) pos: vec3<f32>, @location(1) it: vec4<f32>) -> Tree {
    let h = it.z * (1.0 - step(it.z * 320.0, length(it.xy - u.eye.xz)));
    let s = it.w;
    let rad = h * (0.26 + 0.12 * s);
    let p = vec3<f32>(pos.x * rad, pos.y * h, pos.z * rad);
    let sway = sin(time() * 1.3 + s * 40.0) * 0.015 * h * pos.y;
    var o: Tree;
    o.w = vec3<f32>(it.x + p.x + sway, p.y, it.y + p.z);
    o.n = normalize(vec3<f32>(pos.x, (pos.y - 0.55) * 2.0, pos.z));
    o.seed = s;
    o.y = pos.y;
    o.pos = clip(o.w);
    return o;
}

@fragment
fn fs_tree(i: Tree) -> @location(0) vec4<f32> {
    let n = normalize(i.n + (vec3<f32>(vnoise(i.w.xz * 0.7), 0.0, vnoise(i.w.zx * 0.7 + 3.0)) - 0.5) * 0.9);
    let alb = select(mix(vec3<f32>(0.12, 0.2, 0.08), vec3<f32>(0.22, 0.3, 0.12), i.seed)
        * (0.75 + 0.5 * vnoise(i.w.xz * 1.3 + i.w.y)), vec3<f32>(0.22, 0.16, 0.1), i.y < 0.2);
    let ao = 0.45 + 0.55 * smoothstep(0.15, 1.0, i.y);
    let c = shade(to_linear(alb), n, ao, sunlit(i.w, n));
    return vec4<f32>(display(aerial(c, i.w)), 0.0);
}

// ── BIRDS

fn bh(n: f32) -> f32 { return fract(sin(n * 127.1) * 43758.5453); }

@vertex
fn vs_bird(@builtin(vertex_index) vi: u32) -> World {
    let bird = vi / 6u;
    let k = vi % 6u;
    let b = f32(bird);
    let s1 = bh(b);
    let s2 = bh(b + 17.0);
    let s3 = bh(b + 41.0);
    let radius = 260.0 + s1 * 520.0;
    let speed = (0.08 + s2 * 0.06) * select(0.85, 1.0, s3 > 0.5);
    let t = time();
    let a = t * speed + s1 * 6.2831;
    let c = vec3<f32>(cos(a) * radius, 880.0 + s2 * 380.0 + sin(t * 0.5 + b) * 18.0, sin(a) * radius);
    let fwd = normalize(vec3<f32>(-sin(a), 0.0, cos(a)));
    let side = normalize(cross(fwd, vec3<f32>(0.0, 1.0, 0.0)));
    let flap = sin(t * (7.0 + s3 * 3.0) + b) * 0.55;
    let span = 2.6 + s3 * 1.4;
    let tip = side * span * cos(flap) + vec3<f32>(0.0, span * sin(flap), 0.0);
    var p: vec3<f32>;
    switch k {
        case 0u, 3u: { p = c - fwd * 0.6; }
        case 1u, 4u: { p = c + fwd * 0.9; }
        case 2u: { p = c + tip; }
        default: { p = c - tip * vec3<f32>(1.0, -1.0, 1.0) - vec3<f32>(0.0, 2.0 * span * sin(flap), 0.0); }
    }
    var o: World;
    o.w = p;
    o.pos = clip(p);
    return o;
}

@fragment
fn fs_bird(i: World) -> @location(0) vec4<f32> {
    return vec4<f32>(display(aerial(vec3<f32>(0.012, 0.011, 0.01) + sky_amb() * 0.05, i.w)), 0.0);
}

// ── DEPTH (the shadow map): the landmark and house vertex stages alone, with eye at the origin in `vp`

@vertex
fn vs_landmark_depth(@location(0) p: vec3<f32>) -> @builtin(position) vec4<f32> {
    return u.vp * vec4<f32>(p, 1.0);
}

@vertex
fn vs_house_depth(@location(0) pos: vec3<f32>, @location(1) ia: vec4<f32>, @location(2) ib: vec4<f32>,
    @location(3) ic: vec4<f32>, @location(4) id: vec2<f32>) -> @builtin(position) vec4<f32> {
    let p = house_world(pos, ia, ib, id);
    return u.vp * vec4<f32>(p + vec3<f32>(ia.x, 0.0, ia.y), 1.0);
}
