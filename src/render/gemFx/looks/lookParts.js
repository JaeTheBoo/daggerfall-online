// @ts-check
// What the looks of the special gems share: puffs and sparks, stones that fly and fall, flames on a body, lightning
// strands, a bolt with its tail, and the crystal shield. Everything is drawn from a time alone, so any moment of an
// effect can be shown.
import { heldBetween, EIGHTH, fixedRandom, partWay, pictureNow, FULL_TURN } from '../fixedRandom.js';

/** @typedef {import('../gemPainter.js').GemPainter} GemPainter */
/** @typedef {import('../gemPainter.js').PictureLook} PictureLook */
/** @typedef {import('../gemPainter.js').Place} Place */
/** @typedef {import('../gemPainter.js').Spot} Spot */
/** @typedef {import('../gemColours.js').GemColour} GemColour */
/** @typedef {{ feet: Place, size: number }} Body where a body stands, and how big it is beside a man */
/** The dust of the land, from light to dark, and the fog of a smokescreen. */
export const DUSTS = Object.freeze(/** @type {GemColour[]} */ (['dust', 'dustDark', 'dustDarkest']));
export const FOGS = Object.freeze(/** @type {GemColour[]} */ (['fog', 'fogDark', 'fogDarkest']));
/** The pictures in a puff's, a frost burst's and a flame's animation that run before it is gone. */
const PUFF_PICTURES = 7;
const FROST_PICTURES = 8;
export const FLAME_PICTURES = 9;
/**
 * @typedef {object} Timing when in a look it is, and how much of it there is
 * @property {number} time seconds since it began, in steps @property {number} exact the same, to the frame
 * @property {number} clock seconds that never start over @property {number} amount how much of it is drawn, 1 for all
 * @property {number} seconds how long the effect works @property {number} count @property {number} seed another for each
 */
/** The colours of light that the elements throw. */
export const LIGHT_OF = Object.freeze({
  fire: Object.freeze([1, 0.55, 0.2]),
  frost: Object.freeze([0.5, 0.75, 1]),
  shock: Object.freeze([0.75, 0.8, 1]),
  poison: Object.freeze([0.6, 1, 0.4]),
  magic: Object.freeze([0.85, 0.6, 1]),
  gold: Object.freeze([1, 0.85, 0.4]),
});
/**
 * @typedef {object} Staging whom a look is on, and who sees it
 * @property {string | null} element @property {Body | null} foe @property {Body[]} foes @property {Place} at where it began
 * @property {Place} player @property {number} yaw the way the player looks, in radians from north to east
 * @property {boolean} isInside whether the eye is theirs @property {any} memory what a look that stays keeps
 */

/** Draws a number of things, as many of them as the settings leave. @param {number} count @param {number} amount
 *  @param {(index: number, count: number) => void} draw */
export function each(count, amount, draw) {
  const whole = Math.round(count * amount);
  for (let index = 0; index < whole; index++) draw(index, whole);
}
/** @typedef {Timing & Staging} Moment one moment of a look, as the engine hands it over (gemFxEngine.js) */
/** Whether something is in the middle of its life, which goes from 0 to 1. @param {number} life */
export const isUnderway = (life) => life > 0 && life < 1;
/** One of the angles that a small thing turns by as it flies. @param {number} steps */
export const turned = (steps) => (steps & 7) * EIGHTH;
/** Whether a star shows as its twin now. @param {number} seconds @param {number} index */
export const twinkling = (seconds, index) => pictureNow(seconds + index) & 1;
/** A height that starts at `from`, goes up at `speed` and falls. @param {number} from @param {number} speed
 *  @param {number} time @param {number} [fall] */
export const thrown = (from, speed, time, fall = 5) => from + speed * time - fall * time * time;

/** One puff that opens and breaks up over its life. @param {GemPainter} brush @param {number} life @param {Place} at
 *  @param {number} high @param {GemColour} colour @param {any} [flip] */
export function puff(brush, life, at, high, colour, flip) {
  if (isUnderway(life)) brush.put('puff', life * PUFF_PICTURES, at[0], at[1], at[2], { high, colour, flip });
}
/** One burst of frost over its life. @param {GemPainter} brush @param {number} life @param {Place} at
 *  @param {number} high @param {any} [flip] */
export function frostPuff(brush, life, at, high, flip) {
  if (isUnderway(life)) brush.put('frost', life * FROST_PICTURES, at[0], at[1], at[2], { high, wide: 1.2, flip });
}

/** Small stones that fly from a spot and fall. @param {GemPainter} brush @param {number} time @param {number} count
 *  @param {{ spot: Spot, seed: number, colour: GemColour, out?: number, up?: number, high?: number, amount: number,
 *   spread?: number, bias?: number }} how `out` and `up` metres a second at most */
export function stones(brush, time, count, how) {
  const { spot, seed, colour, out = 3, up = 3, high = 0.13, spread = 0, bias = 0, amount } = how;
  if (time > 0)
    each(count, amount, (i) => {
      const angle = fixedRandom(i, seed) * FULL_TURN;
      const far = spread * fixedRandom(i, seed + 4) + out * (0.3 + 0.7 * fixedRandom(i, seed + 1)) * time;
      const y = thrown(spot[1], up * (0.4 + 0.6 * fixedRandom(i, seed + 2)), time);
      const size = high * (1 + fixedRandom(i, seed + 3));
      const look = { high: size, colour, turn: turned(pictureNow(time + i)), bias };
      if (y > 0)
        brush.put(
          i & 1 ? 'stoneA' : 'stoneB',
          0,
          spot[0] + Math.cos(angle) * far,
          y,
          spot[2] + Math.sin(angle) * far,
          look,
        );
    });
}

/** Stars that rise round a body for `long` seconds. @param {GemPainter} brush @param {number} time @param {number} long
 *  @param {number} count @param {{ amount: number, seed: number, ahead?: number, wide?: number, blue?: boolean }} how
 *   `ahead` metres in front of where the brush stands, `wide` times their ring, `blue` for no gold among them */
export function risingStars(brush, time, long, count, { amount, seed, ahead = 0, wide = 1, blue = false }) {
  const names = blue ? ['starBlue', 'starBlue', 'starCross'] : ['starGold', 'starBlue', 'starYellow'];
  if (time > 0)
    each(count, amount, (i) => {
      const life = (time - fixedRandom(i, seed) * long) / 0.8;
      if (!isUnderway(life)) return;
      const angle = fixedRandom(i, seed + 1) * FULL_TURN;
      const far = (0.3 + fixedRandom(i, seed + 2) * 0.4) * wide;
      const look = { high: 0.27 - life * 0.12, near: 0.7, twinkles: twinkling(time, i) };
      brush.put(names[i % 3], 0, Math.cos(angle) * far, 0.2 + life * 1.9, ahead + Math.sin(angle) * far, look);
    });
}

/** Stars that fly out from a spot on a body and are gone in `long` seconds. @param {GemPainter} brush
 *  @param {number} time @param {number} long @param {number} count
 *  @param {{ amount: number, seed: number, y?: number, out?: number, names?: string[], high?: number,
 *   colour?: GemColour, bias?: number }} how */
export function sparks(brush, time, long, count, how) {
  const { amount, seed, y = 1.15, out = 1.2, names = ['starBlue'], high = 0.2, colour, bias = 0.4 } = how;
  each(count, amount, (i) => {
    const life = time / (long * (0.6 + fixedRandom(i, seed) * 0.4));
    if (!isUnderway(life)) return;
    const angle = fixedRandom(i, seed + 1) * FULL_TURN;
    const far = out * (0.4 + 0.6 * fixedRandom(i, seed + 2)) * Math.sqrt(life);
    const look = { high: high * (1 - life * 0.5), bias, colour, twinkles: twinkling(time, i) };
    const up = Math.sin(angle) * far * 0.85 - life * life * 0.4;
    brush.put(names[i % names.length], 0, Math.cos(angle) * far, y + up, 0, look);
  });
}

/** Small flames on a body that burns, which die down over `long` seconds. @param {GemPainter} brush
 *  @param {number} time @param {number} long @param {number} amount @param {number} seed */
export function bodyFlames(brush, time, long, amount, seed) {
  const left = heldBetween((long - time) / (long * 0.6));
  if (left > 0 && time > 0)
    each(4 + 6 * left, amount, (i) => {
      const life = (fixedRandom(i, seed) + time * (1.1 + fixedRandom(i, seed + 1) * 0.6)) % 1;
      const x = (fixedRandom(i, seed + 2) - 0.5) * 0.75;
      const y = 0.25 + fixedRandom(i, seed + 3) * 0.9 + life * 0.7;
      brush.put('blaze', 3 + life * 6, x, y, 0, {
        high: (0.3 + left * 0.3) * (1 - life * 0.4),
        flip: i & 1,
        bias: 0.3,
      });
    });
}

/** Fire that opens round a spot on a body. @param {GemPainter} brush @param {number} time @param {number} count
 *  @param {number} high @param {number} wide @param {number} seed */
export function fireBurst(brush, time, count, high, wide, seed) {
  for (let i = 0; i < count; i++) {
    const life = (time - fixedRandom(i, seed) * 0.08) / 0.5;
    const angle = fixedRandom(i, seed + 1) * FULL_TURN;
    const far = Math.sqrt(heldBetween(life)) * fixedRandom(i, seed + 2) * wide;
    const look = { high: high * (0.7 + fixedRandom(i, seed + 3) * 0.5), bias: 0.5, flip: i & 1 };
    if (isUnderway(life))
      brush.put('blaze', life * FLAME_PICTURES, Math.cos(angle) * far, 1.1 + Math.sin(angle) * far * 0.8, 0, look);
  }
}

/** Flames that spread over the ground from the middle, out to `wide` metres. @param {GemPainter} brush
 *  @param {number} time @param {number} count @param {number} wide @param {number} seed @param {number} amount */
export function groundFire(brush, time, count, wide, seed, amount) {
  each(count, amount, (i) => {
    const life = (time - fixedRandom(i, seed) * 0.08) / (0.45 + fixedRandom(i, seed + 1) * 0.25);
    if (!isUnderway(life)) return;
    const angle = fixedRandom(i, seed + 2) * FULL_TURN;
    const far = Math.sqrt(life) * (0.35 + fixedRandom(i, seed + 3) * 0.65) * wide;
    const y = 0.45 + fixedRandom(i, seed + 4) * Math.sqrt(life);
    const look = { high: 0.9 + fixedRandom(i, seed + 5) * 0.7, flip: i & 1, bias: 0.2 };
    brush.put('blaze', life * FLAME_PICTURES, Math.cos(angle) * far, y, Math.sin(angle) * far, look);
  });
}

/** Smoke that goes up from a fire. @param {GemPainter} brush @param {number} time @param {number} count
 *  @param {number} seed @param {number} amount */
export function smokeAfter(brush, time, count, seed, amount) {
  each(count, amount, (i) => {
    const life = (time - 0.18 - fixedRandom(i, seed) * 0.3) / 1.15;
    const angle = fixedRandom(i, seed + 1) * FULL_TURN;
    const far = 0.4 + heldBetween(life);
    const at = [Math.cos(angle) * far, 0.6 + heldBetween(life) * 1.6, Math.sin(angle) * far * 0.7];
    puff(brush, life, at, 0.85 + heldBetween(life) * 0.6, 'smoke', i & 1);
  });
}

/** Lightning strands joined into a ring. @param {GemPainter} brush @param {number} y @param {number} far its radius
 *  @param {number} count of strands @param {number} thick @param {number} beat which shape it has now
 *  @param {number} fade */
export function strandRing(brush, y, far, count, thick, beat, fade) {
  const joint = (/** @type {number} */ index) => {
    const id = index % count;
    const angle = (id / count) * FULL_TURN;
    const out = far * (1 + (fixedRandom(beat * 3 + id, 4) - 0.5) * 0.1);
    return [Math.cos(angle) * out, y + (fixedRandom(beat * 5 + id, 6) - 0.5) * 0.3, Math.sin(angle) * out];
  };
  for (let index = 0; index < count; index++)
    brush.stretch('strand', beat + index, joint(index), joint(index + 1), thick, { fade, flip: (beat + index) & 1 });
}

/** A chain of strands from one spot to another. @param {GemPainter} brush @param {Place} from @param {Place} to
 *  @param {{ links: number, beat: number, seed: number, thick: number, jag: number, rise: number, reach?: number,
 *   fade?: number, colour?: GemColour }} how `jag` metres its joints stand off the line, `rise` its middle over it, and
 *   `reach` how much of the way it goes */
export function strandChain(brush, from, to, how) {
  const { links, beat, seed, thick, jag, rise, reach = 1, fade = 0, colour } = how;
  const joint = (/** @type {number} */ index) => {
    const way = (index / links) * reach;
    const off = index && index < links ? jag : 0;
    return [
      partWay(from[0], to[0], way) + (fixedRandom(beat * 7 + index, seed) - 0.5) * off,
      partWay(from[1], to[1], way) +
        (fixedRandom(beat * 5 + index, seed + 9) - 0.5) * off * 1.6 +
        Math.sin(way * Math.PI) * rise,
      partWay(from[2], to[2], way),
    ];
  };
  for (let index = 0; index < links; index++)
    brush.stretch('strand', beat + index * 2 + seed, joint(index), joint(index + 1), thick, {
      fade,
      colour,
      flip: (beat + index) & 1,
    });
}

/** A bolt on its way, with its tail. @param {GemPainter} brush @param {string} name @param {Place} from
 *  @param {Place} to @param {number} way how far along it is, 0 to 1 @param {number} time @param {number} high
 *  @param {PictureLook & { amount: number }} how */
export function bolt(brush, name, from, to, way, time, high, { amount, ...look }) {
  for (let i = 0; i < 1 + 4 * amount; i++) {
    const back = way - i * 0.05;
    if (back < 0) break;
    const shake = (/** @type {number} */ axis) =>
      i ? (fixedRandom(i * 3 + axis, pictureNow(time) % 9) - 0.5) * 0.14 : 0;
    const [x, y, z] = [0, 1, 2].map((axis) => partWay(from[axis], to[axis], back) + shake(axis));
    brush.put(name, pictureNow(time) + i, x, y, z, { high: high * (1 - i * 0.16), near: 0.8, flip: i & 1, ...look });
  }
}
