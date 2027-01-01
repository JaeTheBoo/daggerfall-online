// @ts-check
// How the armour gems look: what answers an enemy's blow, a landing or a dodge, round the player's own body.
import { heldBetween, fixedRandom, partWay, pictureNow, FULL_TURN } from '../fixedRandom.js';
import { drawCrystalShield, GLASS } from './crystalShield.js';
import {
  bodyFlames,
  DUSTS,
  each,
  frostPuff,
  isUnderway,
  LIGHT_OF,
  puff,
  risingStars,
  stones,
  strandRing,
  thrown,
  turned,
  twinkling,
} from './lookParts.js';
import { shocked, standOn } from './strikeLooks.js';

/** @typedef {import('./lookParts.js').GemPainter} GemPainter */
/** @typedef {import('./lookParts.js').Moment} Moment */
/** @typedef {import('./lookParts.js').Body} Body */
/** @typedef {import('../gemPainter.js').Spot} Spot */

/** Stands the brush on the player, ahead being where the eye looks if it is their own. @param {GemPainter} brush
 *  @param {Moment} moment */
export const standOnPlayer = (brush, { player, isInside }) =>
  brush.stand(player, { ahead: isInside ? 'eye' : 'north' });

/** How far a body stands from the brush over the ground. @param {GemPainter} brush @param {Body} body */
function metresTo(brush, body) {
  const [x, , z] = brush.from(body.feet);
  return Math.hypot(x, z);
}

/** A wave of dust and stones out over the ground. @param {GemPainter} brush @param {Moment} moment */
export function aftershock(brush, { time, amount, at }) {
  brush.stand(at);
  for (const wave of [0, 1])
    each(30, amount, (i, count) => {
      const life = (time - wave * 0.13) / (0.6 + fixedRandom(i, wave) * 0.25);
      const angle = ((i + fixedRandom(i, 2 + wave)) / count) * FULL_TURN;
      const far = 0.6 + Math.sqrt(heldBetween(life)) * (2.5 - wave * 0.9);
      const spot = [Math.cos(angle) * far, 0.2 + heldBetween(life) * 0.45, Math.sin(angle) * far];
      puff(brush, life, spot, 0.7 + fixedRandom(i, 4) * 0.35, DUSTS[(i + wave) % 3], i & 1);
    });
  each(40, amount, (i) => {
    const far = 0.7 + fixedRandom(i, 5) * 2.4;
    const age = time - far * 0.07;
    const angle = fixedRandom(i, 6) * FULL_TURN;
    const y = thrown(0.08, 1.8 + fixedRandom(i, 7) * 2, age, 5.5);
    const look = { high: 0.13 + fixedRandom(i, 8) * 0.13, turn: turned(pictureNow(time + i)) };
    if (age > 0 && y > 0)
      brush.put(i & 1 ? 'stoneA' : 'stoneB', 0, Math.cos(angle) * far, y, Math.sin(angle) * far, {
        ...look,
        colour: 'basalt',
      });
  });
}

/** Sand that turns round the player, thin in front of the eye. @param {GemPainter} brush @param {Moment} moment */
export function dustVeil(brush, moment) {
  const { time, amount, seconds, isInside } = moment;
  standOnPlayer(brush, moment);
  const full = heldBetween(time / 0.35) * heldBetween((seconds + 0.4 - time) / 0.45);
  const fade = 1 - full;
  each(210, amount, (i) => {
    const layer = i % 4;
    const y = 0.15 + fixedRandom(i, 2) ** 1.5 * 2.3;
    if (y > full * 2.6 || (layer && isInside && y > 0.95 && y < 2.05)) return;
    const far = (isInside ? 1.5 : 1.1) + fixedRandom(i, 1) * 1.9;
    const angle = fixedRandom(i, 3) * FULL_TURN + time * (0.9 + layer * 0.25);
    brush.put('puff', 1 + (Math.floor(time * 5 + i) % 4), Math.cos(angle) * far, y, Math.sin(angle) * far, {
      ...{ high: 0.5 + fixedRandom(i, 4) * 0.35, wide: 1.35, colour: i % 3 ? 'sand' : 'dustDark', flip: i & 1, fade },
    });
  });
  each(16, amount, (i) => {
    const angle = fixedRandom(i, 5) * FULL_TURN + time * 1.9;
    const y = 0.5 + fixedRandom(i, 6) * 1.6;
    const look = { high: 1.1, colour: /** @type {const} */ ('grains'), fade };
    brush.put('dust', 1 + (pictureNow(time + i) % 3), Math.cos(angle) * 2.3, y, Math.sin(angle) * 2.3, look);
  });
}

/** Ice round each frozen enemy, that flies apart as it thaws. @param {GemPainter} brush @param {Moment} moment
 *  @param {number} delay how long the cold takes to a metre */
function iceOnFoes(brush, { time, amount, seconds, foes, at }, delay) {
  foes.forEach((foe, index) => {
    brush.stand(at);
    const age = time - metresTo(brush, foe) * delay;
    standOn(brush, foe);
    if (age > 0 && age < seconds + 0.15) {
      const grown = heldBetween(age / 0.15) * heldBetween((seconds + 0.15 - age) / 0.15);
      each(5, amount, (i, count) => {
        const angle = (i / count) * FULL_TURN + index;
        const high = (0.42 + fixedRandom(i + index * 9, 1) * 0.25) * grown;
        const look = { high, foot: true, flip: i & 1, bias: Math.sin(angle) < 0 ? 0.3 : 0 };
        if (high > 0) brush.put('crystal', i * 3, Math.cos(angle) * 0.4, -0.12, Math.sin(angle) * 0.35, look);
      });
    }
    const thawed = age - seconds;
    if (thawed > 0)
      each(6, amount, (i) => {
        const angle = fixedRandom(i + index * 13, 2) * FULL_TURN;
        const y = thrown(1 + fixedRandom(i, 3) * 0.8, 1.4, thawed);
        const look = { high: 0.19, turn: turned(pictureNow(time + i)), bias: 0.3 };
        if (y > 0) brush.put('crystal', i, Math.cos(angle) * thawed * 1.7, y, Math.sin(angle) * thawed * 1.2, look);
        const spot = [(fixedRandom(i, 4) - 0.5) * 0.8, 0.5 + fixedRandom(i, 5) * 1.3, -0.2];
        frostPuff(brush, thawed / 0.5, spot, 0.7, i & 1);
      });
  });
}

/** @param {GemPainter} brush @param {Moment} moment */
export function frostNova(brush, moment) {
  const { time, amount, at, isInside } = moment;
  brush.stand(at);
  brush.glow(0, 0, 5.5, 0.55 * (1 - time / 0.8), LIGHT_OF.frost);
  if (!isInside && time < 0.14) brush.put('crystal', pictureNow(time), 0, 1.05, 0, { high: 1.5, bias: 0.4 });
  if (time < 0.9)
    each(44, amount, (i, count) => {
      const way = time / 0.42;
      const angle = ((i + fixedRandom(i, 6) * 0.6) / count) * FULL_TURN;
      const far = (isInside ? 0.9 : 0.5) + heldBetween(way) * 4.4;
      const [x, z] = [Math.cos(angle) * far, Math.sin(angle) * far];
      const look = { high: 0.34 + fixedRandom(i, 8) * 0.3, turn: turned(pictureNow(time + i)) };
      if (way < 1) brush.put('crystal', i, x, 0.35 + fixedRandom(i, 7) * 0.7, z, look);
      const life = (time - 0.03) / (0.6 + fixedRandom(i, 9) * 0.25);
      const spot = [x * 0.93, 0.35 + fixedRandom(i, 10) * 0.5, z * 0.93];
      frostPuff(brush, life, spot, 0.75 + heldBetween(way) * 0.35, i & 1);
    });
  iceOnFoes(brush, moment, 0.07);
}

/** How far Breakwater's wave has run. @param {number} time */
const waveFront = (time) => 0.6 + heldBetween(time / 0.75) ** 0.8 * 5.8;

/** @param {GemPainter} brush @param {Moment} moment */
export function breakwater(brush, { time, amount, at }) {
  brush.stand(at);
  const end = heldBetween((time - 0.72) / 0.45);
  const front = waveFront(time);
  [0.8, 0.5, 0.22].forEach((curl, row) => {
    const far = Math.max(0.3, front - row * 0.38);
    each(14 + far * 9, amount, (i, count) => {
      const angle = ((i + fixedRandom(i, row) * 0.7) / count) * FULL_TURN;
      const y = curl * (1 - end * 0.7);
      const picture = Math.min(7, 1 + ((pictureNow(time) + i) % 3) + Math.round(end * 4));
      brush.put('frost', picture, Math.cos(angle) * far, y, Math.sin(angle) * far, {
        ...{ high: (1.1 - row * 0.12) * (0.8 + fixedRandom(i, 3 + row) * 0.4), wide: 1.5, flip: i & 1 },
        colour: row ? 'water' : 'foam',
      });
    });
  });
  each(46, amount, (i) => {
    const age = time - fixedRandom(i, 7) * 0.6;
    const angle = fixedRandom(i, 8) * FULL_TURN;
    const far = waveFront(time - age) + age * 1.5;
    const y = thrown(0.9, 1.4 + fixedRandom(i, 9) * 1.4, age);
    if (age > 0 && y > 0) brush.put('starBlue', 0, Math.cos(angle) * far, y, Math.sin(angle) * far, { high: 0.13 });
  });
}

/** How long the ring of Reflect takes to open, and the spell to fly back, in seconds. */
const RING_OPENS_S = 0.12;
const FLIES_BACK_S = 0.5;
/** The picture of each element's spell in flight. */
export const SPELL_PICTURES = Object.freeze({
  fire: 'fire',
  frost: 'crystal',
  shock: 'ball',
  poison: 'poison',
  magic: 'magic',
});
/** @param {string | null} element */
export const spellPicture = (element) =>
  SPELL_PICTURES[/** @type {keyof typeof SPELL_PICTURES} */ (element ?? 'magic')] ?? 'magic';

/** A ring of gold in front of the player, and the enemy's spell on its way back. @param {GemPainter} brush
 *  @param {Moment} moment */
export function sendsSpellBack(brush, { time, amount, at, foe, element, isInside }) {
  if (!foe) return;
  brush.stand(at, { ahead: foe.feet });
  const ring = isInside ? 1.65 : 0.95;
  const [, endY, endZ] = brush.from(foe.feet);
  brush.glow(0, 0.8, 2.4, 0.6 * (1 - time / 0.4), [1, 0.85, 0.4]);
  const way = time / FLIES_BACK_S;
  if (way < 1)
    each(5, Math.max(0.4, amount), (i) => {
      const back = heldBetween(way - i * 0.035);
      const shake = i ? (fixedRandom(i, pictureNow(time) % 9) - 0.5) * 0.2 : 0;
      const look = { high: 0.95 - i * 0.13, near: 0.8, flip: true };
      brush.put(
        spellPicture(element),
        pictureNow(time) + i,
        0,
        partWay(1.25, endY + 1.15, back) + shake,
        partWay(ring, endZ, back),
        look,
      );
    });
  if (time < 0.75) {
    const open = heldBetween(time / RING_OPENS_S);
    const fade = heldBetween((time - 0.4) / 0.35);
    const wide = 0.55 + open * 0.4;
    each(11, amount, (i, count) => {
      const angle = (i / count) * FULL_TURN + time * 5;
      brush.put('magic', pictureNow(time) + i, Math.cos(angle) * wide, 1.2 + Math.sin(angle) * wide, ring, {
        ...{ high: 0.62, colour: 'gold', fade, near: 0.4 },
      });
    });
    if (time < 0.2)
      brush.put('magic', 2 + (pictureNow(time) % 3), 0, 1.25, ring, { high: 0.8, colour: 'gold', near: 0.4 });
    each(16, amount, (i) => {
      const life = time / 0.6;
      const angle = fixedRandom(i, 1) * FULL_TURN;
      if (!isUnderway(life)) return;
      const spot = [Math.cos(angle) * (0.9 + life), 1.2 + Math.sin(angle) * (0.9 + life * 0.7)];
      brush.put('starGold', 0, spot[0], spot[1], ring + life * fixedRandom(i, 2), {
        high: 0.24 - life * 0.12,
        near: 0.4,
      });
    });
  }
  const struck = time - FLIES_BACK_S;
  if (struck <= 0) return;
  standOn(brush, foe);
  spellLands(brush, element, struck, amount, 1.1, 0.8, 3);
}

/** What an element's spell does as it lands on a body. @param {GemPainter} brush @param {string | null} element
 *  @param {number} time @param {number} amount @param {number} high @param {number} wide @param {number} seed */
export function spellLands(brush, element, time, amount, high, wide, seed) {
  const tint = LIGHT_OF[/** @type {keyof typeof LIGHT_OF} */ (element ?? 'magic')] ?? LIGHT_OF.magic;
  brush.glow(0, 0, 1.4 + wide, 0.7 * (1 - time / 0.45), tint);
  const names = { fire: 'blaze', frost: 'frost', poison: 'puff', magic: 'burst', shock: 'spark' };
  const name = names[/** @type {keyof typeof names} */ (element ?? 'magic')] ?? 'burst';
  const pictures = brush.sprites[name]?.frames.length ?? 1;
  each(9, amount, (i) => {
    const life = (time - fixedRandom(i, seed) * 0.08) / 0.5;
    if (!isUnderway(life)) return;
    const angle = fixedRandom(i, seed + 1) * FULL_TURN;
    const far = Math.sqrt(life) * fixedRandom(i, seed + 2) * wide;
    const look = { high: high * (0.7 + fixedRandom(i, seed + 3) * 0.5), bias: 0.5, flip: i & 1 };
    const colour = element === 'poison' ? 'venom' : 'plain';
    brush.put(name, life * pictures, Math.cos(angle) * far, 1.1 + Math.sin(angle) * far * 0.8, 0, { ...look, colour });
  });
}

/** How many blows Static Charge gathers before its wave. */
export const CHARGES = 5;

/** The strands that circle the player, one for each blow. @param {GemPainter} brush @param {Moment} moment */
export function staticCharge(brush, moment) {
  const { time, clock, count, memory, isInside } = moment;
  const beat = pictureNow(clock);
  standOnPlayer(brush, moment);
  brush.glow(0, isInside ? 1.4 : 0, 1.4, 0.12 * count, [0.55, 0.85, 1]);
  for (let i = 0; i < count; i++) {
    const angle = (i / CHARGES) * FULL_TURN + clock * 2.4;
    const age = time - (memory.charged?.[i] ?? 0);
    const far = isInside ? 1.5 : 0.5;
    const x = Math.cos(angle) * far;
    const y = isInside ? 0.85 + (i % 3) * 0.18 : 0.55 + (i % 3) * 0.45;
    const z = isInside ? 1.5 + Math.sin(angle) * 0.4 : Math.sin(angle) * far;
    const high = 0.72 + 0.4 * heldBetween(1 - age / 0.2);
    brush.put('strand', beat + i * 2, x, y, z, { high, near: 0.6, flip: (beat + i) & 1 });
    if (age < 0.3) brush.put('spark', age * 12, x, y, z, { high: 0.85, near: 0.6, bias: 0.05 });
  }
}

/** Rings of lightning out from where the player stood at the last blow. @param {GemPainter} brush
 *  @param {Moment} moment */
export function chargeWaveAt(brush, { time, clock, amount, at, isInside }) {
  const beat = pictureNow(clock);
  brush.stand(at);
  brush.glow(0, 0, 4.4, 0.8 * (1 - time / 0.6), [0.5, 0.8, 1]);
  const far = 0.5 + heldBetween(time / 0.34) * 3.6;
  const fade = heldBetween((time - 0.36) / 0.36) * 0.9;
  for (const ring of [0, 1, 2]) {
    const out = far - ring * 0.5;
    const count = Math.round((9 + far * 3) * Math.max(0.6, amount));
    if (out > 0.4) strandRing(brush, 0.35 + ring * 0.45, out, count, 0.85 - ring * 0.2, beat + ring * 5, fade);
  }
  if (!isInside && time < 0.2) brush.put('spark', 1 + time * 12, 0, 1, 0, { high: 1.3, bias: 0.4 });
}

/** The wave of a Static Charge on the enemies it reached. @param {GemPainter} brush @param {Moment} moment */
export function chargedFoes(brush, { time, amount, foes, at }) {
  foes.forEach((foe, index) => {
    brush.stand(at);
    shocked(brush, foe, time - metresTo(brush, foe) * 0.08, amount, index, 1.5);
  });
}

/** Rings of steel in front of the shield, and one over the ground. @param {GemPainter} brush @param {Moment} moment */
export function ringingShield(brush, { time, amount, player, isInside }) {
  brush.stand(player, { ahead: 'eye' });
  const front = isInside ? 1.3 : 0.55;
  brush.glow(0, 0, 3, 0.55 * (1 - time / 0.6), [0.9, 0.95, 1.05]);
  for (const ring of [0, 1, 2, 3]) {
    const age = time - ring * 0.13;
    if (age <= 0 || age > 0.55) continue;
    const far = (0.3 + age * 2.6) * (isInside ? 0.8 : 1);
    const end = heldBetween((age - 0.22) / 0.33);
    const look = { high: (isInside ? 0.25 : 0.42) * (1 - end * 0.4), fade: end, near: 0.4 };
    each(9 + far * (isInside ? 17 : 11), amount, (i, count) => {
      const angle = ((i + ring * 0.5) / count) * FULL_TURN;
      const y = 1.2 + Math.sin(angle) * far;
      if (y > 0.1)
        brush.put('magic', 3 + ((pictureNow(time) + i) % 4), Math.cos(angle) * far, y, front, {
          ...look,
          colour: 'plate',
        });
    });
  }
  each(36, amount, (i, count) => {
    const way = time / 0.38;
    const angle = ((i + fixedRandom(i, 1) * 0.6) / count) * FULL_TURN;
    const far = 0.4 + heldBetween(way) * 2.6;
    if (way > 1.5) return;
    brush.put('starBlue', 0, Math.cos(angle) * far, 0.25 + fixedRandom(i, 2) * 0.35, Math.sin(angle) * far, {
      ...{ high: 0.24 + fixedRandom(i, 3) * 0.12, colour: 'steel', fade: heldBetween((way - 0.9) / 0.6) },
    });
  });
  if (time < 0.15) {
    const look = { high: isInside ? 0.36 : 0.75, near: 0.4, bias: 0.3 };
    brush.put('starBlue', 0, 0.1, 1.25, front + 0.1, { ...look, colour: 'steel' });
  }
}

/** How long Shatterward's glass stands whole before it flies apart, in seconds. */
const SHATTERS_S = 1 / 8;

/** @param {GemPainter} brush @param {Moment} moment */
export function shatterward(brush, moment) {
  const { exact, at, foes } = moment;
  const broken = exact - SHATTERS_S;
  brush.stand(at);
  brush.glow(0, 0, 4.3, 0.75 * (1 - broken / 0.7), [0.85, 0.5, 1]);
  drawCrystalShield(brush, moment, GLASS.violet, { made: 3 + exact, broken, struck: exact, fast: 7 });
  for (const foe of foes) {
    brush.stand(at);
    const age = broken - metresTo(brush, foe) * 0.1;
    if (age <= 0 || age > 0.45) continue;
    standOn(brush, foe);
    brush.put('burst', 1 + age * 16, 0, 1.15, 0, { high: 1.9, colour: 'arcane', bias: 0.4 });
  }
}

/** The shield that Overflow's healing makes. It stands until it is used up. @param {GemPainter} brush
 *  @param {Moment} moment */
export function overflow(brush, moment) {
  const { time, exact, player, memory, amount, isInside } = moment;
  brush.stand(player, { ahead: isInside ? 'eye' : 'north' });
  risingStars(brush, time, 1.2, 26, { amount, seed: 1, ahead: isInside ? 2 : 0 });
  brush.stand(player);
  const struck = memory.struckAt === undefined ? -1 : exact - memory.struckAt;
  drawCrystalShield(brush, moment, GLASS.opal, { made: exact, broken: -1, struck, fast: 0 });
}

/** The same shield as the last of it is used up. @param {GemPainter} brush @param {Moment} moment */
export function shieldBreaks(brush, moment) {
  const { exact, at, memory } = moment;
  brush.stand(at);
  drawCrystalShield(brush, moment, GLASS.opal, {
    made: (memory.stood ?? 1) + exact,
    broken: exact,
    struck: -1,
    fast: 3.6,
  });
}

/** Where stone `index` circles the player now. @param {number} index @param {number} clock @param {boolean} isInside
 *  @returns {Spot} */
function stoneOrbit(index, clock, isInside) {
  const far = isInside ? 1.5 : 1;
  const angle = (index / 3) * FULL_TURN + clock * 2.5;
  const y = 1.15 + Math.sin(clock * 3 + index * 2) * 0.12;
  return [Math.cos(angle) * far, y, Math.sin(angle) * far + (isInside ? 0.9 : 0)];
}

/** How long a stone takes to rise to where it circles, in seconds. */
const STONE_RISES_S = 0.35;

/** The stones that circle the player. @param {GemPainter} brush @param {Moment} moment */
export function circlingStones(brush, moment) {
  const { time, clock, amount, count, memory, isInside } = moment;
  standOnPlayer(brush, moment);
  for (let index = 0; index < count; index++) {
    const age = time - (memory.raised?.[index] ?? 0);
    const spot = (/** @type {number} */ back) => {
      const [x, y, z] = stoneOrbit(index, clock - back, isInside);
      return [x, partWay(-0.3, y, 1 - (1 - heldBetween((age - back) / STONE_RISES_S)) ** 2), z];
    };
    const [x, y, z] = spot(0);
    const high = (0.4 + index * 0.04) * (isInside ? 0.8 : 1);
    brush.put('stoneA', 0, x, y, z, { high, colour: 'pebble', turn: turned(pictureNow(clock) + index * 2), near: 0.7 });
    each(4, amount, (i) => {
      const [tailX, tailY, tailZ] = spot(0.05 + i * 0.05);
      const look = { high: 0.1, turn: turned(pictureNow(clock + i)), near: 0.7 };
      const drop = 0.12 + fixedRandom(i, index) * 0.14;
      if (age > 0.4)
        brush.put(i & 1 ? 'stoneA' : 'stoneB', 0, tailX, tailY - drop, tailZ, { ...look, colour: 'pebble' });
    });
    if (age < 0.6)
      each(6, amount, (i, all) => {
        const angle = (i / all) * FULL_TURN;
        const at = [x + Math.cos(angle) * (0.2 + age * 0.6), 0.2 + age * 0.4, z + Math.sin(angle) * 0.3];
        puff(brush, age / 0.55, at, 0.45, DUSTS[i % 3], i & 1);
      });
  }
}

/** How long a stone waits in a blow's way, and then flies at who struck, in seconds. */
const STONE_GUARDS_S = 0.1;
const STONE_FLIES_S = 0.24;
/** How long after a stone goes it strikes. */
export const STONE_LANDS_S = STONE_GUARDS_S + STONE_FLIES_S;

/** A stone takes a blow and flies at who struck it. @param {GemPainter} brush @param {Moment} moment */
export function stoneFlies(brush, { time, amount, at, foe }) {
  if (!foe) return;
  brush.stand(at, { ahead: foe.feet });
  const [, endY, endZ] = brush.from(foe.feet);
  const guard = Math.max(0.5, endZ * 0.33);
  stones(brush, time, 10, { spot: [0, 1.3, guard], seed: 30, colour: 'pebble', out: 1.9, up: 1.5, high: 0.09, amount });
  const way = heldBetween((time - STONE_GUARDS_S) / STONE_FLIES_S);
  if (way < 1) {
    const look = { high: 0.44, colour: /** @type {const} */ ('pebble'), turn: turned(pictureNow(time)), near: 0.6 };
    brush.put('stoneA', 0, 0, partWay(1.3, endY + 1.2, way), partWay(guard, endZ, way), look);
    return;
  }
  const landed = time - STONE_GUARDS_S - STONE_FLIES_S;
  standOn(brush, foe);
  const chips = { seed: 40, colour: /** @type {const} */ ('pebble'), out: 2.6, up: 2.4, bias: 0.3 };
  stones(brush, landed, 16, { spot: [0, 1.2, -0.1], ...chips, amount });
  for (let i = 0; i < 4; i++) {
    const spot = [(fixedRandom(i, 48) - 0.5) * 0.7, 1.1 + (fixedRandom(i, 49) - 0.5) * 0.6, -0.25];
    puff(brush, landed / 0.5, spot, 0.7, DUSTS[i % 3], i & 1);
  }
}

/** How far Slipped Moment reaches, in metres. */
const SLIPPED_M = 8;

/** A ring of steel dust, and specks that hang in the slow air. @param {GemPainter} brush @param {Moment} moment */
export function slippedMoment(brush, { time, amount, seconds, at }) {
  brush.stand(at);
  const far = heldBetween(time / 0.35) * SLIPPED_M;
  const fade = 1 - heldBetween((seconds + 0.1 - time) / 0.2);
  if (time < 0.42)
    each(54, amount, (i, count) => {
      const angle = ((i + fixedRandom(i, 1) * 0.6) / count) * FULL_TURN;
      const high = (0.7 + fixedRandom(i, 3) * 0.4) * (1 - heldBetween((time - 0.2) / 0.3) * 0.6);
      const y = 0.3 + fixedRandom(i, 2) * 0.5;
      const look = { high, colour: /** @type {const} */ ('steel') };
      brush.put(
        'dust',
        1 + ((pictureNow(time) + i) % 3),
        Math.cos(angle) * (0.2 + far),
        y,
        Math.sin(angle) * (0.2 + far),
        look,
      );
    });
  each(40, amount, (i) => {
    const out = 1 + Math.sqrt(fixedRandom(i, 5)) * 6.6;
    const angle = fixedRandom(i, 4) * FULL_TURN;
    const y = 0.3 + ((fixedRandom(i, 6) + time * 0.05) % 1) * 2;
    if (out < far)
      brush.put('starBlue', 0, Math.cos(angle) * out, y, Math.sin(angle) * out, { high: 0.09, colour: 'steel', fade });
  });
}

/** Magic that takes a part of a blow, in front of the player. @param {GemPainter} brush @param {Moment} moment */
export function arcaneSkin(brush, { time, amount, player, seed, isInside }) {
  brush.stand(player, { ahead: 'eye' });
  brush.glow(0, isInside ? 1.2 : 0, 1.6, 0.6 * (1 - time / 0.4), LIGHT_OF.magic);
  const side = (seed & 1 ? -1 : 1) * (isInside ? 0.42 : 0.3);
  const [y, z] = isInside ? [1.35, 1.3] : [1.3, 0.15];
  if (time < 0.42)
    each(2, Math.max(0.5, amount), (i) => {
      const look = { bias: 0.5, near: 0.4, fade: heldBetween((time - 0.24) / 0.18) * 0.8, flip: i & 1 };
      const high = (isInside ? 0.42 : 1.15) * (1 - i * 0.25);
      brush.put('spark', time * 12 + i, side + i * 0.12, y - i * 0.15, z, { high, colour: 'lilac', ...look });
    });
  each(26, amount, (i) => {
    const life = time / (0.4 + fixedRandom(i, 1) * 0.35);
    if (!isUnderway(life)) return;
    const angle = fixedRandom(i, 2 + (seed % 7)) * FULL_TURN;
    const far = (0.35 + fixedRandom(i, 5) * 0.75) * Math.sqrt(life);
    const up = y + Math.sin(angle) * far - life * life * 0.5;
    const look = { high: (0.24 - life * 0.12) * (isInside ? 0.7 : 1), bias: 0.5, near: 0.4 };
    if (up > 0.05)
      brush.put(i % 3 ? 'starBlue' : 'starCross', 0, side + Math.cos(angle) * far, up, z, { ...look, colour: 'lilac' });
  });
  if (isInside) return;
  each(12, amount, (i) => {
    const life = (time - fixedRandom(i, 8) * 0.1) / 0.3;
    const angle = fixedRandom(i, 9) * FULL_TURN;
    if (!isUnderway(life)) return;
    const spot = [
      partWay(Math.cos(angle) * 0.45, side, life),
      partWay(0.4 + fixedRandom(i, 10) * 1.3, y, life),
      partWay(Math.sin(angle) * 0.3, z, life),
    ];
    const look = { high: 0.26, colour: /** @type {const} */ ('arcane'), bias: 0.4 };
    brush.put('magic', 2 + (pictureNow(time + i) % 5), spot[0], spot[1], spot[2], look);
  });
}

/** How far the player's second jump leaves its cloud under them, in metres. */
const CLOUD_M = 0.78;

/** A small cloud under the feet that jumped from it. @param {GemPainter} brush @param {Moment} moment */
export function skyStep(brush, { time, amount, at, isInside }) {
  brush.stand([at[0], at[1] - CLOUD_M, at[2]], { ahead: isInside ? 'eye' : 'north' });
  const [ahead, wide] = isInside ? [1.4, 1.3] : [0, 1];
  each(22, amount, (i, count) => {
    const life = (time - fixedRandom(i, 1) * 0.06) / (0.75 + fixedRandom(i, 2) * 0.35);
    const angle = ((i + fixedRandom(i, 3)) / count) * FULL_TURN;
    const far = (0.12 + Math.sqrt(heldBetween(life)) * (0.55 + fixedRandom(i, 4) * 0.45)) * wide;
    const y = CLOUD_M - 0.05 - heldBetween(life) * 0.3 + fixedRandom(i, 5) * 0.14;
    const spot = [Math.cos(angle) * far, y, ahead + Math.sin(angle) * far * 0.8];
    puff(brush, life, spot, 0.6 + fixedRandom(i, 6) * 0.35, 'mist', i & 1);
  });
  each(12, amount, (i) => {
    const age = time - fixedRandom(i, 7) * 0.1;
    const angle = fixedRandom(i, 8) * FULL_TURN;
    const far = (0.6 + fixedRandom(i, 9) * 1.1) * age;
    const y = CLOUD_M + 0.1 - 1.6 * age * age;
    const look = { high: 0.13, fade: heldBetween((age - 0.35) / 0.35), twinkles: twinkling(time, i) };
    if (age > 0 && age < 0.7) brush.put('starBlue', 0, Math.cos(angle) * far, y, ahead + Math.sin(angle) * far, look);
  });
}

/** One flame of the trail that a runner leaves. @param {GemPainter} brush @param {Moment} moment */
export function fireTrail(brush, { time, amount, seconds, seed, at }) {
  const left = heldBetween((seconds - time) / 1.1);
  if (!left) return;
  brush.stand(at);
  brush.glow(0, 0, 0.9, 0.5 * heldBetween((seconds - time) / 0.8), LIGHT_OF.fire);
  const born = heldBetween(time / 0.15);
  each(17, amount, (index) => {
    const i = index + (seed % 64) * 17;
    const x = (fixedRandom(i, 1) - 0.5) * 0.9;
    const z = (fixedRandom(i, 2) - 0.5) * 0.9;
    const life = (fixedRandom(i, 3) + time * (1.2 + fixedRandom(i, 4) * 0.6)) % 1;
    const high = (0.5 + fixedRandom(i, 5) * 0.4) * born * (0.45 + left * 0.55) * (1 - life * 0.35);
    brush.put('blaze', 3 + life * 6, x, 0.2 + life * 0.42, z, { high, flip: i & 1, near: 1 });
    if (index % 4 === 0) {
      const rise = (fixedRandom(i, 6) + time * 0.7) % 1;
      const look = { high: 0.1 * (1 - rise * 0.5), fade: Math.max(1 - left, rise * 0.7), near: 1 };
      brush.put('starGold', 0, x, 0.3 + rise * 1.3, z, look);
    }
    if (index % 7 === 0 && left < 0.6) {
      const rise = (fixedRandom(i, 7) + time * 0.6) % 1;
      brush.put('puff', 2 + rise * 5, x, 0.4 + rise * 0.9, z, { high: 0.4, colour: 'smoke', fade: 0.3 + rise * 0.5 });
    }
  });
}

/** Stars round a copy of the player, that scatter as it goes. The copy itself is a body's picture (gemFxEngine.js).
 *  @param {GemPainter} brush @param {Moment} moment */
export function copyStars(brush, { time, amount, seconds, at }) {
  brush.stand(at, { ahead: 'eye' });
  const end = heldBetween((time - seconds) / 0.35);
  each(9, amount, (i) => {
    const life = (fixedRandom(i, 1) + time * 0.55) % 1;
    const angle = fixedRandom(i, 2) * FULL_TURN;
    const fade = Math.max(end, heldBetween((life - 0.7) / 0.3));
    const look = { high: 0.15 - life * 0.06, near: 0.6, fade, twinkles: twinkling(time, i) };
    brush.put('starBlue', 0, Math.cos(angle) * 0.5, 0.15 + life * 1.75, Math.sin(angle) * 0.35, look);
  });
  if (time < 0.3) brush.put('dust', pictureNow(time) % 4, 0, 1.15, 0, { high: 1.5, near: 0.6, bias: 0.2 });
  if (end > 0)
    each(26, amount, (i) => {
      const angle = fixedRandom(i, 3) * FULL_TURN;
      const far = 0.25 + end * fixedRandom(i, 4) * 0.8;
      const y = 0.2 + fixedRandom(i, 5) * 1.6 + end * 0.3;
      const look = { high: 0.17, near: 0.6, fade: end * 0.6 };
      brush.put('starBlue', 0, Math.cos(angle) * far, y, Math.sin(angle) * far * 0.5, look);
    });
}

/** Flames on a body that a gem's fire caught, for `seconds`. @param {GemPainter} brush @param {Moment} moment */
export function catchesFire(brush, { time, amount, seconds, seed, foe }) {
  if (!foe) return;
  standOn(brush, foe);
  bodyFlames(brush, time, seconds, amount, seed % 50);
}
