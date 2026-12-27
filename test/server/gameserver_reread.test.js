// A seat reads its record again when its character's home asks (game-server/src/seatReread.js): the uses it counted on
// the old sheet go out first, what it counts while the read is out waits for the new sheet, and the ask reaches the
// seat from the home feed's answer through the main thread and the pool.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { rereadSeat } from '../../game-server/src/seatReread.js';
import { openSeatEvents, tallyUse, sendUses, seatLeft } from '../../game-server/src/seatEvents.js';
import { CharacterSeats } from '../../game-server/src/rooms.js';
import { createRoomPool, workerOf, JOIN, REREAD, PUPIL_LOST, FORWARD_MS } from '../../game-server/src/pool.js';
import { recordStats, stockSheet, wearSky } from '../../game-server/src/character.js';
import { wearLayer } from '../../game-server/src/seatLayer.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { SeatMagic } from '../../game-server/src/seatMagic.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { poolMaxOf } from '../../game-server/src/poolCount.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import { skyWith } from '../../tools/lib/playSky.mjs';

const CI = `r${'d'.repeat(20)}`;
const N = '0123456789abcdef';
const L = SKILLS.LongBlade;

/** A sheet whose Long Blade stands at `long`. */
function sheetAt(long) {
  const sheet = stockSheet();
  sheet.skills = new Array(35).fill(20);
  sheet.skills[L] = long;
  return sheet;
}
/** A seat on its record, its events kept, and a seat source whose read waits until `answer` is called. */
function stood(long = 40) {
  const events = [];
  const logs = [];
  const seat = { account: 'acct', name: 'Ann', roomKey: 'dungeon:m1', ci: CI, sheet: sheetAt(long), sheetFrom: 'record', nonce: N, log: (l) => logs.push(l) };
  openSeatEvents(seat, (ev) => events.push(ev));
  const asked = [];
  let answer = () => {};
  const seatOf = {
    reread: (ci, nonce, account) => {
      asked.push([ci, nonce, account]);
      return new Promise((resolve) => (answer = resolve));
    },
  };
  return { seat, events, logs, asked, seatOf, answer: (read) => answer(read) };
}
/** A mage's record read off its save, as the seat source reads one: a stock sheet plays under no sky. */
function mageRecord() {
  const saved = snapshotPlayer(playerEntity);
  return recordStats(JSON.stringify({ ...saved, career: { name: 'Mage' }, level: 11, stats: { ...saved.stats, intelligence: 50, endurance: 50 } }));
}
/** A seat on a mage's record, joined in a room that counts its health and magicka and holds its magic. */
async function counted() {
  const stand = stood();
  const { seat } = stand;
  const record = await mageRecord();
  seat.sheet = record.sheet;
  const room = { key: seat.roomKey, nowMs: 0, foes: [], rest: new Map(), bodies: [], log() {} };
  const vitals = new RoomVitals(room, { mode: 'enforce' });
  const magic = new SeatMagic({ rolls: () => 0.5, std: () => new Map(), openedOf: () => 0, vitals, roundMs: ROUND_MS });
  room.spells = { magic };
  seat.renown = 9;
  wearLayer(seat);
  vitals.join(seat, { vt: true, signed: seat.sheet.level });
  return { ...stand, record, vitals, magic, count: seat.vitals };
}
/** A made spell of a Fortify of 30 points on each of `attributes`. */
const fortifySpell = (...attributes) => ({
  name: 'Vigour', element: 4, rangeType: 0, icon: 1, custom: true,
  effects: attributes.map((attribute) => ({
    type: 9, subType: STAT_KEYS_ORDER.indexOf(attribute), durationBase: 60, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
    magnitudeBaseLow: 30, magnitudeBaseHigh: 30, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
  })),
});
const usesOf = (events) => events.filter((e) => e.k === 'use').map((e) => [e.u[L], e.w[L][0]]);

test('reread: the old sheet\'s uses go out before the read, those made meanwhile wait, and the new sheet weighs them', async () => {
  const { seat, events, asked, seatOf, answer } = stood(40);
  tallyUse(seat, L, 1, false, 1_000);
  const reading = rereadSeat(seat, N, { seatOf, clock: () => 2_000 });
  assert.deepEqual(asked, [[CI, N, 'acct']], 'its own character, nonce and account: a sealed read needs no token');
  assert.deepEqual(usesOf(events), [[1, 40]], 'sent at once, weighed at 40');
  assert.equal(tallyUse(seat, L, 1, false, 2_100), 0, 'a use while the read is out waits');
  const twice = rereadSeat(seat, N, { seatOf });
  assert.equal(asked.length, 1, 'one read at a time');
  assert.equal(await twice, false);
  const next = sheetAt(41);
  answer({ sheet: next, companions: ['wolf'] });
  assert.equal(await reading, true);
  assert.equal(seat.sheet, next);
  assert.deepEqual(seat.companions, ['wolf']);
  sendUses(seat, 3_000, true);
  assert.deepEqual(usesOf(events), [[1, 40], [1, 41]], 'the use made while it read is weighed on the new sheet');
  assert.ok(events[1].m >= events[0].m, 'and sent after');
});

test('reread: only the seat the home named, on its record, reads; the same save leaves its sheet, and a seat that leaves meanwhile says why its uses went', async () => {
  const one = stood();
  // a source that answers at once, so a refusal that asked anyway fails on what it asked
  const quick = { reread: (/** @type {any[]} */ ...a) => (one.asked.push(a), Promise.resolve(null)) };
  assert.equal(await rereadSeat(one.seat, 'fedcba9876543210', { seatOf: quick }), false, 'another seat\'s nonce');
  assert.equal(await rereadSeat(one.seat, N, { seatOf: {} }), false, 'a source that cannot read again');
  one.seat.sheetFrom = 'claim';
  assert.equal(await rereadSeat(one.seat, N, { seatOf: quick }), false, 'a seat on no record');
  assert.equal(await rereadSeat({ ...one.seat, events: null }, N, { seatOf: quick }), false, 'a seat with no realm character');
  assert.deepEqual(one.asked, []);
  const same = stood();
  const sheet = same.seat.sheet;
  const reading = rereadSeat(same.seat, N, { seatOf: same.seatOf });
  tallyUse(same.seat, L, 1, false, 10);
  same.answer({ sheet });
  assert.equal(await reading, false, 'the record kept: the sheet stays');
  assert.equal(same.seat.events.held.size, 0, 'and what waited is counted');
  const failed = stood();
  const lost = rereadSeat(failed.seat, N, { seatOf: failed.seatOf });
  failed.answer(null);
  assert.equal(await lost, false, 'a read that found nothing keeps the sheet');
  assert.equal(failed.seat.events.reading, false);
  const gone = stood();
  const leaving = rereadSeat(gone.seat, N, { seatOf: gone.seatOf });
  tallyUse(gone.seat, L, 1, false, 10);
  // as seats.js seatLeave leaves
  gone.seat.left = true;
  seatLeft(gone.seat);
  gone.answer({ sheet: sheetAt(50) });
  assert.equal(await leaving, false, 'a seat that left takes no sheet');
  assert.ok(gone.logs.some((l) => l.includes('uses held while its record was read again')), gone.logs.join('\n'));
});

test('reread: the same save under another sky wears the layer again, reads the books again and keeps the count at its fraction; the same sky changes nothing', async () => {
  const { seat, seatOf, answer, record, vitals, count } = await counted();
  const magicka = poolMaxOf(seat, 'm');
  count.hp = count.max / 2;
  Object.assign(count.m, { heard: true, v: magicka / 2, max: magicka });
  /** What the reread may move: the layer, the count under it, and the books it is weighed by. */
  const stand = () => ({ layer: seat.sheet.renownHp, max: count.max, hp: count.hp, magicka: count.m.v, most: count.m.max, guard: vitals._book(count, seat), pool: vitals._poolBook(count, seat) });
  /** A reread that finds the sheet it stands on, under the sky `firm`, laid in place as the seat source lays it. */
  const rereadUnder = async (firm) => {
    const reading = rereadSeat(seat, N, { seatOf });
    answer(wearSky(record, firm));
    return reading;
  };
  const before = stand();
  assert.equal(await rereadUnder(null), false, 'no sky before and none now');
  const kept = stand();
  assert.deepEqual(kept, before);
  assert.ok(kept.guard === before.guard && kept.pool === before.pool, 'the books it read stand');

  const firm = skyWith([['hp', 1], ['mp', 1], ['blowTaken', -1]]);
  assert.equal(await rereadUnder(firm), true, 'the stars moved the sheet in place');
  const starred = stand();
  assert.ok(starred.layer > before.layer && starred.max > before.max, `the layer rose: ${before.max} to ${starred.max}`);
  assert.equal(starred.max, seat.sheet.maxHealth, 'and the count stands under it at once');
  assert.ok(count.cap >= starred.max, 'its next report may rise to it');
  assert.ok(Math.abs(starred.hp - starred.max / 2) <= 1, `health keeps its half: ${starred.hp} of ${starred.max}`);
  assert.ok(starred.most > before.most && Math.abs(starred.magicka - starred.most / 2) <= 1, `and magicka: ${starred.magicka} of ${starred.most}`);
  assert.equal(starred.guard.sky.blow, 1, 'the guard keeps off a blow what the stars do');
  assert.notEqual(starred.pool, before.pool, 'and the pools too');
  assert.equal(await rereadUnder(firm), false, 'the same sky is no move');

  count.hp = count.max;
  assert.equal(await rereadUnder(null), true, 'the stars given back');
  const plain = stand();
  assert.deepEqual([plain.layer, plain.max, plain.hp], [before.layer, before.max, before.max], 'the count falls to the maximum without them');
  assert.equal(plain.guard.sky.blow, before.guard.sky.blow);
});

test('reread: a new save under another sky keeps the count of a character whose own Fortify still runs', async () => {
  const { seat, seatOf, answer, record, magic, count } = await counted();
  const maxima = () => [seat.sheet.maxHealth, poolMaxOf(seat, 'm')];
  const [plainHealth, plainMagicka] = maxima();
  wearSky(record, skyWith([['hp', 1], ['mp', 1]]));
  wearLayer(seat);
  magic.selfCast(seat, fortifySpell('intelligence', 'endurance'), 10, 0);
  const [health, magicka] = maxima();
  count.hp = count.max = health;
  Object.assign(count.m, { heard: true, v: magicka, max: magicka });

  // the stars given back for gold: the save moved and the sky with it, so the sheet is a new one
  const reading = rereadSeat(seat, N, { seatOf });
  answer(await mageRecord());
  assert.equal(await reading, true);
  assert.notEqual(seat.sheet, record.sheet, 'a new sheet');
  // 30 Endurance gives a level 11 body 30 health, and 30 Intelligence a mage 30 magicka
  assert.deepEqual([count.max, count.m.max], [plainHealth + 30, plainMagicka + 30], 'the stars are off the maxima, and the Fortify is on them');
  assert.ok(count.max < health && count.m.max < magicka);
  assert.deepEqual([count.hp, count.m.v], [count.max, count.m.max], 'and a full count stays full');
});

test("reread: the home feed's ask, and its word that the home holds no pupil state, reach the character's seat by the main thread, and a pool posts each to the seat's worker", async (t) => {
  const characters = new CharacterSeats();
  const asked = [];
  const lost = [];
  characters.take(CI, { close: () => {} }, () => {}, (nonce) => asked.push(nonce), () => lost.push(CI));
  characters.reread(CI, N);
  characters.reread(`r${'e'.repeat(20)}`, N);
  characters.pupilLost(CI);
  characters.pupilLost(`r${'e'.repeat(20)}`);
  assert.deepEqual(asked, [N], 'its own seat, once; a character seated nowhere here hears nothing');
  assert.deepEqual(lost, [CI], 'the pupil state lost, the same');
  const workers = [];
  const pool = createRoomPool({
    count: 1,
    log: () => {},
    reportMs: 1e9,
    start: () => {
      const w = Object.assign(new EventEmitter(), { got: [], postMessage: (q) => { for (let i = 0; i < q.length; i += 3) w.got.push(q.slice(i, i + 3)); }, terminate: async () => {} });
      workers.push(w);
      return w;
    },
  });
  t.after(() => pool.close());
  assert.equal(workerOf('dungeon:m1', 1), 0);
  const seat = pool.join({ ws: { close: () => {} }, room: 'dungeon:m1', who: { s: 'acct', n: 'Ann', rc: 1, ci: CI }, hello: { tok: 't' } });
  seat.reread(N);
  seat.pupilLost();
  await new Promise((resolve) => setTimeout(resolve, FORWARD_MS + 10));
  const id = workers[0].got[0][1];
  assert.deepEqual(workers[0].got.map(([k, i, p]) => [k, i, k === REREAD ? p : null]), [[JOIN, id, null], [REREAD, id, N], [PUPIL_LOST, id, null]]);
  seat.leave();
  seat.reread(N);
  seat.pupilLost();
  await new Promise((resolve) => setTimeout(resolve, FORWARD_MS + 10));
  assert.equal(workers[0].got.filter(([k]) => k === REREAD || k === PUPIL_LOST).length, 2, 'a seat that left is asked nothing');
});
