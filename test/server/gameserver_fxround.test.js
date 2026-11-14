// A round the server runs on what a foe's spell left on a seat (game-server/src/seatMagic.js _tell,
// src/net/gsWire.js readGsFx). Health is told and taken in whole points. The game's own rounds take whole points; a
// round that took less than one (a mod's spell could) is carried to the next, and no frame names a health of nought,
// which the page's reader refused whole, so its markers missed the list that frame carried.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip } from './spellSeats.mjs';
import { fight } from './spellPage.mjs';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { readGsFx, GS_LINGER } from '../../src/net/gsWire.js';
import { entityIsParalyzed, hasActiveEffect } from '../../src/systems/effects.js';

const effect = (type, subType, o = {}) => ({
  type, subType, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: 1, magnitudeBaseHigh: 1, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1, ...o,
});
/** A made touch that holds for 3 rounds and burns a point a round for 9, as a mod's foe might cast. */
const SMOULDER = { name: 'Smoulder', index: 50, element: 4, rangeType: 1, custom: true, effects: [effect(0, -1), effect(1, 0, { durationBase: 9 })] };

test('a burn’s rounds on a held seat: the page reads every round, is held exactly as long as the seat, and its health is the count’s', { skip }, async (t) => {
  const P = await fight(t, { character: { health: 300 } });
  const { R, ana, page, L } = P;
  const magic = R.foes.spells.magic;
  const full = L.hp;
  // the chance passes on a low roll, and every save fails on a high one, each round's as well
  const list = [0];
  P.struckBy(SMOULDER, () => (list.length ? list.shift() : 0.99));
  R.foes.rolls = () => 0.99;
  assert.deepEqual([magic.paralysed(ana.seat), entityIsParalyzed(page)], [true, true], 'held on both');
  const heldTogether = [];
  for (let round = 0; round < 12; round++) {
    for (let k = 0; k < ROUND_MS / 250; k++) P.tick();
    heldTogether.push(magic.paralysed(ana.seat) === entityIsParalyzed(page));
  }
  const frames = ana.heard.filter((x) => x.t === 'fx');
  const took = frames.reduce((n, x) => n + (x.dmg ?? 0), 0);
  assert.ok(frames.length >= 8 && took >= 8, `the rounds were told: ${JSON.stringify(frames)}`);
  assert.deepEqual([frames.filter((x) => readGsFx(x) === null), P.unread], [[], []], 'the page reads every round');
  assert.ok(frames.filter((x) => x.dmg != null).every((x) => x.dmg >= 1 && Number.isInteger(x.w)), 'a round’s health comes with its word, for the door’s claims');
  assert.ok(heldTogether.every(Boolean), `the page was held exactly as long as the seat: ${heldTogether}`);
  assert.deepEqual([magic.paralysed(ana.seat), entityIsParalyzed(page)], [false, false]);
  const landed = ana.heard.find((x) => x.t === 'harm').dmg;
  assert.deepEqual([L.hp, page.health, P.cuts()], [full - landed - took, full - landed - took, []], 'and the count is the page’s health');
});

test('a round that took under a point of health names no health: the fraction is carried, and the list it carries reaches the page', { skip }, async (t) => {
  const P = await fight(t, { character: { health: 300 } });
  const { R, ana, page, L } = P;
  const magic = R.foes.spells.magic;
  const M = magic.of(ana.seat, R.clock.now);
  const full = L.hp;
  const round = (dmg) => {
    magic._tell(M, { dmg, m: 0, f: 0 }, R.clock.now);
    P.tick();
  };
  // the seat's first word says that nothing lingers: the rounds after it are what is counted here
  round(0);
  const told = ana.heard.filter((x) => x.t === 'fx').length;
  const fx = () => ana.heard.filter((x) => x.t === 'fx').slice(told);
  round(0.3);
  assert.deepEqual(fx(), [], 'nothing new and no whole point: no frame');
  // the same round begins a silence: the frame carries the list and no health
  M.target.activeEffects.push({ kind: 'silenced', roundsRemaining: 2 });
  round(0.3);
  assert.deepEqual(fx(), [{ t: 'fx', l: [[GS_LINGER.silenced, 2]] }]);
  assert.deepEqual([P.unread, hasActiveEffect(page, 'silenced')], [[], true], 'the page read it, and shows the silence');
  round(0.3);
  assert.equal(fx().length, 1, 'nine tenths carried');
  round(0.3);
  const last = fx().at(-1);
  assert.deepEqual([fx().length, last.dmg, Number.isInteger(last.w)], [2, 1, true], 'the fourth round brings the whole point, with its word');
  assert.ok(Math.abs(M.part - 0.2) < 1e-9, `and two tenths go on (${M.part})`);
  assert.deepEqual([L.hp, page.health, P.cuts()], [full - 1, full - 1, []]);
  // a round of whole points is told as it was
  round(3);
  assert.deepEqual([fx().at(-1).dmg, L.hp, page.health], [3, full - 4, full - 4]);
});

test('the wire: an `fx` frame with a health of nought is read for its list, and takes no health', () => {
  assert.deepEqual(readGsFx({ t: 'fx', l: [[GS_LINGER.paralyze, 2]], dmg: 0 }), { l: [[GS_LINGER.paralyze, 2]], f: 0, m: 0, dmg: 0 });
  assert.deepEqual(readGsFx({ t: 'fx', l: [], dmg: 0, f: 64 }), { l: [], f: 64, m: 0, dmg: 0 });
  for (const dmg of [-1, 0.5, 1.5, '1', 1e9]) assert.equal(readGsFx({ t: 'fx', l: [], dmg }), null, String(dmg));
});
