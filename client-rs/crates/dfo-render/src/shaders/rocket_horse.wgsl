// Port of src/render/rocketPass.js ROCKET_HORSE_VS + ROCKET_HORSE_FS: the horses, instanced billboards cut out of a
// drawn galloping (fat) horse, upright to the eye, the nose the way it goes on the screen, depth written. a_a its
// place and length, a_b the way it goes and its gallop's phase, a_c its coat.
struct Horse {
  params: vec4<f32>,                 // x = uLight
  coats: array<vec4<f32>, ROCKET_COAT_N>,  // uCoat
  manes: array<vec4<f32>, ROCKET_COAT_N>,  // uMane
};
@group(1) @binding(0) var<uniform> u: Horse;

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) p: vec2<f32>,
  @location(1) world_pos: vec3<f32>,
  @location(2) gallop: f32,
  @location(3) @interpolate(flat) coat: i32,
};

@vertex
fn vs_main(@location(0) a_q: vec2<f32>, @location(1) a_a: vec4<f32>, @location(2) a_b: vec4<f32>,
           @location(3) a_c: f32) -> VsOut {
  var o: VsOut;
  let to_eye = normalize(frame.cam_pos.xyz - a_a.xyz);
  let side = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), to_eye));
  let up = normalize(cross(to_eye, side));
  let facing = select(1.0, -1.0, dot(a_b.xyz, side) < 0.0);
  let half_ = a_a.w * 0.5;
  o.p = vec2<f32>(a_q.x * 1.15, a_q.y * 1.0 + 0.1);
  let w = a_a.xyz + side * (o.p.x * facing * half_) + up * (o.p.y * half_);
  o.world_pos = w;
  o.gallop = a_b.w;
  o.coat = i32(a_c + 0.5);
  o.pos = frame.proj * frame.view * vec4<f32>(w, 1.0);
  return o;
}

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
  let pa = p - a;
  let ba = b - a;
  let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  return length(pa - ba * h) - r;
}
fn ell(p: vec2<f32>, c: vec2<f32>, r: vec2<f32>) -> f32 { return (length((p - c) / r) - 1.0) * min(r.x, r.y); }
fn smin(a: f32, b: f32, k: f32) -> f32 {
  let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
  return mix(b, a, h) - k * h * (1.0 - h);
}
// one leg from its joint: the upper swung by a1 (from straight down, + toward the nose), the lower by a2, each l long;
// answers the leg and its hoof
fn leg(p: vec2<f32>, j: vec2<f32>, a1: f32, a2: f32, l: f32) -> vec2<f32> {
  let k = j + l * vec2<f32>(sin(a1), -cos(a1));
  let h = k + l * vec2<f32>(sin(a2), -cos(a2));
  let hoof = seg(p, h, h + 0.05 * vec2<f32>(sin(a2), -cos(a2)), 0.05);
  return vec2<f32>(min(seg(p, j, k, 0.062), seg(p, k, h, 0.05)), hoof);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
  let p = in.p;
  let g = in.gallop * 6.2832;
  // the fat horse: a barrel ROCKET_HORSE_GIRTH times a horse's depth, its belly jiggling with the gallop, on stubby legs
  let gg = ROCKET_HORSE_GIRTH;
  let jig = 1.0 + 0.06 * sin(g * 2.0);
  var d = smin(smin(ell(p, vec2<f32>(0.0, 0.04), vec2<f32>(0.58, 0.22 * gg * jig)), ell(p, vec2<f32>(0.37, 0.07), vec2<f32>(0.24, 0.21 * gg)), 0.1), ell(p, vec2<f32>(-0.38, 0.08), vec2<f32>(0.26, 0.22 * gg)), 0.1);
  d = smin(d, seg(p, vec2<f32>(0.42, 0.26), vec2<f32>(0.64, 0.58), 0.11), 0.07);   // the neck
  d = smin(d, seg(p, vec2<f32>(0.62, 0.62), vec2<f32>(0.86, 0.48), 0.075), 0.04);  // the head
  d = smin(d, ell(p, vec2<f32>(0.86, 0.475), vec2<f32>(0.075, 0.068)), 0.02);      // the muzzle
  d = min(d, seg(p, vec2<f32>(0.62, 0.68), vec2<f32>(0.59, 0.80), 0.028));          // the ear
  // the gallop, paddling: forelegs reaching and folding, hind legs driving, under the belly
  var hoof = 1e3;
  let l = 0.21 * ROCKET_HORSE_LEGS;
  let under = 0.04 - 0.22 * gg * 0.72;
  for (var i = 0; i < 2; i++) {
    let o2 = f32(i) * 0.9;
    let sf = sin(g + o2);
    let sh = sin(g + o2 + 3.1416);
    let fore = leg(p, vec2<f32>(0.33 - 0.07 * f32(i), under), 0.25 + 0.6 * sf, 0.25 + 0.6 * sf - 1.1 * max(0.0, sin(g + o2 + 1.2)), l);
    d = min(d, fore.x);
    hoof = min(hoof, fore.y);
    let hind = leg(p, vec2<f32>(-0.40 + 0.07 * f32(i), under), -0.15 + 0.55 * sh, -0.15 + 0.55 * sh + 0.8 * max(0.0, sin(g + o2 + 4.3)), l);
    d = min(d, hind.x);
    hoof = min(hoof, hind.y);
  }
  // the tail and the mane, flowing back
  let w1 = 0.05 * sin(g * 0.5);
  let w2 = 0.08 * sin(g * 0.5 + 1.0);
  var hair = min(min(seg(p, vec2<f32>(-0.60, 0.26), vec2<f32>(-0.78, 0.22 + w1), 0.06), seg(p, vec2<f32>(-0.78, 0.22 + w1), vec2<f32>(-0.93, 0.11 + w2), 0.05)), seg(p, vec2<f32>(-0.93, 0.11 + w2), vec2<f32>(-1.03, -0.03 + w2 * 1.5), 0.04));
  hair = min(hair, seg(p, vec2<f32>(0.39, 0.37), vec2<f32>(0.60, 0.70), 0.045 + 0.012 * sin(p.y * 70.0)));
  let all_ = min(min(d, hoof), hair);
  if (all_ > 0.0) { discard; }
  let k = clamp(in.coat, 0, ROCKET_COAT_N - 1);
  let coat = u.coats[k].xyz;
  let mane = u.manes[k].xyz;
  var col = coat * (0.8 + 0.28 * smoothstep(-0.25, 0.3, p.y));   // the belly in its own shadow
  if (hair < 0.0) { col = mane; } else if (hoof < 0.0) { col = vec3<f32>(0.09, 0.07, 0.06); }
  col = mix(col, vec3<f32>(0.04), 1.0 - smoothstep(0.016, 0.026, length(p - vec2<f32>(0.71, 0.60))));   // the eye
  col = mix(col, vec3<f32>(1.0), 1.0 - smoothstep(0.004, 0.009, length(p - vec2<f32>(0.718, 0.607))));
  col = mix(col, vec3<f32>(0.05), 1.0 - smoothstep(0.008, 0.014, length(p - vec2<f32>(0.905, 0.505))));   // the nostril
  col = mix(col, coat * 0.25, smoothstep(-0.03, -0.012, all_));   // the outline
  // a sky thing: fogged, never under a floor of it
  return vec4<f32>(mix(frame.fog_color.xyz, col * clamp(u.params.x, 0.45, 1.25), max(fog_factor_at(in.world_pos), 0.8)), 1.0);
}
