// @ts-check
// THE SEASON'S SNOW ON THE HORIZON. The streamed ground wears the snowpack's cover about the player
// (scenes/snowCoverHost.js), and past it the rings stood in their summer tint, a green horizon under a white near
// field. The rings now read the season's snowline where the player stands - the window's middle line on the snow lane,
// or Daggerfall's whole winter off it - each place's line moved by its air's difference from the player's (a warmer
// place's line higher by the lapse rate), and a vertex whitened by the cover its height reads, where its climate's ground
// wears snow. The ring program reads it (render/farRing.js); every layer it draws takes it. Pure but for the GL door.
import { climateAirAt, LAPSE_C_PER_M, COLDEST_DAY, dayOfSky } from '../systems/weather/airTemperature.js';
import { groundWearsSnow, SEASON } from '../world/climateSwaps.js';
import { CLIMATES, getWorldClimateSettings } from '../formats/mapsFile.js';
import { FAR_CELL, FAR_RADIUS } from '../world/terrain/midRingGrid.js';
import { TERRAIN_SIZE } from '../world/terrain/terrainSampler.js';
import { SNOWCAP } from '../world/peaks/snowcap.js';
import { coverAtHeight } from '../systems/weather/snowpack.js';

/** The air's map: a texel every `step` map pixels out to `reach` (the far field's rim and a cell); how much of the snow's
 *  colour a whole cover lays on the ground and on the canopy; the texture unit it rides in the ring's pass. */
export const RING_SNOW = Object.freeze({ step: FAR_CELL, reach: (FAR_RADIUS + 2) * FAR_CELL, ground: 0.95, canopy: 0.6, unit: 27 });
/** Daggerfall's winter off the snow lane: every climate whose ground wears snow is white to the sea. */
export const CLASSIC_WINTER_LINE = Object.freeze([-10000, -9999, -9998]);

/**
 * The air about a base, a texel every RING_SNOW.step pixels: each its climate's mean and swing (climateAirAt) and whether
 * its ground wears snow in winter (1; the sea's, a desert's and a snowless set's 0). Texel (i, j) is pixel
 * (x0 + i step, y0 + j step).
 * @param {(px: number, py: number) => number} climateOf @param {number} baseX @param {number} baseY
 */
export function ringSnowAir(climateOf, baseX, baseY, { step, reach } = RING_SNOW) {
  const half = Math.ceil(reach / step),
    side = 2 * half + 1,
    x0 = baseX - half * step,
    y0 = baseY - half * step,
    data = new Float32Array(side * side * 4),
    wears = new Map();
  for (let j = 0; j < side; j++)
    for (let i = 0; i < side; i++) {
      const px = x0 + i * step,
        py = y0 + j * step,
        climate = climateOf(px, py),
        air = climateAirAt(climate, px, py),
        at = (j * side + i) * 4;
      let snowy = wears.get(climate);
      if (snowy === undefined) wears.set(climate, (snowy = climate >= 0 && climate !== CLIMATES.Ocean && groundWearsSnow(getWorldClimateSettings(climate), SEASON.Winter) ? 1 : 0));
      data[at] = air.mean;
      data[at + 1] = air.amp;
      data[at + 2] = snowy;
      data[at + 3] = 1;
    }
  return { data, side, x0, y0, step, baseX, baseY };
}

/**
 * The scene's x and z to the air's texture coordinates, for the ring's origin (the scene point of its base pixel's
 * south-west corner): `[su, ou, sv, ov]`, u = x su + ou, v = z sv + ov.
 * @param {{ side: number, x0: number, y0: number, step: number, baseX: number, baseY: number }} air @param {ArrayLike<number>} origin
 */
export function ringSnowMap(air, origin, out = new Float32Array(4)) {
  const span = TERRAIN_SIZE * air.step * air.side;
  out[0] = 1 / span;
  out[1] = ((air.baseX - air.x0 - 0.5) / air.step + 0.5) / air.side - origin[0] / span;
  out[2] = -1 / span;
  out[3] = ((air.baseY + 0.5 - air.y0) / air.step + 0.5) / air.side + origin[2] / span;
  return out;
}

/**
 * The snowline the horizon reads, `[h10, h50, h90, on]`: the snow lane's frame's (renderer.setSnowFrame's - its window's
 * middle line, none while its pack lays none: scenes/snowCoverHost.js horizonLine), Daggerfall's whole winter where
 * `winter` (the lane off), else none.
 * @param {?{ horizon?: ArrayLike<number> }} frame @param {boolean} winter
 */
export function ringSnowLine(frame, winter, out = new Float32Array(4)) {
  if (frame?.horizon) out.set(frame.horizon);
  else if (winter) {
    out.set(CLASSIC_WINTER_LINE);
    out[3] = 1;
  } else out.fill(0);
  return out;
}

/**
 * The player's air and the season's phase, `[mean, swing, cos]`: a place's seasonal air is mean - swing cos (airTemperature.js
 * seasonAir), so the shader moves each place's line by its difference from these.
 * @param {number} climate @param {number} px @param {number} py @param {number} minute the clock's (the frame's)
 */
export function ringSnowHere(climate, px, py, minute, out = new Float32Array(3)) {
  const air = climateAirAt(climate, px, py);
  out[0] = air.mean;
  out[1] = air.amp;
  out[2] = Math.cos((2 * Math.PI * (dayOfSky(minute) - COLDEST_DAY)) / 360);
  return out;
}

/**
 * The shader's reading in JS (ringSnowAt): a texel of the air's map, the player's air (ringSnowHere), the line
 * (ringSnowLine) and a height over the sea in metres - the cover the horizon lays there, 0 to 1.
 * @param {ArrayLike<number>} texel @param {ArrayLike<number>} here @param {ArrayLike<number>} line @param {number} height
 */
export function ringSnowCoverAt(texel, here, line, height) {
  if (!(line[3] > 0.5)) return 0;
  const shift = (texel[0] - texel[1] * here[2] - (here[0] - here[1] * here[2])) / LAPSE_C_PER_M;
  return coverAtHeight([line[0] + shift, line[1] + shift, line[2] + shift], height) * texel[2];
}

const glslFloat = (/** @type {number} */ value) => (Number.isInteger(value) ? `${value}.0` : `${value}`);
/** The ring's vertex program's reading: `ringSnowAt(world, originY)` the cover at a scene point, its height over the
 *  ring's sea `seaY` (its own frame's). The cover is snowpack.js coverAtHeight, term for term. @param {number} seaY */
export const ringSnowGlsl = (seaY) => `
uniform highp sampler2D uSnowAir;   // the air's map - mean, swing, whether the ground wears snow
uniform vec4 uSnowAirMap;           // u = x * .x + .y, v = z * .z + .w
uniform vec4 uSnowLine;             // the player's snowline (h10, h50, h90); w 1 while snow lies
uniform vec3 uSnowHere;             // the player's air (mean, swing) and the season's cos
const vec3 RING_SNOW_RGB = vec3(${SNOWCAP.rgb.map((channel) => glslFloat(channel / 255)).join(', ')});
float ringSnowCover(vec3 line, float h) {
  float lo = max(1.0, line.y - line.x), hi = max(1.0, line.z - line.y);
  if (h <= line.x) return max(0.0, 0.1 + 0.1 * (h - line.x) / (0.25 * lo));
  if (h <= line.y) return 0.1 + 0.4 * (h - line.x) / lo;
  if (h <= line.z) return 0.5 + 0.4 * (h - line.y) / hi;
  return min(1.0, 0.9 + 0.1 * (h - line.z) / (0.25 * hi));
}
float ringSnowAt(vec3 world, float originY) {
  if (uSnowLine.w < 0.5) return 0.0;
  vec4 air = textureLod(uSnowAir, vec2(world.x * uSnowAirMap.x + uSnowAirMap.y, world.z * uSnowAirMap.z + uSnowAirMap.w), 0.0);
  float shift = ((air.x - air.y * uSnowHere.z) - (uSnowHere.x - uSnowHere.y * uSnowHere.z)) / ${glslFloat(LAPSE_C_PER_M)};
  return ringSnowCover(uSnowLine.xyz + shift, world.y - originY - ${glslFloat(seaY)}) * air.z;
}
`;

/** The air's texture made again (RGBA16F, linear, clamped) - `tex` reused when handed. @param {WebGL2RenderingContext} gl @param {{ data: Float32Array, side: number }} air @param {?WebGLTexture} tex */
export function uploadRingSnowAir(gl, air, tex = null) {
  const out = tex ?? gl.createTexture();
  gl.activeTexture(gl.TEXTURE0 + RING_SNOW.unit);
  gl.bindTexture(gl.TEXTURE_2D, out);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, air.side, air.side, 0, gl.RGBA, gl.FLOAT, air.data);
  gl.activeTexture(gl.TEXTURE0);
  return out;
}
