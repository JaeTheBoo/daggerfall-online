// Port of egSkyMap.js evergloamFs: THE EVERGLOAM over the Shade Perilous - near-black, a huge low moon on the key
// light's own bearing with its seas and craters and a cold halo, a scatter of stars, a thin silver aurora, black glass
// thorns against its lower limb, and below the dark with silver mist glinting, the moon's glade across it. MOON_* are
// EG_SKY_MOON's (made from the band's key light); the craters and thorns EG_SKY_CRATERS and EG_SKY_THORNS.
const MOON: vec3<f32> = MOON_V;
const MOON_R: vec3<f32> = MOON_R_V;
const MOON_U: vec3<f32> = MOON_U_V;
const MOON_RAD: f32 = 0.21;
const MOON_AZ: f32 = MOON_AZ_V;
const LIGHT2: vec2<f32> = vec2<f32>(-0.6, 0.8);   // the face's light, from the upper left
const MOONC: vec3<f32> = SKY_MOON;
const MARE: vec3<f32> = SKY_MARE;
const HIGH: vec3<f32> = SKY_HIGH;
const HALO: vec3<f32> = SKY_HALO;
const STAR: vec3<f32> = SKY_STAR;
const AURORA: vec3<f32> = SKY_AURORA;
const ROCK: vec3<f32> = SKY_ROCK;
const T_AURORA: f32 = 2.0;
const T_MIST: f32 = 1.0;
const T_GLINT: f32 = 9.0;
const N_CRATERS: i32 = 8;
var<private> CRATER: array<vec4<f32>, 8> = array<vec4<f32>, 8>(
  vec4<f32>(-0.35, 0.3, 0.2, 0.0), vec4<f32>(0.42, -0.2, 0.16, 1.0), vec4<f32>(0.1, -0.55, 0.11, 0.0),
  vec4<f32>(-0.52, -0.36, 0.09, 0.0), vec4<f32>(0.32, 0.5, 0.12, 0.0), vec4<f32>(0.64, 0.22, 0.07, 0.0),
  vec4<f32>(-0.1, 0.05, 0.06, 0.0), vec4<f32>(-0.72, 0.04, 0.08, 0.0),
);
const N_THORNS: i32 = 5;
var<private> THORN: array<vec4<f32>, 5> = array<vec4<f32>, 5>(
  vec4<f32>(-0.13, 0.33, 0.012, 0.03), vec4<f32>(0.04, 0.22, 0.009, -0.02), vec4<f32>(0.16, 0.29, 0.011, -0.04),
  vec4<f32>(-0.3, 0.14, 0.008, 0.02), vec4<f32>(0.33, 0.12, 0.007, -0.015),
);

// THE MOON'S FACE at (u, v) of its disc: the limb darkening, the seas, each crater a bowl, a young one's rays; five tones
fn moon_face(uv: vec2<f32>) -> vec3<f32> {
  let r = length(uv);
  var t = 0.8 - 0.22 * r * r - 0.3 * smoothstep(0.5, 0.64, dfbm(uv * 1.7 + 3.0, 4));
  for (var k = 0; k < N_CRATERS; k++) {
    let c = CRATER[k];
    let q = (uv - c.xy) / c.z;
    let l = length(q);
    let n = q / max(l, 1e-3);
    if (l < 0.88) { t += -0.12 + 0.2 * dot(-n, LIGHT2) * smoothstep(0.25, 0.88, l); }
    else if (l < 1.15) { t += 0.13 * max(dot(n, LIGHT2), 0.0); }
    if (c.w > 0.5 && l > 1.1 && l < 4.5) { t += 0.1 * step(0.86, fract(atan2(q.y, q.x) / TAU * 14.0 + 0.3 * dnoise(q * 1.3))) * (1.0 - l / 4.5); }
  }
  t = floor(clamp(t, 0.0, 1.0) * 5.0 + 0.5) / 5.0;
  if (t < 0.5) { return mix(MARE, MOONC, t * 2.0); }
  return mix(MOONC, HIGH, t * 2.0 - 1.0);
}

fn sky_at(d: vec3<f32>, cell: vec2<f32>) -> vec4<f32> {
  let e = asin(clamp(d.y, -1.0, 1.0));
  let az = atan2(d.x, d.z);
  let ang = acos(clamp(dot(d, MOON), -1.0, 1.0));
  var col: vec3<f32>;
  if (e >= 0.0) {
    col = mix(HOR, ZEN, smoothstep(0.0, 0.6, e));
    // a scatter of cold stars, washed out about the moon
    let up = smoothstep(0.02, 0.15, e) * smoothstep(MOON_RAD * 1.3, MOON_RAD * 3.2, ang);
    if (dhash(cell * 0.7071 + 13.1) > 0.9958) { col = max(col, STAR * (0.25 + 0.5 * dhash(cell + 7.7)) * up); }
    // THE THIN SILVER AURORA: one ribbon, broken, drifting
    if (e > 0.55 && e < 0.95) {
      let ring = vec2<f32>(cos(az), sin(az));
      let hem_e = 0.62 + 0.07 * dnoise(ring * 2.0 + orbit(T_AURORA, 0.4));
      let rise = e - hem_e;
      let on = smoothstep(0.45, 0.7, dfbm(ring * 1.4 + orbit(T_AURORA, 0.5) + 2.0, 3));
      let rays = 0.5 + 0.5 * step(0.5, fract(az / TAU * 160.0 + 1.3 * dnoise(ring * 7.0)));
      col += AURORA * 0.22 * band4(step(0.0, rise) * exp(-rise * 14.0) * on * rays);
    }
    // THE COLD HALO: a glow hugging the moon and a thin ring out at nearly twice its radius
    let hr = (ang - MOON_RAD * 1.85) / 0.012;
    if (ang > MOON_RAD) {
      col += HALO * band4(exp(-(ang - MOON_RAD) / 0.06) * 0.9 + exp(-hr * hr) * 0.55);
    } else {
      col = moon_face(vec2<f32>(dot(d, MOON_R), dot(d, MOON_U)) / sin(MOON_RAD));
    }
  } else {
    // the dark below, silver mist drifting in it and glinting - and the moon's glade across it, widening as it nears
    let q = deck_at(d, 0.02);
    let mist = smoothstep(0.52, 0.78, dfbm(q * 0.35 + orbit(T_MIST, 0.9), 4));
    let dz = wrap_pi(az - MOON_AZ);
    let glade = exp(-dz * dz / (0.012 + 0.08 * (-e)));
    col = DEEP + GLOW * 0.22 * band4(mist * (0.45 + 0.9 * glade));
    let g = dhash(cell * 1.17 + 4.4);
    if (g > 0.97 - 0.05 * glade && mist > 0.1) { col = max(col, GLOW * (0.35 + 0.5 * glade) * (0.5 + 0.5 * sin(spin(T_GLINT) + g * 997.0))); }
  }
  var hz = haze_at(e);
  // THE THORNS: black glass spines against the moon's lower limb, bending
  for (var k = 0; k < N_THORNS; k++) {
    let s = THORN[k];
    if (e < -0.02 || e > s.y) { continue; }
    let h = clamp(e / s.y, 0.0, 1.0);
    let x = abs(wrap_pi(az - MOON_AZ - s.x - s.w * h * h));
    if (x < s.z * (1.0 - h) + 0.0015) { col = ROCK; hz = haze_far(e); }
  }
  return vec4<f32>(col, hz);
}
