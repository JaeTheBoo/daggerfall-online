// Port of src/render/ecotoneGlsl.js: the ground's share of its neighbours' tile sets, the twin of world/ecotone.js
// term for term (the same hash, lattices and constants). A library chunk, no entry point: ecotone.rs fills the
// UPPER_CASE tokens (the ECOTONE dials, the bind group and bindings, and DECODE, the lane's colour decode or none).
// A terrain draw binds the pixel's neighbours' sets (at most three) and says which of them each neighbour wears
// (side, corner: 0 the pixel's own) and the pixel's first world tile (origin.xy; origin.z 0 when no neighbour's set
// differs, and the blend is one test). One sampler serves the three sets: they are sampled as the pixel's own set is.

struct Eco {
    // the W, E, S, N neighbours' sets: 0 the pixel's own, 1-3 eco_arr_1-3
    side: vec4<i32>,
    // the SW, SE, NW, NE neighbours'
    corner: vec4<i32>,
    // the pixel's first world tile (x east, z north of row ROW0); z 1 when a neighbour's set differs
    origin: vec4<i32>,
}

@group(ECO_GROUP) @binding(ECO_BINDING_0) var eco_arr_1: texture_2d_array<f32>;
@group(ECO_GROUP) @binding(ECO_BINDING_1) var eco_arr_2: texture_2d_array<f32>;
@group(ECO_GROUP) @binding(ECO_BINDING_2) var eco_arr_3: texture_2d_array<f32>;
@group(ECO_GROUP) @binding(ECO_BINDING_3) var eco_sampler: sampler;
@group(ECO_GROUP) @binding(ECO_BINDING_4) var<uniform> eco: Eco;

// u32 arithmetic wraps, as the JS's Math.imul and >>> do
fn eco_hash(c: vec2<i32>, salt: u32) -> f32 {
    var h = (u32(c.x) * 0x8da6b343u) ^ (u32(c.y) * 0xd8163841u) ^ (salt * 0xcb1ab31fu);
    h ^= h >> 16u;
    h *= 0x7feb352du;
    h ^= h >> 15u;
    h *= 0x846ca68bu;
    h ^= h >> 16u;
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

fn eco_noise(lt: vec2<f32>, cell: i32, salt: u32) -> f32 {
    let q = lt / f32(cell);
    let fl = floor(q);
    let i = eco.origin.xy / cell + vec2<i32>(fl);
    let fr = q - fl;
    let u = fr * fr * (3.0 - 2.0 * fr);
    let a = eco_hash(i, salt);
    let b = eco_hash(i + vec2<i32>(1, 0), salt);
    let c = eco_hash(i + vec2<i32>(0, 1), salt);
    let d = eco_hash(i + vec2<i32>(1, 1), salt);
    let top = a + (b - a) * u.x;
    let bot = c + (d - c) * u.x;
    return top + (bot - top) * u.y;
}

fn eco_share(u: f32, lt: vec2<f32>, salt: u32) -> f32 {
    let d = u + WARP0_AMP * (2.0 * eco_noise(lt, WARP0_CELL, salt) - 1.0) + WARP1_AMP * (2.0 * eco_noise(lt, WARP1_CELL, salt + 1u) - 1.0);
    let p = clamp(0.5 + d / BAND2, 0.0, 1.0);
    let n0 = PATCH0_WEIGHT * eco_noise(lt, PATCH0_CELL, salt + 2u) + PATCH1_WEIGHT * eco_noise(lt, PATCH1_CELL, salt + 3u);
    let n = clamp((n0 - 0.5) * STRETCH + 0.5, 0.0, 1.0);
    return smoothstep(EDGE_NEG, EDGE_POS, EDGE_NEG + EDGE_SPAN * p - n);
}

fn eco_add(w: ptr<function, vec4<f32>>, slot: i32, v: f32) {
    if (slot == 1) {
        (*w).y += v;
    } else if (slot == 2) {
        (*w).z += v;
    } else if (slot == 3) {
        (*w).w += v;
    } else {
        (*w).x += v;
    }
}

// the shares of the pixel's own set and of eco_arr_1-3 at pixel-local metres (x own; summing to 1)
fn eco_weights(local: vec2<f32>) -> vec4<f32> {
    if (eco.origin.z == 0) {
        return vec4<f32>(1.0, 0.0, 0.0, 0.0);
    }
    let sx = select(1.0, -1.0, local.x < 409.6);
    let sz = select(1.0, -1.0, local.y < 409.6);
    let ux = select(local.x - 819.2, local.x, sx < 0.0);
    let uz = select(local.y - 819.2, local.y, sz < 0.0);
    // the nearer corner's three neighbours; a seam with the pixel's own set across it and one set along the far row
    // moves no weight
    let nx = select(eco.side.y, eco.side.x, sx < 0.0);
    let nz = select(eco.side.w, eco.side.z, sz < 0.0);
    let nd = select(select(eco.corner.w, eco.corner.z, sx < 0.0), select(eco.corner.y, eco.corner.x, sx < 0.0), sz < 0.0);
    var ox = 1.0;
    var oz = 1.0;
    let lt = local / 6.4;
    if (abs(ux) < REACH && !(nx == 0 && nd == nz)) {
        let s = eco_share(ux, lt, SALT_X);
        ox = select(1.0 - s, s, sx < 0.0);
    }
    if (abs(uz) < REACH && !(nz == 0 && nd == nx)) {
        let s = eco_share(uz, lt, SALT_Z);
        oz = select(1.0 - s, s, sz < 0.0);
    }
    var w = vec4<f32>(ox * oz, 0.0, 0.0, 0.0);
    if (ox * oz >= 1.0) {
        return w;
    }
    eco_add(&w, nx, (1.0 - ox) * oz);
    eco_add(&w, nz, ox * (1.0 - oz));
    eco_add(&w, nd, (1.0 - ox) * (1.0 - oz));
    return w;
}

// the layer as GL picks one: the nearest, clamped by the sampler
fn eco_layer(z: f32) -> i32 {
    return max(i32(floor(z + 0.5)), 0);
}

// `own` the pixel's own decoded texel, `w` eco_weights, `tl` its (uv, layer), `gx` and `gy` its gradient
fn ecotone(own: vec3<f32>, w: vec4<f32>, tl: vec3<f32>, gx: vec2<f32>, gy: vec2<f32>) -> vec3<f32> {
    if (w.x >= 1.0) {
        return own;
    }
    var c = own * w.x;
    let l = eco_layer(tl.z);
    if (w.y > 0.0) {
        c += w.y * DECODE(textureSampleGrad(eco_arr_1, eco_sampler, tl.xy, l, gx, gy).rgb);
    }
    if (w.z > 0.0) {
        c += w.z * DECODE(textureSampleGrad(eco_arr_2, eco_sampler, tl.xy, l, gx, gy).rgb);
    }
    if (w.w > 0.0) {
        c += w.w * DECODE(textureSampleGrad(eco_arr_3, eco_sampler, tl.xy, l, gx, gy).rgb);
    }
    return c;
}
