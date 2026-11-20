// Port of src/render/waterSurface.js WATER_SURFACE_VS + waterSurfaceFs, the classic lane's arm (uSceneOn 0: no copy
// of the frame under the water, so the blend shows the ground drawn under the sheet and the sheet's alpha is how much
// of it the water hides). Kept: the lift and the swell (SWELL_GLSL, built from the same trains in water.rs), the
// corner table and its shore feather, the puddle records' art masks, the open sea, WATER1's fine trains and the rain,
// Fresnel and the sky's reflection, the body's light (sun, moon, the 16 point lights and the indirect light at a
// quarter), Beer-Lambert over the bed's path, the foam, the sun's, moon's and lamps' glints and the fog. Not ported
// yet: the frame copy and refraction, the ripple field, the aurora, the cloud and sun shadows, the coast's wander,
// the snow over puddles, the far ring's sea haze, the jungle haze and the Deep Waters fog (see SHADERS.md).
struct Sheet {
  model: mat4x4<f32>,      // uModel
  params: vec4<f32>,       // x uTileSize, y uTileDim, z uOpen, w the puddle masks' count
  body: vec4<f32>,         // the climate's water texel, averaged (the JS reads it at mip level 8)
  mask: array<vec4<u32>, 8>,          // uWaterMask: 256 nibbles, tile byte -> water corners
  puddle_layer: array<vec4<i32>, 16>, // a record's layer in t_puddles, -1 when it is no puddle
};
struct Water {
  wind: vec4<f32>,      // xy uWindDir, z uWindStrength, w uRain
  time: vec4<f32>,      // x uTime, y uSwell
  zenith: vec4<f32>,    // uSkyZenith
  horizon: vec4<f32>,   // uSkyHorizon
};
@group(1) @binding(0) var<uniform> sheet: Sheet;
@group(1) @binding(1) var t_tilemap: texture_2d<u32>;
@group(1) @binding(2) var t_puddles: texture_2d_array<f32>;
@group(1) @binding(3) var s_puddles: sampler;
@group(2) @binding(0) var<uniform> water: Water;

const LIFT: f32 = 0.08;                  // WATER_LIFT
const TINT: vec3<f32> = vec3<f32>(0.36, 0.5, 0.6);   // WATER_TINT
const F0: f32 = 0.02;                    // WATER_F0
const SHORE_SOFT: f32 = 0.16;            // SHORE_SOFTNESS
const ABSORB: vec3<f32> = vec3<f32>(0.55, 0.3, 0.22);   // WATER_ABSORB
const OPEN_PATH: f32 = 60.0;
const FOAM_DEPTH: f32 = 0.22;
const FOAM_RUNUP: f32 = 2.2;
const CREST_SLOPE: f32 = 0.075;
const SHELF_SHEET_DEPTH: f32 = 1.668;
const SWELL_DEPTH: f32 = 2.5;

//SWELL

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) world_pos: vec3<f32>,
  @location(1) local_xz: vec2<f32>,
  @location(2) depth: f32,
  @location(3) grow: f32,
};

@vertex
fn vs_main(@location(0) a_pos: vec3<f32>, @location(1) a_depth: f32) -> VsOut {
  var world = sheet.model * vec4<f32>(a_pos.x, a_pos.y + LIFT, a_pos.z, 1.0);
  // A negative depth is water on ground never carved: no swell, or its troughs go under the ground.
  var grow = 1.0;
  if (sheet.params.z < 0.5) {
    grow = select(smoothstep(SHELF_SHEET_DEPTH, SHELF_SHEET_DEPTH + SWELL_DEPTH, a_depth), 0.0, a_depth < 0.0);
  }
  let sw = swell_at(world.xz, water.time.x, water.wind.xy, water.time.y * grow);
  // The heave fades out before the far rings' strided grids alias it; the slope stays the fragment's.
  let lift = sw.x * (1.0 - smoothstep(300.0, 600.0, length(world.xz - frame.cam_pos.xz)));
  world.y += lift;
  var o: VsOut;
  o.world_pos = world.xyz;
  o.local_xz = a_pos.xz;
  o.depth = max(abs(a_depth) + lift, 0.0);
  o.grow = grow;
  o.pos = frame.proj * frame.view * world;
  return o;
}

fn water_corners(data: u32) -> u32 {
  let v = sheet.mask[data >> 5u];
  let word = v[(data >> 3u) & 3u];
  return (word >> ((data & 7u) * 4u)) & 15u;
}

fn coverage(m: u32, f: vec2<f32>) -> f32 {
  let c00 = f32(m & 1u);
  let c10 = f32((m >> 1u) & 1u);
  let c01 = f32((m >> 2u) & 1u);
  let c11 = f32((m >> 3u) & 1u);
  return mix(mix(c00, c10, f.x), mix(c01, c11, f.x), f.y);
}

// A tile's turn as TERRAIN_FS applies it.
fn puddle_rot(turn: u32, v: vec2<f32>) -> vec2<f32> {
  switch turn {
    case 1u: { return vec2<f32>(v.y, -v.x); }
    case 2u: { return -v; }
    case 3u: { return vec2<f32>(-v.y, v.x); }
    default: { return v; }
  }
}
fn puddle_trans(turn: u32) -> vec2<f32> {
  switch turn {
    case 1u: { return vec2<f32>(0.0, 1.0); }
    case 2u: { return vec2<f32>(1.0, 1.0); }
    case 3u: { return vec2<f32>(1.0, 0.0); }
    default: { return vec2<f32>(0.0); }
  }
}

// WATER1's fine trains on the wind and the rain's two, each fading with distance on its own wavelength's scale.
fn wave_gradient(p: vec2<f32>, t: f32, dist: f32) -> vec2<f32> {
  let s = 0.35 + 0.65 * water.wind.z;
  let d0 = water.wind.xy;
  let d1 = vec2<f32>(0.809 * d0.x - 0.588 * d0.y, 0.588 * d0.x + 0.809 * d0.y);
  let d2 = vec2<f32>(0.766 * d0.x + 0.643 * d0.y, -0.643 * d0.x + 0.766 * d0.y);
  var g = vec2<f32>(0.0);
  g += (0.07 * s * exp(-dist * 0.004)) * cos(dot(p, d0) * 1.10 + t * 2.1) * d0;
  g += (0.06 * s * exp(-dist * 0.010)) * cos(dot(p, d1) * 2.30 + t * 3.4) * d1;
  g += (0.05 * s * exp(-dist * 0.020)) * cos(dot(p, d2) * 4.10 + t * 4.6) * d2;
  if (water.wind.w > 0.0) {
    let near = exp(-dist * 0.012);
    let r0 = vec2<f32>(0.96, 0.28);
    let r1 = vec2<f32>(-0.28, 0.96);
    g += (0.16 * water.wind.w * near) * cos(dot(p, r0) * 6.0 + t * 9.0) * r0;
    g += (0.16 * water.wind.w * near) * cos(dot(p, r1) * 6.3 - t * 8.3) * r1;
  }
  return g;
}

fn hash21(q: vec2<f32>) -> f32 {
  var p = fract(q * vec2<f32>(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), f.x), mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), f.x), f.y);
}
fn lace(p: vec2<f32>, t: f32) -> f32 {
  let drift = water.wind.xy * t * 0.35;
  return 0.65 * vnoise(p * 0.9 - drift) + 0.35 * vnoise(p * 2.7 + drift.yx);
}

// horizonHaze.js SEA_LOOK_GLSL.
fn sea_fresnel(ndv: f32, f0: f32) -> f32 { return f0 + (0.85 - f0) * pow(1.0 - clamp(ndv, 0.0, 1.0), 5.0); }
fn sea_sky_refl(ry: f32, zenith: vec3<f32>, horizon: vec3<f32>) -> vec3<f32> { return mix(horizon, zenith, clamp(0.2 + ry * 1.4, 0.0, 1.0)); }
fn sea_light(ambient: vec3<f32>, sun_color: vec3<f32>, sun_diff: f32, moon_color: vec3<f32>, moon_diff: f32) -> vec3<f32> {
  return ambient + sun_color * (sun_diff * 0.6) + moon_color * moon_diff;
}
fn sea_sun_lobe(nh: f32) -> f32 { return pow(max(nh, 0.0), 180.0); }
fn sea_moon_lobe(nh: f32) -> f32 { return pow(max(nh, 0.0), 220.0); }

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  var edge = 1.0;
  var body = sheet.body.rgb * TINT;
  let unwrapped = i.local_xz / sheet.params.x;
  // The footprint taken before any discard (derivatives need uniform control flow).
  let wgx = dpdx(unwrapped);
  let wgy = dpdy(unwrapped);
  if (sheet.params.z < 0.5) {
    let dim = i32(sheet.params.y);
    let cell = clamp(vec2<i32>(floor(unwrapped)), vec2<i32>(0), vec2<i32>(dim - 1));
    let data = textureLoad(t_tilemap, cell, 0).r;
    let corners = water_corners(data);
    if (corners == 0u) { discard; }
    let f = fract(unwrapped);
    edge = smoothstep(0.5 - SHORE_SOFT, 0.5 + SHORE_SOFT, coverage(corners, f));
    // A puddle record keeps only the texels its own art paints water.
    let rec = data >> 2u;
    let layer = sheet.puddle_layer[rec >> 2u][rec & 3u];
    if (layer >= 0) {
      let turn = data & 3u;
      let puv = puddle_rot(turn, f) + puddle_trans(turn);
      let pa = textureSampleGrad(t_puddles, s_puddles, puv, layer, puddle_rot(turn, wgx), puddle_rot(turn, wgy)).r;
      edge *= smoothstep(0.3, 0.7, pa);
    }
    if (edge <= 0.002) { discard; }
  }
  // The open sea from under its own crest is not drawn.
  if (sheet.params.z > 0.5 && frame.cam_pos.y - i.world_pos.y + 0.02 < 0.0) { discard; }
  let t = water.time.x;
  let to_eye = frame.cam_pos.xyz - i.world_pos;
  let dist = length(to_eye);
  let v = to_eye / max(dist, 1e-4);
  let sw = swell_at(i.world_pos.xz, t, water.wind.xy, water.time.y * i.grow);
  let g = sw.yz + wave_gradient(i.world_pos.xz, t, dist);
  let n = normalize(vec3<f32>(-g.x, 1.0, -g.y));
  let ndv = clamp(dot(n, v), 0.0, 1.0);
  let fres = sea_fresnel(ndv, F0);
  let r = reflect(-v, n);
  let sky_refl = sea_sky_refl(r.y, water.zenith.rgb, water.horizon.rgb);
  // The cloud shadow is 1 here (not ported): the sun's light while it is up.
  let shadow = select(0.0, 1.0, frame.light_dir.w > 0.0);
  let diff = max(dot(n, frame.light_dir.xyz), 0.0) * shadow;
  let mdiff = max(dot(n, frame.moon_dir.xyz), 0.0);
  var lit = body * sea_light(frame.ambient.xyz, frame.sun_color.xyz, frame.light_dir.w * diff, frame.moon_color.xyz, frame.moon_dir.w * mdiff);
  var point_acc = vec3<f32>(0.0);
  var point_spec = vec3<f32>(0.0);
  for (var k = 0; k < 16; k++) {
    if (f32(k) >= frame.counts.x) { break; }
    let l = frame.points[k].xyz - i.world_pos;
    let d = length(l);
    let att = clamp(1.0 - d / frame.points[k].w, 0.0, 1.0);
    let ld = l / max(d, 1e-4);
    point_acc += att * att * max(dot(n, ld), 0.0) * frame.point_colors[k].xyz;
    // Water sends back little light diffusely and a lot as a glint.
    point_spec += att * pow(max(dot(n, normalize(ld + v)), 0.0), 90.0) * frame.point_colors[k].xyz;
  }
  lit += body * point_acc * 0.25;
  let il = frame.indirect.xyz - i.world_pos;
  let id = length(il);
  let iatt = clamp(1.0 - id / max(frame.indirect.w, 1e-4), 0.0, 1.0);
  lit += body * (iatt * iatt * max(dot(n, il / max(id, 1e-4)), 0.0)) * frame.indirect_color.xyz * 0.25;
  // The path through the water, from the bed under the sheet; the blend shows the ground, cover is what the water hides.
  let slant = max(v.y, 0.12);
  let path = select((i.depth + 0.02) / slant, OPEN_PATH, sheet.params.z > 0.5);
  let tr = dot(exp(-ABSORB * path), vec3<f32>(0.3333));
  var cover = 1.0 - tr * (1.0 - fres);
  var own = lit * (1.0 - tr) * (1.0 - fres) + sky_refl * fres;
  // The foam: the shore's band (the crest pushing it up the bank) and the steep crests in a strong wind, as a lace.
  let vdepth = select(i.depth, OPEN_PATH, sheet.params.z > 0.5);
  let band = FOAM_DEPTH * (1.0 + water.wind.z);
  let shore = 1.0 - smoothstep(0.0, band, vdepth - sw.x * FOAM_RUNUP);
  let crest = smoothstep(CREST_SLOPE, CREST_SLOPE * 1.6, length(sw.yz)) * smoothstep(0.55, 0.9, water.wind.z);
  let lc = lace(i.world_pos.xz, t);
  let foam = max(shore * shore * smoothstep(0.62 - 0.25 * shore * water.wind.z, 0.82, lc), crest * smoothstep(0.6, 0.85, lc)) * 0.75 * exp(-dist * 0.004);
  let foam_lit = vec3<f32>(0.92, 0.95, 0.96) * (frame.ambient.xyz + frame.sun_color.xyz * (frame.light_dir.w * shadow * max(n.y, 0.0)) + frame.moon_color.xyz * (frame.moon_dir.w * 0.5));
  let kf = foam * 0.9;
  own = mix(own, foam_lit, kf);
  cover = mix(cover, 1.0, kf);
  edge = max(edge, foam * smoothstep(0.0, 0.2, edge));
  let h = normalize(frame.light_dir.xyz + v);
  let spec = sea_sun_lobe(dot(n, h)) * frame.light_dir.w * shadow * (1.0 - foam);
  let hm = normalize(frame.moon_dir.xyz + v);
  let mspec = sea_moon_lobe(dot(n, hm)) * frame.moon_dir.w;
  own += frame.sun_color.xyz * (1.6 * spec) + frame.moon_color.xyz * (0.7 * mspec) + point_spec * 1.2;
  // The fog over the water's own light at its share, as a premultiplied colour takes it.
  let fw = fog_factor_at(i.world_pos);
  let fogged = own * fw + frame.fog_color.xyz * (1.0 - fw) * cover;
  return vec4<f32>(fogged / max(cover, 1e-3), edge * cover);
}
