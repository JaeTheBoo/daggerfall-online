// Port of src/render/starfall/starfallPass.js STAR_SKY_VS + STAR_SKY_FS: a star's glow (kind 1, camera-facing and
// round) or a fall's trail (kind 0, a ribbon back up its path), added onto the frame. The eye is the frame's camera.
// Not ported: the travel focus and the jungle haze (fog.wgsl leaves them out too).
struct Sky {
  head: vec4<f32>,    // uHead, w = uKind (0 trail, 1 glow)
  dir: vec4<f32>,     // uDir, w = uLen
  color: vec4<f32>,   // uColor, w = uLight
  params: vec4<f32>,  // x = uW, y = uTime
};
@group(1) @binding(0) var<uniform> sky: Sky;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) world_pos: vec3<f32>,
};

@vertex
fn vs_main(@location(0) a_p: vec2<f32>) -> VsOut {
  var o: VsOut;
  let head = sky.head.xyz;
  let eye = frame.cam_pos.xyz;
  let w = sky.params.x;
  var p: vec3<f32>;
  if (sky.head.w < 0.5) {
    let mid = head + sky.dir.xyz * sky.dir.w * a_p.y;
    let side = normalize(cross(sky.dir.xyz, eye - mid));
    p = mid + side * a_p.x * w * (1.0 - 0.8 * a_p.y);
  } else {
    let f = normalize(eye - head);
    let side = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), f));
    let up = cross(f, side);
    p = head + side * a_p.x * w + up * (a_p.y * 2.0 - 1.0) * w;
  }
  o.uv = a_p;
  o.world_pos = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  var light: f32;
  var col: vec3<f32>;
  let white = vec3<f32>(1.0, 0.98, 1.0);
  if (sky.head.w < 0.5) {
    let across = 1.0 - abs(in.uv.x);
    let flick = 0.85 + 0.15 * sin(in.uv.y * 60.0 - sky.params.y * 24.0);
    light = across * across * pow(1.0 - in.uv.y, 2.2) * flick;
    col = mix(white, sky.color.xyz, clamp(in.uv.y * 2.5, 0.0, 1.0));
  } else {
    let r = length(vec2<f32>(in.uv.x, in.uv.y * 2.0 - 1.0));
    if (r > 1.0) { discard; }
    light = pow(1.0 - r, 2.0) * 1.6 + step(r, 0.12) * 0.8;
    col = mix(white, sky.color.xyz, smoothstep(0.05, 0.7, r));
  }
  // the sky's light is the night's: fogged, never under a floor of it
  return vec4<f32>(col * light * sky.color.w * max(fog_factor_at(in.world_pos), 0.35), 1.0);
}
