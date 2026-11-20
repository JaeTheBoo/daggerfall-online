// Port of src/render/rocketPass.js ROCKET_SKY_VS + ROCKET_SKY_FS: one triangle at the far plane. Mode 0 the frenzy's
// brown sky (depth LESS_EQUAL against the cleared depth, so the land stands over it), mode 1 its wash over the whole
// picture (no depth test). Blended by the frenzy's weight; the frame's alpha is kept. Every colour is written in from
// dfo-scene's rocket tables (`RocketLook`), as the JS writes rocketEvent.js's in.
struct RocketSky {
  params: vec4<f32>,  // x = uWeight, y = uTime, z = uMode
};
@group(1) @binding(0) var<uniform> u: RocketSky;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@location(0) a_p: vec2<f32>) -> VsOut {
  var o: VsOut;
  o.ndc = a_p;
  o.pos = vec4<f32>(a_p, 1.0, 1.0);
  return o;
}

fn rh(n: f32) -> f32 { return fract(sin(n) * 43758.5453); }
fn vn(p: vec2<f32>) -> f32 {
  let i = floor(p);
  var q = fract(p);
  q = q * q * (3.0 - 2.0 * q);
  let k = vec2<f32>(1.0, 57.0);
  let a = rh(dot(i, k));
  let b = rh(dot(i + vec2<f32>(1.0, 0.0), k));
  let c = rh(dot(i + vec2<f32>(0.0, 1.0), k));
  let d = rh(dot(i + vec2<f32>(1.0, 1.0), k));
  return mix(mix(a, b, q.x), mix(c, d, q.x), q.y);
}
fn fbm(p0: vec2<f32>) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var p = p0;
  for (var i = 0; i < 5; i++) { s += a * vn(p); p = p * 2.03 + 17.1; a *= 0.5; }
  return s;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let weight = u.params.x;
  let t = u.params.y;
  if (u.params.z > 0.5) {
    // the wash: the frenzy's brown over the picture, thicker at its edges, dripping from its top
    let q = in.ndc;
    let edge = smoothstep(0.55, 1.35, length(q * vec2<f32>(0.8, 1.0)));
    let drip = smoothstep(0.0, 0.25, q.y - 0.72 + 0.22 * pow(vn(vec2<f32>(q.x * 9.0, 0.0)), 3.0) * (1.0 + 0.4 * sin(t * 0.6 + q.x * 5.0)));
    return vec4<f32>(ROCKET_FRENZY_ZENITH, clamp(weight * (ROCKET_WASH + 0.35 * edge + 0.5 * drip), 0.0, 0.85));
  }
  // the ray rebuilt from the view's rotation and the projection's two scales
  let v = frame.view;
  let rot = mat3x3<f32>(v[0].xyz, v[1].xyz, v[2].xyz);
  let inv_p = vec2<f32>(1.0 / frame.proj[0][0], 1.0 / frame.proj[1][1]);
  let dir = normalize(transpose(rot) * vec3<f32>(in.ndc.x * inv_p.x, in.ndc.y * inv_p.y, -1.0));
  let e = clamp(dir.y, 0.0, 1.0);
  var col = mix(ROCKET_FRENZY_HORIZON, ROCKET_FRENZY_ZENITH, pow(e, 0.55));
  // the churn: brown clouds on a ceiling over the land, swirling as they boil
  var p = dir.xz / (max(dir.y, 0.0) + 0.18) * 1.6;
  let a = t * 0.07;
  p = mat2x2<f32>(cos(a), sin(a), -sin(a), cos(a)) * p + vec2<f32>(t * 0.09, t * -0.05);
  let n = fbm(p + 1.7 * fbm(p * 0.6 - t * 0.04));
  let up = smoothstep(-0.02, 0.12, dir.y);
  col = mix(col, ROCKET_FRENZY_SWIRL * (0.7 + 0.6 * n), up * smoothstep(0.35, 0.75, n));
  col = mix(col, ROCKET_POOP_DARK, up * 0.6 * smoothstep(0.62, 0.9, n));
  return vec4<f32>(col, clamp(weight, 0.0, 1.0) * 0.94);
}
