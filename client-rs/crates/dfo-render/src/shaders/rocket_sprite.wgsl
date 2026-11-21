// Port of src/render/rocketPass.js ROCKET_SPRITE_VS + ROCKET_SPRITE_FS: instanced billboards by mode. 0 a mound's
// chunk of poop (its flight worked out from the clock, nothing simulated), 1 the frenzy's falling chunk, both cut out
// and depth written; 2 a fart's cloud, soft and blended, no depth written. Faced by the view's own right and up.
// Mode 0: a_a the mound (x, the ground, z, its jet's height), a_b (seed + the chunk's index, a flight, the surges'
// rate, the mound's height). Mode 1: a_a (its place in the square, its seed, its speed). Mode 2: a_a (place, size),
// a_b (fade, seed).
struct Sprite {
  params: vec4<f32>,  // x = uTime, y = uJet, z = uRise, w = uFrenzy
  more: vec4<f32>,    // x = uLight, y = uMode
};
@group(1) @binding(0) var<uniform> u: Sprite;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) world_pos: vec3<f32>,
  @location(2) seed: f32,
  @location(3) fade: f32,
};

fn rh(n: f32) -> f32 { return fract(sin(n) * 43758.5453); }
// GLSL mod: x - y * floor(x / y) (WGSL's % truncates).
fn gmod(x: f32, y: f32) -> f32 { return x - y * floor(x / y); }

@vertex
fn vs_main(@location(0) a_q: vec2<f32>, @location(1) a_a: vec4<f32>, @location(2) a_b: vec4<f32>) -> VsOut {
  var o: VsOut;
  let t = u.params.x;
  let mode = i32(u.more.y + 0.5);
  let eye = frame.cam_pos.xyz;
  var c: vec3<f32>;
  var size: f32;
  var spin = 0.0;
  o.fade = 1.0;
  if (mode == 0) {
    let idx = floor(a_b.x);
    let s0 = fract(a_b.x);
    let str_ = u.params.y * u.params.z * (0.62 + 0.38 * sin(t * a_b.z * 6.2832 + s0 * 40.0));
    let s = fract(t / (a_b.y * (0.85 + 0.3 * rh(idx + 0.5))) + rh(s0 * 91.7 + idx * 3.1));
    let h = a_a.w * str_ * (0.55 + 0.45 * rh(idx * 7.7 + s0));
    let th = 6.2832 * rh(idx * 1.37 + s0 * 13.1);
    let l = (0.15 + 0.3 * rh(idx * 5.3 + s0)) * h;
    c = vec3<f32>(a_a.x + cos(th) * l * s, a_a.y + a_b.w * 0.85 + h * 4.0 * s * (1.0 - s), a_a.z + sin(th) * l * s);
    size = (0.55 + 0.5 * rh(idx * 2.9 + s0 * 7.0)) * (1.0 + 0.5 * u.params.w) * smoothstep(0.02, 0.2, str_);
    spin = 0.5 * sin(t * (1.5 + 2.0 * rh(idx + s0)) + idx);   // a wobble as it flies
    o.seed = rh(idx * 0.77 + s0);
  } else if (mode == 1) {
    let span = ROCKET_RAIN_SPAN_M;
    let top = ROCKET_RAIN_TOP_M;
    c = vec3<f32>(eye.x + (fract(a_a.x - eye.x / span) - 0.5) * span,
                  eye.y + top - gmod(t * a_a.w + a_a.z * 97.0, top + 20.0),
                  eye.z + (fract(a_a.y - eye.z / span) - 0.5) * span);
    size = select(0.0, 0.6 + 0.5 * rh(a_a.z * 31.0), a_a.z < u.params.w);   // as many falling as the frenzy is whole
    spin = 0.6 * sin(t * (1.0 + 2.0 * rh(a_a.z * 7.0)) + a_a.z * 50.0);
    o.seed = a_a.z;
  } else {
    c = a_a.xyz;
    size = a_a.w;
    o.fade = a_b.x;
    o.seed = a_b.y;
  }
  let q = mat2x2<f32>(cos(spin), sin(spin), -sin(spin), cos(spin)) * a_q;
  o.uv = a_q;
  // uRight and uUp: the view's first two rows
  let v = frame.view;
  let right = vec3<f32>(v[0].x, v[1].x, v[2].x);
  let up = vec3<f32>(v[0].y, v[1].y, v[2].y);
  let w = c + (right * q.x + up * q.y) * size;
  o.world_pos = w;
  o.pos = frame.proj * frame.view * vec4<f32>(w, 1.0);
  return o;
}

fn ell(p: vec2<f32>, c: vec2<f32>, r: vec2<f32>) -> f32 { return (length((p - c) / r) - 1.0) * min(r.x, r.y); }

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  var p = in.uv;
  let light = u.more.x;
  let fog_col = frame.fog_color.xyz;
  if (u.more.y > 1.5) {
    // a fart's cloud: four lumps, boiling, greener at its heart
    var cover = 0.0;
    for (var i = 0; i < 4; i++) {
      let fi = f32(i);
      let c = vec2<f32>(rh(in.seed * 13.0 + fi) - 0.5, rh(in.seed * 29.0 + fi * 3.0) - 0.5) * 0.8;
      let r = 0.42 + 0.18 * rh(in.seed * 7.0 + fi) + 0.04 * sin(u.params.x * 2.0 + fi * 2.1 + in.seed * 9.0);
      cover = max(cover, 1.0 - smoothstep(r * 0.55, r, length(p - c)));
    }
    if (cover <= 0.01) { discard; }
    let col = mix(ROCKET_GAS_EDGE, ROCKET_GAS, cover) * clamp(light, 0.45, 1.25);
    return vec4<f32>(mix(fog_col, col, max(fog_factor_at(in.world_pos), 0.7)), cover * in.fade * 0.78);
  }
  // a chunk of poop: three tiers of a swirl and its curled tip, outlined, its folds dark and its tops shining
  p.y += 0.12;
  let t0 = ell(p, vec2<f32>(0.0, -0.55), vec2<f32>(0.86, 0.32));
  let t1 = ell(p, vec2<f32>(0.02, -0.14), vec2<f32>(0.64, 0.27));
  let t2 = ell(p, vec2<f32>(0.03, 0.22), vec2<f32>(0.42, 0.22));
  let tip = length(p - vec2<f32>(0.10 + 0.04 * sin(p.y * 9.0), 0.50)) - 0.13;
  let d = min(min(t0, t1), min(t2, tip));
  if (d > 0.0) { discard; }
  var ty = (p.y + 0.55) / 0.32;
  if (t2 < 0.0 || tip < 0.0) { ty = (p.y - 0.22) / 0.22; } else if (t1 < 0.0) { ty = (p.y + 0.14) / 0.27; }
  var col = mix(ROCKET_POOP_DARK, ROCKET_POOP, smoothstep(-0.9, -0.1, ty));
  col = mix(col, ROCKET_POOP_SHINE, 0.7 * (1.0 - smoothstep(0.0, 0.22, length(vec2<f32>(p.x + 0.22, ty * 0.25 - 0.12)))));
  col *= 0.9 + 0.2 * in.seed;
  col = mix(col, ROCKET_POOP_DARK * 0.6, smoothstep(-0.07, -0.02, d));   // its outline
  return vec4<f32>(mix(fog_col, col * clamp(light, 0.35, 1.3), fog_factor_at(in.world_pos)), 1.0);
}
