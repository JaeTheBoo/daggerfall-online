// Port of egSkyMap.js wellheadFs: THE HAVOC WELLHEAD - a red-orange sky under heavy ash lit from below, the crater's
// basalt cliffs round the line, eruption columns on its rim churning up into the ash, the magma lake below with its
// crust plates. The drifts' turns are EG_SKY_DRIFT[3]'s; the crater EG_SKY_CRATER; the eruptions EG_SKY_ERUPTIONS.
const LID: vec3<f32> = SKY_LID;
const LIT: vec3<f32> = SKY_LIT;
const ROCK: vec3<f32> = SKY_ROCK;
const FIRE: vec3<f32> = SKY_FIRE;
const COLS: f32 = 720.0;
const T_ASH: f32 = 1.0;
const T_LAKE: f32 = 1.0;
const T_LAVA: f32 = 4.0;
const T_PLUME: f32 = 8.0;
const N_ERUPT: i32 = 4;
var<private> ERUPT: array<vec4<f32>, 4> = array<vec4<f32>, 4>(
  vec4<f32>(0.55, 0.012, 0.42, 0.34), vec4<f32>(-0.9, 0.009, 0.32, 0.28), vec4<f32>(2.4, 0.014, 0.48, 0.4),
  vec4<f32>(-2.6, 0.008, 0.26, 0.26),
);

// the crust's plates: the nearest seam's distance, the plate's own draw
fn plates(p: vec2<f32>) -> vec2<f32> {
  let i = floor(p);
  let f = fract(p);
  var d1 = 8.0;
  var d2 = 8.0;
  var id = 0.0;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let g = vec2<f32>(f32(x), f32(y));
      let r = g + vec2<f32>(dhash(i + g), dhash(i + g + 19.19)) - f;
      let dd = dot(r, r);
      if (dd < d1) { d2 = d1; d1 = dd; id = dhash(i + g + 7.7); } else if (dd < d2) { d2 = dd; }
    }
  }
  return vec2<f32>(sqrt(d2) - sqrt(d1), id);
}
// the crater's rim over the line at azimuth az: its basalt columns' tops
fn rim_at(az: f32) -> f32 {
  let id = gmod(floor((az + PI) / TAU * COLS), COLS);
  return 0.0350 + 0.0600 * dfbm(vec2<f32>(cos(az), sin(az)) * 2.2 + 4.0, 3) + 0.01 * (dhash(vec2<f32>(id, 3.0)) - 0.5);
}

fn sky_at(d: vec3<f32>, cell: vec2<f32>) -> vec4<f32> {
  let e = asin(clamp(d.y, -1.0, 1.0));
  let az = atan2(d.x, d.z);
  var near = 0.0;
  for (var k = 0; k < N_ERUPT; k++) { near = max(near, exp(-abs(wrap_pi(az - ERUPT[k].x)) * 6.0)); }
  var col: vec3<f32>;
  if (e >= 0.0) {
    // red-orange low, its crown black-red
    col = mix(HOR, ZEN, smoothstep(0.0, 0.6, e));
    // HEAVY ASH: a lid low and thick, lit from beneath - brightest over the eruptions
    let p = deck_at(d, 0.05) + orbit(T_ASH, 1.6);
    let n = lid_at(p);
    let outward = d.xz / max(length(d.xz), 1e-4);
    let face = clamp((n - lid_at(p + outward * 0.2)) * 6.0, 0.0, 1.0);
    let rim = smoothstep(0.24, 0.36, n) * (1.0 - smoothstep(0.36, 0.52, n));
    let cover = smoothstep(0.24, 0.42, n) * smoothstep(0.012, 0.12, e);
    let lit = band4((face * 0.8 + rim * 0.45) * exp(-e * 2.0) * (0.55 + 0.9 * near) + 0.05);
    col = mix(col, mix(LID, LIT, lit) * mix(1.0, 0.3, smoothstep(0.4, 1.2, e)), step(0.5, cover));
  } else {
    // THE MAGMA LAKE: crust plates on fire, drifting round a closed loop, the molten seams between them pulsing
    let q = deck_at(d, 0.02) * 3.2 + orbit(T_LAKE, 1.8);
    let v = plates(q + vec2<f32>(dnoise(q * 0.6), dnoise(q * 0.6 + 5.3)) * 0.9);
    let seam = (1.0 - smoothstep(0.02, 0.07, v.x)) * (0.55 + 0.45 * step(0.3, dnoise(q * 0.9 + 2.0)));
    let flat0 = smoothstep(0.06, 0.32, -e);
    let heat = band4(mix(0.2, seam * (0.75 + 0.25 * flow_noise(q * 3.0, vec2<f32>(0.6, 0.8), 2.0, T_LAVA)) + step(v.y, 0.12) * 0.35, flat0) + near * 0.12 * exp(e * 8.0));
    col = mix(DEEP * (0.6 + 0.6 * v.y), GLOW, heat);
  }
  var hz = haze_at(e);
  // THE CRATER'S BASALT CLIFFS: columns round the line - a joint, a lit face, a turned face - their feet lit by the lake
  let top = rim_at(az);
  if (e > -0.03 && e < top) {
    let facet = fract((az + PI) / TAU * COLS);
    var face_k = 0.7;
    if (facet < 0.12) { face_k = 0.35; } else if (facet < 0.55) { face_k = 1.0; }
    col = ROCK * face_k + GLOW * 0.3 * exp(-(e + 0.03) * 45.0) * (0.6 + 0.8 * near);
    hz = mix(0.45, 1.0, exp(-max(e, 0.0) * 30.0));
  }
  // THE ERUPTIONS: a fountain of fire on the rim, its plume churning up into the ash, lit from below
  for (var k = 0; k < N_ERUPT; k++) {
    let s = ERUPT[k];
    let foot = rim_at(s.x) - 0.004;
    if (e < foot || e > s.z) { continue; }
    let x = wrap_pi(az - s.x);
    let t = (e - foot) / (s.z - foot);
    let wd = s.y + s.w * t * 0.25;
    let churn = flow_noise(vec2<f32>(x / wd * 1.5, e * 18.0), vec2<f32>(0.0, -1.0), 3.0, T_PLUME);
    if (abs(x) > wd * (0.8 + 0.4 * churn)) { continue; }
    let fire = exp(-t * 6.0);
    col = mix(LID, LIT, band4(0.2 + 0.55 * churn * exp(-t * 2.5) + fire));
    if (t < 0.12 && abs(x) < s.y * 1.1) { col = FIRE; }
    hz = haze_far(e) * 0.85 * (1.0 - fire * 0.5);
  }
  return vec4<f32>(col, hz);
}
