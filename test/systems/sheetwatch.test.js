// The page's watch on its own pace (src/systems/sheetWatch.js) and the slice it tells (src/net/realm/sheetSlice.js):
// what is told and when, and how a slice lies on a save.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { SKILLS } from '../../src/systems/skills.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { setSheetHome, sheetLeft, sheetRead } from '../../src/systems/sheetWatch.js';
import { sheetSliceOf, sheetFrameOk, sheetApplied, SHEET_WORN_MAX } from '../../src/net/realm/sheetSlice.js';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sheet = () => {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  e.skills = new Array(Math.max(...Object.values(SKILLS)) + 1).fill(30);
  e.stats.speed = 50;
  e.items = [{ uid: U(1), group: 'Weapons', equipSlot: 19 }, { uid: U(2), group: 'Armor', equipSlot: null }, { group: 'Weapons', equipSlot: 3 }];
  e.activeEffects = [];
  return e;
};

test('sheet watch: the slice is told when the pace moves, and only then', async () => {
  const e = sheet();
  /** @type {any[]} */
  const told = [];
  let answer = /** @type {any} */ ({ ok: true });
  const session = { sheet: async (/** @type {any} */ s) => (told.push(s), answer) };
  setSheetHome(session, e, { later: () => null });
  assert.equal(await sheetRead(), true, 'the pace as it stands is told at the first read');
  assert.deepEqual(told[0], { worn: [[U(1), 19]], fx: [] }, 'the pieces worn by their ids, and the effects');
  assert.equal(await sheetRead(), false, 'a pace that did not move tells nothing');
  // a buff: the pace moves, and the slice with the effect is told
  const before = paceOfSheet(e);
  e.activeEffects = [{ kind: 'fortifyAttribute', stat: 'speed', magnitude: 30 }];
  assert.ok(paceOfSheet(e).foot > before.foot);
  assert.equal(await sheetRead(), true);
  assert.deepEqual(told[1].fx, e.activeEffects);
  // a tell the home did not take is told again; a home that keeps no pace is told no more
  e.activeEffects = [];
  answer = { ok: false, why: 'timeout' };
  assert.deepEqual([await sheetRead(), await sheetRead(), told.length], [false, false, 4]);
  answer = { ok: false, why: 'off' };
  assert.deepEqual([await sheetRead(), await sheetRead(), told.length], [false, false, 5]);
  // the watch ends with its session, and a session that cannot tell a sheet is no home for it
  sheetLeft(session);
  e.stats.speed = 90;
  assert.equal(await sheetRead(), false);
  setSheetHome({}, e, { later: () => null });
  assert.equal(await sheetRead(), false);
  setSheetHome(null);
});

test('sheet watch: a Fortify that moves no pace is told as it lands and as it ends, and its rounds alone tell nothing', async () => {
  const e = sheet();
  /** @type {any[]} */
  const told = [];
  setSheetHome({ sheet: async (/** @type {any} */ s) => (told.push(s), { ok: true }) }, e, { later: () => null });
  await sheetRead();
  const before = paceOfSheet(e);
  e.activeEffects = [{ kind: 'fortifyAttribute', stat: 'personality', settingsKey: 'k', magnitude: 30, roundsRemaining: 9, bundleSelfCast: true }];
  assert.deepEqual(paceOfSheet(e), before, 'the pace stands still');
  assert.equal(await sheetRead(), true);
  assert.deepEqual(told.at(-1).fx, e.activeEffects);
  e.activeEffects[0].roundsRemaining = 8;
  assert.equal(await sheetRead(), false, 'a round gone is no news');
  e.activeEffects[0].magnitude = 20;
  assert.equal(await sheetRead(), true, 'other points are');
  e.activeEffects[0].ended = true;
  assert.equal(await sheetRead(), true, 'and so is its end');
  setSheetHome(null);
});

test('sheet slice: held to its shape, and laid on a save it moves only what it names', () => {
  const ok = { q: 1, n: 0, worn: [[U(1), 19]], fx: [{ kind: 'x' }] };
  assert.equal(sheetFrameOk(ok), true);
  assert.equal(sheetFrameOk({ ...ok, worn: [], fx: [] }), true);
  /** @type {[string, any][]} */
  const bad = [
    ['no number', { ...ok, q: undefined }],
    ['no count of saves', { ...ok, n: undefined }],
    ['an id that is none', { ...ok, worn: [['x', 1]] }],
    ['a slot that is none', { ...ok, worn: [[U(1), -1]] }],
    ['an id twice', { ...ok, worn: [[U(1), 1], [U(1), 2]] }],
    ['too many pieces', { ...ok, worn: Array.from({ length: SHEET_WORN_MAX + 1 }, (_, i) => [U(i + 1), 1]) }],
    ['effects that are no list', { ...ok, fx: {} }],
    ['an effect that is no record', { ...ok, fx: [7] }],
    ['effects too large', { ...ok, fx: [{ junk: 'x'.repeat(40_000) }] }],
  ];
  for (const [name, m] of bad) assert.equal(sheetFrameOk(m), false, name);
  // laid on a save: a piece with an id is worn where the slice says, or not worn; one with no id is left as it stands
  const save = { items: sheet().items, activeEffects: [{ kind: 'old' }] };
  assert.equal(sheetApplied(save, { worn: [[U(2), 7]], fx: [{ kind: 'new' }] }), true);
  assert.deepEqual([save.items.map((/** @type {any} */ it) => it.equipSlot), save.activeEffects], [[null, 7, 3], [{ kind: 'new' }]]);
  assert.equal(sheetApplied(save, { worn: [[U(2), 7]], fx: [{ kind: 'new' }] }), false, 'the same slice moves nothing');
  assert.equal(sheetApplied(null, { worn: [], fx: [] }), false);
  assert.deepEqual(sheetSliceOf({}), { worn: [], fx: [] });
});
