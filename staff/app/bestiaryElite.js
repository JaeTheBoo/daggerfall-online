// @ts-check
// An elite foe's look on one sprite frame, as the game's billboard shaders draw it (src/systems/hitFlash.js
// ELITE_GLOW_GLSL, its pulse systems/eliteFoes.js eliteGlow): a blue outline two texels round the silhouette, the body
// warmed toward gold on the pulse, and embers climbing off the top, all in a quad padded past the sprite. Pure over
// RGBA buffers, so the tests hold it; the viewer paints what it answers.

/** The shader's colours and the pulse's shape, restated for a canvas: the outline, the body's warmth, the gold. */
const RIM_COLOUR = Object.freeze([0.35, 0.75, 1.0]);
const WARM_TINT = Object.freeze([1.1, 1.04, 0.82]);
const GOLD = Object.freeze([1.0, 0.68, 0.16]);
const GOLD_SHARE = 0.035;
const PULSE = Object.freeze({ middle: 0.775, swing: 0.225, speed: 3.2, low: 0.55 });
/** How high an ember climbs, in texels, and the share of columns that carry one each cycle. */
const EMBER_RISE = 18;
const EMBER_SHARE = 0.3;
/** Texels within this squared distance of the silhouette are the outline's. */
const OUTLINE_REACH = 4;

/** The pulse at a moment, 0.55 to 1. */
export const elitePulse = (seconds) => PULSE.middle + PULSE.swing * Math.sin(seconds * PULSE.speed);
/** How far the pulse stands toward its peak, 0 to 1. */
const pulseShare = (pulse) => Math.max(0, Math.min(1, (pulse - PULSE.low) / (1 - PULSE.low)));
/** The shader's hash, fract(sin(dot(p, (127.1, 311.7))) * 43758.5453). */
function shaderHash(x, y) {
  const value = Math.sin(x * 127.1 + y * 311.7) * 43758.5453;
  return value - Math.floor(value);
}

/**
 * A frame made ready for the look, once a frame: the sprite padded by `pad` (left, bottom, right, top, as shares of
 * its size - eliteFoes.js ELITE_FOE_PAD), which texels are its body, which are the outline's, and how far each empty
 * texel stands above the nearest body texel below it (0 for none within an ember's climb).
 * @param {{ width: number, height: number, rgba: Uint8ClampedArray }} frame @param {readonly number[]} pad
 */
export function eliteFrameOf(frame, pad) {
  const left = Math.max(2, Math.round(pad[0] * frame.width));
  const bottom = Math.max(2, Math.round(pad[1] * frame.height));
  const right = Math.max(2, Math.round(pad[2] * frame.width));
  const top = Math.max(3, Math.round(pad[3] * frame.height));
  const width = frame.width + left + right, height = frame.height + top + bottom;
  const base = new Uint8ClampedArray(width * height * 4);
  for (let y = 0; y < frame.height; y++) {
    base.set(frame.rgba.subarray(y * frame.width * 4, (y + 1) * frame.width * 4), ((y + top) * width + left) * 4);
  }
  const body = new Uint8Array(width * height);
  for (let i = 0; i < body.length; i++) body[i] = base[i * 4 + 3] >= 128 ? 1 : 0;
  const outline = new Uint8Array(width * height), heightAbove = new Uint8Array(width * height);
  const reach = [];
  for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) if ((dx || dy) && dx * dx + dy * dy <= OUTLINE_REACH) reach.push([dx, dy]);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const at = y * width + x;
      if (body[at]) continue;
      if (reach.some(([dx, dy]) => x + dx >= 0 && y + dy >= 0 && x + dx < width && y + dy < height && body[(y + dy) * width + x + dx])) {
        outline[at] = 1;
        continue;
      }
      for (let k = 1; k <= EMBER_RISE && y + k < height; k++) {
        if (body[(y + k) * width + x]) {
          heightAbove[at] = k;
          break;
        }
      }
    }
  }
  return { width, height, left, bottom, top, base, body, outline, heightAbove };
}

/**
 * The frame's pixels at a moment: the body warmed by the pulse, the outline in its blue, and this moment's embers.
 * @param {ReturnType<typeof eliteFrameOf>} ready @param {number} seconds @param {Uint8ClampedArray} [into]
 */
export function eliteFramePixels(ready, seconds, into = new Uint8ClampedArray(ready.width * ready.height * 4)) {
  const share = pulseShare(elitePulse(seconds));
  const outlineBrightness = 0.4 + 0.6 * share;
  const outline = RIM_COLOUR.map((channel) => Math.min(1, channel * 2) * outlineBrightness * 255);
  const tint = WARM_TINT.map((channel) => 1 + (channel - 1) * share);
  for (let i = 0, count = ready.width * ready.height; i < count; i++) {
    const at = i * 4;
    if (ready.body[i]) {
      const red = ready.base[at], green = ready.base[at + 1], blue = ready.base[at + 2];
      const warmth = GOLD_SHARE * share * ((0.299 * red + 0.587 * green + 0.114 * blue) / 255) * 255;
      into[at] = red * tint[0] + GOLD[0] * warmth;
      into[at + 1] = green * tint[1] + GOLD[1] * warmth;
      into[at + 2] = blue * tint[2] + GOLD[2] * warmth;
      into[at + 3] = 255;
    } else if (ready.outline[i]) {
      into[at] = outline[0];
      into[at + 1] = outline[1];
      into[at + 2] = outline[2];
      into[at + 3] = 255;
    } else {
      into[at + 3] = 0;
    }
  }
  // each column holds at most one ember a cycle; whether it burns, its speed and its start are hashes of the column
  for (let x = 0; x < ready.width; x++) {
    const column = x - ready.left;
    const speed = 5 + 7 * shaderHash(column, 1.7);
    const cycle = (seconds * speed) / EMBER_RISE + shaderHash(column, 9.1);
    const cycleIndex = Math.floor(cycle);
    if (shaderHash(column, cycleIndex + 3) > EMBER_SHARE) continue;
    const climbed = cycle - cycleIndex;
    const height = 3 + Math.floor(climbed * EMBER_RISE);
    const glow = 0.55 + 0.6 * (1 - climbed);
    for (let y = 0; y < ready.height; y++) {
      const i = y * ready.width + x;
      if (ready.heightAbove[i] !== height) continue;
      into[i * 4] = Math.min(255, outline[0] * glow);
      into[i * 4 + 1] = Math.min(255, outline[1] * glow);
      into[i * 4 + 2] = Math.min(255, outline[2] * glow);
      into[i * 4 + 3] = 255;
    }
  }
  return into;
}
