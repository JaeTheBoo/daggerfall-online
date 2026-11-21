// Port of src/render/newEraPass.js NEWERA_PUFF_VS + NEWERA_PUFF_FS: the mushroom clouds' puffs, upright to the eye,
// fire to smoke by their heat, fogged, blended far to near (the host sorts them).
struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) world: vec3<f32>,
  @location(2) heat: f32,
  @location(3) alpha: f32,
  @location(4) seed: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, @location(0) a: vec4<f32>, @location(1) b: vec4<f32>) -> VsOut {
  var q = array<vec2<f32>, 6>(vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0));
  let c = q[vi];
  var o: VsOut;
  o.uv = c;
  o.heat = b.x;
  o.alpha = b.y;
  o.seed = b.z;
  o.world = a.xyz + (frame.bb_right.xyz * c.x + frame.bb_up.xyz * c.y) * a.w;
  o.pos = frame.proj * frame.view * vec4<f32>(o.world, 1.0);
  return o;
}

fn fbm(p0: vec2<f32>) -> f32 {
  var s = 0.0; var a = 0.5; var p = p0;
  for (var i = 0; i < 4; i++) { s += a * vn(p); p = p * 2.03 + 17.1; a *= 0.5; }
  return s;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let t = ne.misc.z;
  let p = i.uv;
  let r = length(p);
  let n = fbm(p * 2.2 + i.seed * 17.0 + vec2<f32>(t * 0.05, -t * 0.08));
  let cover = 1.0 - smoothstep(0.45 + 0.35 * n, 1.0, r);
  if (cover <= 0.01) { discard; }
  let h = clamp(i.heat * (1.15 - r * 0.5) + (n - 0.5) * 0.25, 0.0, 1.0);
  var fire = mix(FIRE2, FIRE1, h / 0.66);
  if (h > 0.66) { fire = mix(FIRE1, FIRE0, (h - 0.66) / 0.34); }
  let smoke = SMOKE * (0.55 + 0.6 * n) * clamp(ne.misc.w, 0.4, 1.2) * mix(0.8, 1.1, smoothstep(-0.8, 0.8, p.y));
  let col = mix(smoke, fire, smoothstep(0.08, 0.5, h));
  return vec4<f32>(mix(frame.fog_color.rgb, col, max(fog_factor_at(i.world), 0.5 + 0.5 * h)), cover * i.alpha);
}
