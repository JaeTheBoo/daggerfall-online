// The grass field: src/render/labGrass.js GAME_GRASS_VS + GAME_GRASS_FS (the lab's program under the pixel, fog,
// light and meadow edits), one program for the three styles (uPixel, uArt).
//
// Left out, for later work:
// - the sun's cascade shadow, the lanterns' cube shadows and the cloud deck's shadow (vSun is a full sun, every
//   lantern unshadowed): shadowPass.js and cloudShadow.js are not ported;
// - the ground field texture (snow depth, wetness, drowning): the JS draw binds its zero field always, so its terms
//   are their zero values here;
// - the eye's adaptation texture (airPass.js): the lane's exposure arrives already multiplied by the eye;
// - the jungle haze and the Deep Waters fog in the fog factor.
// The ordered dither reads GL's rows (from the bottom) off the target's height, F.fog.w; 0 reads wgpu's own.

struct Frame {
    vp: mat4x4<f32>,
    eye: vec4<f32>,          // xyz the eye, w the range
    sun_dir: vec4<f32>,      // w the sun's scale
    moon_dir: vec4<f32>,     // w the moon's scale
    wind: vec4<f32>,         // xy the wind, z the time (s), w the meadow's switch
    blade_scale: vec4<f32>,  // height floor, height span, width floor, width span
    amb: vec4<f32>,          // w the weather's dim
    sun_col: vec4<f32>,      // w the lane's switch
    moon_col: vec4<f32>,     // w the lane's exposure times the eye
    tones: array<vec4<f32>, 4>,
    art_ground: vec4<f32>,   // w the art's share of the ground's hue
    px: vec4<f32>,           // the pixel style's switch, its variants, its ramp steps, its tint bands
    fog_color: vec4<f32>,    // w the fog mode (0 none, 1 linear, 2 exp, 3 exp2)
    fog: vec4<f32>,          // density, linear start, linear end, the target's height (px)
    cam_pos: vec4<f32>,
    indirect: vec4<f32>,     // the player's light and its reach
    indirect_color: vec4<f32>,
    points: array<vec4<f32>, 48>,
    point_colors: array<vec4<f32>, 48>,
    art_mode: vec4<f32>,     // x the ladder pick's switch (0 the meadow's own), y its steps, z its last variant
    art_var: array<vec4<f32>, 8>,   // the set's variants: scale, stiffness, sway
    art_box: array<vec4<f32>, 8>,   // their sprites' boxes: u0, u1, v0, v1
    art_pick: array<vec4<f32>, 8>,  // the ladder's steps: variant, poor share, lush share
};

struct Slot {
    cell_frame: vec4<f32>,   // origin x, origin z, height base, height span
    n: vec4<f32>,            // the blades the fade law runs over, the cell's span, the lanterns it walks
    idx: array<vec4<i32>, 2>,
};

@group(0) @binding(0) var<uniform> F: Frame;
@group(1) @binding(0) var<uniform> S: Slot;
@group(2) @binding(0) var sheet: texture_2d<f32>;
@group(2) @binding(1) var sheet_s: sampler;

const TAU: f32 = 6.283185307179586;
const PI: f32 = 3.141592653589793;

struct VsIn {
    @builtin(vertex_index) vid: u32,
    @builtin(instance_index) iid: u32,
    @location(0) corner: vec2<f32>,
    @location(3) card: f32,
    @location(1) pa: vec4<f32>,
    @location(2) pb: vec4<f32>,
    @location(4) pc: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) t: f32,
    @location(1) tint: f32,
    @location(2) fade: f32,
    @location(3) lam: f32,
    @location(4) moon_lam: f32,
    @location(5) ground: vec3<f32>,
    @location(6) world: vec3<f32>,
    @location(7) uv: vec2<f32>,
    @location(8) @interpolate(flat) variant: f32,
    @location(9) @interpolate(flat) sun: f32,
    @location(10) near: vec3<f32>,
    @location(11) far: f32,
    @location(12) @interpolate(flat) point: vec3<f32>,
};

fn hash(q: vec2<f32>) -> f32 {
    var p = fract(q * vec2<f32>(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

fn el_attenuation(d: f32, range: f32) -> f32 {
    let x = d / max(range, 1e-4);
    let x2 = x * x;
    var win = clamp(1.0 - x2 * x2, 0.0, 1.0);
    win *= win;
    return 2.0 / (1.0 + 16.0 * x2) * win;
}

fn off() -> VsOut {
    var o: VsOut;
    o.pos = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    return o;
}

@vertex
fn vs_main(v: VsIn) -> VsOut {
    let hw = u32(v.pa.w * 65535.0 + 0.5);
    let slope = (vec2<f32>(f32(((hw >> 5u) & 31u) ^ 15u), f32((hw & 31u) ^ 15u)) - 15.0) * 0.05;
    let g_n = vec3<f32>(slope.x, sqrt(max(1.0 - dot(slope, slope), 0.0)), slope.y);
    let bs = F.blade_scale;
    let inst = vec4<f32>(S.cell_frame.xy + v.pa.xy * S.n.y, bs.x + f32(hw >> 10u) / 63.0 * bs.y, v.pc.a * TAU);
    let inst2 = vec4<f32>(v.pb.xy * 0.5 - 0.25, v.pb.z, bs.z + v.pb.w * bs.w);
    let root_y = S.cell_frame.z + v.pa.z * S.cell_frame.w;
    let root = inst.xy;
    let range = F.eye.w;
    let d = distance(root, F.eye.xz);
    let fade = 1.0 - smoothstep(range * 0.55, range, d);
    let u = select(0.0, f32(v.iid) / S.n.x, S.n.x > 0.5);
    if (fade <= 0.001 || u > fade * 1.15) {
        return off();
    }
    var h = max(0.0, inst.z);
    let art = F.wind.w > 0.5;
    let pixel = F.px.x;
    var m_var = 0.0;
    var m_stiff = 1.0;
    var m_sway = 1.0;
    var m_c = v.corner;
    var m_dir = vec2<f32>(1.0, 0.0);
    var m_lean = vec2<f32>(0.0);
    if (art) {
        let lush = smoothstep(0.3, 0.7, inst2.z);
        let mr = v.pb.w;
        if (F.art_mode.x > 0.5) {
            // labGrass.js ladderPick: the set's shares off the width byte in order, the last variant the rest
            m_var = F.art_mode.z;
            var at = 0.0;
            for (var s = 0; s < i32(F.art_mode.y); s++) {
                let step = F.art_pick[s];
                at += mix(step.y, step.z, lush);
                if (mr < at) {
                    m_var = step.x;
                    break;
                }
            }
        } else {
            let mb = mix(0.008, 0.02, lush);
            let mf = mix(0.01, 0.14, lush);
            let md = mix(0.24, 0.02, lush);
            if (mr < mb) {
                m_var = 4.0;
            } else if (mr < mb + mf) {
                m_var = 2.0;
            } else if (mr < mb + mf + md) {
                m_var = 3.0;
            } else if ((mr - mb - mf - md) / (1.0 - mb - mf - md) < mix(0.62, 0.3, lush)) {
                m_var = 1.0;
            }
        }
        let k = i32(m_var);
        let mv = F.art_var[k];
        h *= mv.x * mix(0.8, 1.25, lush);
        m_stiff = mv.y;
        m_sway = mv.z;
        let b = F.art_box[k];
        m_c = mix(b.xz, b.yw, v.corner);
        let m_yaw = hash(v.pa.xy * 64.0);
        let m_a = (m_yaw + fract(v.card)) * PI;
        m_dir = vec2<f32>(cos(m_a), sin(m_a));
        if ((fract(m_yaw * 8.0) >= 0.5) != (v.card >= 1.0)) {
            m_dir = -m_dir;
        }
        if (fract(v.card) > 0.5 && d > range * (0.25 + 0.05 * fract(m_yaw * 64.0))) {
            return off();
        }
    }
    var t = v.corner.y;
    let wind_v = F.wind.xy;
    let wdir = select(vec2<f32>(1.0, 0.0), normalize(wind_v), length(wind_v) > 1e-4);
    let along = dot(root, wdir);
    let gust = sin(F.wind.z * 1.7 - along * 0.35 + inst.w * 0.6) * 0.5 + 0.5;
    let push = length(wind_v) * (0.6 + gust * 0.45);
    let lean = inst2.xy + wdir * push * 0.032;
    var p: vec3<f32>;
    var pxz = root + lean * (t * t) * h;
    let to_eye = F.eye.xz - root;
    let side = select(vec2<f32>(1.0, 0.0), normalize(vec2<f32>(-to_eye.y, to_eye.x)), length(to_eye) > 1e-4);
    pxz += side * (v.corner.x - 0.5) * mix(inst2.w * (1.0 - t * 0.75), h * 0.5, pixel);
    if (art) {
        t = m_c.y;
        m_lean = inst2.xy * m_stiff + (lean - inst2.xy) * m_sway;
        pxz = root + m_lean * (t * t) * h + m_dir * (m_c.x - 0.5) * h;
    }
    p = vec3<f32>(pxz.x, root_y + t * h, pxz.y);
    if (art) {
        p.y += dot(p.xz - root, -g_n.xz) / max(g_n.y, 0.3);
    }
    var o: VsOut;
    o.t = t;
    o.fade = fade;
    o.tint = inst2.z;
    o.ground = v.pc.rgb;
    o.uv = v.corner;
    o.variant = min(floor(hash(v.pa.xy * 64.0) * F.px.y), F.px.y - 1.0);
    var nrm = normalize(vec3<f32>(-lean.y, 0.0, lean.x) + 1.2 * g_n);
    if (art) {
        o.variant = m_var;
        o.uv = m_c;
        nrm = normalize(vec3<f32>(-m_lean.y, 0.0, m_lean.x) + 1.2 * g_n);
    }
    let sun_dir = normalize(F.sun_dir.xyz);
    let moon_dir = normalize(F.moon_dir.xyz);
    o.lam = max(dot(nrm, sun_dir), 0.0);
    o.moon_lam = max(dot(nrm, moon_dir), 0.0);
    if (art) {
        var m_n = vec2<f32>(-m_dir.y, m_dir.x);
        if (dot(m_n, F.eye.xz - root) < 0.0) {
            m_n = -m_n;
        }
        let face = vec3<f32>(m_n.x, 0.0, m_n.y);
        o.lam *= mix(1.0, clamp(0.72 + 0.28 * dot(face, sun_dir), 0.5, 1.0), length(sun_dir.xz));
        o.moon_lam *= mix(1.0, clamp(0.72 + 0.28 * dot(face, moon_dir), 0.5, 1.0), length(moon_dir.xz));
    }
    let root_w = vec3<f32>(root.x, root_y, root.y);
    let provoking = v.vid % 3u == 2u;
    o.sun = select(0.0, 1.0, provoking && F.sun_dir.w > 0.0);
    let i_l = F.indirect.xyz - root_w;
    let i_d = length(i_l);
    let i_att = clamp(1.0 - i_d / max(F.indirect.w, 1e-4), 0.0, 1.0);
    o.near = i_att * i_att * max(dot(nrm, i_l / max(i_d, 1e-4)), 0.0) * F.indirect_color.rgb;
    o.far = smoothstep(range * 0.12, range * 0.6, d);
    var pt = vec3<f32>(0.0);
    if (provoking) {
        let count = i32(S.n.z);
        for (var j = 0; j < 8; j++) {
            if (j >= count) {
                break;
            }
            let i = S.idx[j / 4][j % 4];
            let l = F.points[i];
            let p_l = l.xyz - root_w;
            let pd = length(p_l);
            if (pd >= l.w) {
                continue;
            }
            let pcl = clamp(1.0 - pd / l.w, 0.0, 1.0);
            let pa = select(pcl * pcl, el_attenuation(pd, l.w), F.sun_col.w > 0.5);
            pt += pa * max(dot(nrm, p_l / max(pd, 1e-4)), 0.0) * F.point_colors[i].rgb;
        }
    }
    o.point = pt;
    o.world = p;
    o.pos = F.vp * vec4<f32>(p, 1.0);
    return o;
}

fn el_decode(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return mix(hi, lo, step(c, vec3<f32>(0.04045)));
}

fn el_encode(x: vec3<f32>) -> vec3<f32> {
    let c = clamp(x, vec3<f32>(0.0), vec3<f32>(1.0));
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055;
    return mix(hi, lo, step(c, vec3<f32>(0.0031308)));
}

fn el_tonemap(x: vec3<f32>) -> vec3<f32> {
    return x * (1.0 + x / 4.0 / 4.0) / (1.0 + x);
}

fn el_tonemap_rgb(x: vec3<f32>) -> vec3<f32> {
    let c = max(x, vec3<f32>(0.0));
    let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let tl = l * (1.0 + l / 4.0 / 4.0) / (1.0 + l);
    let tc = el_tonemap(c);
    let hue = select(vec3<f32>(0.0), c * (tl / l), l > 0.0);
    return mix(hue, tc, clamp(tc, vec3<f32>(0.0), vec3<f32>(1.0)));
}

fn fog_factor(world: vec3<f32>) -> f32 {
    let mode = i32(F.fog_color.w + 0.5);
    if (mode == 0) {
        return 1.0;
    }
    let d = length(world - F.cam_pos.xyz);
    if (mode == 1) {
        return clamp((F.fog.z - d) / max(F.fog.z - F.fog.y, 1e-4), 0.0, 1.0);
    }
    if (mode == 3) {
        let f = F.fog.x * d;
        return exp(-f * f);
    }
    return exp(-F.fog.x * d);
}

fn bayer4(frag: vec2<f32>) -> f32 {
    let fc = select(frag, vec2<f32>(frag.x, F.fog.w - frag.y), F.fog.w > 0.0);
    let q = vec2<i32>(fc) & vec2<i32>(3);
    let x = q.x ^ q.y;
    let m = ((x & 1) << 3u) | ((q.y & 1) << 2u) | (x & 2) | ((q.y & 2) >> 1u);
    return (f32(m) + 0.5) / 16.0;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
    let pixel = F.px.x;
    let art_on = F.wind.w > 0.5;
    let lod = log2(max(max(abs(dpdx(i.uv.y)), abs(dpdy(i.uv.y))) * 64.0, 1.0));
    let px_uv = vec2<f32>((i.variant + i.uv.x) / F.px.y, i.uv.y);
    let px_lod = textureSampleLevel(sheet, sheet_s, px_uv, lod);
    let px_auto = textureSample(sheet, sheet_s, px_uv);
    var t = i.t;
    var px_tone = 0.0;
    var px_blade = 0.0;
    var art = vec3<f32>(0.0);
    if (pixel > 0.5) {
        let px = select(px_auto, px_lod, art_on);
        if (px.a < 0.5 || i.fade < bayer4(i.pos.xy)) {
            discard;
        }
        px_tone = floor(px.r * 4.0 + 0.5);
        t = px.g;
        px_blade = px.b;
        if (art_on) {
            art = px.rgb;
            t = i.uv.y;
            px_tone = 0.0;
        }
    }
    let root = i.ground * F.tones[0].rgb;
    let mid = i.ground * F.tones[1].rgb;
    let tip = i.ground * F.tones[2].rgb;
    let top = i.ground * F.tones[3].rgb;
    var c = mix(root, mid, smoothstep(0.0, 0.55, t));
    c = mix(c, tip, smoothstep(0.5, 1.0, t));
    if (pixel > 0.5) {
        var tone = top;
        if (px_tone < 1.5) {
            tone = root;
        } else if (px_tone < 2.5) {
            tone = mid;
        } else if (px_tone < 3.5) {
            tone = tip;
        }
        c = tone * (0.95 + px_blade * 0.10);
    }
    if (art_on) {
        let m_s = clamp(i.ground / F.art_ground.rgb, vec3<f32>(0.5), vec3<f32>(1.6));
        let k = clamp((art.g - max(art.r, art.b)) * 12.0, 0.0, 1.0) * F.art_ground.w;
        c = art * mix(vec3<f32>(dot(m_s, vec3<f32>(0.299, 0.587, 0.114))), m_s, k);
    }
    let bands = F.px.w;
    c *= 0.88 + mix(i.tint, floor(i.tint * (bands - 1.0) + 0.5) / (bands - 1.0), pixel) * 0.24;
    c = mix(c, i.ground, i.far);
    let sun = F.sun_col.rgb * (F.sun_dir.w * i.lam * i.sun);
    let light = F.amb.rgb * (0.9 + 0.10 * t) + sun + F.moon_col.rgb * (F.moon_dir.w * i.moon_lam) + i.near + i.point;
    if (F.sun_col.w > 0.5) {
        c = el_encode(el_tonemap_rgb(el_decode(c) * light * F.moon_col.w));
    } else {
        c = c * light;
    }
    c *= F.amb.w;
    c += F.sun_col.rgb * (F.sun_dir.w * 0.12) * mix(smoothstep(0.86, 1.0, t), step(3.5, px_tone), pixel) * i.lam * i.sun;
    if (pixel > 0.5 && !art_on) {
        let l = max(dot(c, vec3<f32>(0.299, 0.587, 0.114)), 1e-4);
        let g = max(1.0, floor(pow(l, 1.0 / 2.2) * F.px.z + 0.5)) / F.px.z;
        c *= pow(g, 2.2) / l;
    }
    c = mix(F.fog_color.rgb, c, fog_factor(i.world));
    return vec4<f32>(c, mix(i.fade * smoothstep(0.0, 0.30, i.t), 1.0, pixel));
}
