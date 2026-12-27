// The title screen's shaders: the continent and its sea under a morning sky, height fog and the lakes' mist, and a
// grade - all of it the port's own, no picture of anyone's. Positions reach the vertex stage in metres (x east, y up,
// z south, the Imperial City at the origin) and leave it camera-relative, so the continent's millions of metres keep
// their precision. Colours are written display-ready (tonemapped, gamma'd).

export const COMMON = `
precision highp float;
precision highp int;
precision highp sampler2D;
uniform vec3 uEye;
uniform vec3 uSun;
uniform vec3 uSunCol;
uniform vec3 uSkyAmb;
uniform vec3 uGroundAmb;
uniform float uMist;
uniform float uTime;
uniform float uFogA;
uniform float uFogH;
float hash12(vec2 p){ vec3 p3 = fract(vec3(p.xyx) * 0.1031); p3 += dot(p3, p3.yzx + 33.33); return fract((p3.x + p3.y) * p3.z); }
float vnoise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash12(i), hash12(i + vec2(1, 0)), f.x), mix(hash12(i + vec2(0, 1)), hash12(i + vec2(1, 1)), f.x), f.y); }
float fbm(vec2 p){ float a = 0.5, v = 0.0; for (int i = 0; i < 5; i++){ v += a * vnoise(p); p = mat2(1.6, -1.2, 1.2, 1.6) * p + 3.1; a *= 0.5; } return v; }
float fbm3(vec2 p){ float a = 0.5, v = 0.0; for (int i = 0; i < 3; i++){ v += a * vnoise(p); p = mat2(1.6, -1.2, 1.2, 1.6) * p + 3.1; a *= 0.5; } return v; }
vec3 toLinear(vec3 c){ return pow(c, vec3(2.2)); }
vec3 display(vec3 c){ c = max(c, 0.0); c = c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14); return pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2)); }

vec3 skyColour(vec3 ray){
  float s = uSun.y;
  float day = smoothstep(-0.14, 0.32, s);
  float up = max(ray.y, 0.0);
  vec3 zenith = mix(vec3(0.004, 0.007, 0.022), vec3(0.055, 0.13, 0.32), day);
  vec3 horizon = mix(vec3(0.018, 0.022, 0.05), vec3(0.42, 0.46, 0.52), day);
  vec2 rh = normalize(ray.xz + 1e-5), sh = normalize(uSun.xz + 1e-5);
  float toward = max(0.0, dot(rh, sh));
  float dawn = smoothstep(-0.2, 0.0, s) * (1.0 - smoothstep(0.12, 0.5, s));
  float hz = exp(-up * 5.5);
  vec3 c = mix(zenith, horizon, hz);
  c += (vec3(1.0, 0.34, 0.09) * pow(toward, 8.0) * 1.3 + vec3(0.5, 0.26, 0.2) * pow(toward, 2.5) * 0.18) * dawn * hz * hz;
  c += vec3(0.16, 0.07, 0.12) * dawn * exp(-up * 3.0) * 0.18;
  if (ray.y < 0.0) c = mix(c, horizon * 0.55, (1.0 - smoothstep(-0.25, 0.0, ray.y)));
  float cosS = dot(ray, uSun);
  c += uSunCol * (smoothstep(0.99972, 0.99992, cosS) * 7.0 + pow(max(cosS, 0.0), 380.0) * 1.1 + pow(max(cosS, 0.0), 22.0) * 0.16);
  return c;
}

// exponential height fog along a segment, in the form that never overflows: the two ends' densities, not a ratio of
// exponentials of the whole path (a ray from a continent's height reads exp(2800) the other way)
float heightFog(float a, float b, float y0, float y1, float len){
  float e0 = exp(-max(y0, -50.0) * b), e1 = exp(-max(y1, -50.0) * b), dy = (y1 - y0) * b;
  return abs(dy) < 1e-3 ? a * len * e0 : a * len * (e0 - e1) / dy;
}
vec3 aerial(vec3 col, vec3 p){
  vec3 d = p - uEye; float len = length(d); vec3 rd = d / max(len, 1e-3);
  float fog = heightFog(uFogA, 1.0 / uFogH, uEye.y, p.y, len);
  float mist = heightFog(0.0011 * uMist, 1.0 / 26.0, max(uEye.y, 0.0), max(p.y, 0.0), len) * (0.55 + 0.9 * vnoise(p.xz * 0.0035 + vec2(uTime * 0.03, uTime * 0.01)));
  vec3 sky = skyColour(rd);
  vec3 mistCol = uSkyAmb * 1.5 + uSunCol * 0.12 + sky * 0.25;
  col = mix(col, sky * 0.95, 1.0 - exp(-fog));
  return mix(col, mistCol, 1.0 - exp(-mist));
}

vec3 shade(vec3 albedo, vec3 n, float ao, float lit){
  float ndl = max(dot(n, uSun), 0.0);
  vec3 amb = mix(uGroundAmb, uSkyAmb, n.y * 0.5 + 0.5);
  return albedo * (amb * ao + uSunCol * ndl * lit);
}
`;

export const FULLSCREEN = `#version 300 es
void main(){ vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2.0 - 1.0, 0, 1); }`;

/** The continent: one grid over the field, heights from its alpha, lit and hazed; the borders inked at the end. */
export const CONTINENT_VERTEX = `#version 300 es
precision highp float;
layout(location = 0) in vec2 aUv;
uniform sampler2D uField; uniform mat4 uVP; uniform vec3 uEye;
uniform vec2 uUnits; uniform vec2 uIC; uniform float uUnitM; uniform float uByteM; uniform float uExag; uniform float uShore;
out vec2 vUv; out vec3 vW;
void main(){
  vUv = aUv;
  float h = textureLod(uField, aUv, 0.0).a * 255.0;
  float y = h > 0.5 ? (h - uShore) * uByteM * uExag : -60.0 * uExag;
  vec2 pic = aUv * uUnits;
  vW = vec3((pic.x - uIC.x) * uUnitM, y, (pic.y - uIC.y) * uUnitM);
  gl_Position = uVP * vec4(vW - uEye, 1.0);
}`;

const CLOUD_PAINT = `
uniform float uClouds;
float cloudCover(vec2 p){
  vec2 q = p / 210000.0 + vec2(uTime * 0.004, -uTime * 0.002);
  return smoothstep(0.58, 0.8, fbm(q) * 0.82 + vnoise(q * 9.0) * 0.18) * uClouds;
}
// the land below the field's texel (3.84 km): its fields and woods, its folds
float landDetail(vec2 p){ return fbm(p / 9000.0) * 0.5 + fbm(p / 1800.0) * 0.32 + vnoise(p / 520.0) * 0.18; }
vec3 paintClouds(vec3 c, vec2 p){
  float cv = cloudCover(p);
  float sh = cloudCover(p - uSun.xz / max(uSun.y, 0.2) * 9000.0);
  c *= 1.0 - 0.45 * sh;
  vec3 white = (uSunCol * max(uSun.y, 0.1) * 1.6 + uSkyAmb * 1.2) * 0.9;
  return mix(c, white, cv * 0.88);
}
`;

export const CONTINENT_FRAGMENT = `#version 300 es
${COMMON}
${CLOUD_PAINT}
uniform sampler2D uField; uniform sampler2D uBorder;
uniform vec2 uUnits; uniform float uUnitM; uniform float uByteM; uniform float uExag; uniform float uBorders;
uniform vec2 uIC; uniform float uMarker; uniform vec4 uRivers[32]; uniform int uRiverCount; uniform vec2 uCities[80]; uniform int uCityCount;
in vec2 vUv; in vec3 vW; out vec4 o;
float segDist(vec2 p, vec2 a, vec2 b){ vec2 ab = b - a; float t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0); return length(p - a - ab * t); }
void main(){
  vec4 f = texture(uField, vUv);
  if (f.a * 255.0 < 2.5) discard;
  vec2 tx = 1.0 / vec2(textureSize(uField, 0));
  float hl = texture(uField, vUv - vec2(tx.x, 0)).a, hr = texture(uField, vUv + vec2(tx.x, 0)).a;
  float hd = texture(uField, vUv - vec2(0, tx.y)).a, hu = texture(uField, vUv + vec2(0, tx.y)).a;
  float k = 255.0 * uByteM * uExag;
  float sx = (hr - hl) * k / (2.0 * tx.x * uUnits.x * uUnitM), sz = (hu - hd) * k / (2.0 * tx.y * uUnits.y * uUnitM);
  vec3 n = normalize(vec3(-sx, 1.0, -sz));
  vec3 alb = toLinear(f.rgb);
  float dl = landDetail(vW.xz);
  alb *= 0.78 + 0.44 * dl;
  n = normalize(n + vec3(vnoise(vW.xz / 7000.0) - 0.5, 0.0, vnoise(vW.zx / 7000.0 + 5.0) - 0.5) * 0.35 * (1.0 - smoothstep(4e5, 2e6, uEye.y)));
  vec3 c = shade(alb, n, 1.0, 1.0);
  c = paintClouds(c, vW.xz);
  // the rivers: a meandering stroke a kilometre and more wide, the sea's own water
  vec2 pic = vUv * uUnits;
  vec2 wob = (vec2(fbm3(pic * 0.9), fbm3(pic * 0.9 + 7.0)) - 0.5) * 0.7;
  float rd = 1e9;
  vec2 q = pic + wob;
  for (int i = 0; i < 32; i++) {
    if (i >= uRiverCount) break;
    vec4 sg = uRivers[i];
    if (q.x < min(sg.x, sg.z) - 0.5 || q.x > max(sg.x, sg.z) + 0.5 || q.y < min(sg.y, sg.w) - 0.5 || q.y > max(sg.y, sg.w) + 0.5) continue;   // the segment's box first
    rd = min(rd, segDist(q, sg.xy, sg.zw));
  }
  float px = length(fwidth(pic));
  float river = 1.0 - smoothstep(0.07, 0.07 + max(px, 0.02), rd);
  c = mix(c, (uSkyAmb * 0.9 + uSunCol * max(uSun.y, 0.0) * 0.25) * toLinear(vec3(0.16, 0.3, 0.38)) * 2.0, river * 0.92);
  // the cities of the geography: a speck of stone and roofs each, a few kilometres across
  float town = 0.0;
  float speck = max(0.1, px * 1.6);   // never under a couple of pixels: on the last frame they are the map's dots
  for (int i = 0; i < 80; i++) { if (i >= uCityCount) break; town = max(town, 1.0 - smoothstep(speck, speck + max(px, 0.02), length(pic - uCities[i]))); }
  c = mix(c, toLinear(vec3(0.58, 0.5, 0.42)) * (uSkyAmb + uSunCol * max(uSun.y, 0.0) * 0.6), town * 0.85);
  float ink = texture(uBorder, vUv).r * uBorders;
  c = mix(c, vec3(1.0, 0.74, 0.34) * (uSunCol * 0.25 + 0.5), ink * 0.9);
  // the Imperial City, marked at the end: a gold point that breathes
  float dm = length(pic - uIC);
  c += vec3(1.0, 0.78, 0.4) * uMarker * (exp(-dm * dm * 8.0) * 1.6 + exp(-dm * 1.4) * 0.12) * (0.85 + 0.15 * sin(uTime * 3.0));
  o = vec4(display(aerial(c, vW)), 0.0);
}`;

/** A wide plane under the camera: the sea, at the continent's scale. */
export const PLANE_VERTEX = `#version 300 es
precision highp float;
uniform mat4 uVP; uniform vec3 uEye; uniform float uAltitude; uniform float uHalfSize;
out vec3 vW;
void main(){
  const vec2 corners[6] = vec2[6](vec2(-1, -1), vec2(1, -1), vec2(-1, 1), vec2(-1, 1), vec2(1, -1), vec2(1, 1));
  vec2 c = corners[gl_VertexID] * uHalfSize;
  vW = vec3(uEye.x + c.x, uAltitude, uEye.z + c.y);
  gl_Position = uVP * vec4(vW - uEye, 1.0);
}`;

export const OCEAN_FRAGMENT = `#version 300 es
${COMMON}
${CLOUD_PAINT}
uniform sampler2D uField; uniform vec2 uUnits; uniform vec2 uIC; uniform float uUnitM;
in vec3 vW; out vec4 o;
void main(){
  vec2 uv = (vW.xz / uUnitM + uIC) / uUnits;
  vec3 sea = toLinear(vec3(18.0, 46.0, 70.0) / 255.0) * 0.7;
  if (all(greaterThan(uv, vec2(0))) && all(lessThan(uv, vec2(1)))) sea = toLinear(texture(uField, uv).rgb) * 0.7;
  float dist = length(vW - uEye);
  float s = max(1.0, dist / 4000.0);
  vec2 p = vW.xz / s;
  float w1 = vnoise(p * 0.02 + uTime * 0.05), w2 = vnoise(p * 0.07 - uTime * 0.08);
  vec3 n = normalize(vec3((w1 - 0.5) * 0.12 + (w2 - 0.5) * 0.06, 1.0, (w2 - 0.5) * 0.1));
  vec3 v = normalize(uEye - vW);
  float fres = 0.02 + 0.98 * pow(1.0 - max(dot(v, n), 0.0), 5.0);
  vec3 refl = skyColour(reflect(-v, n));
  vec3 c = mix(sea * (uSkyAmb * 1.2 + uSunCol * max(uSun.y, 0.0) * 0.5), refl, fres);
  c += uSunCol * pow(max(dot(reflect(-uSun, n), v), 0.0), 220.0) * 2.5;
  c = paintClouds(c, vW.xz);
  o = vec4(display(aerial(c, vW)), 0.0);
}`;

/** The frame's last pass: the scene, its bloom off its own mips, a grade and a grain. */
export const POST_FRAGMENT = `#version 300 es
precision highp float;
uniform sampler2D uScene; uniform vec2 uRes; uniform float uTime; uniform float uWarm;
out vec4 o;
float hash(vec2 p){ return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
void main(){
  vec2 uv = gl_FragCoord.xy / uRes;
  vec3 c = texture(uScene, uv).rgb;
  vec3 b = textureLod(uScene, uv, 2.0).rgb * 0.45 + textureLod(uScene, uv, 4.0).rgb * 0.35 + textureLod(uScene, uv, 6.0).rgb * 0.3;
  c += max(b - 0.6, 0.0) * 0.85;
  c = clamp(c, 0.0, 1.0);
  float l = dot(c, vec3(0.3, 0.55, 0.15));
  c = mix(c, c * c * (3.0 - 2.0 * c), 0.35);
  c *= mix(vec3(0.94, 1.0, 1.05), vec3(1.05, 1.0, 0.92), smoothstep(0.15, 0.7, l));
  c = mix(c, vec3(l) * vec3(1.08, 0.98, 0.82), uWarm * 0.28);
  c = mix(vec3(0.012, 0.016, 0.022), c, 0.985);
  c += (hash(uv * uRes + fract(uTime) * 61.0) - 0.5) * 0.022;
  o = vec4(c, 1.0);
}`;
