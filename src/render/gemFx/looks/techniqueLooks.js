// @ts-check
// How the six techniques look that only a gem gives (combat/technique/techniqueRoster.js mech 'zone'): Tornado, Fire
// Tornado, Dragon's Breath, Basalt Wave, Stone Gaze and Smokescreen. The page draws them where it opens one.
import { heldBetween, fixedRandom, partWay, pictureNow, FULL_TURN } from '../fixedRandom.js';
import { standOnPlayer } from './guardLooks.js';
import { DUSTS, each, FOGS, isUnderway, LIGHT_OF, puff, thrown, turned } from './lookParts.js';

/** @typedef {import('./lookParts.js').GemPainter} GemPainter */
/** @typedef {import('./lookParts.js').Moment} Moment */

/** Half the cone that a breath or a gaze fills, in radians, as it is drawn. */
const CONE = 0.525;
/** How far a breath and a gaze reach, in metres. */
const CONE_M = 8;
const LEAVES = Object.freeze(['leafA', 'leafB', 'leafC', 'twigA', 'twigB']);
const FLAMES = Object.freeze(/** @type {const} */ (['flame', 'flameDark']));

/** The way of a spot over the ground from a player's look. @param {number} yaw @param {number} off radians to the right
 *  @param {number} far @returns {readonly [number, number]} */
const aimed = (yaw, off, far) => [Math.sin(yaw + off) * far, Math.cos(yaw + off) * far];

/** Three arms of dust that climb a cone round the player, with leaves in them. @param {GemPainter} brush
 *  @param {Moment} moment */
export function tornado(brush, moment) {
  const { time, amount, seconds, isInside } = moment;
  standOnPlayer(brush, moment);
  const on = heldBetween(time / 0.35) * heldBetween((seconds + 0.3 - time) / 0.4);
  if (on <= 0) return;
  const top = isInside ? 4.4 : 3.5;
  const dying = heldBetween((time - seconds + 0.05) / 0.45);
  const reach = heldBetween(time / 0.4) * top;
  each(260, amount, (i) => {
    const life = (fixedRandom(i) + time * 0.55) % 1;
    const y = life * top;
    // few puffs pass over the eye's line, so the fight stays readable
    if (y > reach || (i % 5 && (isInside ? y > 0.7 && y < 2.6 : y > 1 && y < 1.9 && i % 2))) return;
    const far = (isInside ? 2.1 : 0.72) + y * y * 0.09 + y * 0.1 + (fixedRandom(i, 1) - 0.5) * 0.25;
    const angle = ((i % 3) * FULL_TURN) / 3 + fixedRandom(i, 2) * 0.9 - y * 1.15 + time * 7.5;
    const lean = Math.sin(time * 2.3 + y * 0.7) * 0.1 * y;
    const picture = 1 + (Math.floor(time * 10 + i) % 4) + heldBetween((life - 0.72) / 0.28) * 4 + dying * 6;
    const look = { high: 0.36 + y * 0.13, wide: 1.3, colour: DUSTS[i % 3], flip: i & 1, near: 1.4 };
    brush.put(
      'puff',
      Math.min(7, Math.round(picture)),
      Math.cos(angle) * far + lean,
      y + 0.12,
      Math.sin(angle) * far,
      look,
    );
  });
  const fade = 1 - on;
  each(26, amount, (i) => {
    const angle = fixedRandom(i, 3) * FULL_TURN + time * (3.4 + fixedRandom(i, 4));
    const far = 3.1 + fixedRandom(i, 5) * 0.8;
    const look = { high: 0.55, wide: 1.5, colour: DUSTS[(i + 1) % 3], flip: i & 1, fade };
    brush.put('puff', 2 + (Math.floor(time * 9 + i) % 4), Math.cos(angle) * far, 0.2, Math.sin(angle) * far, look);
  });
  each(34, amount, (i) => {
    const y = 0.3 + ((fixedRandom(i, 6) + time * 0.3) % 1) * 4;
    const far = 1.3 + fixedRandom(i, 7) * 1.4 + y * 0.25;
    const angle = fixedRandom(i, 8) * FULL_TURN + time * (6.2 - fixedRandom(i, 9) * 2);
    const look = { high: 0.2 + fixedRandom(i, 10) * 0.16, turn: turned(Math.floor(time * 9 + i)), flip: i & 1, fade };
    brush.put(LEAVES[i % 5], 0, Math.cos(angle) * far, y, Math.sin(angle) * far, look);
  });
  each(12, amount, (i) => {
    const angle = fixedRandom(i, 11) * FULL_TURN + time * 5;
    const y = 0.6 + fixedRandom(i, 12) * 3;
    brush.put('dust', Math.floor(time * 10 + i) % 4, Math.cos(angle) * 3, y, Math.sin(angle) * 3, { high: 1.3, fade });
  });
}

/** Four arms of fire that open out over the ground. @param {GemPainter} brush @param {Moment} moment */
export function fireTornado(brush, { time, amount, seconds, at, isInside }) {
  brush.stand(at);
  const grown = heldBetween(time / seconds);
  const out = 1.2 + grown * 6.8;
  const on = heldBetween(time / 0.25) * heldBetween((seconds + 0.35 - time) / 0.35);
  if (on <= 0) return;
  brush.glow(0, 0, out + 0.6, 0.5 * on, [1, 0.5, 0.2]);
  const top = 3.7 - grown * 0.9;
  const dying = heldBetween((time - seconds + 0.05) / 0.4);
  each(240 + out * 62, amount, (i) => {
    const life = (fixedRandom(i) + time * 0.6) % 1;
    const y = life * top;
    if (y > heldBetween(time / 0.3) * top || (isInside && i % 5 && out < 3 && y > 0.7 && y < 2.4)) return;
    const far = out - 0.75 + y * 0.22 + (fixedRandom(i, 1) - 0.5) * 0.55;
    const angle = ((i % 4) * FULL_TURN) / 4 + fixedRandom(i, 2) * 1.15 - y * 0.75 + time * (7.5 - grown * 4.2);
    const [x, z] = [Math.cos(angle) * far, Math.sin(angle) * far];
    const old = heldBetween((life - 0.7) / 0.3) * 3 + dying * 5;
    if (i % 7 === 0 && life > 0.45) {
      const look = { high: 0.75, wide: 1.3, colour: /** @type {const} */ ('smoke'), flip: i & 1 };
      brush.put('puff', Math.min(7, 2 + old), x, y + 0.5, z, look);
    } else if (i % 3) {
      const look = { high: 0.46 + y * 0.12 + grown * 0.3, wide: 1.25, colour: FLAMES[i & 1], flip: i & 2 };
      brush.put('puff', Math.min(7, 1 + ((pictureNow(time) + i) % 4) + old), x, y + 0.12, z, look);
    } else {
      const look = { high: 0.44 + y * 0.09 + grown * 0.22, flip: i & 1 };
      brush.put('blaze', Math.min(8, 3 + ((pictureNow(time) + i) % 2) + old), x, y + 0.12, z, look);
    }
  });
  each(40, amount, (i) => {
    const life = (fixedRandom(i, 3) + time * 0.8) % 1;
    const angle = fixedRandom(i, 4) * FULL_TURN + time * 3;
    const far = out + 0.4 + life;
    const look = { high: 0.13, fade: 1 - on };
    brush.put('starGold', 0, Math.cos(angle) * far, 0.3 + life * 3.4, Math.sin(angle) * far, look);
  });
}

/** How long the dragon's head is there before it breathes, and after, in seconds. */
const HEAD_COMES_S = 0.3;
const HEAD_STAYS_S = 0.4;

/** The dragon's head over the player's shoulder, and the fire it breathes the way they look. @param {GemPainter} brush
 *  @param {Moment} moment */
export function dragonBreath(brush, { time, amount, seconds, player, yaw, isInside }) {
  brush.stand(player);
  const [headOff, headFar, headUp, tall] = isInside ? [-0.42, 2.3, 2.2, 1] : [-0.9, 1, 2.65, 1.35];
  const [headX, headZ] = aimed(yaw, headOff, headFar);
  const [lightX, lightZ] = aimed(yaw, 0, 4);
  brush.glow(lightX, lightZ, 5, 0.6 * heldBetween((seconds + 0.4 - time) / 0.4), [1, 0.62, 0.25]);
  each(230, amount, (i) => {
    const long = 0.5 + fixedRandom(i, 1) * 0.16;
    const first = fixedRandom(i) * long;
    const turnOf = Math.floor((time - first) / long);
    const born = first + turnOf * long;
    const life = (time - born) / long;
    if (born < 0 || born > seconds || life < 0) return;
    const id = i * 13 + turnOf + 1;
    const off = (fixedRandom(id, 2) - 0.5) * 2 * CONE;
    const far = 0.6 + life ** 0.85 * (CONE_M - 0.6);
    const [wayX, wayZ] = aimed(yaw, off, far);
    const from = heldBetween(life * 1.6);
    const [x, z] = [partWay(headX, wayX, from), partWay(headZ, wayZ, from)];
    const y = partWay(headUp - 0.2, 0.35 + fixedRandom(id, 3) * 1.25, heldBetween(life * 1.5));
    if (life > 0.5 && i % 3 === 0) {
      const look = { high: 0.5 + life * 0.7, wide: 1.3, colour: /** @type {const} */ ('smoke'), flip: i & 1 };
      brush.put('puff', 1 + (life - 0.5) * 10, x, y + 0.5, z, look);
    } else if (i % 3 === 1) {
      const look = { high: 0.26 + life * 1.05, wide: 1.3, colour: FLAMES[life > 0.5 ? 1 : 0], flip: i & 1, near: 0.9 };
      brush.put('puff', 1 + life * 5, x, y, z, look);
    } else {
      const isYoung = life < 0.35;
      const picture = isYoung ? pictureNow(time) + i : Math.min(8, 3 + (life - 0.35) * 8);
      brush.put(isYoung ? 'fire' : 'blaze', picture, x, y, z, { high: 0.22 + life * 0.85, flip: i & 1, near: 0.9 });
    }
  });
  const leaves = seconds + HEAD_STAYS_S;
  const big = heldBetween((time + 0.1) / HEAD_COMES_S) * heldBetween((leaves - time) / 0.25);
  if (big > 0) {
    const shake = time < seconds && pictureNow(time) & 1 ? 0.02 : 0;
    brush.put('dragon', 0, headX, headUp + shake, headZ, {
      ...{ high: tall * (0.6 + 0.4 * big), near: 0.4, fade: 1 - big, bias: 0.3, turn: 0.1 },
    });
  }
  for (const began of [-0.05, leaves - 0.2])
    each(9, amount, (i) => {
      const life = (time - began - fixedRandom(i, 7) * 0.12) / 0.45;
      if (!isUnderway(life)) return;
      const angle = fixedRandom(i, 8) * FULL_TURN;
      const out = 0.15 + life * 0.5;
      const look = { high: isInside ? 0.45 : 0.6, near: 0.6, bias: 0.35, flip: i & 1 };
      const spot = [headX + Math.cos(angle) * out, headUp + Math.sin(angle) * out];
      brush.put('blaze', 2 + life * 7, spot[0], spot[1], headZ, look);
    });
}

/** The pillars of a Basalt Wave: how far out each ring stands, how many it has and how high they are.
 *  @type {readonly { far: number, count: number, high: number }[]} */
const PILLARS = Object.freeze([
  { far: 1.9, count: 8, high: 1.5 },
  { far: 4.4, count: 15, high: 2.2 },
  { far: 7.2, count: 21, high: 1.9 },
]);
/** How long after another each ring rises, how long its pillars stand, and how long they sink, in seconds. */
const NEXT_RING_S = 0.25;
const PILLARS_STAND_S = 1.15;
const PILLARS_SINK_S = 0.45;
const ROCKS = Object.freeze(['rock4', 'rock6', 'rock14', 'rock4', 'rock28', 'rock18', 'rock27']);

/** Pillars that rise round the slam in three rings, and sink again. @param {GemPainter} brush @param {Moment} moment */
export function basaltWave(brush, { time, amount, at }) {
  brush.stand(at);
  PILLARS.forEach(({ far, count, high: tall }, ring) => {
    const start = time - ring * NEXT_RING_S;
    if (start <= 0) return;
    each(count, amount, (i, all) => {
      const id = ring * 100 + i;
      const age = start - fixedRandom(id) * 0.06;
      const angle = ((i + fixedRandom(id, 1) * 0.7) / all) * FULL_TURN;
      const out = far + (fixedRandom(id, 2) - 0.5) * (ring ? 1.3 : 0.4);
      const [x, z] = [Math.cos(angle) * out, Math.sin(angle) * out];
      const rise = heldBetween(age / 0.13);
      const over = rise < 1 ? rise * 1.12 : 1 + 0.12 * Math.max(0, 1 - (age - 0.13) / 0.1);
      const sunk = heldBetween((age - PILLARS_STAND_S) / PILLARS_SINK_S);
      const high = tall * (0.65 + fixedRandom(id, 3) * 0.6);
      const look = { high, foot: true, flip: fixedRandom(id, 4) > 0.5, near: 0.9 };
      if (age > 0 && sunk < 1)
        brush.put(ROCKS[(i * 3 + ring) % 7], 0, x, high * (over - 1.06 - sunk * sunk), z, {
          ...look,
          colour: 'basalt',
        });
      for (const cloud of [0, 1]) {
        const life = (age - cloud * 0.05) / (0.65 + fixedRandom(id, 5 + cloud) * 0.3);
        const away = out + heldBetween(life) * 0.8;
        const spot = [
          Math.cos(angle) * away + fixedRandom(id, 7 + cloud) - 0.5,
          0.35 + heldBetween(life) * 0.7,
          Math.sin(angle) * away,
        ];
        puff(brush, life, spot, 1 + fixedRandom(id, 9 + cloud) * 0.5, DUSTS[(i + cloud) % 3], cloud);
      }
      if (sunk > 0) puff(brush, sunk * 0.9, [x, 0.25, z], 0.9, DUSTS[i % 3], i & 1);
    });
  });
  each(34, amount, (i) => {
    const ring = i % 3;
    const age = time - ring * NEXT_RING_S;
    const angle = fixedRandom(i, 20) * FULL_TURN;
    const y = thrown(0.2, 3.5 + fixedRandom(i, 22) * 3.5, age, 5.5);
    const out = 1 + ring * 2.6 + (2 + fixedRandom(i, 21) * 3) * age * 0.6;
    const look = { high: 0.14 + fixedRandom(i, 23) * 0.16, turn: turned(pictureNow(age)) };
    if (age > 0 && y > 0)
      brush.put(i & 1 ? 'stoneA' : 'stoneB', 0, Math.cos(angle) * out, y, Math.sin(angle) * out, {
        ...look,
        colour: 'basalt',
      });
  });
}

/** A gaze that sweeps out the way the player looked, green at its front and stone behind. @param {GemPainter} brush
 *  @param {Moment} moment */
export function stoneGaze(brush, { time, amount, at, memory, yaw }) {
  memory.yaw ??= yaw;
  brush.stand(at);
  const [lightX, lightZ] = aimed(memory.yaw, 0, 4);
  brush.glow(lightX, lightZ, 4.6, 0.5 * (1 - time / 0.9), [0.75, 1, 0.72]);
  each(170, amount, (i) => {
    const born = fixedRandom(i) * 0.22;
    const life = (time - born) / (0.62 + fixedRandom(i, 2) * 0.25);
    if (!isUnderway(life)) return;
    const way = heldBetween((time - born) / 0.5);
    const [x, z] = aimed(memory.yaw, (fixedRandom(i, 1) - 0.5) * 2 * CONE, 0.5 + way * (CONE_M - 0.5));
    const y = 1.45 - way * 0.75 + (fixedRandom(i, 3) - 0.5) * (0.3 + way * 1.3);
    const colour = born < 0.13 ? 'plain' : 'stoneDust';
    const look = { high: 0.3 + way * 0.75, wide: 1.35, flip: i & 1, near: 1.2 };
    brush.put('puff', life * 7, x, y, z, { ...look, colour });
  });
}

/** Smoke that fills a circle round where it was made, and thins out in front of the eye. @param {GemPainter} brush
 *  @param {Moment} moment */
export function smokescreen(brush, { time, amount, seconds, at, player }) {
  brush.stand(at);
  const [ownX, , ownZ] = brush.from(player);
  const grown = heldBetween(time / 0.55) ** 0.55;
  const end = heldBetween((time - seconds) / 0.7);
  if (end >= 1) return;
  const first = heldBetween(1 - time / 0.9);
  each(330, amount, (i) => {
    const layer = i % 5;
    const far = Math.sqrt(fixedRandom(i, 1)) * 4.9 * grown;
    const angle = fixedRandom(i, 2) * FULL_TURN + time * (0.16 + layer * 0.05) * (layer & 1 ? 1 : -1);
    const [x, z] = [Math.cos(angle) * far, Math.sin(angle) * far];
    const y = 0.18 + fixedRandom(i, 3) ** 1.35 * (2.1 - far * 0.14);
    // the smoke stays thin round the player at the height of their eye, so they see whom they fight
    if (y > 0.25 + grown * 3 || (layer && y > 0.7 && y < 2.2 && Math.hypot(x - ownX, z - ownZ) < 2.6)) return;
    const picture = Math.min(7, 1 + (Math.floor(time * 4 + i) % 4) + Math.floor(end * 5));
    const look = { high: 0.62 + fixedRandom(i, 4) * 0.5 + first * 0.25, wide: 1.45, flip: i & 1, near: 1.6 };
    brush.put('puff', picture, x, y, z, { ...look, colour: FOGS[i % 3] });
  });
  each(46, amount, (i) => {
    const life = (time - fixedRandom(i, 5) * 0.12) / (0.6 + fixedRandom(i, 6) * 0.3);
    const angle = fixedRandom(i, 7) * FULL_TURN;
    const far = heldBetween(life) ** 0.6 * 3.4;
    const y = 0.35 + fixedRandom(i, 8) * 0.9 + heldBetween(life) * 0.7;
    puff(
      brush,
      life,
      [Math.cos(angle) * far, y, Math.sin(angle) * far],
      0.8 + heldBetween(life) * 0.6,
      FOGS[i % 2],
      i & 1,
    );
  });
}

/** Stone dust off a body as it turns to stone, and as it comes back. @param {GemPainter} brush @param {Moment} moment */
export function turnsToStone(brush, { time, amount, foe }) {
  if (!foe) return;
  brush.stand(foe.feet, { size: foe.size, ahead: 'eye' });
  brush.glow(0, 0, 1, 0.2 * (1 - time), LIGHT_OF.poison);
  each(8, amount, (i) => {
    const spot = [fixedRandom(i, 3) - 0.5, 0.3 + fixedRandom(i, 4) * 1.6, -0.15];
    puff(brush, (time - fixedRandom(i, 1) * 0.15) / 0.5, spot, 0.7, 'stoneDust', i & 1);
  });
  each(12, amount, (i) => {
    const angle = fixedRandom(i, 5) * FULL_TURN;
    const out = 0.25 + (0.6 + fixedRandom(i, 6) * 1.9) * time;
    const y = thrown(0.6 + fixedRandom(i, 7) * 1.1, 0.6 + fixedRandom(i, 8) * 1.8, time);
    const look = { high: 0.11 + fixedRandom(i, 9) * 0.15, turn: turned(pictureNow(time + i)), bias: 0.3 };
    if (y > 0)
      brush.put(i & 1 ? 'stoneA' : 'stoneB', 0, Math.cos(angle) * out, y, Math.sin(angle) * out, {
        ...look,
        colour: 'stone',
      });
  });
}
