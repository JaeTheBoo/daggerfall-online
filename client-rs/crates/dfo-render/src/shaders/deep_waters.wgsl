// Port of src/render/deepWatersRender.js (Iliac Puddle No More's programs): FLOOR_VS + FLOOR_FS (the seafloor),
// SURFACE_VS + TOP_FS / TOP_FAR_FS / UNDERSIDE_FS (the surface from above and below), DECOR_VS + DECOR_FS (the
// decorations and the fish), SKY_FOG_VS + SKY_FOG_FS (the distance fog over the sky) and SKY_FOG_VS + UNDER_LOOK_FS
// (the water body and the shafts while the eye is under the sea), with src/render/columnGlsl.js COLUMN_GLSL (the
// water column's share) and the Deep Waters half of src/render/fogGlsl.js FOG_GLSL (dwWaterFog).
// The pass is self-contained, as the JS's is: group 0 is its own frame, not the world programs' `frame`.
// Not ported: the travel view's focus (the camera stands in) and the jungle haze (a factor of 1), as fog.wgsl.
// A `uPass` uniform becomes two entry points (`_mul` the multiplier, `_add` the added colour).

struct Deep {
  proj: mat4x4<f32>,
  view: mat4x4<f32>,
  cam_pos: vec4<f32>,       // uCamPos
  fog_color: vec4<f32>,     // uFogColor, w = uFogDensity
  fog: vec4<f32>,           // x = uFogMode, yz = uFogRange
  dw_fog: array<vec4<f32>, 5>,   // uDwFog
  cam_fwd: vec4<f32>,       // uDwCamFwd, w = uColumnOn
  column: vec4<f32>,        // x = uSeaY, y = uTopVision, zw = uSurfaceScroll
  top_color: vec4<f32>,     // uTopColor (and the top's uColor)
  scene_tint: vec4<f32>,    // uSceneTint
  cam_right: vec4<f32>,     // uCamRight, w = uLiftY
  cam_up: vec4<f32>,        // uCamUp, w = uUnderwater
  view_col2: vec4<f32>,     // uViewCol2
  ray_c: vec4<f32>,         // uRayC
  ray_x: vec4<f32>,         // uRayX
  ray_y: vec4<f32>,         // uRayY
  look_keep: vec4<f32>,     // uKeep, w = uReach
  look_body: vec4<f32>,     // uBody, w = uTime
  look_sun: vec4<f32>,      // uSunW, w = the look's uSeaY
  look_shaft: vec4<f32>,    // uShaft
  under_color: vec4<f32>,   // the underside's uColor
  under_fog: vec4<f32>,     // uUnderwaterFogColor, w = uUndersideAlpha
  horizon: vec4<f32>,       // uHorizonColor, w = uColumnFogStrength
  fade: vec4<f32>,          // x = uFadeStart, y = uFadeEnd, z = uShelfMix, w = uDepthGamma
  floor_k: vec4<f32>,       // x = uTextureWorldScale
};
@group(0) @binding(0) var<uniform> deep: Deep;
@group(0) @binding(1) var t_surface: texture_2d<f32>;   // uSurfaceTex (the column's) and the surfaces' uMainTex
@group(0) @binding(2) var s_repeat: sampler;

struct Item {
  model: mat4x4<f32>,
  origin: vec4<f32>,        // uPixelOrigin
  sand: vec4<f32>,
  mid: vec4<f32>,
  deep: vec4<f32>,
  swamp: vec4<f32>,
  params: vec4<f32>,        // x = uTextureStrength, y = uAmbientBoost, z = uCutoff, w = uFacing
  anim: vec4<f32>,          // x = uTick, y = uFrames
};
@group(1) @binding(0) var<uniform> item: Item;
@group(1) @binding(1) var t_main: texture_2d<f32>;
@group(1) @binding(2) var s_main: sampler;
@group(1) @binding(3) var t_decor: texture_2d_array<f32>;

// ── fogGlsl.js ──
fn fog_factor_at(p: vec3<f32>) -> f32 {
  let mode = i32(deep.fog.x + 0.5);
  if (mode == 0) { return 1.0; }
  let d = length(p - deep.cam_pos.xyz);
  if (mode == 1) { return clamp((deep.fog.z - d) / max(deep.fog.z - deep.fog.y, 1e-4), 0.0, 1.0); }
  if (mode == 3) { let f = deep.fog_color.w * d; return exp(-f * f); }
  return exp(-deep.fog_color.w * d);
}
fn dw_water_distance(p: vec3<f32>) -> f32 {
  let r = p - deep.cam_pos.xyz;
  let dist = length(r);
  let to_surface = deep.dw_fog[0].y - deep.cam_pos.y;
  let dy = r.y / max(dist, 1e-6);
  if (dy > 1e-4 && to_surface > 0.0) { return min(to_surface / dy, dist); }
  return dist;
}
fn dw_water_close(d: f32) -> f32 {
  let v = deep.dw_fog[0].z;
  return max(smoothstep(0.5 * v, 1.45 * v, d), deep.dw_fog[3].w * smoothstep(deep.dw_fog[4].x, deep.dw_fog[4].y, d));
}
fn dw_water_fog(col: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
  if (deep.dw_fog[0].x < 0.5) { return col; }
  let d = dw_water_distance(p);
  let c = (col * exp(-d * deep.dw_fog[1].xyz) + (1.0 - exp(-d * deep.dw_fog[1].w)) * deep.dw_fog[2].xyz) * deep.dw_fog[2].w;
  return mix(c, deep.dw_fog[3].xyz, dw_water_close(d));
}

// ── columnGlsl.js: what the top covers, carried toward the top's colour by min(behind / vision, 1) ──
fn dw_column(col_in: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
  var col = col_in;
  let sea_y = deep.column.x;
  if (deep.cam_fwd.w > 0.5 && p.y < sea_y && deep.cam_pos.y > p.y) {
    let to_frag = p - deep.cam_pos.xyz;
    let s = clamp((sea_y - deep.cam_pos.y) / min(to_frag.y, -1e-4), 0.0, 1.0);
    let entry = deep.cam_pos.xyz + to_frag * s;
    let behind = max(dot(p - entry, deep.cam_fwd.xyz), 0.0);
    let t = min(behind / max(deep.column.y, 1.0), 1.0);
    let uv = (entry.xz - item.origin.xz) / 819.2 * SURFACE_TEXTURE_TILING + deep.column.zw;
    var st = textureSampleLevel(t_surface, s_repeat, uv, 0.0).rgb * deep.top_color.rgb;
    st = mix(st, deep.top_color.rgb * 0.32, 0.22);
    st = mix(deep.fog_color.xyz, st, fog_factor_at(entry));
    col = mix(col, st, t);
  }
  return col;
}

// ── the seafloor ──
struct FloorOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) color: vec4<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) world: vec3<f32>,
};
@vertex
fn vs_floor(@location(0) a_pos: vec3<f32>, @location(1) a_color: vec4<f32>, @location(2) a_uv: vec2<f32>) -> FloorOut {
  var o: FloorOut;
  let w = item.model * vec4<f32>(a_pos, 1.0);
  o.world = w.xyz;
  o.color = a_color;
  o.uv = a_uv;
  o.pos = deep.proj * deep.view * w;
  return o;
}
@fragment
fn fs_floor(i: FloorOut) -> @location(0) vec4<f32> {
  let cw = clamp(i.color.xw, vec2<f32>(0.0), vec2<f32>(1.0));
  let depth = exp2(log2(cw.x) * deep.fade.w);
  let strength = vec2<f32>(cw.y * item.params.x) * vec2<f32>(0.35, 0.75);
  let shelf = vec2<f32>(1.0, 0.7) - i.color.zy;
  let shelf_mix = deep.fade.z;
  let sand = clamp(shelf.x * shelf_mix - depth + 1.0, 0.0, 1.0);
  let swamp = clamp(shelf.y * 1.42857146, 0.0, 1.0) * 0.5;
  let dp = clamp(depth - shelf.x * shelf_mix * 0.5, 0.0, 1.0);
  let mid = max(1.0 - sand - dp, 0.0);
  var col = mid * item.mid.rgb + sand * item.sand.rgb + dp * item.deep.rgb;
  col = mix(col, item.swamp.rgb, swamp);
  let tex = textureSample(t_main, s_main, i.uv * deep.floor_k.x).rgb;
  col = mix(col, tex, strength.x);
  let lum = dot(tex, vec3<f32>(0.299, 0.587, 0.114)) * 0.9 - 0.45;
  col *= strength.y * lum + 1.0;
  col *= item.params.y;
  col *= mix(vec3<f32>(1.0), deep.scene_tint.rgb, deep.scene_tint.a);
  col = mix(deep.fog_color.xyz, col, fog_factor_at(i.world));
  col = dw_column(col, i.world);
  return vec4<f32>(dw_water_fog(col, i.world), 1.0);
}

// ── the surface ──
struct SurfOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) world: vec3<f32>,
};
@vertex
fn vs_surface(@location(0) a_pos: vec3<f32>, @location(1) a_uv: vec2<f32>) -> SurfOut {
  var o: SurfOut;
  let w = item.model * vec4<f32>(a_pos.x, a_pos.y + deep.cam_right.w, a_pos.z, 1.0);
  o.world = w.xyz;
  o.uv = a_uv * SURFACE_TEXTURE_TILING + deep.column.zw;
  o.pos = deep.proj * deep.view * w;
  return o;
}
fn top_colour(i: SurfOut) -> vec3<f32> {
  var col = textureSample(t_surface, s_repeat, i.uv).rgb * deep.top_color.rgb;
  return mix(col, deep.top_color.rgb * 0.32, 0.22);
}
@fragment
fn fs_top(i: SurfOut) -> @location(0) vec4<f32> {
  let col = top_colour(i);
  if (deep.cam_up.w > 0.5) { discard; }
  if (deep.cam_pos.y - i.world.y + 0.02 < 0.0) { discard; }
  let a = clamp(deep.top_color.a, 0.0, 1.0);
  if (a - 0.001 < 0.0) { discard; }
  return vec4<f32>(mix(deep.fog_color.xyz, col, fog_factor_at(i.world)), a);
}
struct FarOut {
  @location(0) color: vec4<f32>,
  @builtin(frag_depth) depth: f32,
};
@fragment
fn fs_top_far(i: SurfOut) -> FarOut {
  let col = top_colour(i);
  if (deep.cam_up.w > 0.5) { discard; }
  if (deep.cam_pos.y - i.world.y + 0.02 < 0.0) { discard; }
  var o: FarOut;
  o.depth = 0.99999;
  o.color = vec4<f32>(mix(deep.fog_color.xyz, col, fog_factor_at(i.world)), 1.0);
  return o;
}
@fragment
fn fs_under(i: SurfOut) -> @location(0) vec4<f32> {
  let tex = textureSample(t_surface, s_repeat, i.uv).rgb;
  if (deep.cam_up.w < 0.5) { discard; }
  let d = i.world - deep.cam_pos.xyz;
  if (d.y + 0.02 < 0.0) { discard; }
  let fs = deep.fade.x;
  var fade = clamp((length(d) - fs) / (max(fs + 1.0, deep.fade.y) - fs), 0.0, 1.0);
  fade = fade * fade * (3.0 - 2.0 * fade);
  let a = min(max(fade, clamp(deep.under_fog.w, 0.0, 1.0)), 1.0);
  if (a - 0.001 < 0.0) { discard; }
  var col = tex * deep.under_color.rgb;
  col = mix(col, deep.horizon.rgb, fade);
  col = mix(col, deep.under_fog.rgb, clamp(deep.horizon.w, 0.0, 1.0) * 0.35);
  return vec4<f32>(dw_water_fog(col, i.world), a);
}

// ── the decorations ──
struct DecorOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) start: f32,
  @location(2) world: vec3<f32>,
};
@vertex
fn vs_decor(@location(0) a_pos: vec3<f32>, @location(1) a_tangent: vec4<f32>, @location(2) a_start: f32) -> DecorOut {
  var o: DecorOut;
  let up_vector = vec3<f32>(0.0, 1.0, 0.0);
  let facing = i32(item.params.w + 0.5);
  var right = deep.cam_right.xyz;
  if (facing == 0) { right = normalize(cross(deep.view_col2.xyz, up_vector)); }
  var up = up_vector;
  if (facing == 2) { up = deep.cam_up.xyz; }
  let corner = a_tangent.zw - vec2<f32>(0.5);
  let p = a_pos + right * (corner.x * a_tangent.x) + up * (corner.y * a_tangent.y);
  let w = item.model * vec4<f32>(p, 1.0);
  o.world = w.xyz;
  o.uv = a_tangent.zw;
  o.start = a_start;
  o.pos = deep.proj * deep.view * w;
  return o;
}
@fragment
fn fs_decor(i: DecorOut) -> @location(0) vec4<f32> {
  let frames = max(item.anim.y, 1.0);
  let layer = i.start + item.anim.x;
  let t = textureSample(t_decor, s_main, i.uv, i32(layer - frames * floor(layer / frames)));
  // DECORATION_COLOR (1.12, 1.12, 1.12, 1)
  if (t.w - item.params.z < 0.0) { discard; }
  let tint = deep.scene_tint.www * (deep.scene_tint.xyz - vec3<f32>(1.0)) + vec3<f32>(1.0);
  let col = dw_column(t.xyz * 1.12 * tint, i.world);
  return vec4<f32>(dw_water_fog(col, i.world), 1.0);
}

// ── the rays: the sky's fog and the look under the sea, a full-screen triangle ──
struct RayOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) ray: vec3<f32>,
};
@vertex
fn vs_ray(@builtin(vertex_index) id: u32) -> RayOut {
  var o: RayOut;
  let p = vec2<f32>(f32((id & 1u) << 2u) - 1.0, f32((id & 2u) << 1u) - 1.0);
  o.ray = deep.ray_c.xyz + p.x * deep.ray_x.xyz + p.y * deep.ray_y.xyz;
  o.pos = vec4<f32>(p, 1.0, 1.0);
  return o;
}
fn sky_d(ray: vec3<f32>) -> f32 {
  let dir = normalize(ray);
  let to_surface = deep.dw_fog[0].y - deep.cam_pos.y;
  if (dir.y > 1e-4 && to_surface > 0.0) { return min(to_surface / dir.y, deep.dw_fog[4].z); }
  return deep.dw_fog[4].z;
}
@fragment
fn fs_sky_mul(i: RayOut) -> @location(0) vec4<f32> {
  let d = sky_d(i.ray);
  let k = deep.dw_fog[2].w * (1.0 - dw_water_close(d));
  return vec4<f32>(exp(-d * deep.dw_fog[1].xyz) * k, 1.0);
}
@fragment
fn fs_sky_add(i: RayOut) -> @location(0) vec4<f32> {
  let d = sky_d(i.ray);
  let f = dw_water_close(d);
  let k = deep.dw_fog[2].w * (1.0 - f);
  return vec4<f32>((1.0 - exp(-d * deep.dw_fog[1].w)) * deep.dw_fog[2].xyz * k + deep.dw_fog[3].xyz * f, 0.0);
}
fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  var f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), f.x), mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), f.x), f.y);
}
fn shaft_at(g: vec2<f32>, t: f32) -> f32 {
  let n = vnoise(g * 0.42 + vec2<f32>(t * 0.09, t * 0.06)) * 0.62 + vnoise(g * 1.07 - vec2<f32>(t * 0.14, -t * 0.11)) * 0.38;
  return smoothstep(0.56, 0.8, n);
}
@fragment
fn fs_look_mul(i: RayOut) -> @location(0) vec4<f32> {
  return vec4<f32>(deep.look_keep.xyz, 1.0);
}
@fragment
fn fs_look_add(i: RayOut) -> @location(0) vec4<f32> {
  var add = deep.look_body.xyz;
  let shaft = deep.look_shaft.xyz;
  if (shaft.r + shaft.g + shaft.b > 0.0) {
    let dir = normalize(i.ray);
    let max_reach = deep.look_keep.w;
    let sea_y = deep.look_sun.w;
    var reach = max_reach;
    if (dir.y > 1e-4) { reach = min(reach, max(0.0, sea_y - deep.cam_pos.y) / dir.y); }
    // a white-noise jitter on the start, so ten steps band nowhere
    let j = hash(i.pos.xy);
    var acc = 0.0;
    for (var k = 0; k < 10; k++) {
      let s = (f32(k) + j) / 10.0 * reach;
      let p = deep.cam_pos.xyz + dir * s;
      let h = sea_y - p.y;
      if (h < 0.0) { continue; }
      let g = p.xz + deep.look_sun.xz * (h / max(deep.look_sun.y, 0.2));
      acc += shaft_at(g, deep.look_body.w) * exp(-s * 0.07 - h * 0.035);
    }
    add += shaft * (acc / 10.0) * (reach / max(max_reach, 1e-3) * 0.5 + 0.5);
  }
  return vec4<f32>(add, 0.0);
}
