// What raises a seat's attributes on the server (game-server/src/seatBuffs.js): the save's told entries raise none,
// and a Fortify the server took from a self cast or a bottle stands on the sheet every roll reads, runs the room's
// rounds, and goes with the character to its next room.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { recordStats } from '../../game-server/src/character.js';
import { SeatMagic } from '../../game-server/src/seatMagic.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { toldOff } from '../../game-server/src/seatBuffs.js';
import { liveStat } from '../../src/systems/statMods.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** Orc Strength: Fortify Strength on the caster, in SPELLS.STD. */
const ORC_STRENGTH = 82;

test('buffs: a record raises no attribute by what its save told: a Fortify, a raised ceiling, a poison\'s gain; what lowers stays', { skip }, async () => {
  const save = JSON.parse(await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10 }));
  const plain = (await recordStats(JSON.stringify(save), { arena2: ARENA2 })).sheet;
  const base = liveStat(plain, 'strength');
  save.activeEffects = [
    { kind: 'fortifyAttribute', stat: 'strength', magnitude: 450, roundsRemaining: 9999, statMaxMods: { strength: 450 } },
    { kind: 'poison', statMods: { strength: 50, agility: -5 }, roundsRemaining: 99 },
    { kind: 'drainAttribute', stat: 'strength', magnitude: 3, roundsRemaining: 99 },
  ];
  const sheet = (await recordStats(JSON.stringify(save), { arena2: ARENA2 })).sheet;
  assert.equal(liveStat(sheet, 'strength'), base - 3, 'the drain stands, the forged gains do not');
  assert.equal(liveStat(sheet, 'agility'), liveStat(plain, 'agility') - 5, 'a poison\'s loss stands');
  assert.equal(toldOff({ activeEffects: [{ kind: 'artifact', statMods: { strength: 20 } }, { kind: 'disease', statMaxMods: { luck: 9 } }] }), 2);
  const told = { activeEffects: [{ kind: 'disease', statMaxMods: { luck: 9 }, statMods: { luck: -2 } }] };
  toldOff(told);
  assert.deepEqual(told.activeEffects, [{ kind: 'disease', statMods: { luck: -2 } }], 'a raised ceiling is taken off the entry it rode, its loss kept');
});

test('buffs: a vampire\'s record keeps its night gain past 100 - the raised ceiling is the curse\'s own, taken from its clipped map', { skip }, async () => {
  const save = JSON.parse(await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10 }));
  save.stats = { ...save.stats, strength: 96 };
  const plain = (await recordStats(JSON.stringify(save), { arena2: ARENA2 })).sheet;
  save.activeEffects = [
    ...(save.activeEffects ?? []),
    { kind: 'racialOverride', racial: 'vampirism', clan: 0, statMods: { strength: 500 }, statMaxMods: { strength: 500, luck: 9 } },
  ];
  const sheet = (await recordStats(JSON.stringify(save), { arena2: ARENA2 })).sheet;
  const curse = sheet.activeEffects.find((/** @type {any} */ a) => a.kind === 'racialOverride');
  assert.deepEqual([curse.statMods, curse.statMaxMods], [{ strength: 24 }, { strength: 24 }], 'a quarter of 96, and the cap lifted by it alone');
  assert.equal(liveStat(sheet, 'strength'), liveStat(plain, 'strength') + 24, 'the whole gain, past 100');
  assert.ok(liveStat(sheet, 'strength') > 100);
});

test('buffs: a Fortify the seat cast on itself stands on its sheet, ends with its rounds, and goes with it to its next room', { skip }, async () => {
  const { spellsByIndex } = await magicFiles({ arena2: ARENA2 });
  const read = await recordStats(await characterSave(ARENA2, { name: 'Ann', kind: 'mage', level: 10 }), { arena2: ARENA2 });
  const base = liveStat(read.sheet, 'strength');
  const magic = (rolls = () => 0.99) => new SeatMagic({ rolls, std: () => spellsByIndex, openedOf: () => 0, vitals: null, roundMs: ROUND_MS });
  const here = magic();
  const carry = {};
  const seat = { account: 'acct', ci: 'r1', name: 'Ann', sheet: read.sheet, events: { carry }, send: () => {} };
  here.selfCast(seat, spellsByIndex.get(ORC_STRENGTH), 10, 0);
  const lifted = liveStat(read.sheet, 'strength');
  assert.ok(lifted > base, `the sheet every roll reads holds the Fortify: ${base} -> ${lifted}`);
  // it leaves after a round: the rest goes with it, and this room's sheet holds none
  here.step(ROUND_MS);
  assert.equal(here.park(seat, 1_000), 0, 'no ward went');
  assert.equal(carry.buffs.length, 1, 'the buff went');
  assert.equal(liveStat(read.sheet, 'strength'), base, 'off the sheet as it left');
  const there = magic();
  there.arrive(seat, 1_000, 0);
  assert.equal(liveStat(read.sheet, 'strength'), lifted, 'on it again in the next room');
  for (let k = 1; k < 400 && liveStat(read.sheet, 'strength') > base; k++) there.step(k * ROUND_MS);
  assert.equal(liveStat(read.sheet, 'strength'), base, 'and off it once its rounds ran out');
});
