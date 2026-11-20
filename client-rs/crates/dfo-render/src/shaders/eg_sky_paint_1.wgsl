// Port of egSkyMap.js soulCairnFs: THE SOUL CAIRN - violet-black, thick with soul-stars crowding in a stream of the dead,
// a pale soul-aurora, and below a sea of mist rolling outward in slow banded swells, black cairns standing out of it.
// The drifts' turns are EG_SKY_DRIFT[1]'s; the cairns EG_SKY_CAIRNS; STREAM_* the stream's pole and its frame.
const STAR: vec3<f32> = SKY_STAR;
const SOUL: vec3<f32> = SKY_SOUL;
const AURORA: vec3<f32> = SKY_AURORA;
const HEM: vec3<f32> = SKY_HEM;
const ROCK: vec3<f32> = SKY_ROCK;
const STREAM: vec3<f32> = STREAM_V;
const STREAM_A: vec3<f32> = STREAM_A_V;
const STREAM_B: vec3<f32> = STREAM_B_V;
const T_STREAM: f32 = 1.0;
const T_AURORA: f32 = 2.0;
const T_SWELL: f32 = 5.0;
const T_MIST: f32 = 1.0;
const T_BREATH: f32 = 3.0;
const N_CAIRNS: i32 = 7;
var<private> CAIRN: array<vec4<f32>, 7> = array<vec4<f32>, 7>(
  vec4<f32>(0.3, 0.06, 0.008, 1.0), vec4<f32>(0.95, 0.045, 0.007, 2.0), vec4<f32>(1.9, 0.07, 0.009, 3.0),
  vec4<f32>(2.8, 0.05, 0.007, 4.0), vec4<f32>(-0.7, 0.055, 0.008, 5.0), vec4<f32>(-1.6, 0.04, 0.006, 6.0),
  vec4<f32>(-2.4, 0.065, 0.009, 7.0),
);

// a star of the stream at this texel: the brightest few carry a four-point glint into their neighbours
fn bright_at(c: vec2<f32>) -> f32 { return step(0.9986, dhash(c * 0.7071 + 5.3)); }

fn sky_at(d: vec3<f32>, cell: vec2<f32>) -> vec4<f32> {
  let e = asin(clamp(d.y, -1.0, 1.0));
  let az = atan2(d.x, d.z);
  var col: vec3<f32>;
  if (e >= 0.0) {
    col = mix(HOR, ZEN, smoothstep(0.0, 0.85, e));
    // THE SOUL-STREAM: a faint violet glow where the stars crowd, drifting
    let off = dot(d, STREAM);
    let along = vec2<f32>(dot(d, STREAM_A), dot(d, STREAM_B));
    let crowd = exp(-off * off * 40.0) * (0.5 + 0.5 * dfbm(along * 3.0 + vec2<f32>(off * 6.0) + orbit(T_STREAM, 0.3), 3));
    col += AURORA * 0.09 * band4(crowd);
    // THE SOUL-STARS: single texels of cold white or cyan, crowding in the stream, breathing slowly
    let up = smoothstep(0.015, 0.1, e);
    if (dhash(cell * 0.7071 + 5.3) > 0.984 - 0.07 * crowd) {
      let which = dhash(cell + 2.9);
      let b = dhash(cell + 8.1);
      let breath = 0.75 + 0.25 * sin(spin(T_BREATH + floor(which * 4.0)) + b * TAU);
      col = max(col, select(STAR, SOUL, which > 0.55) * (0.24 + 0.5 * b * b) * breath * up);
    }
    let glint = max(max(bright_at(cell + vec2<f32>(1.0, 0.0)), bright_at(cell - vec2<f32>(1.0, 0.0))), max(bright_at(cell + vec2<f32>(0.0, 1.0)), bright_at(cell - vec2<f32>(0.0, 1.0))));
    col = max(col, STAR * 0.3 * glint * up);
    if (bright_at(cell) > 0.5) { col = max(col, mix(STAR, SOUL, dhash(cell + 1.3)) * 0.8 * up); }
    // THE PALE SOUL-AURORA: curtains hanging from a wandering hem, fine rays, four steps, drifting
    if (e > 0.34 && e < 1.15) {
      let ring = vec2<f32>(cos(az), sin(az));
      let curtain = sin(az * 2.0 + dfbm(ring * (0.8 + 1.6 * e) + orbit(T_AURORA, 0.6), 4) * 4.5 + spin(T_AURORA));
      let hem_e = 0.39 + 0.1 * dnoise(ring * 2.2 + orbit(T_AURORA, 0.4));
      let rise = e - hem_e;
      let body = step(0.0, rise) * exp(-rise * 3.2) * smoothstep(0.3, 0.85, curtain) * (1.0 - smoothstep(0.95, 1.15, e));
      let rays = 0.45 + 0.55 * step(0.5, fract(az / TAU * 120.0 + 1.7 * dnoise(ring * 6.0)));
      let k = band4(body * rays);
      let hem = step(0.0, rise) * step(rise, 0.025) * step(0.3, curtain);
      col += mix(AURORA * 0.32, HEM * 0.42, hem) * k;
    }
  } else {
    // THE SEA OF MIST: swells rolling outward from under the halls to the horizon, banded, a body of slow mist on them
    let q = deck_at(d, 0.015);
    let warp = dfbm(q * 0.22 + orbit(T_MIST, 0.7), 3);
    let swell = 0.5 + 0.5 * sin(length(q) * 1.5 + warp * 2.6 - spin(T_SWELL));
    let crest = smoothstep(0.6, 0.95, swell);
    let body = dfbm(q * 0.8 + vec2<f32>(warp) + orbit(T_MIST, 0.5), 4);
    let near = smoothstep(0.02, 0.16, -e);
    col = mix(DEEP, GLOW, band4(mix(0.35, crest * 0.75 + body * 0.4 - 0.1, near)));
    // soul-light deep in the mist
    let g = dhash(cell * 1.31 + 9.7);
    if (g > 0.9965) { col = max(col, SOUL * 0.32 * (0.6 + 0.4 * sin(spin(T_BREATH) + g * 997.0))); }
  }
  var hz = haze_at(e);
  // THE CAIRNS: black stones stacked, standing out of the mist on the line
  for (var k = 0; k < N_CAIRNS; k++) {
    let s = CAIRN[k];
    let x = abs(wrap_pi(az - s.x));
    if (e < -0.02 || e > s.y || x > s.z * 1.5) { continue; }
    let h = clamp(e / s.y, 0.0, 1.0);
    let course = floor(h * 7.0);
    var wd = s.z * (1.0 - 0.45 * h) * (0.8 + 0.4 * dhash(vec2<f32>(course, s.w)));
    if (h > 0.86) { wd *= (1.0 - h) / 0.14; }   // its capstone, pointed
    if (x < wd) { col = ROCK; hz = haze_far(e); }
  }
  return vec4<f32>(col, hz);
}
