// Port of src/render/gate/gatePass.js BEACON_DRAW_VS + BEACON_DRAW_FS as starfallPass.js builds them: the star's
// column of light, its foot under the ground, banded and brightest over the stone, added onto the frame.
// The eye is the frame's camera (the JS hands uEye and uCamPos the same point outside the travel view). Not ported:
// the travel focus and the jungle haze (fog.wgsl leaves them out too).
struct Beacon {
  origin: vec4<f32>,  // uOrigin, w = uRadius
  params: vec4<f32>,  // x = uTime (gateClock), y = uFade, z = uBelow, w = uHeight
  color: vec4<f32>,   // uColor, w = uFoot
};
@group(1) @binding(0) var<uniform> beacon: Beacon;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) world_pos: vec3<f32>,
};

const TAU: f32 = 6.283185307179586;

@vertex
fn vs_main(@location(0) a_uv: vec2<f32>) -> VsOut {
  var o: VsOut;
  let a = a_uv.x * TAU;
  let origin = beacon.origin.xyz;
  // never thinner than a few pixels: far off, the column widens with its distance
  let rad = max(beacon.origin.w, length(frame.cam_pos.xz - origin.xz) * BEACON_WIDEN);
  let p = origin + vec3<f32>(cos(a) * rad, -beacon.params.z + a_uv.y * beacon.params.w, sin(a) * rad);
  o.uv = a_uv;
  o.world_pos = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let h = in.uv.y;
  let foot = beacon.color.w;
  let above = clamp((h - foot) / (1.0 - foot), 0.0, 1.0);
  let bands = 0.6 + 0.4 * sin((above * 38.0 - beacon.params.x * BEACON_CLIMB_HZ) * TAU);
  let fall = pow(1.0 - above, 1.6);
  let rise = smoothstep(foot, foot + 0.01, h);
  let axis = vec3<f32>(beacon.origin.x, in.world_pos.y, beacon.origin.z);
  let core = abs(dot(normalize(in.world_pos - axis), normalize(frame.cam_pos.xyz - in.world_pos)));
  let light = (0.25 + 0.75 * fall) * bands * rise * core * core;
  let f = max(fog_factor_at(in.world_pos), BEACON_FOG_FLOOR);
  return vec4<f32>(beacon.color.xyz * light * f * beacon.params.y, 1.0);
}
