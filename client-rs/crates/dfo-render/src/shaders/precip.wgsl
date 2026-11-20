// Port of src/render/precipitation.js PRECIP_VS + PRECIP_FS: the classic lane's rain streaks and snow, a particle
// volume that wraps round the camera, animated here from each particle's seed. Depth-tested, never written, alpha
// blended, unfogged (the volume hugs the camera inside any fog's near field). uCamPos is frame.cam_pos and uCamRight
// the flats' right (frame.bb_right), as the hosts hand the JS program. Not ported: the enhanced lane's LAB_WX and
// PIXEL_SNOW programs (see SHADERS.md).
struct Precip {
  box_fall: vec4<f32>,    // uBox, w = uFall
  slant_size: vec4<f32>,  // xy = uSlant, zw = uSize
  color: vec4<f32>,       // uColor
  misc: vec4<f32>,        // x = uTime, y = uDrift, z = uSnow (0 or 1), w = the target's height in pixels
};
@group(1) @binding(0) var<uniform> pr: Precip;

// GLSL's mod (x - y * floor(x / y)); WGSL's % keeps the sign of x.
fn gmod(x: f32, y: f32) -> f32 { return x - y * floor(x / y); }

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) fade: f32,
};

@vertex
fn vs_main(@location(0) seed: vec3<f32>, @location(1) corner: vec2<f32>) -> VsOut {
  let t = pr.misc.x;
  let bx = pr.box_fall.xyz;
  let fall = pr.box_fall.w;
  let slant = pr.slant_size.xy;
  let size = pr.slant_size.zw;
  let snow = pr.misc.z > 0.5;
  let phase = seed.x * 37.0 + seed.z * 91.0;
  let fall_y = seed.y * bx.y - t * fall;
  var dx = 0.0;
  var dz = 0.0;
  if (snow) {
    dx = sin(t * 0.7 + phase) * pr.misc.y;
    dz = cos(t * 0.6 + phase * 1.3) * pr.misc.y;
  }
  let local = vec3<f32>(
    gmod(seed.x * bx.x + t * slant.x + dx, bx.x),
    gmod(fall_y, bx.y),
    gmod(seed.z * bx.z + t * slant.y + dz, bx.z));
  let center = frame.cam_pos.xyz - bx * 0.5 + local;
  // Rain streaks along the fall; snow squares face the camera about Y.
  let fall_dir = normalize(vec3<f32>(slant.x, -fall, slant.y));
  let up_axis = select(-fall_dir, vec3<f32>(0.0, 1.0, 0.0), snow);
  // DEPARTURE: the JS canvas is multisampled, so a streak under a pixel wide still shows, faintly. Without MSAA it
  // would drop out, so a quad under a pixel is drawn one pixel across at the alpha its coverage would have given.
  let cw = (frame.proj * frame.view * vec4<f32>(center, 1.0)).w;
  // A metre at the drop's depth in pixels: proj[1].y * height / 2 / w, the same across (proj[0].x * width is it).
  let px = size * frame.proj[1].y * 0.5 * pr.misc.w / max(cw, 1e-4);
  let grow = max(vec2<f32>(1.0), 1.0 / max(px, vec2<f32>(1e-4)));
  let world = center + frame.bb_right.xyz * (corner.x * size.x * grow.x) + up_axis * (corner.y * size.y * grow.y);
  // Particles near the volume's edge fade, to hide the wrap.
  let edge = abs(local / bx - 0.5) * 2.0;
  var o: VsOut;
  o.fade = (1.0 - smoothstep(0.85, 1.0, max(edge.x, edge.z))) / (grow.x * grow.y);
  o.pos = frame.proj * frame.view * vec4<f32>(world, 1.0);
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  return vec4<f32>(pr.color.rgb, pr.color.a * i.fade);
}
