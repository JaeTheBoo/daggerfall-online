// @ts-check
// How the accessory gems look: what goes with the player, heals, draws in gold, and stays of a spell.
import { heldBetween, fixedRandom, partWay, pictureNow, FULL_TURN } from '../fixedRandom.js';
import { spellLands, spellPicture, standOnPlayer } from './guardLooks.js';
import {
  bolt,
  each,
  fireBurst,
  isUnderway,
  LIGHT_OF,
  risingStars,
  sparks,
  thrown,
  turned,
  twinkling,
} from './lookParts.js';
import { standOn } from './strikeLooks.js';

/** @typedef {import('./lookParts.js').GemPainter} GemPainter */
/** @typedef {import('./lookParts.js').Moment} Moment */
/** @typedef {import('../gemPainter.js').Spot} Spot */
/** @typedef {import('../gemColours.js').GemColour} GemColour */

/** How long an orb takes to form, and to be gone once it is taken, in seconds. */
const ORB_FORMS_S = 0.85;
const ORB_GOES_S = 0.18;

/** The orb of a Soul Lantern: it waits where an enemy fell, until somebody takes it. @param {GemPainter} brush
 *  @param {Moment} moment */
export function soulLantern(brush, moment) {
  const { time, amount, at, seconds, player, memory, isInside } = moment;
  const taken = memory.takenAt === undefined ? -1 : time - memory.takenAt;
  if (taken >= 0 && memory.isMine) {
    brush.stand(player, { ahead: isInside ? 'eye' : 'north' });
    brush.glow(0, 0, 2, 0.5 * (1 - taken / 0.6), [0.7, 0.9, 1]);
    risingStars(brush, taken, 1.1, 26, { amount, seed: 9, ahead: isInside ? 1.8 : 0 });
  }
  brush.stand(at, { ahead: 'eye' });
  if (time > 0.1 && time < 1.1)
    each(16, amount, (i) => {
      const life = (time - 0.1 - fixedRandom(i, 1) * 0.35) / 0.55;
      if (!isUnderway(life)) return;
      const angle = fixedRandom(i, 2) * FULL_TURN + life * 4;
      const far = (1 - life) * 0.8;
      const y = partWay(0.2 + fixedRandom(i, 3) * 1.2, 1, life);
      brush.put('starYellow', 0, Math.cos(angle) * far, y, Math.sin(angle) * far * 0.6, { high: 0.17, bias: 0.3 });
    });
  const born = heldBetween((time - 0.35) / (ORB_FORMS_S - 0.35));
  const left = taken < 0 ? heldBetween((seconds - time) / 0.8) : 1 - heldBetween(taken / ORB_GOES_S);
  if (born <= 0 || left <= 0) return;
  const y = partWay(0.55, 1.2, 1 - (1 - born) ** 2) + Math.sin(time * 3) * 0.06 * born;
  brush.glow(0, 0, 1.7, (0.5 + Math.sin(time * 4) * 0.08) * born * left, [1, 0.98, 0.8]);
  const high = (0.95 + Math.sin(time * 4) * 0.05) * born * left;
  brush.put('magic', 3 + (pictureNow(time * 0.7) % 7), 0, y, 0, { high, colour: 'moon', near: 0.5 });
  each(7, amount, (i, count) => {
    const angle = (i / count) * FULL_TURN + time * 1.6;
    const look = { high: 0.13 * born, near: 0.6, twinkles: twinkling(time, i), fade: 1 - left };
    const spot = [Math.cos(angle) * 0.48, y + Math.sin(angle * 2 + time) * 0.2, Math.sin(angle) * 0.34];
    brush.put(i & 1 ? 'starYellow' : 'starGold', 0, spot[0], spot[1], spot[2], look);
  });
}

/** How long before it strikes the flame leaves its circle, how long it stays on the enemy and how long it takes back,
 *  in seconds. */
export const FLAME_DARTS_S = 0.22;
const FLAME_STAYS_S = 0.12;
const FLAME_RETURNS_S = 0.3;

/** The flame that circles the player, and darts at the enemy it burns. @param {GemPainter} brush
 *  @param {Moment} moment */
export function guardianFlame(brush, moment) {
  const { time, clock, amount, foe, memory, isInside } = moment;
  standOnPlayer(brush, moment);
  const far = isInside ? 1.55 : 1.15;
  const struck = memory.struckAt === undefined ? Infinity : time - memory.struckAt - FLAME_DARTS_S;
  const target = foe && struck < FLAME_STAYS_S + FLAME_RETURNS_S ? brush.from(foe.feet) : null;
  const spot = (/** @type {number} */ back) => {
    const angle = (clock - back) * Math.PI;
    const own = [
      Math.cos(angle) * far,
      1.35 + Math.sin((clock - back) * 4) * 0.1,
      Math.sin(angle) * far + (isInside ? 0.75 : 0),
    ];
    if (!target) return own;
    const when = struck - back;
    const way =
      when < 0 ? heldBetween(1 + when / FLAME_DARTS_S) : 1 - heldBetween((when - FLAME_STAYS_S) / FLAME_RETURNS_S);
    const eased = way * way * (3 - 2 * way);
    return [
      partWay(own[0], target[0], eased),
      partWay(own[1], target[1] + 1.15, eased),
      partWay(own[2], target[2], eased),
    ];
  };
  each(13, amount, (index) => {
    const i = index + 1;
    const [x, y, z] = spot(i * 0.034);
    const isFlame = i < 8;
    const look = { high: isFlame ? 0.4 - i * 0.032 : 0.13, near: 0.9, flip: i & 1 };
    const at = [x + (fixedRandom(i, 1) - 0.5) * 0.08, y - 0.02 + fixedRandom(i, 2) * 0.1 + i * 0.008];
    brush.put(isFlame ? 'blaze' : 'starGold', isFlame ? 3 + ((pictureNow(clock) + i) % 4) : 0, at[0], at[1], z, look);
  });
  const [x, y, z] = spot(0);
  brush.glow(x, z, 1.5, 0.45, [1, 0.6, 0.25]);
  brush.put('fire', pictureNow(clock), x, y, z, { high: 0.72, near: 0.9, flip: pictureNow(clock) & 1 });
  if (!foe || struck < 0 || struck > 0.55) return;
  standOn(brush, foe);
  brush.glow(0, 0, 2, 0.7 * (1 - struck / 0.5), LIGHT_OF.fire);
  fireBurst(brush, struck, Math.round(8 * amount), 0.65, 0.6, 5);
}

/** Blue stars that turn up round the player as their magicka comes back. @param {GemPainter} brush
 *  @param {Moment} moment */
export function lastReserve(brush, moment) {
  const { time, amount, isInside } = moment;
  standOnPlayer(brush, moment);
  const [ahead, wide] = isInside ? [1.9, 2] : [0, 1];
  const full = heldBetween(time / 0.25) * heldBetween((1.75 - time) / 0.4);
  brush.glow(0, isInside ? 1.5 : 0, 2.1, 0.75 * full, [0.45, 0.75, 1.1]);
  each(80, amount, (i) => {
    const life = (time - fixedRandom(i, 1) * 1.25) / 0.75;
    if (!isUnderway(life)) return;
    const angle = fixedRandom(i, 2) * FULL_TURN + time * 3.2;
    const far = (0.4 + fixedRandom(i, 3) * 0.4) * wide;
    const look = { high: 0.3 - life * 0.14, near: 0.8, twinkles: twinkling(time, i) };
    brush.put(
      i % 3 ? 'starBlue' : 'starCross',
      0,
      Math.cos(angle) * far,
      0.1 + life * 2.2,
      ahead + Math.sin(angle) * far,
      look,
    );
  });
  if (full > 0)
    each(12, amount, (i, count) => {
      const angle = (i / count) * FULL_TURN - time * 2.2;
      const far = isInside ? 1.7 : 0.85;
      brush.put('magic', 3 + ((pictureNow(time) + i) % 5), Math.cos(angle) * far, 0.18, ahead + Math.sin(angle) * far, {
        ...{ high: 0.4, colour: 'labradorBlue', fade: 1 - full, near: 0.8 },
      });
    });
}

/** The most coins that one pile shows, and how wide one looks as it turns. */
const COINS_MOST = 26;
const COIN_WIDE = Object.freeze([1, 0.55, 0.25, 0.55]);

/** The gold of an enemy flies to the player. @param {GemPainter} brush @param {Moment} moment */
export function coinDraw(brush, { time, amount, count, at, player, isInside }) {
  brush.stand(at);
  const [endX, endY, endZ] = brush.from(player);
  const far = Math.hypot(endX, endZ);
  const hand = endY + (isInside ? 0.95 : 1);
  const long = 0.42 + Math.min(0.5, far * 0.04);
  each(Math.min(COINS_MOST, 6 + count / 4), amount, (i) => {
    const age = time - 0.24 - fixedRandom(i, 1) * 0.12;
    const pops = 0.34 + fixedRandom(i, 3) * 0.12;
    const flies = long + fixedRandom(i, 7) * 0.12;
    if (age < 0 || age > pops + flies) return;
    const angle = fixedRandom(i, 4) * FULL_TURN;
    const up = Math.min(age, pops);
    const out = (0.5 + fixedRandom(i, 6) * 1.1) * up;
    const from = [Math.cos(angle) * out, thrown(0.35, 2.6 + fixedRandom(i, 8) * 1.8, up, 4.6), Math.sin(angle) * out];
    const way = heldBetween((age - pops) / flies);
    const spot = (/** @type {number} */ share) => [
      partWay(from[0], endX, share),
      partWay(from[1], hand, share) + Math.sin(share * Math.PI) * 0.35,
      partWay(from[2], endZ, share),
    ];
    const [x, y, z] = spot(way * way);
    brush.put('coin', 0, x, y, z, { high: 0.15, wide: COIN_WIDE[pictureNow(time + i) % 4], near: 0.5, bias: 0.2 });
    if (way > 0)
      for (const back of [1, 2]) {
        const [tailX, tailY, tailZ] = spot(Math.max(0, way * way - back * 0.06));
        brush.put('starGold', 0, tailX, tailY, tailZ, { high: 0.13 - back * 0.03, bias: 0.15 });
      }
    else if (i % 4 === pictureNow(time) % 4) brush.put('starYellow', 0, x, y + 0.03, z, { high: 0.16, bias: 0.25 });
  });
  const got = time - 0.24 - long - 0.3;
  if (got <= 0 || got > 0.6) return;
  brush.stand(player, { ahead: 'eye' });
  brush.glow(0, 0, 1.3, 0.4 * (1 - got / 0.6), [1, 0.85, 0.35]);
  each(12, amount, (i) => {
    const life = (got - fixedRandom(i, 10) * 0.2) / 0.4;
    const angle = fixedRandom(i, 11) * FULL_TURN;
    const out = 0.25 + life * 0.35;
    const look = { high: 0.2 - life * 0.1, near: 0.6 };
    if (isUnderway(life))
      brush.put(
        i & 1 ? 'starGold' : 'starYellow',
        0,
        Math.cos(angle) * out,
        1.1 + life * 0.6,
        Math.sin(angle) * out + (isInside ? 1.6 : 0),
        look,
      );
  });
}

/** How long a healing potion is held up, and then how long its stars take to each ally, in seconds. */
const DRINKS_S = 0.4;
const SHARED_S = 0.6;

/** Stars from the player to each ally who drinks with them. `foes` are the allies. @param {GemPainter} brush
 *  @param {Moment} moment */
export function sharedDraught(brush, moment) {
  const { time, amount, player, foes, isInside } = moment;
  if (time < 0.6) {
    brush.stand(player, { ahead: 'eye' });
    const y = (isInside ? 1.05 : 1.15) + heldBetween(time / 0.2) * 0.42;
    const look = { high: 0.34, turn: heldBetween((time - 0.2) / 0.2) * -1.9, near: 0.3 };
    brush.put('bottle', 0, 0.3, y, isInside ? 0.95 : 0.3, look);
  }
  const age = time - DRINKS_S;
  if (age <= 0) return;
  standOnPlayer(brush, moment);
  risingStars(brush, age, 1.4, 24, { amount, seed: 1, ahead: isInside ? 2 : 0 });
  foes.forEach((ally, index) => {
    brush.stand(player);
    const [x, y, z] = brush.from(ally.feet);
    each(20, amount, (i) => {
      const way = (age - 0.1 - i * 0.022 - index * 0.05) / SHARED_S;
      if (!isUnderway(way)) return;
      const spot = [
        x * way + (fixedRandom(i, 1 + index) - 0.5) * 0.35,
        y * way + 1.1 + Math.sin(way * Math.PI) * 1.1 + (fixedRandom(i, 3 + index) - 0.5) * 0.3,
        z * way,
      ];
      const look = { high: 0.18 + fixedRandom(i, 5) * 0.12, near: 0.9, twinkles: twinkling(time, i) };
      brush.put(['starGold', 'starBlue', 'starYellow'][i % 3], 0, spot[0], spot[1], spot[2], look);
    });
    brush.stand(ally.feet);
    risingStars(brush, age - 0.65 - index * 0.12, 1.5, 18, { amount, seed: 20 + index * 40 });
  });
}

/** How wide Healing Light's circle is, in metres. */
const LIGHT_M = 3;
const LIGHT_STARS = Object.freeze(['starGold', 'starYellow', 'starGold', 'starBlue']);

/** @param {GemPainter} brush @param {Moment} moment */
export function healingLight(brush, { time, amount, seconds, at }) {
  brush.stand(at);
  const full = heldBetween(time / 0.35) * heldBetween((seconds + 0.2 - time) / 0.4);
  if (full <= 0) return;
  brush.glow(0, 0, LIGHT_M, 0.55 * full, [1, 0.88, 0.5]);
  each(26, amount, (i, count) => {
    const angle = (i / count) * FULL_TURN + time * 0.35;
    const y = 0.14 + (pictureNow(time + i * 3) % 4 === 0 ? 0.05 : 0);
    const look = { high: 0.24, fade: 1 - full, twinkles: (pictureNow(time) + i) & 1 };
    brush.put(i & 1 ? 'starGold' : 'starYellow', 0, Math.cos(angle) * LIGHT_M, y, Math.sin(angle) * LIGHT_M, look);
  });
  each(52, amount, (i) => {
    const run = time / (1.5 + fixedRandom(i, 1)) + fixedRandom(i, 2);
    const life = run % 1;
    const id = i * 17 + Math.floor(run);
    const angle = fixedRandom(id, 3) * FULL_TURN;
    const far = Math.sqrt(fixedRandom(id, 4)) * (LIGHT_M - 0.2);
    const fade = Math.max(1 - full, heldBetween((life - 0.75) / 0.25));
    const look = { high: 0.24 - life * 0.12, fade, twinkles: twinkling(time, i) };
    brush.put(LIGHT_STARS[i % 4], 0, Math.cos(angle) * far, 0.1 + life * 1.9, Math.sin(angle) * far, look);
  });
}

/** How long a part of a split spell flies to the next enemy, in seconds. */
export const SPLIT_FLIES_S = 0.36;

/** @param {GemPainter} brush @param {Moment} moment */
export function splitBolt(brush, { time, amount, foe, foes, element }) {
  if (!foe) return;
  foes.forEach((other, index) => {
    brush.stand(foe.feet);
    const [x, y, z] = brush.from(other.feet);
    const way = time / SPLIT_FLIES_S;
    if (way < 1) bolt(brush, spellPicture(element), [0, 1.2, 0], [x, y + 1.15, z], way, time, 0.55, { amount });
    const landed = time - SPLIT_FLIES_S;
    if (landed <= 0) return;
    standOn(brush, other);
    spellLands(brush, element, landed, amount * 0.6, 0.65, 0.5, 10 + index * 5);
  });
}

/** How each element lies on the ground: its picture, how many there are of it and how high, whether it goes up, and
 *  its colours. @type {Readonly<Record<string, { name: string, count: number, high: number, rises: number, wide: number,
 *   colour?: GemColour }>>} */
const ON_THE_GROUND = Object.freeze({
  fire: { name: 'blaze', count: 60, high: 0.55, rises: 0.45, wide: 1 },
  frost: { name: 'frost', count: 60, high: 0.55, rises: 0.08, wide: 1.4 },
  shock: { name: 'spark', count: 46, high: 0.5, rises: 0.1, wide: 1 },
  poison: { name: 'poison', count: 74, high: 0.5, rises: 0.05, wide: 1.5 },
  magic: { name: 'magic', count: 56, high: 0.45, rises: 0.12, wide: 1.2, colour: 'arcane' },
});
/** How wide the ground is that a spell stays on, in metres. */
const GROUND_M = 3.8;

/** An area spell that stays where it landed. @param {GemPainter} brush @param {Moment} moment */
export function lingeringGround(brush, { time, amount, seconds, at, element }) {
  const { name, count, high, rises, wide, colour } = ON_THE_GROUND[element ?? 'magic'] ?? ON_THE_GROUND.magic;
  const full = heldBetween(time / 0.2) * heldBetween((seconds + 0.35 - time) / 0.6);
  if (full <= 0) return;
  brush.stand(at);
  const tint = LIGHT_OF[/** @type {keyof typeof LIGHT_OF} */ (element ?? 'magic')] ?? LIGHT_OF.magic;
  brush.glow(0, 0, GROUND_M, 0.35 * full, tint);
  each(count, amount, (i) => {
    const angle = fixedRandom(i, 6) * FULL_TURN + Math.sin(time * 0.5 + i) * 0.12;
    const far = Math.sqrt(fixedRandom(i, 7)) * GROUND_M * heldBetween(0.3 + time / 0.35);
    const life = (fixedRandom(i, 11) + time * (0.8 + fixedRandom(i, 12) * 0.5)) % 1;
    const y = 0.2 + fixedRandom(i, 8) * 0.16 + life * rises + Math.sin(time * 1.7 + i * 1.3) * 0.05;
    const look = { high: high * (0.8 + fixedRandom(i, 9) * 0.6), wide, colour, flip: i & 1 };
    const fade = Math.max(1 - full, 0.22 + 0.3 * fixedRandom(i, 10));
    brush.put(name, pictureNow(time * 0.6) + i, Math.cos(angle) * far, y, Math.sin(angle) * far, { ...look, fade });
  });
  if (element === 'frost')
    each(18, amount, (i) => {
      const angle = fixedRandom(i, 13) * FULL_TURN;
      const far = Math.sqrt(fixedRandom(i, 14)) * GROUND_M;
      const look = { high: (0.25 + fixedRandom(i, 15) * 0.25) * full, turn: turned(i), fade: 1 - full };
      brush.put('crystal', i, Math.cos(angle) * far, 0.12, Math.sin(angle) * far, look);
    });
}

/** The stars of a Constellation, where they hang over the player: to the right, up and ahead. @type {readonly Spot[]} */
const SKY = Object.freeze([
  [-1, 2.75, 0.1],
  [-0.5, 3.12, 0.1],
  [0.05, 2.82, 0.1],
  [0.5, 3.2, 0.1],
  [1.05, 2.92, 0.1],
]);
/** How long a star takes to rise to its place and to fall, and how long after another each falls, in seconds. */
const STAR_RISES_S = 0.5;
export const STAR_FALLS_S = 0.3;
export const NEXT_STAR_S = 0.14;
/** How long the whole fall of the five takes to draw, in seconds. */
export const STARS_FALL_S = SKY.length * NEXT_STAR_S + STAR_FALLS_S + 0.5;

/** Where a star hangs. The player's own eye sees them ahead of it. @param {number} index @param {boolean} isInside
 *  @returns {Spot} */
function starPlace(index, isInside) {
  const [x, y, z] = SKY[index];
  return isInside ? [x * 1.35 + 0.3, y - 0.12, 3.6] : [x, y, z];
}

/** The stars that are lit, over the player's head. @param {GemPainter} brush @param {Moment} moment */
export function constellation(brush, { time, clock, amount, count, player, memory, isInside }) {
  brush.stand(player, { ahead: 'eye' });
  for (let index = 0; index < Math.min(count, SKY.length); index++) {
    const lit = memory.lit?.[index];
    const [x, y, z] = starPlace(index, isInside);
    const way = lit ? heldBetween((time - lit.time) / STAR_RISES_S) : 1;
    if (lit && way < 1) {
      const from = lit.at ? brush.from(lit.at) : [0, 0, 0];
      const eased = 1 - (1 - way) ** 2;
      for (let i = 0; i < 6; i++) {
        const back = Math.max(0, eased - i * 0.06);
        const spot = [partWay(from[0], x, back), partWay(from[1] + 0.6, y, back), partWay(from[2], z, back)];
        brush.put(i & 1 ? 'starCross' : 'starBlue', 0, spot[0], spot[1], spot[2], { high: 0.3 - i * 0.035, near: 0.6 });
      }
      continue;
    }
    brush.put((pictureNow(clock) + index) % 5 === 0 ? 'starCross' : 'starBlue', 0, x, y, z, { high: 0.36, near: 0.6 });
    if (!index) continue;
    const [lastX, lastY, lastZ] = starPlace(index - 1, isInside);
    const dots = Math.round(5 * amount);
    for (let dot = 1; dot < dots; dot++) {
      const share = dot / dots;
      if ((pictureNow(clock) + dot + index) % 6)
        brush.put('starBlue', 0, partWay(lastX, x, share), partWay(lastY, y, share), partWay(lastZ, z, share), {
          high: 0.07,
          near: 0.6,
        });
    }
  }
}

/** The five stars fall on the enemies near. @param {GemPainter} brush @param {Moment} moment */
export function starsFall(brush, { time, amount, foes, player, isInside }) {
  if (!foes.length) return;
  for (let index = 0; index < SKY.length; index++) {
    const target = foes[index % foes.length];
    const way = heldBetween((time - index * NEXT_STAR_S) / STAR_FALLS_S);
    if (way < 1) {
      brush.stand(player, { ahead: 'eye' });
      const [endX, endY, endZ] = brush.from(target.feet);
      const [x, y, z] = starPlace(index, isInside);
      for (let i = way > 0 ? 6 : 0; i >= 0; i--) {
        const back = Math.max(0, way * way - i * 0.07);
        const spot = [partWay(x, endX, back), partWay(y, endY + 1.1, back), partWay(z, endZ, back)];
        const name = (pictureNow(time) + index) % 5 === 0 || i & 1 ? 'starCross' : 'starBlue';
        brush.put(name, 0, spot[0], spot[1], spot[2], { high: 0.42 - i * 0.045, near: 0.6 });
      }
      continue;
    }
    const landed = time - index * NEXT_STAR_S - STAR_FALLS_S;
    if (landed > 0.45) continue;
    standOn(brush, target);
    brush.glow(0, 0, 2, 0.8 * (1 - landed / 0.45), [0.85, 0.6, 1.1]);
    brush.put('burst', 1 + landed * 18, 0, 1.1, 0, { high: 2.1, colour: 'arcane', bias: 0.4 });
    sparks(brush, landed, 0.5, 10, { amount, seed: 10 + index, high: 0.18, out: 1.5, y: 1.1 });
  }
}

/** How long a ghost takes to rise, and to fade, in seconds. */
export const GHOST_RISES_S = 0.6;
export const GHOST_FADES_S = 0.6;

/** The mist and stars round a ghost. The ghost itself is a body's picture (gemFxEngine.js). @param {GemPainter} brush
 *  @param {Moment} moment */
export function ghostMist(brush, { time, amount, seconds, memory, at }) {
  brush.stand(memory.stands ?? at, { ahead: 'eye' });
  const rise = heldBetween(time / GHOST_RISES_S);
  const gone = heldBetween((time - seconds + GHOST_FADES_S) / GHOST_FADES_S);
  if (gone >= 1) return;
  brush.glow(0, 0, 1.5, 0.4 * rise * (1 - gone), [0.6, 0.85, 1]);
  each(12, amount, (i) => {
    const life = (fixedRandom(i, 1) + time * 0.8) % 1;
    const angle = fixedRandom(i, 2) * FULL_TURN;
    const far = 0.25 + fixedRandom(i, 3) * 0.4;
    const y = 0.1 + life * (rise < 1 ? 1.3 : 0.55);
    const look = {
      high: 0.42 + fixedRandom(i, 4) * 0.25,
      fade: Math.max(life * 0.45, gone, 1 - rise * 2),
      flip: i & 1,
    };
    brush.put('puff', 1 + life * 6, Math.cos(angle) * far, y, Math.sin(angle) * far * 0.6, {
      ...look,
      colour: 'spectre',
    });
  });
  if (rise < 1 || gone > 0)
    each(18, amount, (i) => {
      const life = (fixedRandom(i, 5) + time * 1.1) % 1;
      const angle = fixedRandom(i, 6) * FULL_TURN;
      const look = { high: 0.13 * (1 - life * 0.5), fade: gone * 0.7 };
      brush.put('starBlue', 0, Math.cos(angle) * 0.5, 0.1 + life * 2, Math.sin(angle) * 0.35, look);
    });
}

/** Pale blood where the ghost strikes. @param {GemPainter} brush @param {Moment} moment */
export function ghostStrikes(brush, { time, foe }) {
  if (!foe || time > 0.4) return;
  standOn(brush, foe);
  brush.put('blood', time / 0.08, 0, 1.2, 0, { high: 0.7, colour: 'spectre', bias: 0.4 });
}
