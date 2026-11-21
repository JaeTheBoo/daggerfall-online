// The storm's channels (src/render/lightningBolts.js BOLT_VS/BOLT_FS): each segment a ribbon turned to the eye, a hot
// core with a soft halo, added onto the frame. Never thinner than a pixel floor; past the far plane each vertex is
// drawn along its own sight line just inside it.
struct Bolt {
  a: vec4<f32>,      // x uPx, y uCore, z uHalo, w uMinPx
  b: vec4<f32>,      // x uFar, y uSeen
  color: vec4<f32>,  // uColor
};
@group(1) @binding(0) var<uniform> bolt: Bolt;

struct VOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) across: f32,
  @location(1) glow: f32,
  @location(2) dist: f32,
  @location(3) thin: f32,
};

@vertex
fn vs_main(@location(0) a: vec3<f32>, @location(1) b: vec3<f32>, @location(2) corner: vec2<f32>,
           @location(3) glow: f32) -> VOut {
  let eye = frame.cam_pos.xyz;
  var p = mix(a, b, corner.x);
  let dir = normalize(b - a);
  let to_eye = eye - p;
  let dist = length(to_eye);
  let side = normalize(cross(dir, to_eye / max(dist, 1e-3)));
  let core = max(bolt.a.y * mix(0.35, 1.0, clamp(glow, 0.0, 1.0)), dist * bolt.a.x * bolt.a.w);
  p += side * corner.y * core * bolt.a.z;
  let q = p - eye;
  let l = length(q);
  let lim = bolt.b.x * 0.97;
  if (l > lim) {
    p = eye + q * (lim / l);
  }
  var o: VOut;
  o.across = corner.y * bolt.a.z;
  o.glow = glow;
  o.dist = dist;
  o.thin = clamp(bolt.a.y / core, 0.0, 1.0);
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(v: VOut) -> @location(0) vec4<f32> {
  let x = v.across;
  let core = exp(-x * x * 2.5);
  let halo = 0.25 * exp(-x * x * 0.35);
  let air = exp(-v.dist / bolt.b.y);
  let light = (core + halo) * v.glow * air * mix(0.7, 1.0, v.thin);
  return vec4<f32>(bolt.color.xyz * light, 1.0);
}
