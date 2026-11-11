// @ts-check
// The vista's pixels: one full-screen pass that paints the whole scene from nothing but a seeded noise tile. No game
// data enters it, so it is the project's own art and can stand on the website as well as in the game.
//
// The picture is pixel art by construction. It is drawn at art resolution (vistaLayout.js vistaGrid), every shape is
// tested at the pixel's centre with no smoothing, and the last step snaps each colour to VISTA_PALETTE through a 4x4
// Bayer threshold - the same dither the enhanced skin's ground uses - so gradients step and edges stay hard.
import { FULLSCREEN } from '../intro/introShaders.js';

/** The scene's colours, ramp by ramp. A colour outside this list never reaches the screen. */
export const VISTA_PALETTE = Object.freeze([
  // night, deep to the horizon's glow
  '#030406',
  '#06070c',
  '#0a0c13',
  '#0e121b',
  '#131824',
  '#1a202e',
  '#222a3a',
  '#2c3648',
  '#384458',
  '#4a566c',
  '#5f6c84',
  // violet haze
  '#17141f',
  '#231d30',
  '#322842',
  '#47395a',
  // Masser, the red moon
  '#2a1212',
  '#451a17',
  '#66241c',
  '#8a3424',
  '#ad4a30',
  '#cc6a42',
  '#e4925e',
  '#f4bf8c',
  // Secunda and moonlight
  '#7c8698',
  '#a3acbd',
  '#c9cfdb',
  '#ebeef3',
  // stone
  '#15161a',
  '#1f2026',
  '#2a2b31',
  '#3a3a3f',
  '#4e4c4e',
  '#67635f',
  // lamplight, ember to white heat (brass among it)
  '#2e1a0c',
  '#55300f',
  '#874c14',
  '#b8701e',
  '#c08a3e',
  '#d8962e',
  '#efbe50',
  '#fde58e',
  '#fff7d0',
  // ruby
  '#4e0907',
  '#7a0e09',
  '#b91309',
  '#de3a1c',
  // pine and grass
  '#040706',
  '#08100d',
  '#0e1a15',
  '#16271f',
  '#213628',
  // water
  '#061015',
  '#0a1820',
  '#10232f',
  '#183244',
  '#24465c',
  // fog
  '#2e3644',
  '#424c5c',
  '#5a6374',
  '#7a8292',
  // fireflies
  '#b8d860',
  '#e8f6a0',
]);

const srgbToLinear = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);

/** Oklab of a `#rrggbb` colour - the space the palette match is made in, so a step reads as one step to the eye. */
export function oklab(hex) {
  const [r, g, b] = [1, 3, 5].map((i) => srgbToLinear(parseInt(hex.slice(i, i + 2), 16) / 255));
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

const f = (v) => {
  const s = v.toFixed(5);
  return s.includes('.') ? s : `${s}.0`;
};
const vec3s = (rows) => rows.map((r) => `vec3(${r.map(f).join(', ')})`).join(',\n  ');
const N = VISTA_PALETTE.length;
const PAL_RGB = VISTA_PALETTE.map((h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255));
const PAL_LAB = VISTA_PALETTE.map(oklab);

/** The full-screen triangle the intro's passes already draw with, from the vertex id alone: no buffer to own. */
export const VISTA_VS = FULLSCREEN;

export const VISTA_FS = `#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;

uniform vec2 uRes;
uniform float uTime;
uniform vec2 uPar;
uniform vec4 uDrift;
uniform vec4 uDrift2;
uniform float uShip;
uniform sampler2D uNoise;
uniform float uHz;
uniform vec3 uIsle;
uniform vec3 uMasser;
uniform vec3 uSecunda;
uniform vec3 uHead;
uniform float uShipRow;
uniform vec4 uFg;

out vec4 outColor;

const int NPAL = ${N};
const vec3 PAL_RGB[NPAL] = vec3[NPAL](
  ${vec3s(PAL_RGB)}
);
const vec3 PAL_LAB[NPAL] = vec3[NPAL](
  ${vec3s(PAL_LAB)}
);

#define C(r, g, b) (vec3(r, g, b) / 255.0)
const vec3 K_SKY_TOP = C(5.0, 6.0, 10.0);
const vec3 K_SKY_MID = C(13.0, 17.0, 27.0);
const vec3 K_SKY_LOW = C(27.0, 34.0, 50.0);
const vec3 K_SKY_HZ = C(44.0, 52.0, 72.0);
const vec3 K_VIOLET = C(50.0, 40.0, 66.0);
const vec3 K_MASSER = C(204.0, 106.0, 66.0);
const vec3 K_MASSER_HI = C(244.0, 191.0, 140.0);
const vec3 K_MASSER_LO = C(102.0, 36.0, 28.0);
const vec3 K_SECUNDA = C(201.0, 207.0, 219.0);
const vec3 K_STONE_D = C(25.0, 26.0, 32.0);
const vec3 K_STONE_M = C(38.0, 39.0, 46.0);
const vec3 K_STONE_L = C(64.0, 62.0, 66.0);
const vec3 K_STONE_H = C(104.0, 88.0, 82.0);
const vec3 K_ROOF_D = C(14.0, 18.0, 27.0);
const vec3 K_ROOF_L = C(44.0, 54.0, 72.0);
const vec3 K_LAMP = C(239.0, 190.0, 80.0);
const vec3 K_LAMP_HI = C(253.0, 229.0, 142.0);
const vec3 K_LAMP_LO = C(184.0, 112.0, 30.0);
const vec3 K_EMBER = C(135.0, 76.0, 20.0);
const vec3 K_RUBY = C(185.0, 19.0, 9.0);
const vec3 K_RUBY_HI = C(222.0, 58.0, 28.0);
const vec3 K_RUBY_LO = C(122.0, 14.0, 9.0);
const vec3 K_PINE = C(4.0, 7.0, 6.0);
const vec3 K_PINE_RIM = C(22.0, 39.0, 31.0);
const vec3 K_GROUND = C(8.0, 16.0, 13.0);
const vec3 K_WATER_D = C(6.0, 16.0, 21.0);
const vec3 K_WATER_M = C(16.0, 35.0, 47.0);
const vec3 K_FOG = C(66.0, 76.0, 92.0);
const vec3 K_FOG_D = C(46.0, 54.0, 68.0);
const vec3 K_FOAM = C(90.0, 99.0, 116.0);
const vec3 K_FLY = C(232.0, 246.0, 160.0);
const vec3 K_FLY_D = C(184.0, 216.0, 96.0);
const vec3 K_SAIL = C(103.0, 99.0, 95.0);
const vec3 K_HULL = C(20.0, 14.0, 12.0);

// ── noise ─────────────────────────────────────────────────────────
// One fetch per octave from a 256-texel tile, smoothed across the texel. The octave matrix is whole numbers, so a
// drift that wraps a full tile wraps every octave with it and the sky never jumps.
float tex1(vec2 uv) {
  vec2 i = floor(uv);
  vec2 g = fract(uv);
  g = g * g * (3.0 - 2.0 * g);
  return textureLod(uNoise, (i + g + 0.5) / 256.0, 0.0).r;
}
float tex1g(vec2 uv) {
  vec2 i = floor(uv);
  vec2 g = fract(uv);
  g = g * g * (3.0 - 2.0 * g);
  return textureLod(uNoise, (i + g + 0.5) / 256.0, 0.0).g;
}
const mat2 OCT = mat2(2.0, -1.0, 1.0, 2.0);
float fbm(vec2 uv) {
  float s = 0.0, a = 0.5;
  for (int i = 0; i < 4; i++) {
    s += a * tex1(uv);
    uv = OCT * uv + vec2(17.0, 41.0);
    a *= 0.5;
  }
  return s / 0.9375;
}
float fbm3(vec2 uv) {
  float s = 0.0, a = 0.5;
  for (int i = 0; i < 3; i++) {
    s += a * tex1g(uv);
    uv = OCT * uv + vec2(29.0, 7.0);
    a *= 0.5;
  }
  return s / 0.875;
}
// A ridge line: sharp crests from folded noise, octave on octave.
float ridge(float x, float row) {
  float s = 0.0, a = 0.5, k = 1.0;
  for (int i = 0; i < 5; i++) {
    float n = 1.0 - abs(tex1(vec2(x * k, row + float(i) * 37.0)) * 2.0 - 1.0);
    s += a * n * n;
    k *= 2.0;
    a *= 0.5;
  }
  return s / 0.96875;
}

uint hsh(uvec2 v) {
  v = v * 1664525u + 1013904223u;
  v.x += v.y * 1664525u;
  v.y += v.x * 1664525u;
  v ^= v >> 16u;
  v.x += v.y * 1664525u;
  v.y += v.x * 1664525u;
  v ^= v >> 16u;
  return v.x ^ v.y;
}
float rnd(ivec2 p, int s) {
  return float(hsh(uvec2(p + ivec2(s * 7919, s * 104729)))) * (1.0 / 4294967296.0);
}

float bayer2(vec2 a) { a = floor(a); return fract(a.x * 0.5 + a.y * a.y * 0.75); }
float bayer4(vec2 a) { return bayer2(0.5 * a) * 0.25 + bayer2(a); }

// A blend the pixel way: the pixel takes one colour or the other by the Bayer threshold, never a mix of both.
vec3 dmix(vec3 a, vec3 b, float t, vec2 P) {
  return (t > bayer4(P) + 0.03125) ? b : a;
}
// A stepped level: 0, 1/3, 2/3 or 1, never in between, as a sprite fades.
float steps4(float v) { return floor(clamp(v, 0.0, 0.999) * 4.0) / 3.0; }

// The clock wraps every hour. Every oscillator turns a whole number of times an hour and every scroll crosses a whole
// number of noise tiles, so the wrap lands on the phase it left and nothing on screen jumps.
const float TAU = 6.28318530718;
const float TURN_HOUR = TAU / 3600.0;
const float TILE_HOUR = 256.0 / 3600.0;
float turns(float t, float rate) { return mod(t * (floor(rate / TURN_HOUR + 0.5) * TURN_HOUR), TAU); }
float slide(float t, float rate) { return mod(t * (floor(rate / TILE_HOUR + 0.5) * TILE_HOUR), 256.0); }

// ── the sky ──────────────────────────────────────────────────────
float skyV(vec2 P) { return (P.y - uHz) / uRes.y; }

vec3 skyBase(vec2 P) {
  float v = max(skyV(P), 0.0);
  float span = 1.0 - uHz / uRes.y;
  float k = v / span;
  vec3 c = mix(K_SKY_HZ, K_SKY_LOW, smoothstep(0.0, 0.16, k));
  c = mix(c, K_SKY_MID, smoothstep(0.12, 0.5, k));
  c = mix(c, K_SKY_TOP, smoothstep(0.45, 1.0, k));
  // the horizon's glow: violet away from the castle, a warm breath over it
  float g = exp(-k * 7.0);
  float warm = exp(-abs(P.x - uIsle.x) / (uRes.y * 0.35));
  c += g * (K_VIOLET * 0.16 + C(70.0, 40.0, 24.0) * 0.22 * warm);
  // the moons' haloes
  float dm = length(P - uMasser.xy) / uMasser.z;
  c += K_MASSER_LO * 0.22 * exp(-(dm - 1.0) * 0.9) * step(1.0, dm);
  c += K_MASSER * 0.045 * exp(-(dm - 1.0) * 0.22) * step(1.0, dm);
  float ds = length(P - uSecunda.xy) / uSecunda.z;
  c += K_SECUNDA * 0.07 * exp(-(ds - 1.0) * 0.45) * step(1.0, ds);
  return c;
}

// The galaxy's band: a lane of dust and light rising toward the east, its dark rift down the middle.
float milkyBand(vec2 P, out float rift) {
  float H = uRes.y;
  vec2 u = vec2((P.x - uRes.x * 0.5) / H, skyV(P));
  float slope = 0.42;
  float along = (u.x + u.y * slope) / sqrt(1.0 + slope * slope);
  float d = (u.y - (0.24 + u.x * slope)) / sqrt(1.0 + slope * slope);
  float warp = (fbm3(vec2(along * 9.0, 3.0)) - 0.5) * 0.05;
  d += warp;
  float core = exp(-d * d / (2.0 * 0.07 * 0.07));
  float clump = fbm(vec2(along * 7.0 + 90.0, d * 22.0 + 40.0));
  float riftN = fbm3(vec2(along * 14.0 + 11.0, d * 30.0));
  rift = smoothstep(0.035, 0.0, abs(d - 0.008 + (riftN - 0.5) * 0.03)) * smoothstep(0.35, 0.7, riftN + 0.15);
  float band = core * (0.35 + 0.9 * clump * clump) * (1.0 - 0.75 * rift);
  return band * smoothstep(0.0, 0.14, u.y);
}

vec3 stars(vec2 P, float band) {
  ivec2 ip = ivec2(P);
  float v = skyV(P);
  vec3 c = vec3(0.0);
  float dens = (0.0042 + band * 0.04) * smoothstep(0.015, 0.16, v);
  float h = rnd(ip, 1);
  if (h < dens) {
    float h2 = rnd(ip, 2), h3 = rnd(ip, 3);
    float b = h2 < 0.72 ? 0.2 : (h2 < 0.94 ? 0.42 : 0.72);
    float tw = steps4(0.5 + 0.5 * sin(turns(uTime, 0.6 + h3 * 2.2) + h3 * 40.0));
    b *= (h2 < 0.72) ? 1.0 : (0.55 + 0.45 * tw);
    vec3 tint = h3 < 0.18 ? vec3(0.76, 0.84, 1.0) : (h3 < 0.3 ? vec3(1.0, 0.82, 0.66) : vec3(0.95, 0.94, 0.9));
    c += tint * b;
  }
  // the bright ones, one in a coarse cell, each with a cross that breathes
  vec2 cell = floor(P / 26.0);
  ivec2 ic = ivec2(cell);
  if (rnd(ic, 7) < 0.2 && v > 0.08) {
    vec2 s = cell * 26.0 + vec2(4.0 + floor(rnd(ic, 8) * 18.0), 4.0 + floor(rnd(ic, 9) * 18.0));
    vec2 d = abs(P - s);
    float m = d.x + d.y;
    float pulse = steps4(0.5 + 0.5 * sin(turns(uTime, 0.45 + rnd(ic, 10) * 0.6) + rnd(ic, 11) * 30.0));
    float big = rnd(ic, 12);
    vec3 tint = big < 0.25 ? vec3(0.8, 0.88, 1.0) : vec3(1.0, 0.95, 0.85);
    if (m == 0.0) c = max(c, tint * (0.78 + 0.22 * pulse));
    else if (m == 1.0) c = max(c, tint * (0.3 + 0.32 * pulse));
    else if (big > 0.6 && min(d.x, d.y) == 0.0 && m == 2.0) c = max(c, tint * 0.22 * pulse);
  }
  return c;
}

// A shooting star now and then: a one-pixel line, its head bright, its tail cooling behind it.
vec3 meteors(vec2 P) {
  vec3 c = vec3(0.0);
  float T = 9.0;
  for (int k = 0; k < 2; k++) {
    float slot = floor(uTime / T) - float(k);
    ivec2 is = ivec2(int(slot), 3);
    if (rnd(is, 40) > 0.42) continue;
    float t0 = slot * T + rnd(is, 41) * (T - 2.0);
    float life = 0.55 + 0.6 * rnd(is, 42);
    float age = uTime - t0;
    if (age < 0.0 || age > life) continue;
    float side = rnd(is, 43) < 0.5 ? -1.0 : 1.0;
    float ang = 0.32 + 0.5 * rnd(is, 44);
    vec2 dir = vec2(side * cos(ang), -sin(ang));
    vec2 start = vec2(uRes.x * (0.1 + 0.8 * rnd(is, 45)), uHz + (uRes.y - uHz) * (0.5 + 0.45 * rnd(is, 46)));
    vec2 head = start + dir * uRes.y * 0.7 * age;
    float tail = uRes.y * (0.06 + 0.06 * rnd(is, 47)) * min(1.0, age * 6.0);
    vec2 q = P + 0.5 - head;
    float along, off;
    if (abs(dir.x) >= abs(dir.y)) {
      along = -q.x / dir.x;
      off = (head.y + dir.y * (-along)) - (P.y + 0.5);
    } else {
      along = -q.y / dir.y;
      off = (head.x + dir.x * (-along)) - (P.x + 0.5);
    }
    if (along >= -0.5 && along <= tail && abs(off) < 0.5) {
      float g = 1.0 - clamp(along / tail, 0.0, 1.0);
      float fade = 1.0 - smoothstep(life * 0.55, life, age);
      c += mix(C(160.0, 170.0, 200.0), vec3(1.0, 0.97, 0.88), g) * g * fade;
    }
  }
  return c;
}

// The two moons, each a lit sphere: Masser great and red, Secunda small and silver, both gibbous from the west.
vec3 moon(vec2 P, vec3 m, vec3 base, vec3 hi, vec3 lo, float detail, inout float hit) {
  vec2 d = (P + 0.5 - m.xy) / m.z;
  float r2 = dot(d, d);
  if (r2 > 1.0) return vec3(0.0);
  hit = 1.0;
  vec3 n = vec3(d, sqrt(1.0 - r2));
  vec3 L = normalize(vec3(-0.75, 0.3, 0.55));
  float lit = dot(n, L);
  // maria and craters, painted on the sphere so they bend toward the limb
  vec2 sp = n.xy / (n.z + 0.6) * detail;
  float mar = fbm(sp * 2.2 + vec2(60.0, 13.0));
  float crater = tex1g(sp * 5.0 + 3.0);
  float albedo = 1.0 - 0.38 * smoothstep(0.48, 0.7, mar) - 0.18 * smoothstep(0.62, 0.8, crater);
  float rim = smoothstep(0.8, 1.0, r2);
  float l = clamp(lit * 1.25 + 0.08, 0.0, 1.0) * albedo;
  vec3 c = mix(lo * 0.45, base, smoothstep(0.02, 0.5, l));
  c = mix(c, hi, smoothstep(0.62, 0.95, l));
  c *= 1.0 - 0.25 * rim;
  return c;
}

vec3 clouds(vec2 P, vec3 c) {
  float H = uRes.y;
  float v = skyV(P);
  if (v < 0.02) return c;
  float span = 1.0 - uHz / H;
  float k = v / span;
  // two decks: high cirrus streaks and a low ragged bank over the hills
  float mHi = 1.0 - pow(clamp(abs(k - 0.74) / 0.16, 0.0, 1.0), 2.0);
  float mLo = 1.0 - pow(clamp(abs(k - 0.3) / 0.14, 0.0, 1.0), 2.0);
  if (mHi <= 0.0 && mLo <= 0.0) return c;
  vec2 q = vec2(P.x / H * 3.0, P.y / H * 13.0);
  vec2 toM = normalize(uMasser.xy - P);
  float dM = length(P - uMasser.xy) / uMasser.z;
  float dS = length(P - uSecunda.xy) / uSecunda.z;
  float glowM = exp(-max(dM - 1.0, 0.0) * 0.35);
  float glowS = exp(-max(dS - 1.0, 0.0) * 0.5);
  vec3 outc = c;
  for (int deck = 0; deck < 2; deck++) {
    float m = deck == 0 ? mHi : mLo;
    if (m <= 0.0) continue;
    float drift = deck == 0 ? uDrift.x : uDrift.y;
    vec2 qq = deck == 0 ? q * vec2(0.9, 1.5) + vec2(drift, 20.0) : q * vec2(1.5, 1.0) + vec2(drift, 70.0);
    float dens = fbm(qq) * (0.62 + 0.5 * m);
    float th = deck == 0 ? 0.64 : 0.62;
    if (dens < th - 0.025) continue;
    float toward = fbm(qq + vec2(toM.x * 0.1, toM.y * 0.45)) * (0.62 + 0.5 * m);
    float lit = clamp((dens - toward) * 9.0 + 0.2, 0.0, 1.0);
    float inner = smoothstep(th + 0.03, th + 0.12, dens);
    vec3 body = deck == 0 ? C(22.0, 28.0, 42.0) : C(16.0, 20.0, 30.0);
    vec3 under = deck == 0 ? C(17.0, 21.0, 32.0) : C(11.0, 14.0, 21.0);
    vec3 edge = deck == 0 ? C(66.0, 78.0, 100.0) : C(52.0, 60.0, 78.0);
    float glow = max(glowM, glowS);
    vec3 cc = mix(body, under, inner * (1.0 - lit) * 0.8);
    float rim = step(0.7, lit) * step(dens, th + 0.05 + 0.08 * glow);
    cc = mix(cc, edge, rim * (0.3 + 0.7 * glow));
    cc += (K_MASSER * 0.6 * glowM + K_SECUNDA * 0.25 * glowS) * rim;
    // a solid body; only its outermost pixel is dithered against the sky
    float a = dens >= th ? 1.0 : 0.45;
    outc = dmix(outc, cc, a, P + vec2(float(deck) * 2.0, 1.0));
  }
  return outc;
}

// A flock of bats crossing the sky now and then, wings beating in two frames.
bool batPixel(ivec2 q, int frame) {
  int ax = abs(q.x);
  if (ax > 2 || abs(q.y) > 1) return false;
  if (q.y == 0 && ax <= 1) return true;
  return frame == 0 ? (ax == 2 && q.y == 1) : (ax == 2 && q.y == -1);
}
bool bats(vec2 P) {
  float period = 40.0;
  float slot = floor(uTime / period);
  float ts = uTime - slot * period;
  ivec2 is = ivec2(int(slot), 9);
  if (rnd(is, 50) > 0.6) return false;
  float dur = 14.0 + 6.0 * rnd(is, 51);
  if (ts > dur) return false;
  float dir = rnd(is, 52) < 0.5 ? -1.0 : 1.0;
  float y0 = uHz + (uRes.y - uHz) * (0.3 + 0.45 * rnd(is, 53));
  for (int i = 0; i < 5; i++) {
    float fi = float(i);
    if (fi > 2.0 + 3.0 * rnd(is, 54)) break;
    float x = (dir > 0.0 ? -12.0 : uRes.x + 12.0) + dir * (ts - fi * 0.45) * (uRes.x + 24.0) / dur;
    float y = y0 + sin(ts * 2.1 + fi * 1.9) * 4.0 + fi * 3.0 - fi * fi * 0.6;
    ivec2 q = ivec2(P - floor(vec2(x, y)));
    int frame = int(mod(floor(uTime * 7.0 + fi * 0.5), 2.0));
    if (batPixel(q, frame)) return true;
  }
  return false;
}

// ── the mountains ────────────────────────────────────────────────
float valley(float x, float lo, float edge) {
  float u = abs((x - uRes.x * 0.5) / uRes.y);
  return mix(lo, 1.0, smoothstep(0.03, edge, u));
}
float farHeight(float x) {
  float H = uRes.y;
  return H * (0.04 + 0.17 * ridge(x / H * 2.3 + 11.0, 31.0)) * valley(x, 0.5, 0.42);
}
float midHeight(float x) {
  float H = uRes.y;
  return H * (0.018 + 0.1 * ridge(x / H * 3.7 + 70.0, 113.0)) * valley(x, 0.3, 0.5);
}

// The ranges and the valley fog at their feet, laid over whatever stands behind them.
vec3 mountains(vec2 P, vec3 c, vec2 par) {
  float H = uRes.y;
  float xf = P.x + floor(par.x * 0.01 + 0.5);
  float xm = P.x + floor(par.x * 0.016 + 0.5);
  float hF = farHeight(xf);
  float y = P.y - uHz;
  float toward = sign(uMasser.x - xf);
  if (y < hF) {
    // lit unless a crest between this pixel and the moon stands above the moon's line
    float shade = 0.0;
    for (int i = 1; i <= 6; i++) {
      float sx = float(i) * 4.0;
      if (farHeight(xf + toward * sx) - y > sx * 0.62) { shade = 1.0; break; }
    }
    float crest = hF - y;
    float slope = farHeight(xf + 1.0) - farHeight(xf - 1.0);
    float face = clamp(-slope * toward * 0.9, 0.0, 1.0);
    float lit = (1.0 - shade) * (0.55 + 0.45 * face);
    float snowLine = H * 0.115 + (tex1(vec2(xf * 0.08, 5.0)) - 0.5) * H * 0.05;
    vec3 col = mix(C(14.0, 18.0, 27.0), C(30.0, 37.0, 52.0), lit);
    if (y > snowLine) {
      vec3 snow = mix(C(44.0, 52.0, 70.0), C(116.0, 128.0, 150.0), lit);
      float gully = step(0.62, tex1(vec2(xf * 0.35, y * 0.22 + 60.0)));
      col = mix(snow, col, gully * 0.7 * (1.0 - smoothstep(0.0, 6.0, y - snowLine)));
    }
    if (crest < 1.0 && lit > 0.3) col = mix(col, C(140.0, 150.0, 170.0), 0.35);
    float haze = 0.45 * (1.0 - smoothstep(0.0, H * 0.12, y));
    col = mix(col, K_SKY_HZ * 0.9, 0.22 + haze);
    c = col;
  }
  float hM = midHeight(xm);
  if (y < hM) {
    float shade = 0.0;
    for (int i = 1; i <= 4; i++) {
      float sx = float(i) * 3.0;
      if (midHeight(xm + toward * sx) - y > sx * 0.62) { shade = 1.0; break; }
    }
    float slope = midHeight(xm + 1.0) - midHeight(xm - 1.0);
    float face = clamp(-slope * toward * 0.8, 0.0, 1.0);
    float lit = (1.0 - shade) * (0.4 + 0.6 * face);
    vec3 col = mix(C(9.0, 12.0, 18.0), C(22.0, 28.0, 40.0), lit);
    float crest = hM - y;
    if (crest < 1.5 && lit > 0.5) col = C(40.0, 48.0, 64.0);
    // the tree line, stippled along the lower slopes
    if (y < hM * 0.5 && rnd(ivec2(P), 60) < 0.18) col *= 0.75;
    float haze = 0.35 * (1.0 - smoothstep(0.0, H * 0.06, y));
    col = mix(col, K_SKY_HZ * 0.75, 0.1 + haze);
    c = col;
  }
  // valley fog pooled at the ranges' feet
  float fy = y / (H * 0.07);
  if (fy > -0.2 && fy < 1.0) {
    float n = fbm3(vec2(P.x / H * 3.0 + uDrift.z, P.y / H * 26.0 + 9.0));
    float a = (1.0 - fy) * smoothstep(0.5, 0.72, n) * 0.6;
    vec3 fogc = mix(K_FOG_D, K_FOG, 0.4) + C(60.0, 34.0, 20.0) * 0.5 * exp(-abs(P.x - uIsle.x) / (H * 0.3));
    c = mix(c, fogc, a * 0.75);
  }
  return c;
}

// The ranges as the bay mirrors them: flat silhouettes, hazed toward the horizon. The swell and the dark of the water
// would hide the shading, and a second copy of the shadow walk would double the program the driver compiles.
vec3 mountainsMirrored(vec2 P, vec3 c, vec2 par) {
  float H = uRes.y;
  float y = P.y - uHz;
  float xf = P.x + floor(par.x * 0.01 + 0.5);
  float xm = P.x + floor(par.x * 0.016 + 0.5);
  if (y < farHeight(xf)) {
    vec3 col = y > H * 0.115 ? C(60.0, 70.0, 92.0) : C(22.0, 28.0, 40.0);
    c = mix(col, K_SKY_HZ * 0.9, 0.22 + 0.45 * (1.0 - smoothstep(0.0, H * 0.12, y))) * 0.7;
  }
  if (y < midHeight(xm)) c = mix(C(12.0, 15.0, 22.0), K_SKY_HZ * 0.75, 0.1 + 0.35 * (1.0 - smoothstep(0.0, H * 0.06, y))) * 0.7;
  return c;
}

// ── the island and its castle ────────────────────────────────────
float isleHalf(float y) {
  float t = clamp((y - uIsle.y) / max(1.0, uIsle.z - uIsle.y), 0.0, 1.0);
  return mix(44.0, 30.0, pow(t, 0.8));
}

// Window state: each lit or dark for a minute or so, its own minute, so the castle's life is never in step.
float windowLight(ivec2 id) {
  float h = rnd(id, 70);
  float epoch = floor((uTime + h * 500.0) / (50.0 + h * 40.0));
  if (rnd(id + ivec2(int(epoch), 0), 71) > 0.68) return 0.0;
  float flick = steps4(0.75 + 0.25 * sin(turns(uTime, 2.0 + h * 5.0) + h * 20.0) + (tex1(vec2(slide(uTime, 3.0), h * 200.0)) - 0.5) * 0.3);
  return 0.72 + 0.28 * flick;
}

// The castle sprite, in whole pixels from the middle of its foot: a curtain wall, two round towers, a keep with a
// turret and a chimney, a ruby banner on the spire, a lit gate between two torches. Returns emission in .w.
bool castle(ivec2 q, out vec4 o) {
  int x = q.x, y = q.y, ax = abs(x);
  float tq = floor(uTime * 8.0) / 8.0;
  o = vec4(0.0);
  if (y < 0 || y > 66 || ax > 34) return false;
  // the banner, flying east from the spire
  if (x >= 1 && x <= 9 && y >= 56 && y <= 64) {
    float fx = float(x);
    int wave = int(floor(sin(fx * 0.85 - turns(tq, 7.0)) * 1.2 * fx / 9.0 + 0.5));
    int yy = y - wave;
    int rows = x <= 4 ? 3 : (x <= 7 ? 2 : 1);
    if (yy <= 61 && yy > 61 - rows) {
      vec3 c = yy == 61 ? K_RUBY_HI : (yy == 61 - rows + 1 && rows > 1 ? K_RUBY_LO : K_RUBY);
      o = vec4(c, 0.0);
      return true;
    }
  }
  if (x == 0 && y >= 55 && y < 63) { o = vec4(K_STONE_L, 0.0); return true; }
  // the keep's roof, its chimney and the turret's
  if (y >= 40 && y < 55) {
    int hw = int(floor(8.5 - float(y - 40) * 0.6));
    if (ax <= hw) {
      vec3 c = x <= -hw + 1 ? K_ROOF_L : (x >= hw - 1 ? K_ROOF_D * 0.8 : K_ROOF_D);
      if ((y - 40) % 3 == 0 && ax < hw) c *= 1.18;
      o = vec4(c, 0.0);
      return true;
    }
  }
  if (x >= -5 && x <= -4 && y >= 44 && y < 50) { o = vec4(x == -5 ? K_STONE_L : K_STONE_M, 0.0); return true; }
  // the keep
  if (ax <= 8 && y >= 37 && y < 40) {
    bool corbel = y == 37 ? ((x + 40) % 2 == 0) : true;
    if (corbel) { o = vec4(x <= -7 ? K_STONE_H : K_STONE_M, 0.0); return true; }
  }
  if (ax <= 7 && y < 37) {
    // the gate: an arch of light from the hall, a portcullis across it, a torch either side
    if (ax <= 2 && y < 6 && !(ax == 2 && y == 5)) {
      float flick = 0.85 + 0.15 * steps4(0.5 + 0.5 * sin(turns(uTime, 9.0) + tex1(vec2(slide(uTime, 4.0), 3.0)) * 6.0));
      vec3 g = mix(K_EMBER, K_LAMP_LO, flick);
      if ((x + 2) % 2 == 0 && y > 0) g *= 0.5;
      if (y == 5 || ax == 2) g = mix(g, K_LAMP, 0.4);
      o = vec4(g, 0.85);
      return true;
    }
    if (ax == 4 && y >= 4 && y <= 6) {
      if (y == 4) { o = vec4(C(10.0, 9.0, 8.0), 0.0); return true; }
      float f = steps4(0.5 + 0.5 * sin(turns(uTime, 13.0) + float(x) * 3.0) + (tex1(vec2(slide(uTime, 6.0), float(x) * 9.0 + 50.0)) - 0.5));
      if (y == 6 && f < 0.4) { o = vec4(K_STONE_M, 0.0); return true; }
      o = vec4(mix(K_LAMP_LO, K_LAMP_HI, y == 5 ? f : f * 0.5), 1.0);
      return true;
    }
    vec3 c = x <= -6 ? (x == -7 ? K_STONE_H : K_STONE_L) : (x >= 6 ? K_STONE_D * 0.8 : K_STONE_D);
    // torchlight warming the stone about the gate
    float tg = exp(-length(vec2(float(ax) - 3.0, float(y) - 4.0)) / 3.5);
    c += K_EMBER * 0.5 * tg;
    if (x > -6 && x < 6 && rnd(q, 72) < 0.1) c = K_STONE_M;
    // windows: three columns, four storeys
    if ((x == -4 || x == 0 || x == 4) && y >= 10 && y < 36) {
      int row = (y - 10) % 7;
      if (row < 2) {
        float l = windowLight(ivec2(x, (y - 10) / 7));
        c = l > 0.0 ? mix(K_LAMP_LO, K_LAMP, l) : C(8.0, 9.0, 13.0);
        if (l > 0.0 && row == 1) c = mix(K_LAMP, K_LAMP_HI, l - 0.6);
        o = vec4(c, l);
        return true;
      }
    }
    o = vec4(c, 0.0);
    return true;
  }
  // the turret on the keep's east shoulder
  if (x >= 8 && x <= 12) {
    if (y >= 32 && y < 40) {
      int hw = int(floor(3.5 - float(y - 32) * 0.5));
      if (abs(x - 10) <= hw) { o = vec4(x - 10 <= -hw + 0 ? K_ROOF_L : K_ROOF_D, 0.0); return true; }
    }
    if (y < 32) {
      vec3 c = x == 8 ? K_STONE_M : K_STONE_D;
      if (x == 10 && y >= 22 && y < 24) {
        float l = windowLight(ivec2(10, 9));
        o = vec4(l > 0.0 ? mix(K_LAMP_LO, K_LAMP, l) : C(8.0, 9.0, 13.0), l);
        return true;
      }
      o = vec4(c, 0.0);
      return true;
    }
  }
  // the round towers, their cones overhanging a pixel
  for (int side = -1; side <= 1; side += 2) {
    int lx = x - side * 24;
    if (abs(lx) > 6) continue;
    if (y >= 26 && y < 38) {
      int hw = int(floor(5.5 - float(y - 26) * 0.47));
      if (abs(lx) <= hw) {
        vec3 c = lx <= -hw + 1 ? K_ROOF_L : K_ROOF_D;
        if (lx >= hw - 1) c *= 0.75;
        o = vec4(c, 0.0);
        return true;
      }
    }
    if (y >= 23 && y < 26 && abs(lx) <= 5) { o = vec4(lx <= -4 ? K_STONE_L : K_STONE_M, 0.0); return true; }
    if (y < 23 && abs(lx) <= 4) {
      // a cylinder lit from the west: three tones across it
      vec3 c = lx <= -3 ? K_STONE_L : (lx <= 0 ? K_STONE_M : K_STONE_D);
      if (lx == -4) c = K_STONE_H;
      if (lx == 0 && (y == 8 || y == 9 || y == 16 || y == 17)) {
        float l = windowLight(ivec2(side * 24, y / 8));
        o = vec4(l > 0.0 ? mix(K_LAMP_LO, K_LAMP, l) : C(8.0, 9.0, 13.0), l);
        return true;
      }
      o = vec4(c, 0.0);
      return true;
    }
  }
  // the curtain wall: crenels, arrow slits, the gate and its torches
  if (ax <= 26 && y < 13) {
    if (y >= 10) {
      bool merlon = ((x + 26) % 4) < 2;
      if (!merlon || y == 12) return false;
      o = vec4(y == 11 ? K_STONE_L : K_STONE_M, 0.0);
      return true;
    }
    vec3 c = (x + 26) % 6 == 0 ? K_STONE_D * 0.85 : K_STONE_M;
    if (y == 9) c = K_STONE_L;
    if (rnd(q, 73) < 0.12) c = K_STONE_D;
    if ((ax == 13 || ax == 19) && (y == 5 || y == 6)) c = C(6.0, 7.0, 10.0);
    // a lit loophole or two along the wall walk
    if ((ax == 16) && (y == 5 || y == 6)) {
      float l = windowLight(ivec2(x, 40));
      if (l > 0.0) { o = vec4(mix(K_LAMP_LO, K_LAMP, l), l); return true; }
    }
    o = vec4(c, 0.0);
    return true;
  }
  return false;
}

// A timber landing on the island's west foot, a lantern on its last post.
bool dock(vec2 P, out vec4 o) {
  o = vec4(0.0);
  float x0 = uIsle.x - isleHalf(uIsle.y) - 2.0;
  float dx = P.x - x0;
  float y = P.y - uIsle.y;
  if (dx > 0.0 || dx < -16.0 || y < 0.0 || y > 8.0) return false;
  if (y == 1.0) { o = vec4((int(dx) & 1) == 0 ? C(52.0, 38.0, 28.0) : C(40.0, 29.0, 22.0), 0.0); return true; }
  if (y == 0.0 && (int(-dx) % 5 == 1)) { o = vec4(C(26.0, 19.0, 15.0), 0.0); return true; }
  if (dx == -15.0 && y >= 2.0 && y <= 5.0) { o = vec4(C(30.0, 22.0, 16.0), 0.0); return true; }
  if (dx == -15.0 && y == 6.0) {
    float f = steps4(0.7 + 0.3 * sin(turns(uTime, 4.0) + tex1(vec2(slide(uTime, 2.0), 90.0)) * 4.0));
    o = vec4(mix(K_LAMP_LO, K_LAMP_HI, f), 1.0);
    return true;
  }
  if (dx == -15.0 && y == 7.0) { o = vec4(C(30.0, 22.0, 16.0), 0.0); return true; }
  return false;
}

// The rock the castle stands on, from the waterline to its crown, lit from the west, with the castle on top.
bool island(vec2 P, out vec4 o) {
  o = vec4(0.0);
  float dx = P.x - uIsle.x;
  if (P.y < uIsle.y || dx > 52.0 || dx < -70.0) return false;
  if (dx < -isleHalf(uIsle.y) - 4.0) return dock(P, o);
  if (P.y < uIsle.z) {
    float hw = isleHalf(P.y);
    float jl = floor((tex1(vec2(P.y * 0.45, 12.0)) - 0.5) * 7.0);
    float jr = floor((tex1(vec2(P.y * 0.45, 44.0)) - 0.5) * 7.0);
    if (dx < -hw + jl || dx > hw + jr) return false;
    float fromLeft = dx - (-hw + jl);
    float strata = fract((P.y + floor(tex1(vec2(P.x * 0.2, 77.0)) * 4.0)) / 5.0);
    vec3 c = K_STONE_D;
    if (fromLeft < 2.0) c = K_STONE_H;
    else if (fromLeft < 5.0 + tex1(vec2(P.y * 0.5, 3.0)) * 6.0) c = K_STONE_L;
    else if (dx > hw + jr - 3.0) c = K_STONE_D * 0.7;
    if (strata < 0.2) c *= 0.72;
    if (P.y > uIsle.z - 4.0 && rnd(ivec2(P), 74) < 0.45) c = mix(c, K_PINE_RIM, 0.7);
    // wet rock where the sea breaks
    if (P.y < uIsle.y + 2.0) c = mix(c, K_WATER_M, 0.5);
    // the castle's glow on the rock under its gate
    float gg = exp(-length(vec2(dx, (P.y - uIsle.z) * 1.6)) / 9.0);
    c += K_LAMP_LO * 0.35 * gg;
    o = vec4(c, 0.0);
    return true;
  }
  // the crown: a little soil and scrub, then the castle
  float y = P.y - uIsle.z;
  if (castle(ivec2(int(floor(dx)), int(y) - 1), o)) return true;
  float mound = 1.0 + floor(tex1(vec2(P.x * 0.18, 21.0)) * 3.0);
  if (abs(dx) <= 33.0 - y && y < mound) {
    o = vec4(rnd(ivec2(P), 75) < 0.5 ? K_PINE_RIM : K_GROUND, 0.0);
    return true;
  }
  return dock(P, o);
}

// The keep's chimney smoke, leaning east on the wind and thinning as it climbs.
float smoke(vec2 P, out float side) {
  float dx = P.x - uIsle.x;
  float h = P.y - uIsle.z - 50.0;
  side = 0.0;
  if (h < 0.0 || h > 70.0) return 0.0;
  float cx = -4.5 + h * 0.55 + sin(h * 0.11 - turns(uTime, 0.7)) * 2.2;
  float w = 1.2 + h * 0.2;
  float d = (dx - cx) / w;
  if (abs(d) > 1.8) return 0.0;
  side = d;
  float n = tex1(vec2(dx * 0.18, P.y * 0.16 - uDrift2.x));
  float a = (1.0 - smoothstep(0.5, 1.6, abs(d))) * smoothstep(0.3, 0.6, n) * (1.0 - h / 70.0);
  return a * 0.6;
}

// ── the headland and its lighthouse ──────────────────────────────
float headTop(float x) {
  float lx = uHead.x;
  float reach = lx + uRes.y * 0.12;
  float full = uHead.z - uHead.y;
  float rise = 1.0 - smoothstep(lx + 6.0, reach, x);
  float jag = floor((tex1(vec2(x * 0.3, 88.0)) - 0.5) * 4.0);
  return uHead.y + floor(full * rise + jag * rise);
}

bool lighthouse(ivec2 q, out vec4 o) {
  int x = q.x, y = q.y, ax = abs(x);
  o = vec4(0.0);
  if (y < 0 || y > 40 || ax > 4) return false;
  float pulse = 0.85 + 0.15 * steps4(0.5 + 0.5 * sin(turns(uTime, 2.4)));
  if (y == 40 && x == 0) { o = vec4(K_STONE_L, 0.0); return true; }
  if (y >= 36) {
    int hw = 3 - (y - 36);
    if (ax <= hw) { o = vec4(x <= -hw + 0 ? K_ROOF_L : K_ROOF_D, 0.0); return true; }
    return false;
  }
  if (y >= 32) {
    if (ax == 2) { o = vec4(K_STONE_D, 0.0); return true; }
    if (ax < 2) { o = vec4(mix(K_LAMP, K_LAMP_HI, ax == 0 ? pulse : 0.3), 1.0); return true; }
    return false;
  }
  if (y >= 30) {
    if (ax <= 4 && (y == 30 || (x + 8) % 2 == 0)) { o = vec4(y == 30 ? K_STONE_M : K_STONE_D, 0.0); return true; }
    return false;
  }
  int hw = y < 14 ? 3 : 2;
  if (ax > hw) return false;
  vec3 c = x == -hw ? K_STONE_H : (x < 0 ? K_STONE_L : (x == hw ? K_STONE_D * 0.8 : K_STONE_M));
  if ((y / 5) % 2 == 1) c *= 0.82;
  if (x == 0 && (y == 12 || y == 22)) { o = vec4(mix(K_LAMP_LO, K_LAMP, 0.6), 0.7); return true; }
  if (ax <= 1 && y < 3 && x == 0) { o = vec4(K_EMBER, 0.6); return true; }
  o = vec4(c, 0.0);
  return true;
}

bool headland(vec2 P, out vec4 o) {
  o = vec4(0.0);
  float reach = uHead.x + uRes.y * 0.12;
  if (P.y < uHead.y || P.x > reach + 3.0) return false;
  float top = headTop(P.x);
  if (P.y < top) {
    vec3 c = K_GROUND;
    if (P.y >= top - 1.0) c = K_PINE_RIM;
    else if (rnd(ivec2(P), 80) < 0.18) c = K_STONE_M;
    if (P.y < uHead.y + 2.0) c = mix(c, K_WATER_M, 0.45);
    o = vec4(c, 0.0);
    return true;
  }
  ivec2 q = ivec2(P - vec2(uHead.x, uHead.z));
  return lighthouse(q, o);
}

// The lighthouse's beam: a wedge of light turning on the tower, foreshortened as it swings, a flash when it faces us.
vec3 beam(vec2 P, float fogDensity) {
  vec2 L = vec2(uHead.x, uHead.z + 34.0);
  float th = turns(uTime, TAU / 18.0);
  float s = sin(th), cz = cos(th);
  vec2 d = P + 0.5 - L;
  vec3 c = vec3(0.0);
  float r = length(d);
  c += K_LAMP * 0.5 * exp(-r / 3.5) * step(1.5, r);
  c += K_LAMP_HI * 0.9 * exp(-r / 9.0) * smoothstep(0.86, 1.0, cz);
  float dx = d.x * sign(s);
  if (dx > 2.0) {
    float len = uRes.y * 1.1 * abs(s);
    float spread = 0.05 * dx + 1.0;
    if (abs(d.y + dx * 0.012) < spread && dx < len) {
      float k = (1.0 - abs(d.y) / spread) * (1.0 - dx / len);
      c += mix(K_LAMP, K_LAMP_HI, 0.3) * k * (0.22 + 0.4 * fogDensity) * (0.35 + 0.65 * abs(s));
    }
  }
  return c;
}

// ── the ship ─────────────────────────────────────────────────────
bool ship(vec2 P, out vec4 o) {
  o = vec4(0.0);
  float sx = floor(mix(-30.0, uRes.x + 30.0, uShip));
  float bob = steps4(0.5 + 0.5 * sin(turns(uTime, 1.3))) > 0.5 ? 1.0 : 0.0;
  ivec2 q = ivec2(P - vec2(sx, uShipRow + bob));
  int x = q.x, y = q.y;
  if (y < 0 || y > 16 || x < -9 || x > 10) return false;
  // hull, its bow rising east
  if (y == 0 && x >= -5 && x <= 6) { o = vec4(K_HULL, 0.0); return true; }
  if (y == 1 && x >= -7 && x <= 8) { o = vec4(K_HULL * 1.2, 0.0); return true; }
  if (y == 2 && x >= -8 && x <= 9) { o = vec4(x == -8 ? K_STONE_M : C(40.0, 28.0, 20.0), 0.0); return true; }
  if (y == 3 && ((x >= -8 && x <= -5) || x == 9)) { o = vec4(C(34.0, 24.0, 18.0), 0.0); return true; }
  if (y == 4 && x >= -8 && x <= -6) { o = vec4(C(30.0, 22.0, 16.0), 0.0); return true; }
  // the stern lantern
  if (x == -8 && y == 5) {
    float f = steps4(0.6 + 0.4 * sin(turns(uTime, 5.0)));
    o = vec4(mix(K_LAMP_LO, K_LAMP, f), 1.0);
    return true;
  }
  // the mast, the sail bellied by the wind, a pennant at the top
  if (x == 1 && y >= 3 && y <= 15) { o = vec4(C(30.0, 22.0, 16.0), 0.0); return true; }
  if (y == 15 && x >= 2 && x <= 4) { o = vec4(K_RUBY, 0.0); return true; }
  if (y >= 6 && y <= 13) {
    int belly = (y >= 8 && y <= 11) ? 1 : 0;
    if (x >= -3 && x <= 5 + belly && x != 1) {
      vec3 c = x <= -2 ? K_SAIL * 1.25 : (x >= 4 ? K_SAIL * 0.7 : K_SAIL);
      if (y == 6 || y == 13) c = C(30.0, 22.0, 16.0);
      o = vec4(c, 0.0);
      return true;
    }
  }
  return false;
}

// ── the water ────────────────────────────────────────────────────
// The bay mirrors what stands on it - the headland, the island, the ship, the hills and sky - each about its own
// waterline, rows sliding sideways as the swell passes. Lamps stay bright in the mirror and break into streaks.
vec3 water(vec2 P, vec2 par) {
  float H = uRes.y;
  float depth = clamp((uHz - P.y) / uHz, 0.0, 1.0);
  float tq = floor(uTime * 8.0) / 8.0;
  float row = P.y;
  float swell = sin(row * (1.25 - depth * 0.7) + turns(tq, 2.3)) + (tex1(vec2(row * 0.4, uDrift2.y)) - 0.5) * 1.6;
  float wob = floor(swell * (0.4 + depth * 2.4) + 0.5);
  vec3 refl;
  vec4 o;
  float emit = 0.0;
  vec2 Ph = P + vec2(floor(par.x * 0.032 + 0.5), 0.0);
  vec2 Pi = P + vec2(floor(par.x * 0.026 + 0.5), 0.0);
  vec2 Pp = P + vec2(floor(par.x * 0.02 + 0.5), 0.0);
  if (P.y < uHead.y && headland(vec2(Ph.x + wob, 2.0 * uHead.y - P.y - 1.0), o)) {
    refl = o.rgb; emit = o.w;
  } else if (P.y < uIsle.y && island(vec2(Pi.x + wob, 2.0 * uIsle.y - P.y - 1.0), o)) {
    refl = o.rgb; emit = o.w;
  } else if (P.y < uShipRow && ship(vec2(Pp.x + wob, 2.0 * uShipRow - P.y - 1.0), o)) {
    refl = o.rgb; emit = o.w;
  } else {
    vec2 R = vec2(P.x + wob, 2.0 * uHz - P.y - 1.0);
    vec2 Rs = R + vec2(floor(par.x * 0.006 + 0.5), 0.0);
    refl = mountainsMirrored(R, skyBase(Rs), par);
  }
  float keep = mix(0.62, 0.38, depth);
  vec3 c = mix(K_WATER_D, K_WATER_M, (1.0 - depth) * 0.5);
  c = c * (1.0 - keep) + refl * keep;
  if (emit > 0.0) c = mix(c, refl, emit * 0.85);
  // the moon roads: dashes of light that break and remake on the swell
  vec2 Ps = P + vec2(floor(par.x * 0.006 + 0.5), 0.0);
  float tg = floor(uTime * 6.0);
  for (int m = 0; m < 2; m++) {
    vec3 mo = m == 0 ? uMasser : uSecunda;
    float w = mo.z * (m == 0 ? 0.45 + depth * 1.9 : 0.6 + depth * 1.4);
    float dxm = Ps.x - mo.x;
    if (abs(dxm) > w * 2.2) continue;
    float seg = 2.0 + floor(depth * 4.0);
    float shift = floor(rnd(ivec2(int(row), m), int(tg)) * seg * 4.0);
    float g = rnd(ivec2(int(floor((Ps.x + shift) / seg)), int(row) + m * 997), int(tg) + 3);
    float p = exp(-dxm * dxm / (w * w) * 1.8) * (m == 0 ? 0.92 : 0.38);
    vec3 road = m == 0 ? mix(K_MASSER_LO, K_MASSER, exp(-abs(dxm) / w * 1.5)) : K_SECUNDA * 0.55;
    if (m == 0 && abs(dxm) < w * 0.35 && g < p * 0.5) road = K_MASSER_HI;
    c += (m == 0 ? K_MASSER_LO : K_SECUNDA * 0.3) * 0.18 * exp(-dxm * dxm / (w * w));
    if (g < p) c = mix(c, road, 0.85);
  }
  // starlight caught on ripple crests, thicker toward the horizon
  float tw = floor(uTime * 2.0);
  float seg2 = 2.0 + floor(depth * 5.0);
  if (rnd(ivec2(int(floor((P.x + uDrift.w * 40.0) / seg2)), int(row)), int(tw) + 9) < 0.035 * (1.0 - depth * 0.6))
    c = mix(c, C(56.0, 68.0, 88.0), 0.7);
  // foam where the sea meets the island's foot and the headland's
  float near = abs(P.x + floor(par.x * 0.026 + 0.5) - uIsle.x);
  if (P.y < uIsle.y && P.y >= uIsle.y - 2.0 && near < isleHalf(uIsle.y) + 3.0 && rnd(ivec2(P), int(floor(uTime * 4.0))) < 0.4)
    c = mix(c, K_FOAM, 0.8);
  if (P.y < uHead.y && P.y >= uHead.y - 2.0 && Ph.x < uHead.x + uRes.y * 0.12 + 2.0 && rnd(ivec2(P) + 3, int(floor(uTime * 4.0))) < 0.35)
    c = mix(c, K_FOAM, 0.75);
  return c;
}

// ── the foreground ───────────────────────────────────────────────
float fgLeftTop(float x) {
  float reach = uFg.x;
  if (x > reach) return -1.0;
  float k = 1.0 - smoothstep(0.0, reach, x);
  return floor(uFg.y * pow(k, 0.7) + (tex1(vec2(x * 0.25, 140.0)) - 0.5) * 3.0);
}
float fgRightTop(float x) {
  float reach = uFg.z;
  float from = uRes.x - 1.0 - x;
  if (from > reach) return -1.0;
  float k = 1.0 - smoothstep(0.0, reach, from);
  return floor(uFg.w * pow(k, 0.7) + (tex1(vec2(x * 0.25, 160.0)) - 0.5) * 3.0);
}

// A pine: a one-pixel trunk and five drooping tiers, its crown swaying further than its foot.
bool pine(vec2 q, float h, float sway) {
  if (q.y < 0.0 || q.y > h) return false;
  float f = q.y / h;
  float dx = q.x - floor(sway * f * f + 0.5);
  if (q.y < h * 0.1) return dx == 0.0;
  float tier = fract(f * 5.0 + 0.1);
  float w = (1.0 - f) * h * 0.3 * (1.0 - 0.5 * tier) + 0.5;
  return abs(dx) <= floor(w);
}

bool trees(vec2 P, float side) {
  float tq = floor(uTime * 8.0) / 8.0;
  float sp = 7.0;
  float slot0 = floor((side < 0.0 ? P.x : uRes.x - P.x) / sp);
  for (int j = -2; j <= 2; j++) {
    float slot = slot0 + float(j);
    if (slot < 0.0) continue;
    ivec2 is = ivec2(int(slot), side < 0.0 ? 1 : 2);
    if (rnd(is, 90) > (side < 0.0 ? 0.9 : 0.62)) continue;
    float off = slot * sp + floor(rnd(is, 91) * 6.0);
    float x0 = side < 0.0 ? off : uRes.x - 1.0 - off;
    float top = side < 0.0 ? fgLeftTop(x0) : fgRightTop(x0);
    if (top < 2.0) continue;
    float reach = side < 0.0 ? uFg.x : uFg.z;
    float grow = 1.0 - off / reach;
    float h = floor(mix(16.0, 58.0, rnd(is, 92)) * (0.4 + 0.85 * grow * grow) * uRes.y / 300.0);
    float sway = sin(turns(tq, 1.1) + x0 * 0.21) * 1.4 + sin(turns(tq, 0.37) - x0 * 0.05) * 0.8;
    if (pine(vec2(P.x - x0, P.y - top + 1.0), h, sway)) return true;
  }
  return false;
}

// The near shore: two dark banks framing the bay, pines and grass on them, lit at the edge by the moons.
bool foreground(vec2 P, out vec3 c) {
  c = K_PINE;
  float tl = fgLeftTop(P.x);
  float tr = fgRightTop(P.x);
  float top = max(tl, tr);
  if (P.y < top) {
    c = P.y >= top - 1.0 ? K_PINE_RIM * 0.8 : K_PINE;
    if (P.y < top - 1.0 && rnd(ivec2(P), 95) < 0.08) c = K_GROUND;
    return true;
  }
  // grass blades on the banks' crowns, combed by the gusts
  if (top >= 0.0 && P.y < top + 4.0) {
    float tq = floor(uTime * 8.0) / 8.0;
    float k = P.y - top;
    float lean = floor((sin(turns(tq, 1.7) - P.x * 0.08) * 0.5 + 0.5) * 1.99) * step(1.0, k);
    float xb = P.x - lean;
    float bh = floor(rnd(ivec2(int(xb), 7), 96) * 4.5);
    if (k < bh) { c = k >= bh - 1.0 ? K_PINE_RIM : K_GROUND; return true; }
  }
  float side = tl >= 0.0 ? -1.0 : (tr >= 0.0 ? 1.0 : 0.0);
  if (side == 0.0) {
    // a tree can lean past its bank's reach
    if (P.x < uFg.x + 12.0) side = -1.0;
    else if (P.x > uRes.x - uFg.z - 12.0) side = 1.0;
    else return false;
  }
  if (trees(P, side)) {
    bool rim = !trees(P + vec2(sign(uMasser.x - P.x), 0.0), side);
    c = rim ? mix(K_PINE_RIM, K_MASSER_LO, 0.25) : K_PINE;
    return true;
  }
  return false;
}

vec3 fireflies(vec2 P) {
  vec3 add = vec3(0.0);
  for (int i = 0; i < 14; i++) {
    ivec2 id = ivec2(i, 77);
    float hx = rnd(id, 1), hy = rnd(id, 2), hp = rnd(id, 3);
    float onLeft = hx < 0.65 ? 1.0 : 0.0;
    float bx = onLeft > 0.5 ? hx / 0.65 * uFg.x : uRes.x - (hx - 0.65) / 0.35 * uFg.z;
    float by = (onLeft > 0.5 ? uFg.y : uFg.w) * (0.3 + 1.2 * hy) + 4.0;
    vec2 pos = floor(vec2(
      bx + sin(turns(uTime, 0.15 + hp * 0.25) + hp * 40.0) * 16.0 + sin(turns(uTime, 0.53) + hx * 9.0) * 3.0,
      by + sin(turns(uTime, 0.21 + hy * 0.2) + hx * 30.0) * 8.0));
    float blink = sin(turns(uTime, 0.55 + hp * 0.8) + hp * 70.0);
    float on = steps4(smoothstep(0.25, 0.9, blink));
    if (on <= 0.0) continue;
    vec2 d = abs(P - pos);
    float m = d.x + d.y;
    float k = m == 0.0 ? 1.0 : (m == 1.0 ? 0.32 : (max(d.x, d.y) == 1.0 ? 0.1 : 0.0));
    add += (m == 0.0 ? K_FLY : K_FLY_D) * k * on;
  }
  return add;
}

// ── assembly ─────────────────────────────────────────────────────
vec3 quantize(vec3 c, vec2 P) {
  vec3 lab;
  {
    vec3 l = clamp(c, 0.0, 1.0);
    l = mix(l / 12.92, pow((l + 0.055) / 1.055, vec3(2.4)), step(0.04045, l));
    float L = pow(0.4122214708 * l.r + 0.5363325363 * l.g + 0.0514459929 * l.b, 1.0 / 3.0);
    float M = pow(0.2119034982 * l.r + 0.6806995451 * l.g + 0.1073969566 * l.b, 1.0 / 3.0);
    float S = pow(0.0883024619 * l.r + 0.2817188376 * l.g + 0.6299787005 * l.b, 1.0 / 3.0);
    lab = vec3(0.2104542553 * L + 0.793617785 * M - 0.0040720468 * S,
               1.9779984951 * L - 2.428592205 * M + 0.4505937099 * S,
               0.0259040371 * L + 0.7827717662 * M - 0.808675766 * S);
  }
  lab.x += (bayer4(P) + 0.03125 - 0.5) * 0.036;
  float best = 1e9;
  vec3 outc = PAL_RGB[0];
  for (int i = 0; i < NPAL; i++) {
    vec3 d = lab - PAL_LAB[i];
    d.yz *= 1.8;
    float e = dot(d, d);
    if (e < best) { best = e; outc = PAL_RGB[i]; }
  }
  return outc;
}

void main() {
  vec2 P = floor(gl_FragCoord.xy);
  float H = uRes.y;
  vec2 par = uPar * H;
  vec3 c;
  vec4 o;
  vec3 fgc;
  vec2 Pf = P + vec2(floor(par.x * 0.06 + 0.5), 0.0);
  vec2 Ph = P + vec2(floor(par.x * 0.032 + 0.5), 0.0);
  vec2 Pi = P + vec2(floor(par.x * 0.026 + 0.5), 0.0);
  vec2 Pp = P + vec2(floor(par.x * 0.02 + 0.5), 0.0);
  vec2 Ps = P + vec2(floor(par.x * 0.006 + 0.5), 0.0);
  float fogNear = 0.0;
  if (foreground(Pf, fgc)) {
    c = fgc;
  } else {
    if (headland(Ph, o)) {
      c = o.rgb;
    } else if (island(Pi, o)) {
      c = o.rgb;
    } else if (ship(Pp, o)) {
      c = o.rgb;
    } else if (P.y >= uHz) {
      float rift;
      float band = milkyBand(Ps, rift);
      c = skyBase(Ps);
      c += mix(C(20.0, 24.0, 40.0), C(62.0, 58.0, 78.0), clamp(band, 0.0, 1.0)) * band * 0.85;
      float hitM = 0.0, hitS = 0.0;
      vec3 mm = moon(Ps, uMasser, K_MASSER, K_MASSER_HI, K_MASSER_LO, 1.0, hitM);
      vec3 ms = moon(Ps, uSecunda, K_SECUNDA, vec3(0.96, 0.97, 1.0), C(60.0, 66.0, 82.0), 0.6, hitS);
      if (hitM > 0.0) c = mm;
      else if (hitS > 0.0) c = ms;
      else c += stars(Ps, band) * (1.0 - rift * 0.6) + meteors(Ps);
      c = clouds(Ps, c);
      if (bats(Ps)) c = C(4.0, 5.0, 8.0);
      c = mountains(P, c, par);
      // the castle's smoke, in front of the hills behind it
      float side;
      float sm = smoke(Pi, side);
      if (sm > 0.0) {
        vec3 smc = mix(C(84.0, 80.0, 86.0), C(40.0, 42.0, 50.0), clamp(side * 0.5 + 0.5, 0.0, 1.0));
        c = mix(c, smc, sm);
      }
    } else {
      c = water(P, par);
    }
    // low fog rolling on the water about the island's foot
    float fy = (P.y - (uIsle.y - H * 0.012)) / (H * 0.05);
    if (abs(fy) < 1.0) {
      float n = fbm3(vec2(P.x / H * 2.6 + uDrift.w, P.y / H * 30.0 + 30.0));
      fogNear = (1.0 - fy * fy) * smoothstep(0.55, 0.74, n);
      vec3 fogc = mix(K_FOG_D, K_FOG, 0.5) + K_LAMP_LO * 0.22 * exp(-abs(Pi.x - uIsle.x) / (H * 0.16));
      c = mix(c, fogc, fogNear * 0.42);
    }
    c += beam(Ph, fogNear);
  }
  // mist along the near water and the banks' feet
  float my = P.y / (H * 0.09);
  if (my < 1.0) {
    float n = fbm3(vec2(P.x / H * 2.4 + uDrift2.z, P.y / H * 24.0 + 50.0));
    float a = (1.0 - my) * smoothstep(0.55, 0.78, n) * 0.4;
    c = mix(c, K_FOG_D, a * 0.8);
  }
  c += fireflies(P);
  outColor = vec4(quantize(c, P), 1.0);
}
`;
