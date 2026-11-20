// Port of egSkyMap.js deadlandsFs: THE DEADLANDS over the Broken Galleries - a blood-red sky under a lid of ash lit
// from beneath, the fire-sea below the horizon with its slow bright currents, black volcano spires standing out of the
// haze, a vent's fire on the tallest. The drifts' turns are EG_SKY_DRIFT[0]'s; the spires EG_SKY_SPIRES.
const LID: vec3<f32> = SKY_LID;
const LIT: vec3<f32> = SKY_LIT;
const ROCK: vec3<f32> = SKY_ROCK;
const T_ASH: f32 = 1.0;
const T_SEA: f32 = 1.0;
const T_PULSE: f32 = 6.0;
const T_SMOKE: f32 = 9.0;
const N_SPIRES: i32 = 11;
var<private> SPIRE: array<vec4<f32>, 11> = array<vec4<f32>, 11>(
  vec4<f32>(0.42, 0.22, 0.065, 1.0), vec4<f32>(0.78, 0.1, 0.036, 0.0), vec4<f32>(0.12, 0.07, 0.026, 0.0),
  vec4<f32>(1.6, 0.13, 0.05, 0.0), vec4<f32>(2.35, 0.2, 0.06, 1.0), vec4<f32>(3.0, 0.09, 0.035, 0.0),
  vec4<f32>(-0.5, 0.14, 0.048, 0.0), vec4<f32>(-0.82, 0.08, 0.03, 0.0), vec4<f32>(-1.25, 0.17, 0.055, 1.0),
  vec4<f32>(-2.05, 0.11, 0.04, 0.0), vec4<f32>(-2.7, 0.065, 0.028, 0.0),
);

// a volcano spire s at (az, e): x 1 in its rock (a crooked cone with crags, leaning), y its half-width there
fn spire_at(s: vec4<f32>, dx: f32, e: f32) -> vec2<f32> {
  let h = clamp(e / s.y, 0.0, 1.0);
  let crag = 0.7 + 0.6 * dnoise(vec2<f32>(floor(e * 70.0), s.x * 13.0));
  let wd = s.z * pow(1.0 - h, 1.5) * crag + 0.0025;
  return vec2<f32>(step(abs(dx - s.z * 0.35 * h * h), wd) * step(-0.03, e) * step(e, s.y), wd);
}

fn sky_at(d: vec3<f32>, cell: vec2<f32>) -> vec4<f32> {
  let e = asin(clamp(d.y, -1.0, 1.0));
  let az = atan2(d.x, d.z);
  var col: vec3<f32>;
  if (e >= 0.0) {
    // the air under the lid: blood red low, black-red at its crown
    col = mix(HOR, ZEN, smoothstep(0.0, 0.75, e));
    // THE LID: ash over all the sky, drifting round a closed loop a period, lit from beneath
    let p = deck_at(d, 0.06) * 0.8 + orbit(T_ASH, 1.4);
    let n = lid_at(p);
    let outward = d.xz / max(length(d.xz), 1e-4);
    let face = clamp((n - lid_at(p + outward * 0.2)) * 6.0, 0.0, 1.0);
    let rim = smoothstep(0.3, 0.42, n) * (1.0 - smoothstep(0.42, 0.58, n));
    let cover = smoothstep(0.32, 0.5, n) * smoothstep(0.03, 0.2, e);
    let lit = band4((face * 0.85 + rim * 0.5) * exp(-e * 1.8) + 0.06);
    col = mix(col, mix(LID, LIT, lit) * mix(1.0, 0.3, smoothstep(0.4, 1.2, e)), step(0.5, cover));
  } else {
    // THE FIRE-SEA, far below: a black crust broken by currents, a few broad pools; toward the line its detail sinks
    let q = deck_at(d, 0.02) * 1.3;
    let w = vec2<f32>(dfbm(q * 0.3 + orbit(T_SEA, 0.8) + 1.3, 3), dfbm(q * 0.3 - orbit(T_SEA, 0.8) + 5.1, 3));
    let r = dfbm(q * 0.55 + w * 2.4, 4);
    let vein = 1.0 - smoothstep(0.0, 0.035, abs(r - 0.5));
    let pulse = flow_noise(q * 1.8 + w, vec2<f32>(0.8, 0.6), 3.0, T_PULSE);
    let pool = smoothstep(0.76, 0.92, dfbm(q * 0.18 + w * 0.8 + 9.0, 3));
    let near = smoothstep(0.05, 0.3, -e);
    let heat = band4(mix(0.1, vein * (0.45 + 0.7 * pulse) + pool * 0.6, near));
    col = mix(DEEP * (0.45 + 0.4 * dnoise(q * 2.5)), GLOW, heat);
  }
  var hz = haze_at(e);
  // THE VOLCANO SPIRES: black against the glow, their flanks lit by the fire below; a vent's fire and its smoke
  for (var k = 0; k < N_SPIRES; k++) {
    let s = SPIRE[k];
    let dx = wrap_pi(az - s.x);
    if (e < -0.03 || e > s.y + 0.22 || abs(dx) > s.z * 1.8 + 0.08) { continue; }
    let sp = spire_at(s, dx, e);
    let wd = sp.y;
    if (sp.x > 0.5) {
      let x = abs(dx - s.z * 0.35 * (e / s.y) * (e / s.y));
      col = ROCK + GLOW * 0.2 * step(wd * 0.72, x) * exp(-max(e, 0.0) * 16.0);
      if (s.w > 0.5 && e > s.y * 0.9) { col = mix(col, GLOW * 0.9, step(x, wd * 0.7)); }
      hz = haze_far(e);
    } else if (s.w > 0.5 && e > s.y) {
      let t = (e - s.y) / 0.22;
      let sx = dx - s.z * 0.35 - 0.012 * sin(e * 40.0);
      let smoke = step(abs(sx), 0.006 + 0.035 * t) * (1.0 - t) * step(0.45, flow_noise(vec2<f32>(sx * 40.0, e * 30.0), vec2<f32>(0.0, -1.0), 4.0, T_SMOKE));
      col = mix(col, mix(LID, LIT * 0.6, (1.0 - t) * 0.6), smoke * 0.85);
      hz = mix(hz, haze_far(e), smoke);
    }
  }
  return vec4<f32>(col, hz);
}
