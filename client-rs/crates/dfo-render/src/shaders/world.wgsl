// Port of src/render/renderer.js VS + FS: the textured world mesh program (models, buildings, dungeon blocks).
// Kept: the sun (with the Enhanced Lighting lane's sun map, sun_shadow.wgsl), moon and trilight ambient terms, the 16 point lights, the indirect light, the emission law
// ("emission cancels out other lights"), the window style on the glass and the fog. Not ported yet: the cloud
// shadow, the real windows and window light, the third (automap) light, the automap modes and slice,
// the Deep Waters fog (see SHADERS.md). Alpha is a cutout: a texel under half is dropped.
struct Draw { model: mat4x4<f32>, cut: vec4<f32> };   // uModel; cut.x uDissolveCut (the share of fragments cut)
@group(1) @binding(0) var t_tex: texture_2d<f32>;        // uTex
@group(1) @binding(1) var t_emission: texture_2d<f32>;   // uEmissionTex (black when the record has none)
@group(1) @binding(2) var s_tex: sampler;
@group(2) @binding(0) var<uniform> draw: Draw;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) world_pos: vec3<f32>,
};

@vertex
fn vs_main(@location(0) a_pos: vec3<f32>, @location(1) a_normal: vec3<f32>, @location(2) a_uv: vec2<f32>) -> VsOut {
  var o: VsOut;
  let m3 = mat3x3<f32>(draw.model[0].xyz, draw.model[1].xyz, draw.model[2].xyz);
  o.normal = m3 * a_normal;
  o.uv = a_uv;
  let world = draw.model * vec4<f32>(a_pos, 1.0);
  o.world_pos = world.xyz;
  o.pos = frame.proj * frame.view * world;
  return o;
}

// bayer4 by its bits (orderedDither.js BAYER_GLSL): z = x ^ y; high to low z's low bit, y's low, z's high, y's high.
fn bayer4(p: vec2<f32>) -> f32 {
  let x = u32(p.x) & 3u;
  let y = u32(p.y) & 3u;
  let z = x ^ y;
  return f32(((z & 1u) << 3u) | ((y & 1u) << 2u) | (z & 2u) | ((y >> 1u) & 1u)) / 16.0;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  // dissolveCut (SHIP-FADE): a fading ship's or a dithering occluder's share of its fragments. wgpu's rows run from
  // the top, GL's from the bottom: the same share is cut, the 4x4 pattern is mirrored.
  if (draw.cut.x > 0.0 && bayer4(i.pos.xy) + 0.03125 >= 1.0 - draw.cut.x) { discard; }
  let tex = textureSample(t_tex, s_tex, i.uv);
  // A cutout picture's hole (the JS's RW_MAIN_CUTOUT). Every other texture reaches here opaque: a model's record is
  // decoded with no clear index (a wall's mortar is palette index 0), so only a cut picture carries alpha.
  if (tex.a < 0.5) { discard; }
  let n = normalize(i.normal);
  var diff = max(dot(n, frame.light_dir.xyz), 0.0);
  // EL2: the sun map (sun_shadow.wgsl), read only where the sun lights the face
  if (frame.light_dir.w > 0.0 && diff > 0.0) { diff *= sun_shadow_at(i.world_pos, n); }
  let mdiff = max(dot(n, frame.moon_dir.xyz), 0.0);
  // uEmissionColor: white for a record's own glow, the window style for a window's glass (renderer.rs builds both).
  let emission = textureSample(t_emission, s_tex, i.uv).rgb * EMISSION_COLOR;
  let albedo = max(tex.rgb - emission, vec3<f32>(0.0));
  var ambient = frame.ambient.xyz;
  if (frame.ambient.w > 0.5) {   // Unity's AmbientMode.Trilight
    if (n.y >= 0.0) { ambient = mix(frame.ambient.xyz, frame.ambient_sky.xyz, n.y); }
    else { ambient = mix(frame.ambient.xyz, frame.ambient_ground.xyz, -n.y); }
  }
  var lit = albedo * (ambient + frame.sun_color.xyz * (frame.light_dir.w * diff)
    + frame.moon_color.xyz * (frame.moon_dir.w * mdiff));
  // Point lights: N.L with a squared linear falloff to the range.
  var point_acc = vec3<f32>(0.0);
  for (var k = 0; k < 16; k++) {
    if (f32(k) >= frame.counts.x) { break; }
    let l = frame.points[k].xyz - i.world_pos;
    let d = length(l);
    let att = clamp(1.0 - d / frame.points[k].w, 0.0, 1.0);
    point_acc += att * att * max(dot(n, l / max(d, 1e-4)), 0.0) * frame.point_colors[k].xyz;
  }
  lit += albedo * point_acc;
  // The player-following indirect light, the lanterns' falloff shape.
  let il = frame.indirect.xyz - i.world_pos;
  let id = length(il);
  let iatt = clamp(1.0 - id / max(frame.indirect.w, 1e-4), 0.0, 1.0);
  lit += albedo * (iatt * iatt * max(dot(n, il / max(id, 1e-4)), 0.0)) * frame.indirect_color.xyz;
  return vec4<f32>(mix(frame.fog_color.xyz, lit + emission, fog_factor_at(i.world_pos)), 1.0);
}
