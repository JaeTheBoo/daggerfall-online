// The online layer on a seat's sheet (game-server/src/seatLayer.js): the record's sheet wears Renown's health and
// magicka and the level's floor, as its page does online, however it came: at the welcome, late, or read again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { recordStats } from '../../game-server/src/character.js';
import { standSheet } from '../../game-server/src/sheet.js';
import { rereadSeat } from '../../game-server/src/seatReread.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { evenHpOf } from '../../src/systems/levelEven.js';
import { renownBonus } from '../../src/net/renown.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const N = '0123456789abcdef';

/** A fresh record of a level-10 fighter whose stored maximum is 60, under its floor. */
const record = async () => recordStats(await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10, health: 60 }), { arena2: ARENA2 });
const who = (lv) => ({ s: 'acct', n: 'Ann', rc: 1, ci: `r${'a'.repeat(20)}`, cl: 10, wa: [10, 0], ...(lv != null ? { lv } : {}) });

test('seat layer: a record\'s sheet wears Renown\'s health and magicka and the level\'s floor, at the welcome, late and read again', { skip }, async () => {
  const read = await record();
  const raw = read.sheet.rawMaxHealth;
  const mp = read.sheet.maxMagicka;
  const floor = evenHpOf(read.sheet, read.sheet.stats.endurance);
  assert.ok(floor > 0, 'the stored maximum is under the floor');
  const seat = { name: 'Ann' };
  standSheet(seat, { who: who(10), hello: {}, read: { record: read }, log: () => {} });
  assert.equal(seat.sheet.maxHealth, raw + renownBonus(10).hp + floor, 'stored, Renown and the floor');
  assert.equal(seat.sheet.maxMagicka, mp + renownBonus(10).mp, 'magicka wears Renown\'s too');
  standSheet(seat, { who: who(10), hello: {}, read: { record: read }, log: () => {} });
  assert.equal(seat.sheet.maxHealth, raw + renownBonus(10).hp + floor, 'laid twice, the same');

  // a record that comes after the welcome
  const late = await record();
  let land = () => {};
  const waiting = { record: null, late: new Promise((resolve) => (land = resolve)) };
  const later = { name: 'Ann' };
  standSheet(later, { who: who(20), hello: {}, read: waiting, log: () => {} });
  land({ record: late });
  await waiting.late;
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(later.sheet, late.sheet);
  assert.equal(later.sheet.maxHealth, late.sheet.rawMaxHealth + renownBonus(20).hp + floor);

  // a sheet read again when the home asks
  const again = await record();
  Object.assign(seat, { account: 'acct', ci: who().ci, nonce: N, log: () => {} });
  openSeatEvents(seat, () => {});
  assert.equal(await rereadSeat(seat, N, { seatOf: { reread: async () => again } }), true);
  assert.equal(seat.sheet, again.sheet);
  assert.equal(seat.sheet.maxHealth, raw + renownBonus(10).hp + floor, 'the new sheet wears the layer the old one wore');
});

test('seat layer: a token that signs no Renown lays no layer, and a sheet with no record wears none', { skip }, async () => {
  const read = await record();
  const seat = { name: 'Ann' };
  standSheet(seat, { who: who(null), hello: {}, read: { record: read }, log: () => {} });
  assert.equal(seat.sheet.maxHealth, read.sheet.rawMaxHealth, 'offline, as its page is');
  const none = { name: 'Bo' };
  standSheet(none, { who: who(10), hello: {}, read: null, log: () => {} });
  assert.equal(none.sheetFrom, 'claim');
  assert.equal(none.sheet.renownHp ?? 0, 0, 'no character, no layer');
});
