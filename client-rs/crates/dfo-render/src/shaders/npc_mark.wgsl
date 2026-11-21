// Port of src/render/npcMarkPass.js NPC_MARK_VS + NPC_MARK_FS: a bobbing icon over a person who does something (a quest's
// "!", a merchant's coin, a guild's gem), a pixel grid of MARK_GRID cells, its half-size the larger of MARK_HALF_M and
// MARK_MIN_RAD of the eye's distance. Blended premultiplied (ONE, ONE_MINUS_SRC_ALPHA), tested against the world's
// depth and writing none.
struct Mark {
  at: vec4<f32>,     // uAt, w = uHalf
  right: vec4<f32>,  // uRight, w = uMinRad
  look: vec4<f32>,   // x uKind, y uAlpha
};
@group(1) @binding(0) var<uniform> mark: Mark;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) p: vec2<f32>,
};

@vertex
fn vs_main(@location(0) a_p: vec2<f32>) -> VsOut {
  var o: VsOut;
  let h = max(mark.at.w, length(frame.cam_pos.xyz - mark.at.xyz) * mark.right.w);
  let w = mark.at.xyz + mark.right.xyz * (a_p.x * h) + vec3<f32>(0.0, (a_p.y + 1.0) * h, 0.0);
  o.p = a_p;
  o.pos = frame.proj * frame.view * vec4<f32>(w, 1.0);
  return o;
}

fn box2(p: vec2<f32>, b: vec2<f32>) -> f32 {
  let d = abs(p) - b;
  return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
}

const GRID: f32 = 16.0;

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let p = (floor((i.p * 0.5 + 0.5) * GRID) + 0.5) / GRID * 2.0 - 1.0;
  var d: f32;
  var inner = 1.0;
  var fill: vec3<f32>;
  let kind = i32(mark.look.x + 0.5);
  if (kind == 0) {
    d = min(box2(p - vec2<f32>(0.0, 0.3), vec2<f32>(0.21, 0.52)), box2(p - vec2<f32>(0.0, -0.62), vec2<f32>(0.21, 0.2)));
    fill = vec3<f32>(1.0, 0.93, 0.3);
  } else if (kind == 1) {
    let r = length(p);
    d = r - 0.8;
    inner = select(1.0, 0.0, abs(r - 0.5) < 0.09);
    fill = vec3<f32>(0.92, 0.58, 0.14);
  } else {
    let m = abs(p.x) * 1.25 + abs(p.y);
    d = m - 0.95;
    inner = select(1.0, 0.0, abs(m - 0.5) < 0.1);
    fill = vec3<f32>(0.42, 0.66, 1.0);
  }
  if (d > 0.22) {
    discard;
  }
  var c = select(mix(fill * 0.62, fill, inner), vec3<f32>(0.1, 0.07, 0.04), d > 0.0);
  if (d <= 0.0 && p.y > 0.25 && p.x < 0.0 && inner > 0.5) {
    c = mix(c, vec3<f32>(1.0), 0.3);
  }
  let a = mark.look.y;
  return vec4<f32>(c * a, a);
}
