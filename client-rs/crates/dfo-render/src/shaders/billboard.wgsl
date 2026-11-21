// Port of src/render/renderer.js BB_VS + BB_FS: the billboard flats, bottom-anchored, turned about the up axis to the
// camera, alpha-cut at 0.5. Kept: the quad's placement and uv, the attenuation-only point lights, the indirect light,
// the emission law, the fog, and the blended phase's spectral and concealed looks (cut at 0.1, the texel's alpha).
// Kept too: a foe's tells (systems/hitFlash.js): the struck red, an elite's warmth, rim and embers, a wind-up's glint.
// Kept too: the elite pad (the quad widened past the sprite for the rim and embers), and the sun map at the base.
// Not ported yet: the wind sway, the felled tree's tip, the lamp facing, the low-poly trees, dissolve, vein cracks,
// the batch tint and dye, the cloud shadow, the window light and the Deep Waters fog (see SHADERS.md).
struct Batch {
  size: vec4<f32>,      // uSize (xy); uOrigin is zero: every base is baked in world space
  spectral: vec4<f32>,  // x = uSpectral (0 or 1)
  conceal: vec4<f32>,   // uConceal: x mode (0 plain), y opacity, z seconds, w phase
  fx: vec4<f32>,        // x uHitFlash, y uEliteGlow (negative: a corpse's phase), z uEliteTime
  glint: vec4<f32>,     // uGlint: rgb the blow's colour, a its strength (0 off)
};
@group(1) @binding(0) var t_tex: texture_2d<f32>;
@group(1) @binding(1) var t_emission: texture_2d<f32>;
@group(1) @binding(2) var s_tex: sampler;
@group(2) @binding(0) var<uniform> batch: Batch;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) bb_world: vec3<f32>,
  // EL_BB_VS_EXT vBBSunVis: the sun map's word at the flat's base, one value for the whole quad
  @location(2) @interpolate(flat) sun_vis: f32,
};

const LUM = vec3<f32>(0.299, 0.587, 0.114);

// HIT_FLASH_GLSL hitFlashLit: as bright as the sprite already is in strong light, never darker than a glow in the dark.
fn hit_flash_lit(lit: vec3<f32>, albedo: vec3<f32>, k: f32) -> vec3<f32> {
  if (k <= 0.0) { return lit; }
  let l = dot(albedo, LUM);
  let red = vec3<f32>(1.0, 0.09, 0.06) * max(dot(lit, LUM) * 1.5, 0.45 + 0.8 * l);
  return mix(lit, red, clamp(k, 0.0, 1.0));
}

// ELITE_GLOW_GLSL: the base level's own texels, outside the sprite empty.
const ELITE_GOLD = vec3<f32>(1.0, 0.68, 0.16);
const ELITE_RIM = vec3<f32>(0.35, 0.75, 1.0);
const STAFF_BOSS_RIM = vec3<f32>(1.0, 0.82, 0.18);
const ELITE_RISE = 18.0;
fn elite_alpha_at(p: vec2<i32>) -> f32 {
  let ts = vec2<i32>(textureDimensions(t_tex, 0));
  if (p.x < 0 || p.y < 0 || p.x >= ts.x || p.y >= ts.y) { return 0.0; }
  return textureLoad(t_tex, p, 0).a;
}
// Every texel within 2 of the silhouette (dx*dx + dy*dy <= 4).
fn elite_rim(uv: vec2<f32>) -> f32 {
  let p = vec2<i32>(floor(uv * vec2<f32>(textureDimensions(t_tex, 0))));
  for (var dy = -2; dy <= 2; dy++) {
    for (var dx = -2; dx <= 2; dx++) {
      if ((dx == 0 && dy == 0) || dx * dx + dy * dy > 4) { continue; }
      if (elite_alpha_at(p + vec2<i32>(dx, dy)) >= 0.5) { return 1.0; }
    }
  }
  return 0.0;
}
fn elite_rim_k(g: f32, secs: f32) -> f32 {
  if (g > 0.0) { return g; }
  let boss = select(0.0, 2.0, -g >= 2.0);
  return boss + 0.775 + 0.225 * sin(secs * 3.2 + (-g - boss) * 6.2831853);
}
fn elite_rim_color(k0: f32) -> vec3<f32> {
  let boss = k0 >= 2.0;
  let k = select(k0, k0 - 2.0, boss);
  let full = min(select(ELITE_RIM, STAFF_BOSS_RIM, boss) * 2.0, vec3<f32>(1.0));
  let s = clamp((k - 0.55) / 0.45, 0.0, 1.0);
  return full * mix(0.4, 1.0, s);
}
fn elite_hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn elite_ember(uv: vec2<f32>, secs: f32) -> f32 {
  let ts = vec2<f32>(textureDimensions(t_tex, 0));
  let tp = floor(uv * ts);
  let c = tp.x;
  var d = -1.0;
  for (var i = 1; i <= 18; i++) {
    let y = tp.y - f32(i);
    if (y < 0.0) { break; }
    if (elite_alpha_at(vec2<i32>(i32(c), i32(y))) >= 0.5) { d = f32(i); break; }
  }
  if (d < 3.0) { return 0.0; }
  let speed = 5.0 + 7.0 * elite_hash(vec2<f32>(c, 1.7));
  let cyc = secs * speed / ELITE_RISE + elite_hash(vec2<f32>(c, 9.1));
  let n = floor(cyc);
  if (elite_hash(vec2<f32>(c, n + 3.0)) > 0.3) { return 0.0; }
  let h = 3.0 + floor(fract(cyc) * ELITE_RISE);
  if (d != h) { return 0.0; }
  return 1.0 - fract(cyc);
}
fn elite_glow_lit(lit: vec3<f32>, albedo: vec3<f32>, k0: f32) -> vec3<f32> {
  if (k0 <= 0.0) { return lit; }
  let k = select(k0, k0 - 2.0, k0 >= 2.0);
  let l = dot(albedo, LUM);
  let s = clamp((k - 0.55) / 0.45, 0.0, 1.0);
  return lit * mix(vec3<f32>(1.0), vec3<f32>(1.10, 1.04, 0.82), s) + ELITE_GOLD * (0.035 * s * l);
}

// GLINT_GLSL: a wind-up's glint.
fn glint_rim_color(g: vec4<f32>) -> vec3<f32> { return min(g.rgb * (0.55 + 0.75 * g.a), vec3<f32>(1.0)); }
fn glint_lit(lit: vec3<f32>, albedo: vec3<f32>, g: vec4<f32>) -> vec3<f32> {
  if (g.a <= 0.0) { return lit; }
  let l = dot(albedo, LUM);
  let c = g.rgb * max(dot(lit, LUM) * 1.4, 0.35 + 0.8 * l);
  return mix(lit, c, clamp(g.a, 0.0, 1.0) * 0.45);
}

@vertex
fn vs_main(@location(0) a_center: vec3<f32>, @location(1) a_corner: vec2<f32>) -> VsOut {
  var o: VsOut;
  // A flat's own scale rides on its corner: |x| twice over (1 for every flat today).
  let fs = abs(a_corner.x) * 2.0;
  let ac = vec2<f32>(select(0.5, -0.5, a_corner.x < 0.0), a_corner.y);
  // An elite's quad reaches past its sprite on every side (room for the rim and the embers), its uv past 0..1, which
  // the fragment reads as empty (eliteFoes.js ELITE_FOE_PAD / ELITE_CORPSE_PAD, hitFlash.js TELL_GLINT_PAD).
  var ep = vec4<f32>(0.0);
  if (batch.fx.y > 0.0) { ep = vec4<f32>(0.08, 0.03, 0.08, 0.24); }
  else if (batch.fx.y < 0.0) { ep = vec4<f32>(0.08, 0.03, 0.08, 0.03); }
  else if (batch.glint.a > 0.0) { ep = vec4<f32>(0.001); }
  // A small sprite still gets 2 texels round it and 20 above for the embers (a corpse's top needs none).
  if (ep.x > 0.0) {
    let ts = vec2<f32>(textureDimensions(t_tex, 0));
    ep = max(ep, vec4<f32>(2.0, 2.0, 2.0, select(2.0, 20.0, ep.w > 0.1)) / vec4<f32>(ts, ts));
  }
  let cu = vec2<f32>(mix(-0.5 - ep.x, 0.5 + ep.z, ac.x + 0.5), mix(-0.5 - ep.y, 0.5 + ep.w, ac.y + 0.5));
  let cn = vec2<f32>(cu.x * fs, (cu.y + 0.5) * fs - 0.5);
  let world = a_center
    + frame.bb_right.xyz * (cn.x * batch.size.x)
    + frame.bb_up.xyz * ((cn.y + 0.5) * batch.size.y);
  // Textures are bottom-up (v = 0 is the image's bottom), so the quad's top samples v = 1.
  o.uv = vec2<f32>(cu.x + 0.5, cu.y + 0.5);
  o.bb_world = world;
  o.sun_vis = 1.0;
  if (dot(frame.bb_sun.xyz, frame.bb_sun.xyz) > 0.0) {
    o.sun_vis = sun_shadow_soft_at(a_center + vec3<f32>(0.0, 0.5, 0.0), vec3<f32>(0.0, 1.0, 0.0), batch.size.y);
  }
  o.pos = frame.proj * frame.view * vec4<f32>(world, 1.0);
  return o;
}

// veinCrack.js FLAT_CRACK_GLSL (dfo-hosts vein_crack FLAT_CRACK_WGSL): what the texel keeps of its colour on a worked
// vein - a seam a texel wide on a field of cells, opening from the face's heart outward as the share worked grows.
fn crack_hash(c: vec2<f32>, seed: f32) -> f32 { return fract(sin(dot(c, vec2<f32>(127.1, 311.7)) + seed * 61.7) * 43758.5453); }
fn crack_site(c: vec2<f32>, seed: f32) -> vec2<f32> {
  return c + 0.2 + 0.6 * vec2<f32>(crack_hash(c, seed), crack_hash(c + vec2<f32>(31.7, 11.3), seed));
}
fn vein_crack_shade(uv: vec2<f32>, size: vec2<f32>, crack: vec2<f32>) -> f32 {
  if (crack.x <= 0.0) { return 1.0; }
  let texel = floor(uv * size) + 0.5;
  let p = texel / 7.0;
  let cell = floor(p);
  var d1 = 1e9; var d2 = 1e9;
  var c1 = cell; var c2 = cell;
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let c = cell + vec2<f32>(f32(i), f32(j));
      let d = length(p - crack_site(c, crack.y));
      if (d < d1) { d2 = d1; c2 = c1; d1 = d; c1 = c; } else if (d < d2) { d2 = d; c2 = c; }
    }
  }
  if ((d2 - d1) * 7.0 > 1.0) { return 1.0; }
  let own = crack_hash(c1 + c2 + c1 * c2 * 0.013, crack.y);
  let heart = length(texel / size - 0.5) * 1.6;
  return select(1.0, 0.30, crack.x >= own * 0.35 + heart * 0.75);
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  // A chameleoned foe ripples across the sprite, phased per foe.
  var uv = i.uv;
  let mode = batch.conceal.x;
  if (mode == 1.0) { uv.x += sin(i.uv.y * 28.0 + batch.conceal.z * 7.0 + batch.conceal.w) * 0.008; }
  // Both maps are sampled before any branch or discard (uniform control flow for the mip level).
  var tex = textureSample(t_tex, s_tex, uv);
  let emission = textureSample(t_emission, s_tex, uv).rgb;
  if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) { tex = vec4<f32>(0.0); }
  // a worked vein's seams (batch.size.zw: the share worked and the pattern's seed)
  tex = vec4<f32>(tex.rgb * vein_crack_shade(uv, vec2<f32>(textureDimensions(t_tex, 0)), batch.size.zw), tex.a);
  // The classic cutout; spectral and concealed flats keep their translucency down to 0.1.
  if (tex.a < select(0.5, 0.1, batch.spectral.x == 1.0 || mode > 0.0)) {
    let fogged = fog_factor_at(i.bb_world);
    // A wind-up's glint outlines the sprite in its blow's colour, over an elite's halo while it lasts.
    if (batch.glint.a > 0.0 && mode == 0.0 && elite_rim(uv) > 0.0) {
      return vec4<f32>(mix(frame.fog_color.xyz, glint_rim_color(batch.glint), fogged), 1.0);
    }
    // An elite's rim beside the silhouette and the embers rising off it (a corpse's, negative: the rim alone).
    let g = batch.fx.y;
    if (g != 0.0 && mode == 0.0) {
      if (elite_rim(uv) > 0.0) {
        return vec4<f32>(mix(frame.fog_color.xyz, elite_rim_color(elite_rim_k(g, batch.fx.z)), fogged), 1.0);
      }
      let em = select(0.0, elite_ember(uv, batch.fx.z), g > 0.0);
      if (em > 0.0) {
        return vec4<f32>(mix(frame.fog_color.xyz, elite_rim_color(g) * (0.55 + 0.6 * em), fogged), 1.0);
      }
    }
    discard;
  }
  // Billboards have no normal: the point lights are attenuation-only.
  var point_acc = vec3<f32>(0.0);
  for (var k = 0; k < 16; k++) {
    if (f32(k) >= frame.counts.x) { break; }
    let d = length(frame.points[k].xyz - i.bb_world);
    let att = clamp(1.0 - d / frame.points[k].w, 0.0, 1.0);
    point_acc += att * att * frame.point_colors[k].xyz;
  }
  let albedo = max(tex.rgb - emission, vec3<f32>(0.0));
  let id = length(frame.indirect.xyz - i.bb_world);
  let iatt = clamp(1.0 - id / max(frame.indirect.w, 1e-4), 0.0, 1.0);
  var lit = albedo * (frame.bb_tint.xyz + frame.bb_sun.xyz * i.sun_vis + point_acc + iatt * iatt * frame.indirect_color.xyz) + emission;
  if (mode == 2.0) { lit *= 0.12; }   // SHADE_DARK (systems/concealDraw.js)
  if (mode == 5.0) { lit = mix(lit, vec3<f32>(0.95, 0.06, 0.04), batch.conceal.z); }
  lit = elite_glow_lit(lit, albedo + emission, max(batch.fx.y, 0.0));
  lit = glint_lit(lit, albedo + emission, batch.glint);
  lit = hit_flash_lit(lit, albedo + emission, batch.fx.x);
  if (mode == 4.0) { lit = vec3<f32>(0.0); }
  var alpha = select(1.0, tex.a, batch.spectral.x == 1.0);
  if (mode > 0.0) { alpha = tex.a * batch.conceal.y; }
  return vec4<f32>(mix(frame.fog_color.xyz, lit, fog_factor_at(i.bb_world)), alpha);
}
