// @ts-check
// A region's land, as the writ board reads it (server-account/src/judgedLand.js): the judge is asked once an isolate
// for each region, and every later read that day or any day takes the kept answer. A land the judge could not read is
// never kept, so the next read asks again. With no judge bound, no region posts its Court writs.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import { fakeJudge, judgeBound } from '../fakeJudge.mjs';
import { writsMinute as job, _resetCronForTests } from '../../server-account/src/cron.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { utcDay } from '../../src/net/marksLaw.js';

const NOON = utcDay(T0) * 86_400 + 12 * 3600;
const ANTICLERE = 21;

/**
 * A service whose judge reads each region's land as `land` gives it, with a seated player and a board read.
 * @param {any} t
 * @param {(region: number) => number[] | null} land
 * @param {{ bound?: boolean }} [how]
 */
async function stand(t, land, { bound = true } = {}) {
  let clock = NOON * 1000;
  t.mock.method(Date, 'now', () => clock);
  const judge = fakeJudge(() => null, { land });
  const s = await standService({ ...(bound ? judgeBound(judge) : {}), PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const mac = await s.seated('Mac');
  const landAsks = () => judge.asked.filter((ask) => ask.body?.k === 'land').length;
  const board = async (/** @type {number} */ region) => (await s.call('/v1/writs/list', { character: mac.character, region }, mac.secret)).body;
  return { s, landAsks, board, at: (/** @type {number} */ ms) => { clock = ms; } };
}

test('LAND-KEPT: a region whose writs never post (land of no climate a writ asks) is asked of the judge once an isolate: every later read, that day and the next, takes the kept land (mutant: the kept land unread)', async (t) => {
  const { landAsks, board, at } = await stand(t, () => [CLIMATES.Ocean]);
  assert.deepEqual((await board(ANTICLERE)).writs, [], 'open sea posts nothing');
  assert.equal(landAsks(), 1);
  assert.deepEqual((await board(ANTICLERE)).writs, []);
  assert.equal(landAsks(), 1, 'the second read: the kept land');
  at((NOON + 86_400) * 1000);
  await board(ANTICLERE);
  assert.equal(landAsks(), 1, 'the next day: the land has not changed');
});

test('LAND-KEPT: a land the judge could not read is never kept - the next read asks again and posts (mutant: an unread answer kept as none)', async (t) => {
  let read = false;
  const { landAsks, board } = await stand(t, () => (read ? [CLIMATES.Woodlands] : null));
  assert.deepEqual((await board(ANTICLERE)).writs, [], 'the judge cannot read the land: nothing posted');
  read = true;
  assert.ok((await board(ANTICLERE)).writs.length > 0, 'the next read asks again and posts');
  assert.equal(landAsks(), 2);
});

test('LAND-KEPT: with no judge bound no region posts its Court writs', async (t) => {
  const { board } = await stand(t, () => [CLIMATES.Woodlands], { bound: false });
  assert.deepEqual((await board(ANTICLERE)).writs, []);
});

test('WRITS CLOCK: the clock posts today\'s writs for each region that posted yesterday, off the kept land; a board read after it asks nothing (mutants: the clock posts nothing; the kept land unread)', async (t) => {
  const { s, landAsks, board, at } = await stand(t, () => [CLIMATES.Woodlands]);
  const yesterday = (await board(ANTICLERE)).writs;
  assert.ok(yesterday.length > 0);
  _resetCronForTests();
  const TOMORROW = NOON + 86_400 - 12 * 3600 + 60;
  at(TOMORROW * 1000);
  const ctx = { db: s.env.DB, nowS: TOMORROW, rand: Math.random, budget: () => true };
  assert.equal(await job(ctx, s.env), 1, 'the clock posts the region');
  assert.equal(await job(ctx, s.env), 0, 'posted: the isolate is done for the day');
  const today = (await board(ANTICLERE)).writs;
  assert.ok(today.length > 0, 'the board reads the posted writs');
  assert.equal(landAsks(), 1, 'the land asked once, on the first read');
  assert.notDeepEqual(today.map((writ) => writ.id), yesterday.map((writ) => writ.id), 'today\'s own');
});
