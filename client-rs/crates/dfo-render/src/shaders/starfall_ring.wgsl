// Port of src/render/starfall/starfallPass.js STAR_RING_VS + STAR_RING_FS: the ring of shock, a strip of
// STAR_RING_SEGS bearings round the landing, each edge lifted to its own ground over the heart's, bright at its
// running edge, added onto the frame. uGround's 64 floats ride in 16 vec4s (a uniform array's stride is 16 bytes).
// Not ported: the travel focus and the jungle haze (fog.wgsl leaves them out too).
struct Ring {
  at: vec4<f32>,      // uAt, w = uR
  color: vec4<f32>,   // uColor, w = uFade
  params: vec4<f32>,  // x = uWidth
  ground: array<vec4<f32>, 16>,   // uGround[bearing * 2 + edge]
};
@group(1) @binding(0) var<uniform> ring: Ring;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) d: f32,
  @location(1) world_pos: vec3<f32>,
};

fn ground_at(k: i32) -> f32 {
  let v = ring.ground[k / 4];
  let c = k % 4;
  if (c == 0) { return v.x; }
  if (c == 1) { return v.y; }
  if (c == 2) { return v.z; }
  return v.w;
}

@vertex
fn vs_main(@location(0) a_p: vec2<f32>) -> VsOut {
  var o: VsOut;
  let r0 = ring.at.w;
  let width = ring.params.x;
  let i = i32(a_p.x + 0.5) % STAR_RING_SEGS;
  let j = i32(a_p.y + 0.5);
  let a = f32(i) / f32(STAR_RING_SEGS) * 6.283185307179586;
  var r = r0 + width;
  if (j == 0) { r = max(0.0, r0 - width); }
  let p = ring.at.xyz + vec3<f32>(sin(a) * r, ground_at(i * 2 + j) + STAR_RING_LIFT_M, cos(a) * r);
  if (a_p.y > 0.5) { o.d = r0 + width; } else { o.d = max(0.0, r0 - width); }
  o.world_pos = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let r = ring.at.w;
  let width = ring.params.x;
  let band = 1.0 - smoothstep(0.0, width, abs(in.d - r));
  if (band <= 0.0) { discard; }
  let inner = smoothstep(r - width * 3.0, r, in.d);   // brighter at the running edge, a wake behind it
  return vec4<f32>(ring.color.xyz * band * (0.4 + 0.6 * inner) * ring.color.w * fog_factor_at(in.world_pos), 1.0);
}
