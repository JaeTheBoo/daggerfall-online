// @ts-check
// How the weapon gems look: what a hit does to the enemy it lands on, and to those around it.
import { heldBetween, fixedRandom, partWay, pictureNow, FULL_TURN } from '../fixedRandom.js';
import {
  bodyFlames,
  DUSTS,
  each,
  FLAME_PICTURES,
  frostPuff,
  groundFire,
  isUnderway,
  LIGHT_OF,
  puff,
  smokeAfter,
  sparks,
  stones,
  strandChain,
  thrown,
  turned,
  twinkling,
} from './lookParts.js';

/** @typedef {import('./lookParts.js').GemPainter} GemPainter */
/** @typedef {import('./lookParts.js').Moment} Moment */
/** @typedef {import('./lookParts.js').Body} Body */
/** @typedef {import('../gemPainter.js').Spot} Spot */

/** Stands the brush on a body, in its own size, facing the eye. @param {GemPainter} brush @param {Body} body */
export const standOn = (brush, { feet, size }) => brush.stand(feet, { size, ahead: 'eye' });
/** The colours of Labradorite's wisps, one after the other. */
const WISP_COLOURS = Object.freeze(/** @type {const} */ (['labradorBlue', 'labradorGreen']));
const LEAVES = Object.freeze(['leafA', 'leafB', 'leafC']);

/** Cold on a body: rime on it, mist at its feet and small crystals that fall. @param {GemPainter} brush
 *  @param {number} time @param {number} amount @param {number} on how much of it is there, 0 to 1 */
function rime(brush, time, amount, on) {
  const fade = 1 - on;
  each(16, amount, (i) => {
    const angle = fixedRandom(i, 5) * FULL_TURN;
    const far = 0.3 + fixedRandom(i, 7) * 0.16;
    const isBright = (pictureNow(time) + i * 5) % 14 === 0;
    const high = (0.13 + fixedRandom(i, 8) * 0.12) * (isBright ? 1.5 : 1);
    brush.put('crystal', i, Math.cos(angle) * far, 0.15 + fixedRandom(i, 6) * 1.55, 0, {
      ...{ high, fade, turn: turned(i), bias: 0.45 },
    });
  });
  each(9, amount, (i) => {
    const life = (fixedRandom(i, 9) + time * 0.55) % 1;
    const angle = fixedRandom(i, 10) * FULL_TURN;
    const far = 0.35 + life * 0.6;
    brush.put('puff', 1 + life * 5, Math.cos(angle) * far, 0.16 + life * 0.12, Math.sin(angle) * far, {
      ...{ high: 0.42, wide: 1.5, colour: 'cloud', flip: i & 1, fade: Math.max(fade, heldBetween(life * 1.6 - 0.7)) },
    });
  });
  each(8, amount, (i) => {
    const life = (fixedRandom(i, 11) + time * 0.7) % 1;
    brush.put('crystal', i, (fixedRandom(i, 12) - 0.5) * 0.9, 1.5 - life * 1.4, 0, {
      ...{ high: 0.1, turn: turned(pictureNow(time + i)), fade: Math.max(fade, life * 0.8), bias: 0.4 },
    });
  });
}

/** @param {GemPainter} brush @param {Moment} moment */
export function frostbite(brush, { time, amount, seconds, foe }) {
  if (!foe) return;
  standOn(brush, foe);
  brush.glow(0, 0, 1.9, 0.6 * (1 - time / 0.4), LIGHT_OF.frost);
  each(5, amount, (i) => {
    const at = [(fixedRandom(i, 2) - 0.5) * 0.8, 1 + fixedRandom(i, 3) * 0.8, -0.2];
    frostPuff(brush, (time - fixedRandom(i, 1) * 0.1) / 0.5, at, 0.6 + fixedRandom(i, 4) * 0.35, i & 1);
  });
  const on = heldBetween(time / 0.2) * heldBetween((seconds + 0.4 - time) / 0.4);
  if (on > 0) rime(brush, time, amount, on);
}

/** @param {GemPainter} brush @param {Moment} moment */
export function dazzle(brush, { time, amount, foe }) {
  if (!foe) return;
  standOn(brush, foe);
  brush.glow(0, 0, 2.6, 0.7 * (1 - time / 0.35), [1, 0.9, 0.4]);
  if (time < 0.5) brush.put('burst', 1 + time * 16, 0, 1.45, 0, { high: 3, colour: 'gold', bias: 0.4 });
  if (time < 0.17) brush.put('starGold', 0, 0, 1.45, 0, { high: 0.7, bias: 0.5 });
  const golden = { names: ['starYellow', 'starGold', 'starGold'], high: 0.36, y: 1.45, out: 1.7 };
  sparks(brush, time, 0.85, 22, { amount, seed: 1, ...golden });
  if (time > 0.3 && time < 2)
    each(5, amount, (i, count) => {
      const angle = (i / count) * FULL_TURN + time * 4.5;
      const y = 2.08 + Math.sin(angle * 2) * 0.05;
      const look = { high: 0.2, twinkles: pictureNow(time) & 1 };
      brush.put(i & 1 ? 'starYellow' : 'starGold', 0, Math.cos(angle) * 0.42, y, Math.sin(angle) * 0.42, look);
    });
}

/** How tall each plant of the vines grows, in metres. */
const VINES = Object.freeze({ kelp: 1.3, tendril: 1.25, sprout: 0.75 });
const VINE_KINDS = Object.freeze(/** @type {const} */ (['kelp', 'kelp', 'tendril', 'kelp', 'sprout']));

/** @param {GemPainter} brush @param {Moment} moment */
export function graspingVines(brush, { time, amount, seconds, foe }) {
  if (!foe) return;
  standOn(brush, foe);
  each(13, amount, (i, count) => {
    const age = time - fixedRandom(i, 50) * 0.14;
    const gone = heldBetween((age - seconds - 0.1) / 0.4);
    if (age <= 0 || gone >= 1) return;
    const angle = ((i + fixedRandom(i, 51) * 0.5) / count) * FULL_TURN;
    const [x, z] = [Math.cos(angle), Math.sin(angle)];
    const far = 0.42 + fixedRandom(i, 52) * 0.3;
    const grown = heldBetween(age / 0.28);
    const kind = VINE_KINDS[i % 5];
    const high = VINES[kind] + (kind === 'kelp' ? fixedRandom(i, 53) * 0.6 : 0);
    const y = high * (1 - (1 - grown) ** 2 - 1.03 - gone * gone);
    const turn = kind === 'sprout' ? 0 : -x * 0.3 * grown;
    const look = { high, foot: true, colour: /** @type {const} */ ('vine'), flip: x > 0, turn, near: 1 };
    brush.put(kind, pictureNow(time / 2) + i, x * far, y, z * far * 0.8, look);
    if (i % 2 === 0) puff(brush, age / 0.7, [x * (far + 0.2), 0.2, z * far], 0.6, DUSTS[1 + (i % 2)], i & 2);
  });
  each(12, amount, (i) => {
    const age = time - (i % 2) * (seconds + 0.15);
    const angle = fixedRandom(i, 60) * FULL_TURN;
    const far = 0.3 + (0.7 + fixedRandom(i, 61)) * age;
    const y = thrown(0.4, 2.2 + fixedRandom(i, 62) * 2, age, 3.2);
    const look = { high: 0.22, turn: turned(Math.floor(age * 8 + i)) };
    if (age > 0 && y > 0) brush.put(LEAVES[i % 3], 0, Math.cos(angle) * far, y, Math.sin(angle) * far, look);
  });
}

/** Strands and sparks that take hold of a body for a moment. @param {GemPainter} brush @param {Body} body
 *  @param {number} time @param {number} amount @param {number} seed @param {number} high */
export function shocked(brush, body, time, amount, seed, high) {
  if (time <= 0 || time > 0.75) return;
  standOn(brush, body);
  const beat = pictureNow(time);
  const fade = heldBetween((time - 0.45) / 0.3) * 0.9;
  brush.put('strand', beat + seed, 0, 1.15, 0, { high, bias: 0.4, fade, flip: beat & 1 });
  if (time < 0.3) brush.put('spark', time * 12, 0, 1.1, 0, { high: 0.9, bias: 0.45 });
  each(5, amount, (i) => {
    const age = time - 0.03;
    const angle = fixedRandom(seed * 20 + i, 40) * FULL_TURN;
    const y = thrown(1.2, 1 + fixedRandom(seed * 20 + i, 41) * 2.4, age);
    const look = { high: 0.3, bias: 0.4 };
    if (age > 0 && y > 0.05)
      brush.put('spark', i & 1, Math.cos(angle) * age * 2.2, y, Math.sin(angle) * age * 1.4, look);
  });
}

/** How long lightning takes from one enemy to the next, in seconds. */
const NEXT_ARC_S = 0.08;

/** @param {GemPainter} brush @param {Moment} moment */
export function stormArc(brush, { time, amount, foe, foes }) {
  if (!foe) return;
  brush.stand(foe.feet);
  brush.glow(0, 0, 2.4, 0.6 * (1 - time / 0.5), LIGHT_OF.shock);
  foes.forEach(({ feet }, index) => {
    const age = time - (index + 1) * NEXT_ARC_S;
    if (age < 0 || age > 0.62) return;
    brush.stand(foe.feet);
    const [x, y, z] = brush.from(feet);
    const links = Math.max(2, Math.round(3 * amount));
    const fade = heldBetween((age - 0.42) / 0.2) * 0.85;
    const how = { links, beat: pictureNow(time), seed: index + 1, thick: 0.95, jag: 0.42, rise: 0.25, fade };
    strandChain(brush, [0, 1.15, 0], [x, y + 1.15, z], how);
  });
  [foe, ...foes].forEach((body, index) =>
    shocked(brush, body, time - index * NEXT_ARC_S, amount, index, index ? 1.45 : 1.7),
  );
}

/** How long before it lands Skystone's rock shows, in seconds. */
const SKYSTONE_FALLS_S = 0.6;

/** @param {GemPainter} brush @param {Moment} moment */
export function skystone(brush, { time, amount, seconds, foe, memory }) {
  if (!foe) return;
  const age = time - seconds;
  if (age < 0) memory.feet = [...Array.from(foe.feet)];
  brush.stand(memory.feet ?? foe.feet, { ahead: 'eye' });
  if (age < -SKYSTONE_FALLS_S) return;
  const spot = (/** @type {number} */ when) => {
    const way = heldBetween((when + SKYSTONE_FALLS_S) / SKYSTONE_FALLS_S);
    return [partWay(3.4, 0, way), partWay(8.6, 0.55, way), partWay(1.6, 0, way)];
  };
  if (age < 0.75) {
    const [x, y, z] = spot(age);
    if (age < 0)
      each(16, amount, (i) => {
        const back = age - (i + 1) * 0.026;
        if (back < -SKYSTONE_FALLS_S) return;
        const [tailX, tailY, tailZ] = spot(back);
        const isFire = i < 7;
        const at = [tailX + (fixedRandom(i, 1) - 0.5) * 0.4, tailY + (fixedRandom(i, 2) - 0.5) * 0.4];
        brush.put(isFire ? 'fire' : 'puff', isFire ? pictureNow(time) + i : 3 + (i % 3), at[0], at[1], tailZ, {
          ...{ high: 1.35 - i * 0.05, colour: isFire ? 'plain' : 'smoke', flip: i & 1 },
        });
      });
    brush.put('fire', pictureNow(time), x, y + 0.1, z, {
      high: 2 * (1 - Math.max(0, age) / 0.9),
      flip: pictureNow(time) & 1,
    });
    const fade = heldBetween((age - 0.45) / 0.3);
    const turn = age < 0 ? turned(pictureNow(time)) : 0.3;
    brush.put('rock17', 0, x, y, z, { high: 1.15, colour: 'basalt', turn, fade, bias: 0.1 });
  }
  if (age <= 0) return;
  brush.glow(0, 0, 3.4, 0.9 * (1 - age / 0.7), LIGHT_OF.fire);
  groundFire(brush, age, 18, 2, 3, amount);
  smokeAfter(brush, age, 12, 8, amount);
  stones(brush, age, 16, { spot: [0, 0.2, 0], seed: 30, colour: 'basalt', out: 3, up: 5.5, amount });
}

/** How long a wisp takes to float to where it hangs, in seconds. */
const WISP_OUT_S = 0.55;
/** Where each wisp hangs, from the enemy it came off. @type {readonly Spot[]} */
const WISPS_HANG = Object.freeze([
  [-1.55, 2.05, -0.7],
  [-0.05, 2.75, -0.2],
  [1.55, 2.2, -0.3],
]);

/** Where wisp `index` is `time` seconds after it left. @param {number} index @param {number} time @returns {Spot} */
function wispAt(index, time) {
  const [x, y, z] = WISPS_HANG[index % WISPS_HANG.length];
  const out = 1 - (1 - heldBetween(time / WISP_OUT_S)) ** 3;
  const bob = Math.sin(time * 5 + index * 2) * 0.1;
  return [(x + Math.cos(time * 3 + index) * 0.1) * out, partWay(1.3, y, out) + bob * out, z * out];
}

/** One wisp with its tail. @param {GemPainter} brush @param {(time: number) => Spot} way @param {number} time
 *  @param {number} index @param {number} amount */
function wisp(brush, way, time, index, amount) {
  each(9, amount, (i) => {
    const back = time - (i + 1) * 0.045;
    if (back <= 0) return;
    const [x, y, z] = way(back);
    const [shakeX, shakeY] = [20, 24].map((use) => (fixedRandom(i, use + index) - 0.5) * 0.1);
    brush.put(i & 1 ? 'starCross' : 'starBlue', 0, x + shakeX, y + shakeY, z, { high: 0.19 - i * 0.013, near: 0.8 });
  });
  const [x, y, z] = way(time);
  const colour = WISP_COLOURS[index % 2];
  brush.put('magic', 2 + ((pictureNow(time) + index * 3) % 8), x, y, z, {
    high: 0.62,
    colour,
    near: 0.7,
    flip: pictureNow(time) & 1,
  });
}

/** The wisps that hang where a hit let them go, until each has found an enemy. @param {GemPainter} brush
 *  @param {Moment} moment */
export function wispsHang(brush, { time, amount, at, count, memory }) {
  brush.stand(at);
  for (let index = memory.gone ?? 0; index < count; index++)
    wisp(brush, (when) => wispAt(index, when), time, index, amount);
}

/** A wisp on its way to an enemy, and what it does there. @param {GemPainter} brush @param {Moment} moment */
export function wispFlies(brush, { time, amount, at, seconds, foe, memory }) {
  if (!foe) return;
  const index = memory.index ?? 0;
  const age = time - seconds;
  if (age < 0) {
    brush.stand(at);
    const [endX, endY, endZ] = brush.from(foe.feet);
    /** @type {(when: number) => Spot} */
    const way = (when) => {
      const [x, y, z] = wispAt(index, when + 1);
      const flown = heldBetween(when / Math.max(seconds, 0.05));
      const pull = flown * flown;
      return [
        partWay(x, endX, pull),
        partWay(y, endY + 1.15, pull) + Math.sin(flown * Math.PI) * 0.35,
        partWay(z, endZ, pull),
      ];
    };
    wisp(brush, way, time, index, amount);
    return;
  }
  standOn(brush, foe);
  brush.glow(0, 0, 1.6, 0.6 * (1 - age / 0.45), [0.5, 0.9, 1]);
  if (age < 0.4) brush.put('burst', 1 + age * 18, 0, 1.15, 0, { high: 1.5, colour: 'labradorGreen', bias: 0.4 });
  sparks(brush, age, 0.45, 8, { amount, seed: 30 + index, high: 0.17, out: 1.3 });
}

/** How long after another each of the blades appears, in seconds. */
const NEXT_BLADE_S = 1 / 12;

/** @param {GemPainter} brush @param {Moment} moment */
export function phantomBlades(brush, { time, amount, count, seconds, foe }) {
  if (!foe) return;
  standOn(brush, foe);
  const pierced = time - seconds;
  for (let i = 0; i < count; i++) {
    const age = time - i * NEXT_BLADE_S;
    if (age < 0 || pierced > 0.5) continue;
    // the ring leans towards the eye, so that every blade shows; each points in, then goes through to the other side
    const angle = (i * FULL_TURN * 5) / (count * 2) + 0.26;
    const run = heldBetween((pierced + 1 / 12) * 6);
    const tip = partWay(0.62 + Math.sin(time * 5 + i) * 0.03, -0.45, run);
    const spot = (/** @type {number} */ far) => [
      Math.cos(angle) * far,
      1.25 + Math.sin(angle) * far * 0.8,
      -0.1 - Math.sin(angle) * far * 0.3,
    ];
    const isNew = age < 0.08 || (pierced >= 0 && pierced < 0.09);
    const glass = pierced >= 0.09 ? 0.3 + (pierced - 0.09) * 1.6 : isNew ? 0 : 0.3;
    const colour = isNew ? 'ghostBladeNew' : 'ghostBlade';
    brush.stretch('dagger', 0, spot(tip), spot(tip + 1.05), 0.31, { colour, glass });
    if (age < 0.2)
      each(3, amount, (k) => {
        const [x, y, z] = spot(tip + 0.2 + k * 0.25);
        brush.put('starBlue', 0, x, y + age * (k + 1) * 0.6, z, {
          high: 0.16,
          bias: 0.4,
          fade: heldBetween(age / 0.25),
        });
      });
  }
  if (pierced >= 0 && pierced < 0.6) brush.put('blood', pierced / 0.12, 0, 1.15, 0, { high: 1.25, bias: 0.5 });
  if (pierced > 1 && pierced < 1.5) brush.put('blood', 1 + (pierced - 1) / 0.13, 0, 0.95, 0, { high: 0.6, bias: 0.5 });
}

/** A hailstone's fall takes this share of its time, and the rest it lies broken. */
const HAIL_FALLS = 0.62;

/** @param {GemPainter} brush @param {Moment} moment */
export function hailstorm(brush, { time, amount, seconds, at }) {
  if (time > seconds + 0.2) return;
  brush.stand(at);
  const fade = 1 - heldBetween(time / 0.4) * heldBetween((seconds + 0.2 - time) / 0.5);
  each(26, amount, (i) => {
    const angle = fixedRandom(i, 1) * FULL_TURN + time * 0.7;
    const far = Math.sqrt(fixedRandom(i, 2)) * 2.5;
    const look = { high: 0.8 + fixedRandom(i, 4) * 0.4, wide: 1.5, flip: i & 1, fade };
    const y = 4.1 + fixedRandom(i, 3) * 0.5;
    brush.put('puff', 1 + (Math.floor(time * 3 + i) % 3), Math.cos(angle) * far, y, Math.sin(angle) * far, {
      ...look,
      colour: 'cloud',
    });
  });
  each(46, amount, (i) => {
    const pace = 0.62 + fixedRandom(i, 5) * 0.2;
    const run = time / pace + fixedRandom(i, 6);
    const life = run % 1;
    const began = time - life * pace;
    if (began < 0 || began > seconds - 0.3) return;
    const id = i * 31 + Math.floor(run);
    const angle = fixedRandom(id, 7) * FULL_TURN;
    const far = Math.sqrt(fixedRandom(id, 8)) * 2.6;
    const [x, z] = [Math.cos(angle) * far, Math.sin(angle) * far];
    const left = 1 - life / HAIL_FALLS;
    if (left > 0) {
      const high = 0.38 + fixedRandom(id, 9) * 0.26;
      brush.put('crystal', i, x + left * 0.7, 4 * left + 0.1, z, { high, turn: turned(pictureNow(time + i)) });
      return;
    }
    const lain = (life - HAIL_FALLS) / (1 - HAIL_FALLS);
    brush.put('frost', 1 + lain * 6, x, 0.2, z, { high: 0.62, wide: 1.2, flip: i & 1 });
    for (const side of [-1, 1])
      brush.put('crystal', i + side, x + side * lain * 0.4, 0.12 + Math.sin(lain * Math.PI) * 0.3, z, {
        ...{ high: 0.15, turn: turned(pictureNow(time)), fade: heldBetween(lain * 1.4 - 0.5), bias: 0.1 },
      });
  });
}

/** How far Maelstrom's arms reach, in metres. */
const MAELSTROM_M = 6;

/** @param {GemPainter} brush @param {Moment} moment */
export function maelstrom(brush, { time, amount, foe, foes }) {
  if (!foe) return;
  brush.stand(foe.feet);
  const open = heldBetween(time / 0.2);
  const end = heldBetween((time - 1.15) / 0.4);
  brush.glow(0, 0, 3.5, 0.5 * open * (1 - end), LIGHT_OF.magic);
  each(150, amount, (i) => {
    const life = (fixedRandom(i) + time * 0.95) % 1;
    const far = (1 - life) ** 1.25 * MAELSTROM_M + 0.15;
    if (far > open * MAELSTROM_M || time - life / 0.95 > 1.2) return;
    const angle = ((i % 3) * FULL_TURN) / 3 + fixedRandom(i, 1) * 0.6 + (MAELSTROM_M - far) * 0.75 + time * 3.2;
    const y = 0.25 + life * life + fixedRandom(i, 2) * 0.35;
    brush.put('frost', 1 + ((pictureNow(time) + i) % 4), Math.cos(angle) * far, y, Math.sin(angle) * far, {
      ...{ high: 0.34 + far * 0.1, wide: 1.4, colour: i % 4 ? 'violet' : 'plain', flip: i & 1, fade: end },
    });
  });
  each(24, amount, (i) => {
    const life = (fixedRandom(i, 3) + time * 1.1) % 1;
    const far = (1 - life) * 5;
    const angle = fixedRandom(i, 4) * FULL_TURN + time * 4 + life * 3;
    const y = 0.4 + fixedRandom(i, 5) * 1.4;
    brush.put('starBlue', 0, Math.cos(angle) * far, y, Math.sin(angle) * far, { high: 0.2, fade: end });
  });
  const high = 0.6 + open * 0.9 - end * 1.3;
  if (high > 0)
    brush.put('magic', pictureNow(time), 0, 1.15, 0, { high, colour: 'violet', flip: pictureNow(time) & 1, bias: 0.6 });
  if (time > 0.9) return;
  for (const { feet } of foes) {
    const [x, y, z] = brush.from(feet);
    const out = Math.hypot(x, z) || 1;
    for (let i = 0; i < 3; i++) {
      const back = (0.35 * i) / out;
      const at = [x * (1 + back), y + 0.2, z * (1 + back)];
      puff(brush, (time * 3 + i / 3) % 1, at, 0.6, DUSTS[1], i & 1);
    }
  }
}

/** The killing hit's fire, out over the ground. @param {GemPainter} brush @param {Moment} moment */
export function emberBurst(brush, { time, amount, at }) {
  brush.stand(at);
  brush.glow(0, 0, 4, 0.9 * (1 - time / 0.8), LIGHT_OF.fire);
  groundFire(brush, time, 20, 1.5, 1, amount);
  each(34, amount, (i, count) => {
    const life = (time - fixedRandom(i, 7) * 0.05) / 0.42;
    if (!isUnderway(life)) return;
    const far = heldBetween(time / 0.24) * 4;
    const angle = ((i + fixedRandom(i, 8) * 0.6) / count) * FULL_TURN;
    const high = (0.55 + fixedRandom(i, 9) * 0.3) * (1 - life * 0.4);
    brush.put('blaze', 2 + life * 7, Math.cos(angle) * far, 0.28, Math.sin(angle) * far, {
      high,
      wide: 1.3,
      flip: i & 1,
    });
  });
  each(26, amount, (i) => {
    const age = time - fixedRandom(i, 10) * 0.1;
    const life = age / (0.9 + fixedRandom(i, 11) * 0.9);
    if (!isUnderway(life)) return;
    const angle = fixedRandom(i, 12) * FULL_TURN;
    const far = (0.8 + fixedRandom(i, 13) * 2.6) * Math.sqrt(life);
    const y = 0.6 + (1.3 + fixedRandom(i, 14) * 1.8) * life - 0.5 * life * life;
    const look = { high: 0.2 - life * 0.12, near: 1 };
    brush.put(i % 3 ? 'starGold' : 'starYellow', 0, Math.cos(angle) * far, y, Math.sin(angle) * far, look);
  });
  smokeAfter(brush, time, 9, 15, amount);
}

/** How long a Brand's burst lasts, in seconds. */
export const BRAND_S = 0.75;

/** The side of the cut that a hit goes to: one after the other. @param {number} seed */
const cutSide = (seed) => (seed & 1 ? -1 : 1);

/** Pictures of an element that open one after another along the cut, from shoulder to hip. @param {GemPainter} brush
 *  @param {string} name @param {number} pictures @param {Moment} moment @param {number} high @param {number} long
 *  @param {import('../gemPainter.js').PictureLook} [look] */
function alongCut(brush, name, pictures, { time, amount, seed }, high, long, look = {}) {
  const count = Math.max(3, Math.round(5 * amount));
  for (let i = 0; i < count; i++) {
    const way = i / (count - 1);
    const life = (time - way * 0.1) / long;
    if (!isUnderway(life)) continue;
    const x = (0.5 - way + (fixedRandom(i, seed + 6) - 0.5) * 0.12) * cutSide(seed) * 0.9;
    const y = 1.7 - way * 0.8 + (fixedRandom(i, seed + 7) - 0.5) * 0.14;
    const size = high * (0.55 + 0.45 * Math.sin(way * Math.PI) + fixedRandom(i, seed + 8) * 0.25);
    brush.put(name, life * pictures, x, y, 0, { high: size, bias: 0.45, flip: i & 1, ...look });
  }
}

/** Small pieces of an element that fly off the cut and fall, or rise for a fall under 0. @param {GemPainter} brush
 *  @param {string} name @param {number} count @param {Moment} moment @param {number} high @param {number} fall
 *  @param {import('../gemPainter.js').PictureLook & { spins?: boolean }} [look] */
function offCut(brush, name, count, { time, amount, seed }, high, fall, { spins = false, ...look } = {}) {
  each(count, amount, (i) => {
    const age = time - 0.04 - fixedRandom(i, seed) * 0.08;
    const angle = fixedRandom(i, seed + 1) * FULL_TURN;
    const speed = 0.5 + fixedRandom(i, seed + 2) * 1.1;
    const y = thrown(1.3 + (fixedRandom(i, seed + 3) - 0.5) * 0.7, 0.5 + fixedRandom(i, seed + 4), age, fall);
    if (age <= 0 || age > 0.72 || y < 0.05) return;
    const size = (high + fixedRandom(i, seed + 5) * high * 0.6) * (1 - age * 0.7);
    const turn = spins ? turned(pictureNow(time + i)) : 0;
    const far = speed * age;
    brush.put(name, i, Math.cos(angle) * far, y, Math.sin(angle) * far * 0.6, {
      high: size,
      bias: 0.45,
      turn,
      ...look,
    });
  });
}

/** Lightning strands that run along the cut and change with every picture. @param {GemPainter} brush
 *  @param {Moment} moment @param {number} long */
function strandCut(brush, { time, amount, seed }, long) {
  if (time >= long) return;
  const beat = pictureNow(time);
  const fade = heldBetween((time - long * 0.6) / (long * 0.4)) * 0.8;
  each(2, Math.max(0.5, amount), (i) => {
    const spot = (/** @type {number} */ way) => [
      (0.5 - way) * cutSide(seed) * 1.05,
      1.75 - way * 0.9 + (fixedRandom(beat * 5 + i, 3) - 0.5) * 0.2,
      0,
    ];
    brush.stretch('strand', beat * 2 + i * 3, spot(0), spot(1), 0.75 - i * 0.2, { flip: (beat + i) & 1, fade });
  });
}

/** What each element does along a Brand's cut. @type {Readonly<Record<string, (brush: GemPainter, moment: Moment) => void>>} */
const CUTS = Object.freeze({
  fire(brush, moment) {
    alongCut(brush, 'blaze', FLAME_PICTURES, moment, 0.75, 0.5);
    offCut(brush, 'starGold', 9, moment, 0.12, -0.6);
  },
  frost(brush, moment) {
    alongCut(brush, 'frost', 8, moment, 0.72, 0.5, { wide: 1.2 });
    offCut(brush, 'crystal', 10, moment, 0.17, 3.4, { spins: true });
  },
  shock(brush, moment) {
    strandCut(brush, moment, 0.42);
    if (moment.time < 0.25) brush.put('spark', 1 + pictureNow(moment.time), 0, 1.3, 0, { high: 0.6, bias: 0.4 });
    offCut(brush, 'spark', 9, moment, 0.17, 3.2);
  },
  poison(brush, moment) {
    alongCut(brush, 'puff', 8, moment, 0.72, 0.6, { wide: 1.2, colour: 'venom' });
    offCut(brush, 'puff', 10, moment, 0.17, 2.6, { colour: 'venom' });
  },
  magic(brush, moment) {
    alongCut(brush, 'magic', 10, moment, 0.72, 0.5, { colour: 'arcane' });
    offCut(brush, 'starBlue', 12, moment, 0.16, 0.3);
  },
});

/** A small burst of an element along the hit's cut, for a Brand or a Mind.
 *  @param {'fire' | 'frost' | 'shock' | 'poison' | 'magic'} element */
export const brandOf = (element) => (/** @type {GemPainter} */ brush, /** @type {Moment} */ moment) => {
  if (!moment.foe) return;
  standOn(brush, moment.foe);
  brush.glow(0, 0, 1.9, 0.6 * (1 - moment.time / 0.45), LIGHT_OF[element]);
  CUTS[element](brush, moment);
};

/** Three claws of gold across the enemy, for the hit that Pounce made stronger. @param {GemPainter} brush
 *  @param {Moment} moment */
export function pounce(brush, { time, amount, foe }) {
  if (!foe) return;
  standOn(brush, foe);
  brush.glow(0, 0, 2.8, 0.95 * (1 - time / 0.5), [1, 0.85, 0.35]);
  if (time > 0.62) return;
  const grown = heldBetween(time / 0.13);
  const old = heldBetween((time - 0.24) / 0.38);
  if (time < 0.3) {
    const fade = heldBetween((time - 0.2) / 0.2) * 0.7;
    brush.put('burst', 1 + time * 14, 0, 1.3, 0, { high: 2.2, colour: 'gold', bias: 0.35, fade });
  }
  for (const claw of [-1, 0, 1])
    for (let i = 0; i <= 16 * grown; i++) {
      const way = i / 16;
      const high = (0.07 + 0.25 * Math.sin(way * Math.PI)) * (1 - old * 0.6);
      const y = partWay(2.1, 0.55, way) + Math.abs(claw) * partWay(-0.16, 0.16, way);
      const look = { high, bias: 0.5, fade: old * 0.9 };
      brush.put('magic', 3 + ((pictureNow(time) + i) % 2), partWay(0.42, -0.42, way) + claw * 0.42, y, 0, {
        ...look,
        colour: 'gold',
      });
    }
  const golden = { names: ['starYellow', 'starGold', 'starGold'], high: 0.32, y: 1.3, out: 1.7 };
  sparks(brush, time, 0.6, 30, { amount, seed: 3, ...golden });
}

/** The strands that tie enemies together, violet, and gold for a moment as a hit is shared. @param {GemPainter} brush
 *  @param {Moment} moment */
export function sharedFate(brush, { time, clock, amount, seconds, foe, foes, memory }) {
  if (!foe) return;
  const slow = Math.floor(clock * 7);
  const since = time - (memory.sharedAt ?? -Infinity);
  const isShared = since >= 0 && since < 0.32;
  const fade = heldBetween((time - seconds) / 0.3);
  const colour = isShared ? 'gold' : 'violet';
  foes.forEach(({ feet }, index) => {
    const reach = heldBetween((time - (index + 1) * 0.06) / 0.3);
    if (!reach) return;
    brush.stand(foe.feet);
    const [x, y, z] = brush.from(feet);
    const links = Math.max(2, Math.round(3 * amount));
    const thick = isShared ? 0.75 : 0.42;
    const how = { links, beat: slow, seed: index + 1, thick, jag: 0.16, rise: -0.22, reach, fade };
    strandChain(brush, [0, 1.15, 0], [x, y + 1.15, z], { ...how, colour });
    if (isShared)
      each(4, amount, (i) => {
        const way = since / 0.3 - i * 0.12;
        const look = { high: 0.32, bias: 0.5, twinkles: i & 1 };
        if (isUnderway(way)) brush.put('starGold', 0, x * way, 1.1 + y * way, z * way, look);
      });
  });
  [foe, ...foes].forEach((body, index) => {
    if (time < index * 0.1) return;
    standOn(brush, body);
    const look = { high: isShared ? 1.25 : 0.8, bias: 0.4, fade: Math.max(fade, 0.1), flip: slow & 1 };
    brush.put('strand', slow + index, 0, 1.15, 0, { ...look, colour });
  });
}

/** Rot that leaps from the dead to the next enemy, and takes hold there. @param {GemPainter} brush
 *  @param {Moment} moment */
export function contagion(brush, { time, amount, at, foe }) {
  if (!foe) return;
  const way = (time - 0.15) / 0.6;
  brush.stand(at);
  const [endX, endY, endZ] = brush.from(foe.feet);
  if (way < 1.25)
    each(15, amount, (i) => {
      const back = heldBetween(way - i * 0.035);
      if (way - i * 0.035 < 0 || (way > 1 && i > 6)) return;
      const eased = back * back * (3 - 2 * back);
      const [shakeX, shakeY, shakeZ] = [30, 31, 32].map((use) => (fixedRandom(i, use) - 0.5) * (0.35 + i * 0.012));
      const y = partWay(0.8, endY + 1.1, eased) + Math.sin(eased * Math.PI) * 0.75;
      const isFlame = i % 4 === 3;
      const look = { high: 0.52 - i * 0.02, flip: i & 1, bias: 0.2, fade: Math.max(0, way - 1) * 3 };
      const picture = isFlame ? 3 + (pictureNow(time + i) % 4) : pictureNow(time) + i;
      brush.put(isFlame ? 'blaze' : 'poison', picture, endX * eased + shakeX, y + shakeY, endZ * eased + shakeZ, look);
    });
  if (way < 0.95) return;
  standOn(brush, foe);
  const age = time - 0.75;
  brush.glow(0, 0, 1.2, 0.35 * (1 - age / 1.2), [0.7, 1, 0.35]);
  each(7, amount, (i) =>
    puff(
      brush,
      age / 0.5,
      [(fixedRandom(i, 40) - 0.5) * 0.8, 0.8 + fixedRandom(i, 41) * 0.8, -0.2],
      0.7,
      'venom',
      i & 1,
    ),
  );
  bodyFlames(brush, age + 0.1, 1.2, amount * 0.7, 20);
  each(9, amount, (i) => {
    const angle = fixedRandom(i, 3) * FULL_TURN + time * 0.8;
    const fade = Math.max(0.25, heldBetween(age / 1.2));
    const look = { high: 0.3 + fixedRandom(i, 7) * 0.16, fade, flip: i & 1, bias: Math.sin(angle) < 0 ? 0.25 : 0 };
    brush.put(
      'poison',
      pictureNow(time * 0.7) + i,
      Math.cos(angle) * 0.45,
      0.2 + fixedRandom(i, 6) * 1.25,
      Math.sin(angle) * 0.35,
      look,
    );
  });
}
