// A ward the server judged on a character goes with it to the next room (game-server/src/seatMagic.js park and
// arrive, seats.js, seatEvents.js). A Free Action or a resist potion drunk before a dungeon's door was heard by
// the room the player stood in, and the dungeon's room had never heard of the bottle: its icon showed, and a foe's
// Paralysis held the player all the same. The room table keeps the wards between the character's seats.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openRoom, skip, CELL, CEMETERY } from './spellSeats.mjs';
import { fight } from './spellPage.mjs';
import { recipeOf } from '../../tools/lib/playStage.mjs';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { pvpPotionDrunk, resetPvpPotions } from '../../src/combat/pvpPotions.js';
import { entityIsParalyzed } from '../../src/systems/effects.js';
import { carryOut, carryIn } from '../../game-server/src/seatEvents.js';
import { SeatMagic } from '../../game-server/src/seatMagic.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { GS_LINGER } from '../../src/net/gsWire.js';

const PARALYSIS = 50;
const SPELL_SHIELD = 22;
/** The chance passes on a low roll, and the save fails on a high one. */
const takes = () => {
  const list = [0];
  return () => (list.length ? list.shift() : 0.99);
};
const kinds = (magic, seat, now) => magic.of(seat, now).target.activeEffects.map((a) => a.kind).sort();

/** A character in a cell of open country whose page drinks a Free Action there and says so in its report. */
async function outdoors(t, { realm = true } = {}) {
  const cell = await openRoom(CELL, { realm });
  const dungeon = await openRoom(CEMETERY, { beside: cell });
  t.after(() => {
    cell.close();
    dungeon.close();
  });
  const ana = await cell.enter('Ana', { character: { spells: [SPELL_SHIELD], kit: { potions: { freeAction: 2 } } } });
  ana.stand(cell.spot(0));
  resetPvpPotions();
  const vitals = createGsVitalsHost({ mode: 'exterior' }, { live: () => true, send: (frame) => (ana.say(frame), true), entity: ana.page, now: () => cell.clock.now, timers: { setTimeout: () => 1, clearTimeout() {} } });
  vitals.welcome(true);
  const tick = () => {
    cell.step(250);
    vitals.pump(cell.clock.now);
  };
  for (let k = 0; k < 3; k++) tick();
  // the bottle, as the page's potion door tells it: its kinds and its recipe go up with the next report
  pvpPotionDrunk(ana.page.items.find((it) => it.potionRecipeKey === recipeOf('freeAction')), cell.clock.now);
  for (let k = 0; k < 3; k++) tick();
  vitals.stop();
  const magic = cell.foes.spells.magic;
  assert.deepEqual(kinds(magic, ana.seat, cell.clock.now), ['freeAction'], `the cell’s room heard the bottle: ${cell.lines.join(' | ')}`);
  return { cell, dungeon, ana, magic };
}

test('a Free Action drunk before the dungeon’s door keeps a foe’s Paralysis off inside it, on the server and on the page', { skip }, async (t) => {
  const { cell, dungeon, ana, magic } = await outdoors(t);
  cell.leave(ana);
  assert.deepEqual(kinds(magic, ana.seat, cell.clock.now), [], 'the ward left the cell with the character');
  const P = await fight(t, { stage: dungeon, as: ana });
  const inside = dungeon.foes.spells.magic;
  assert.deepEqual(kinds(inside, P.ana.seat, dungeon.clock.now), ['freeAction'], 'and stands in the dungeon’s room');
  assert.equal(P.ana.seat.events.carry.wards, null, 'taken out of the carries');
  const hit = P.struckBy(PARALYSIS, takes());
  assert.deepEqual([hit.sv.fx.some((r) => r[0] === GS_LINGER.paralyze), inside.paralysed(P.ana.seat), entityIsParalyzed(P.page)], [false, false, false], JSON.stringify(hit));
  // it is taken once: the same character seated again in the room does not hold it twice
  dungeon.leave(P.ana);
  // with the seat gone nothing lingers in the room, and its rounds stop
  dungeon.step(2 * ROUND_MS);
  const again = await dungeon.enter('Ana', { as: P.ana });
  assert.deepEqual(kinds(inside, again.seat, dungeon.clock.now), ['freeAction']);
  // the ward that arrived wakes the room's rounds, and runs out in them
  for (let k = 0; k < 60 && kinds(inside, again.seat, dungeon.clock.now).length; k++) dungeon.step(ROUND_MS);
  assert.deepEqual(kinds(inside, again.seat, dungeon.clock.now), [], 'its rounds ran out in the room it arrived in');
});

test('a ward’s rounds run on while its character is between rooms, and one that ran out on the way keeps nothing off', { skip }, async (t) => {
  const { cell, dungeon, ana, magic } = await outdoors(t);
  const rounds = magic.of(ana.seat, cell.clock.now).target.activeEffects[0].roundsRemaining;
  assert.ok(rounds > 3, `the bottle’s rounds (${rounds})`);
  // the walls' clocks: the character is three rounds on its way
  let wall = 1_760_000_000_000;
  const real = Date.now;
  Date.now = () => wall;
  t.after(() => (Date.now = real));
  cell.foes.wallMs = Date.now;
  cell.leave(ana);
  wall += 3 * ROUND_MS + 10;
  const first = await dungeon.enter('Ana', { as: ana });
  const inside = dungeon.foes.spells.magic;
  assert.deepEqual(inside.of(first.seat, dungeon.clock.now).target.activeEffects.map((a) => [a.kind, a.roundsRemaining, 'at' in a]), [['freeAction', rounds - 3, false]]);
  // away for longer than it had left: nothing arrives, and the foe's Paralysis holds
  dungeon.leave(first);
  wall += rounds * ROUND_MS;
  const P = await fight(t, { stage: dungeon, as: first });
  assert.deepEqual(kinds(inside, P.ana.seat, dungeon.clock.now), []);
  const hit = P.struckBy(PARALYSIS, takes());
  assert.deepEqual([hit.sv.fx.some((r) => r[0] === GS_LINGER.paralyze), inside.paralysed(P.ana.seat)], [true, true]);
});

test('what is carried: a ward the server judged, never the record’s saved one, a worn piece’s or a hold; and it crosses threads as plain data', { skip }, async (t) => {
  const { cell, ana, magic } = await outdoors(t);
  const now = cell.clock.now;
  magic.selfCast(ana.seat, cell.foes.spells.book.get(SPELL_SHIELD), 10, now);
  const list = magic.of(ana.seat, now).target.activeEffects;
  list.push({ kind: 'elementalResistance', element: 1, chance: 40, roundsRemaining: 9, saved: true }, { kind: 'elementalResistance', element: 0, chance: 30, permanent: true, held: true }, { kind: 'paralyze', roundsRemaining: 4 }, { kind: 'spellAbsorption', chanceBase: 10, chanceMod: 5, chancePerLevel: 1, roundsRemaining: 0 }, { kind: 'spellAbsorption', chanceBase: 10, chanceMod: 5, chancePerLevel: 1, roundsRemaining: 6, ended: true });
  assert.equal(magic.park(ana.seat, 5000), 2);
  const carry = ana.seat.events.carry;
  assert.deepEqual(carry.wards.map((w) => [w.kind, w.at, w.saved === true]), [['freeAction', 5000, false], ['spellResistance', 5000, false]], 'the bottle’s and the self cast’s');
  assert.deepEqual(kinds(magic, ana.seat, now), ['elementalResistance', 'elementalResistance', 'paralyze', 'spellAbsorption', 'spellAbsorption'], 'the rest stays in the room');
  // what arrives: a ward alone, with rounds left, and never more rounds than it left with
  const far = new SeatMagic({ rolls: () => 0.5, std: () => cell.foes.spells.book, openedOf: () => 0, vitals: null, roundMs: ROUND_MS });
  const comer = { account: 'acct-y', sheet: ana.seat.sheet, send() {}, events: { carry: { wards: [{ kind: 'freeAction', roundsRemaining: 5, at: 9000 }, { kind: 'paralyze', roundsRemaining: 5, at: 9000 }, { kind: 'spellResistance', chance: 50, roundsRemaining: 1, at: 5000 - ROUND_MS }] } } };
  assert.equal(far.arrive(comer, 5000, 0), 1, 'a wall clock that went back takes no round off and adds none');
  assert.deepEqual(far.of(comer, 0).target.activeEffects, [{ kind: 'freeAction', roundsRemaining: 5 }]);
  // through another thread and back, as the pool hands a character's carries to the worker its next room is on
  const back = carryIn(structuredClone(carryOut(carry)));
  assert.deepEqual(back.wards, carry.wards);
  assert.equal(carryIn(structuredClone(carryOut({ ...carry, wards: [] }))).wards, null, 'none is no list');
  // a seat with no carries (no realm character) parks nothing and keeps its wards in the room
  const plain = new SeatMagic({ rolls: () => 0.5, std: () => cell.foes.spells.book, openedOf: () => 0, vitals: null, roundMs: ROUND_MS });
  const seat = { account: 'acct-x', sheet: ana.seat.sheet, send() {} };
  plain.selfCast(seat, cell.foes.spells.book.get(SPELL_SHIELD), 10, 0);
  assert.deepEqual([plain.park(seat, 5000), plain.arrive(seat, 5000, 0), kinds(plain, seat, 0)], [0, 0, ['spellResistance']]);
});

test('a table that keeps no carries leaves a ward in its room, as it was', { skip }, async (t) => {
  const { cell, dungeon, ana, magic } = await outdoors(t, { realm: false });
  cell.leave(ana);
  assert.deepEqual(kinds(magic, ana.seat, cell.clock.now), ['freeAction']);
  const inside = await dungeon.enter('Ana', { as: ana });
  assert.deepEqual(kinds(dungeon.foes.spells.magic, inside.seat, dungeon.clock.now), []);
});
