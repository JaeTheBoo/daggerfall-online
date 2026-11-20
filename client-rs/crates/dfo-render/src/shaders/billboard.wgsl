// Port of src/render/renderer.js BB_VS + BB_FS: the billboard flats, bottom-anchored, turned about the up axis to the
// camera, alpha-cut at 0.5. Kept: the quad's placement and uv, the attenuation-only point lights, the indirect light,
// the emission law, the fog, and the blended phase's spectral and concealed looks (cut at 0.1, the texel's alpha).
// Not ported yet: the wind sway, the felled tree's tip, the lamp facing, the elite pad, the low-poly trees, the hit
// flash, glint, elite glow, dissolve, vein cracks, the batch tint and dye, the cloud shadow, the window light and the
// Deep Waters fog (see SHADERS.md).
struct Batch {
  size: vec4<f32>,      // uSize (xy); uOrigin is zero: every base is baked in world space
  spectral: vec4<f32>,  // x = uSpectral (0 or 1)
  conceal: vec4<f32>,   // uConceal: x mode (0 plain), y opacity, z seconds, w phase
};
@group(1) @binding(0) var t_tex: texture_2d<f32>;
@group(1) @binding(1) var t_emission: texture_2d<f32>;
@group(1) @binding(2) var s_tex: sampler;
@group(2) @binding(0) var<uniform> batch: Batch;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) bb_world: vec3<f32>,
};

@vertex
fn vs_main(@location(0) a_center: vec3<f32>, @location(1) a_corner: vec2<f32>) -> VsOut {
  var o: VsOut;
  // A flat's own scale rides on its corner: |x| twice over (1 for every flat today).
  let fs = abs(a_corner.x) * 2.0;
  let ac = vec2<f32>(select(0.5, -0.5, a_corner.x < 0.0), a_corner.y);
  let cu = ac;   // no elite pad: the plain quad
  let cn = vec2<f32>(cu.x * fs, (cu.y + 0.5) * fs - 0.5);
  let world = a_center
    + frame.bb_right.xyz * (cn.x * batch.size.x)
    + frame.bb_up.xyz * ((cn.y + 0.5) * batch.size.y);
  // Textures are bottom-up (v = 0 is the image's bottom), so the quad's top samples v = 1.
  o.uv = vec2<f32>(cu.x + 0.5, cu.y + 0.5);
  o.bb_world = world;
  o.pos = frame.proj * frame.view * vec4<f32>(world, 1.0);
  return o;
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
  // The classic cutout; spectral and concealed flats keep their translucency down to 0.1.
  if (tex.a < select(0.5, 0.1, batch.spectral.x == 1.0 || mode > 0.0)) { discard; }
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
  var lit = albedo * (frame.bb_tint.xyz + frame.bb_sun.xyz + point_acc + iatt * iatt * frame.indirect_color.xyz) + emission;
  if (mode == 2.0) { lit *= 0.12; }   // SHADE_DARK (systems/concealDraw.js)
  if (mode == 5.0) { lit = mix(lit, vec3<f32>(0.95, 0.06, 0.04), batch.conceal.z); }
  if (mode == 4.0) { lit = vec3<f32>(0.0); }
  var alpha = select(1.0, tex.a, batch.spectral.x == 1.0);
  if (mode > 0.0) { alpha = tex.a * batch.conceal.y; }
  return vec4<f32>(mix(frame.fog_color.xyz, lit, fog_factor_at(i.bb_world)), alpha);
}
