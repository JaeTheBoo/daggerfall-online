// A character's count goes with it between rooms (game-server/src/vitalsCarry.js): a leave writes its health, pools,
// death, what a foe's spell left on it and its timed guards into the character's carries, and the next join takes
// them once, whatever room, worker or thread it is on. These read the rule's parts, then run it through two real
// room workers.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { WebSocket } from 'ws';
import { RoomVitals, VIT_PVE } from '../../game-server/src/seatVitals.js';
import { parkVitals, takeVitals, lingers, regenAway, HOLDS_CARRIED } from '../../game-server/src/vitalsCarry.js';
import { openSeatEvents, carryOut, carryIn, carryKeyOf } from '../../game-server/src/seatEvents.js';
import { stockSheet } from '../../game-server/src/character.js';
import { workerOf } from '../../game-server/src/pool.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { encodeFrame } from '../../src/net/gsWire.js';
import { healthCapAt } from '../../src/net/wild/pvpVitals.js';
import { respawnHealth } from '../../src/systems/deathRespawn.js';
import { REGENERATION_FLAGS } from '../../src/systems/specialAdvantages.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { armsTop } from '../../src/net/siege/siegeRef.js';
import { request } from 'node:http';
import { journeyed } from '../../game-server/src/journeyCarry.js';
import { createActJudge } from '../../game-server/src/actJudge.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { JUDGE_KEY_HEADER, JUDGE_PATH } from '../../src/net/realm/actKinds.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { _resetFoeHoldsForTests } from '../../src/systems/specialGems/foeHolds.js';
import { beatDue, gemStateOf, isReady, plan, takeTurn } from '../../src/systems/specialGems/gemState.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ROUND_MS = 1000 / CLASSIC_MINUTES_PER_SECOND;
const WALL = 1_760_000_000_000;

/** A room the count lives in, on a wall clock `WALL` ahead of its own, with a seat's magic as the server keeps it. */
function roomOf(key = 'dungeon:a') {
  const lines = [];
  const targets = new Map();
  const magic = {
    roundMs: ROUND_MS,
    of: (seat) => {
      if (!targets.has(seat.account)) targets.set(seat.account, { seat, target: { activeEffects: [] }, heldAt: -Infinity });
      return targets.get(seat.account);
    },
    targetOf: (seat) => targets.get(seat.account)?.target ?? null,
    paralysed: (seat) => !!targets.get(seat.account)?.target.activeEffects.some((a) => a.kind === 'paralyze'),
    died: () => {},
    _wake() {},
  };
  const room = { log: (line) => lines.push(line), key, nowMs: 0, foes: [], rest: new Map(), bodies: [], wallMs: () => WALL + room.nowMs, spells: { magic, seats: new Map() } };
  room.vitals = new RoomVitals(room, { mode: 'enforce' });
  return { room, vitals: room.vitals, magic, lines };
}
/** A realm seat on its record's sheet, its carries kept in `store`. */
function seatIn(store, roomKey, { max = 100 } = {}) {
  const events = [];
  const seat = { account: 'acct-a', ci: 'r1', name: 'Ann', rid: 'relay0001', roomKey, sheet: Object.assign(stockSheet(), { level: 5, maxHealth: max, health: max }), sheetFrom: 'record', level: 5, sent: [], nonce: '0123456789abcdef' };
  seat.send = (f) => seat.sent.push(f);
  seat.shadow = { anchored: true, motor: { pos: [0, 0, 0] } };
  openSeatEvents(seat, (ev) => events.push(ev), store);
  return { seat, events };
}
const vit = (n, w, h, extra = {}) => ({ n, w, h, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g: [], ...extra });

test('vitals carry: what goes with the character is what a foe’s spell or its own left, never what its record or a worn piece holds', () => {
  assert.equal(lingers({ kind: 'paralyze', roundsRemaining: 3 }), true);
  assert.equal(lingers({ kind: 'silenced', roundsRemaining: 1 }), true);
  assert.equal(lingers({ kind: 'drainAttribute', stat: 'strength', magnitude: 4, permanent: true }), true, 'a drain holds till a cure');
  assert.equal(lingers({ kind: 'paralyze', roundsRemaining: 0 }), false);
  assert.equal(lingers({ kind: 'paralyze', roundsRemaining: 3, ended: true }), false);
  assert.equal(lingers({ kind: 'spellResistance', roundsRemaining: 5, saved: true }), false, 'the record reads its saved wards again');
  assert.equal(lingers({ kind: 'spellResistance', permanent: true, held: true }), false, 'and a worn piece is the next room’s to read');
  assert.equal(lingers({ kind: 'castWhenHeld', permanent: true, castByItem: {} }), false);
});

test('vitals carry: a leave writes the count on the wall clock and lets the room go; a join takes it once, with the way’s rounds off', () => {
  const store = new Map();
  const a = roomOf('dungeon:a');
  const { seat } = seatIn(store, 'dungeon:a');
  a.room.nowMs = 1_000;
  a.vitals.join(seat, {}, 1_000);
  a.vitals.report(seat, vit(1, 0, 20), 1_000);
  const L = seat.vitals;
  L.regenTo = 11_000;
  L.regenPerS = 2;
  L.g.shield = 9;
  L.g.shieldTop = 9;
  L.g.shieldUntil = 31_000;
  L.g.saved = { mercy: 900 };
  a.magic.of(seat).target.activeEffects.push({ kind: 'paralyze', roundsRemaining: 4, caster: { cyclic: null } }, { kind: 'spellResistance', roundsRemaining: 9, saved: true });
  a.room.spells.seats.set(`${seat.account}\n${seat.ci}`, { mirror: { chance: 40, until: 21_000 }, mateMirror: { chance: 0, until: -Infinity }, tongue: { chance: 0, until: -Infinity }, mateTongue: { chance: 0, until: -Infinity } });
  assert.equal(parkVitals(a.room, seat, a.room.wallMs(), 1_000), true);
  const c = seat.events.carry;
  assert.deepEqual([c.vit.at, c.vit.hp, c.vit.dead, c.vit.room], [WALL + 1_000, 20, false, 'dungeon:a']);
  assert.deepEqual(c.holds.map((h) => [h.kind, h.roundsRemaining, h.caster, h.at]), [['paralyze', 4, null, WALL + 1_000]]);
  assert.deepEqual(a.magic.targetOf(seat).activeEffects.map((e) => e.kind), ['spellResistance'], 'the room holds it no more');
  assert.deepEqual([c.timed.regenTo, c.timed.g.shieldUntil, c.timed.g.saved.mercy, c.timed.sp.mirror.until], [WALL + 11_000, WALL + 31_000, WALL + 900, WALL + 21_000]);
  // the next room's clock is another: its own nought is 50 s on the wall
  seat.left = true;
  const next = seatIn(store, 'dungeon:b').seat;
  const b = roomOf('dungeon:b');
  b.room.wallMs = () => WALL + 50_000 + b.room.nowMs;
  b.room.spells._seat = (s) => b.room.spells.seats.get('x') ?? (b.room.spells.seats.set('x', { mirror: { chance: 0, until: -Infinity }, mateMirror: { chance: 0, until: -Infinity }, tongue: { chance: 0, until: -Infinity }, mateTongue: { chance: 0, until: -Infinity } }), b.room.spells.seats.get('x'));
  b.room.nowMs = -44_000;
  b.vitals.join(next, {}, -44_000);
  const away = 5_000;
  const M = next.vitals;
  assert.equal(M.hp, 20 + (away / 1000) * 2, 'the count goes on with the Regenerate’s rounds of the way');
  assert.equal(M.regenTo, 11_000 - 50_000, 'and the rest of it runs here');
  assert.deepEqual([M.g.shield, M.g.shieldUntil, M.g.saved.mercy], [9, 31_000 - 50_000, 900 - 50_000]);
  assert.equal(b.room.spells.seats.get('x').mirror.until, 21_000 - 50_000);
  const held = b.magic.targetOf(next).activeEffects;
  assert.deepEqual(held.map((h) => [h.kind, h.roundsRemaining]), [['paralyze', 4 - Math.floor(away / ROUND_MS)]]);
  assert.equal(b.magic.of(next).heldAt, -44_000, 'a hold that came holds from the welcome');
  assert.deepEqual([c.vit, c.timed, c.holds], [null, null, null], 'taken once');
  // the same seat joined again, as its record came: nothing more is taken
  M.hp = 3;
  assert.equal(takeVitals(b.vitals, next, M, -44_000), false);
  assert.equal(M.hp, 3);
});

test('vitals carry: the special gems’ turns and counts go with the character, and what was still to come stays behind', () => {
  let nowS = 1_000;
  _resetFoeHoldsForTests(() => nowS);
  const store = new Map();
  const a = roomOf('dungeon:a');
  const { seat } = seatIn(store, 'dungeon:a');
  a.vitals.join(seat, {}, 0);
  const left = gemStateOf(seat.sheet);
  takeTurn(left, 'skystone', 60);
  beatDue(left, 'emberCloak', 3);
  Object.assign(left, { charges: 4, average: 25, overflow: 7, dustUntil: nowS + 2 });
  left.stars = { count: 3, until: nowS + 12 };
  left.stones = { count: 2, nextAt: nowS + 5 };
  left.giant = { lost: 30, until: -Infinity };
  plan(left, 1, () => assert.fail('a deed of the room it left'));
  parkVitals(a.room, seat, a.room.wallMs(), 0);
  const carried = structuredClone(seat.events.carry.timed);
  seat.left = true;

  nowS = 9_000; // another worker, whose clock is its own, 20 s later on the wall
  const next = seatIn(store, 'dungeon:b').seat;
  next.events.carry.timed = carried;
  const b = roomOf('dungeon:b');
  b.room.nowMs = 20_000;
  b.vitals.join(next, {}, 20_000);
  const here = gemStateOf(next.sheet);
  assert.notEqual(here, left);
  assert.deepEqual([here.charges, here.average, here.overflow], [4, 25, 7]);
  assert.deepEqual(here.stars, { count: 3, until: nowS - 8 }, 'they went out on the way');
  assert.deepEqual(here.stones, { count: 2, nextAt: nowS - 15 });
  assert.deepEqual(here.giant, { lost: 30, until: -Infinity });
  assert.equal(here.dustUntil, nowS - 18);
  assert.deepEqual([...here.beats], [['emberCloak', nowS - 17]]);
  assert.equal(isReady(here, 'skystone'), false, 'a door makes nothing ready sooner');
  nowS += 40;
  assert.equal(isReady(here, 'skystone'), true);
  assert.equal(here.deeds.length, 0);
  _resetFoeHoldsForTests();
});

test('vitals carry: the pools and the credit go on as the room’s own do over the time between; a rest is judged only for a page that came back to its room', () => {
  const store = new Map();
  const a = roomOf('dungeon:a');
  const { seat } = seatIn(store, 'dungeon:a');
  a.vitals.join(seat, {}, 0);
  a.vitals.report(seat, vit(1, 0, 40, { m: 12, mm: 50, f: 30, fm: 90 }), 0);
  seat.vitals.credit = 80;
  seat.vitals.creditAt = -120_000;
  parkVitals(a.room, seat, a.room.wallMs(), 0);
  const carried = structuredClone(seat.events.carry.vit);
  seat.left = true;
  const into = (key, nowMs) => {
    const next = seatIn(store, key).seat;
    next.events.carry.vit = structuredClone(carried);
    const b = roomOf(key);
    b.room.nowMs = nowMs;
    b.vitals.join(next, {}, nowMs);
    return [next.vitals, b.vitals];
  };
  const [M] = into('dungeon:b', 2_000);
  assert.deepEqual([M.hp, M.m.v, M.m.max, M.m.heard, M.f.v, M.f.max], [40, 12, 50, true, 30, 90], 'the pools stand as they left');
  assert.equal(M.credit, M.max * VIT_PVE.bank, 'a credit not spent lapses to the bank, as in a room');
  assert.equal(M.restAt, 2_000, 'a door is no rest');
  assert.equal(into('dungeon:a', 2_000)[0].restAt, 0, 'a page back in its own room may have rested since it left');
  carried.hp = -5;
  const [owed, there] = into('dungeon:b', 0);
  assert.deepEqual([owed.dead, owed.hp], [false, -5]);
  assert.equal(there.pending.has(owed), true, 'a count under nought waits for its page’s word here');
});

test('vitals carry: a count at 0 that waits for its page’s word dies at the leave, once, and the next room counts that death', () => {
  const store = new Map();
  const a = roomOf('dungeon:a');
  const { seat, events } = seatIn(store, 'dungeon:a');
  a.vitals.join(seat, {}, 0);
  a.vitals.report(seat, vit(1, 0, 10), 0);
  a.vitals.harm(seat, null, 30, 100);
  assert.equal(a.vitals.pending.has(seat.vitals), true, 'it waits for its page');
  parkVitals(a.room, seat, a.room.wallMs(), 100);
  assert.deepEqual(events.filter((e) => e.k === 'death').length, 1, 'the death is told at the leave');
  assert.equal(a.vitals.pending.size, 0);
  a.vitals.step(10_000);
  assert.deepEqual(events.filter((e) => e.k === 'death').length, 1, 'and never again by the room it left');
  seat.left = true;
  const next = seatIn(store, 'dungeon:b');
  const b = roomOf('dungeon:b');
  b.vitals.join(next.seat, {}, 0);
  assert.equal(next.seat.vitals.dead, true);
  assert.deepEqual(b.vitals.report(next.seat, vit(1, 0, 0), 0), { dead: true }, 'a page that lies dead is the same death');
  assert.deepEqual(next.events.filter((e) => e.k === 'death'), []);
});

test('vitals carry: a seat that left after a newer seat took the carries writes nothing over them; a seat with no carries keeps the room’s own count', () => {
  const store = new Map();
  const a = roomOf('dungeon:a');
  const { seat } = seatIn(store, 'dungeon:a');
  a.vitals.join(seat, {}, 0);
  seatIn(store, 'dungeon:b');
  assert.equal(parkVitals(a.room, seat, a.room.wallMs(), 0), false);
  assert.equal(seat.events.carry.vit ?? null, null);
  const bare = { account: 'acct-b', ci: null, name: 'Bo', sheet: stockSheet(), sheetFrom: 'record', events: null, send() {} };
  a.vitals.join(bare, {}, 0);
  assert.equal(parkVitals(a.room, bare, a.room.wallMs(), 0), false);
  assert.equal(bare.vitals.hp, bare.vitals.max, 'counted as its room always counted it');
});

test('vitals carry: between rooms the count gains what the game’s rule gives with no rest: the sky’s rounds, a Regenerate and a career’s Regenerate Health', () => {
  const { vitals } = roomOf();
  const seat = { sheet: Object.assign(stockSheet(), { maxHealth: 200 }), sheetFrom: 'record' };
  const L = { max: 200, signed: 1 };
  vitals._book = () => ({ sky: { regen: 10 } });
  // two rounds of the sky's tenth of a per cent ten times over: 2% of 200
  assert.equal(regenAway(vitals, L, seat, null, 2 * ROUND_MS, WALL, 100), 4);
  vitals._book = () => ({ sky: { regen: 0 } });
  assert.equal(regenAway(vitals, L, seat, { at: WALL, regenTo: WALL + 3_000, regenPerS: 2 }, 10_000, WALL + 10_000, 100), 6, 'a Regenerate only for its own time');
  seat.sheet.career = { regeneration: REGENERATION_FLAGS.general };
  assert.equal(regenAway(vitals, L, seat, null, 8 * ROUND_MS + 1, WALL, 150), 16, 'over half: 1% of 200 a round');
  // under half, 2% of 200 a round from 80 to 100, then 1%: five rounds of 4 and three of 2
  assert.equal(regenAway(vitals, L, seat, null, 8 * ROUND_MS, WALL, 80), 26, 'under half: 2% until it passes half');
  assert.equal(regenAway(vitals, L, seat, null, 8 * ROUND_MS, WALL, 195), 5, 'never past the maximum');
  assert.equal(regenAway(vitals, { max: 40, signed: 1 }, seat, null, 8 * ROUND_MS + 1, WALL, 30), 8, 'never under a point');
  seat.sheet.career = { regeneration: REGENERATION_FLAGS.inDarkness };
  assert.equal(regenAway(vitals, L, seat, null, 8 * ROUND_MS, WALL, 100), 0, 'by darkness it is left to the credit');
  assert.equal(regenAway(vitals, L, seat, null, 0, WALL, 100), 0);
});

test('vitals carry: the count crosses threads as plain data, and a carry with none of it is none', () => {
  const c = carryIn({}, 0);
  assert.deepEqual([c.vit, c.holds, c.timed], [null, null, null]);
  c.vit = { at: WALL, hp: 5, dead: false, m: { v: 3, max: 9, heard: true, credit: 1, creditAt: null } };
  c.holds = [{ kind: 'paralyze', roundsRemaining: 2, at: WALL }];
  c.timed = { at: WALL, regenTo: null, regenPerS: 0, g: { saved: {} }, sp: {} };
  const back = carryIn(structuredClone(carryOut(c, 7)), 11);
  assert.deepEqual([back.vit, back.holds, back.timed], [c.vit, c.holds, c.timed], 'on the wall clock already: no thread’s origin moves it');
  c.holds = [];
  assert.equal(carryOut(c, 0).holds, undefined);
  assert.ok(HOLDS_CARRIED >= 4 && VIT_PVE.bank > 0);
});

test('vitals carry: a journey’s minutes pass on the carried count at its next join in the open world, and a cautious one arrives rested in full', () => {
  const store = new Map();
  const a = roomOf('world:3,4');
  const { seat } = seatIn(store, 'world:3,4');
  a.vitals.join(seat, {}, 0);
  a.vitals.report(seat, vit(1, 0, 30, { m: 5, mm: 50, f: 10, fm: 90 }), 0);
  a.magic.of(seat).target.activeEffects.push({ kind: 'paralyze', roundsRemaining: 40, caster: null });
  seat.vitals.regenTo = 9 * ROUND_MS;
  seat.vitals.regenPerS = 1;
  const c = seat.events.carry;
  // two journeys judged before the next join add up, and either one's rest stands
  journeyed(c, { minutes: 20, cautious: false });
  journeyed(c, { minutes: 10, cautious: false });
  journeyed(c, { minutes: -1, cautious: true });
  assert.deepEqual(c.trip, { min: 30, cautious: false });
  parkVitals(a.room, seat, a.room.wallMs(), 0);
  seat.left = true;
  const parked = structuredClone({ vit: c.vit, holds: c.holds, timed: c.timed });
  // a dungeon's join is no journey's end: the trip waits for the open world
  const into = (key) => {
    const next = seatIn(store, key).seat;
    // the record's sky gives two per cent of its magicka a round
    Object.assign(next.sheet, { isPlayer: true, servedPlayer: true, servedSky: Object.freeze({ mpRegen: 20 }) });
    Object.assign(next.events.carry, structuredClone(parked));
    const b = roomOf(key);
    b.vitals.join(next, {}, 0);
    return { next, b };
  };
  const cave = into('dungeon:c');
  assert.equal(cave.next.vitals.hp, 30);
  assert.equal(cave.b.magic.targetOf(cave.next).activeEffects[0].roundsRemaining, 40);
  assert.deepEqual(c.trip, { min: 30, cautious: false }, 'kept for the open world');
  const road = into('world:9,9');
  assert.equal(c.trip, null, 'taken once');
  assert.equal(road.b.magic.targetOf(road.next).activeEffects[0].roundsRemaining, 10, 'thirty of the hold’s rounds ran on the way');
  assert.equal(road.next.vitals.hp, 30 + 9 * (ROUND_MS / 1000), 'the Regenerate ran its rounds on the way and ended there');
  assert.ok(!(road.next.vitals.regenTo > 0), 'and runs no more here');
  assert.ok(road.next.vitals.m.credit >= 30, `the sky’s rounds ran on the way: ${road.next.vitals.m.credit}`);
  // a cautious journey's nights at inns: the arrival is counted full, as its page heals it
  journeyed(c, { minutes: 600, cautious: true });
  const inn = into('world:9,10');
  assert.deepEqual([inn.next.vitals.hp, inn.next.vitals.m.v, inn.next.vitals.f.v], [inn.next.vitals.max, 50, 90]);
  assert.equal(inn.b.magic.targetOf(inn.next).activeEffects.length, 0, 'and its hold ran out on the road');
  assert.deepEqual(inn.b.vitals.report(inn.next, vit(1, 0, 100, { m: 50, mm: 50, f: 90, fm: 90 }), 0), { hp: 100 });
  assert.deepEqual(inn.next.sent, [], 'a full page is cut nothing');
  // and the note crosses threads with the carries
  journeyed(c, { minutes: 5, cautious: true });
  assert.deepEqual(carryIn(structuredClone(carryOut(c, 3)), 8).trip, { min: 5, cautious: true });
  journeyed(c, { minutes: 3, cautious: false });
  assert.deepEqual(c.trip, { min: 8, cautious: true }, 'a reckless journey after a cautious one leaves its rest standing');
});

test('vitals carry: the judge tells the rooms of a journey it let go, with its minutes and whether it rested at inns', async () => {
  const trips = [];
  const judge = await createActJudge({ key: '5f'.repeat(32), port: 0, workers: 1, worker: new URL('./actJudgeStub.mjs', import.meta.url), log: () => {}, onJourney: (ci, trip) => trips.push([ci, trip]) });
  try {
    const post = (body) =>
      new Promise((resolve, reject) => {
        const data = JSON.stringify(body);
        const req = request({ host: judge.host, port: judge.port, method: 'POST', path: JUDGE_PATH, headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: '5f'.repeat(32), 'content-length': Buffer.byteLength(data) } }, (res) => {
          res.resume();
          res.on('end', resolve);
        });
        req.on('error', reject);
        req.end(data);
      });
    await post({ k: 'journey', trip: { id: 'r1', minutes: 600, cautious: true } });
    await post({ k: 'repair' });
    assert.deepEqual(trips, [['r1', { minutes: 600, cautious: true }]]);
  } finally {
    await judge.close();
  }
});

test('vitals carry: the judge’s journey answers its minutes and its rest beside the home’s answer', { skip }, async () => {
  const ctx = await judgeSetup({ arena2: ARENA2 });
  const save = JSON.parse(JSON.stringify(snapshotPlayer(Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 100_000, characterId: 'r1' }))));
  const a = { i: '00000000000000a1', at: 'world:-3,4', o: [-40, 70], to: [200, 150], sp: 1, inn: 1, ship: 1, w: 0 };
  const answer = judgeBody(new TextEncoder().encode(JSON.stringify({ id: 'r1', k: 'journey', a, save })), ctx);
  assert.equal(answer.body.ok, true, answer.body.why);
  assert.ok(answer.body.hm > 0);
  assert.deepEqual(answer.trip, { minutes: answer.body.hm, cautious: true, to: [200, 150] });
  assert.equal(answer.body.trip, undefined, 'the home’s answer is as it was');
  const reckless = judgeBody(new TextEncoder().encode(JSON.stringify({ id: 'r1', k: 'journey', a: { ...a, sp: 0 }, save })), ctx);
  assert.equal(reckless.trip.cautious, false);
});

// ─── through two real room workers ──────────────────────────────────────────────────────────────────────────────

const CI = 'r0123456789abcdef0456';
const ACCOUNT = 'acct-vitals';
const ARMS = /** @type {[number, 0|1]} */ ([armsTop(WEAPONS.Longsword, 3), 0]);
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
/** Two dungeons the game's files build, on worker 0 and worker 1 of two. */
const ROOMS = ['dungeon:m187853213', 'dungeon:m131233'];
const until = async (ok, ms = 20_000) => {
  for (const end = Date.now() + ms; Date.now() < end; await new Promise((r) => setTimeout(r, 25))) if (ok()) return true;
  return ok();
};
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

test('vitals carry: through two real room workers, a hurt count goes on, a death is told once, and a page that stands after it comes back at half', { skip, timeout: 120_000 }, async (t) => {
  assert.deepEqual(ROOMS.map((k) => workerOf(k, 2)), [0, 1]);
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const publicKey = await importPublicKeyB64(raw, { subtle: globalThis.crypto.subtle });
  const events = [];
  const lines = [];
  const gs = await createGameServer({ port: 0, publicKey, log: (l) => lines.push(String(l)), foes: true, workers: 2, vitals: 'enforce', onEvent: (ev) => events.push(ev), setup: { arena2: ARENA2, reach: 'all' } });
  t.after(() => gs.close());
  const max = healthCapAt(10);
  const key = carryKeyOf(ACCOUNT, CI);
  const deaths = () => events.filter((e) => e.k === 'death').length;
  let mints = 0;
  /** A page's socket into `room`: welcomed, standing, and its count reported by `say(h)`. */
  const seatIn = async (room) => {
    const tok = await mintToken({ s: ACCOUNT, n: 'Vita', k: 'linked', ad: 'gs', rc: 1, ci: CI, cl: 10, wa: ARMS }, kp.privateKey, { subtle: globalThis.crypto.subtle, nowS: Math.floor(Date.now() / 1000) - mints++ });
    const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
    const frames = [];
    await new Promise((resolve, reject) => {
      ws.on('open', resolve);
      ws.on('error', reject);
    });
    ws.on('message', (d) => frames.push(JSON.parse(String(d))));
    ws.send(JSON.stringify({ t: 'hello', tok, room, id: 'relay0001', vt: 1 }));
    assert.ok(await until(() => frames.some((m) => m.t === 'welcome')), `welcomed into ${room}`);
    assert.equal(frames.find((m) => m.t === 'welcome').vt, 1, 'and counted');
    ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [0, 0, 0], w: null, anchor: true, free: true, a: 0 }));
    let n = 0;
    const w = () => Math.max(0, ...frames.filter((m) => Number.isSafeInteger(m.w)).map((m) => m.w));
    return {
      frames,
      say: (h) => ws.send(JSON.stringify({ t: 'vit', n: ++n, w: w(), h, hm: max, cv: 0 })),
      cuts: () => frames.filter((m) => m.t === 'vit' && m.c > 0),
      close: async () => {
        const back = gs.pool.carryOf(key);
        ws.close();
        assert.ok(await until(() => gs.pool.carryOf(key) !== back && gs.pool.carryOf(key)?.vit), 'its worker handed back the count');
        return gs.pool.carryOf(key).vit;
      },
    };
  };

  // hurt to a tenth on worker 0
  const a = await seatIn(ROOMS[0]);
  await pause(300);
  a.say(Math.round(max / 10));
  await pause(300);
  const hurt = await a.close();
  assert.deepEqual([hurt.hp, hurt.dead, hurt.room], [Math.round(max / 10), false, ROOMS[0]]);
  // on worker 1 the page says it stands full: what the count cannot account for is cut
  const b = await seatIn(ROOMS[1]);
  await pause(300);
  b.say(max);
  assert.ok(await until(() => b.cuts().length > 0), `the rise to full is cut on the other worker\n${lines.join('\n')}`);
  // it dies there, and the death is told
  b.say(0);
  assert.ok(await until(() => deaths() === 1), 'the death is told');
  const dead = await b.close();
  assert.equal(dead.dead, true);
  // back on worker 0, which remembers it hurt and alive: a page that lies dead is the same death
  const c = await seatIn(ROOMS[0]);
  await pause(300);
  c.say(0);
  await pause(500);
  assert.equal(deaths(), 1, `no second death\n${lines.join('\n')}`);
  await c.close();
  // and a page that stands as it comes in again is alive at half, as a respawn leaves it, never full
  const d = await seatIn(ROOMS[1]);
  await pause(300);
  d.say(max);
  assert.ok(await until(() => lines.some((l) => l.includes('joined again after its death'))), lines.join('\n'));
  assert.ok(lines.some((l) => l.includes(`joined again after its death, at ${respawnHealth(max)} health`)));
  assert.ok(await until(() => d.cuts().length > 0), 'its full health is cut to the half');
  assert.equal(deaths(), 1);
  assert.ok((await d.close()).hp < max);
  // the judge lets it go on a journey by inns while no worker holds its carries: it arrives in the open rested
  gs.journeyed(CI, { minutes: 600, cautious: true });
  const e = await seatIn('world:12,27');
  await pause(300);
  e.say(max);
  await pause(500);
  assert.deepEqual(e.cuts(), [], `the journey’s rest is not cut\n${lines.join('\n')}`);
  await e.close();
});

test('vitals carry: a Renown level gained between rooms raises the counts by the fraction their page kept, never lowers them', () => {
  const store = new Map();
  const a = roomOf('dungeon:a');
  const { seat } = seatIn(store, 'dungeon:a');
  seat.sheet.maxMagicka = 100;
  a.vitals.join(seat, {}, 0);
  a.vitals.report(seat, vit(1, 0, 50, { m: 40, mm: 100, f: 10, fm: 90 }), 0);
  parkVitals(a.room, seat, a.room.wallMs(), 0);
  seat.left = true;
  const parked = structuredClone({ vit: seat.events.carry.vit });
  // the next room's sheet wears a Renown layer of 20 health and 25 magicka more
  const next = seatIn(store, 'dungeon:b').seat;
  Object.assign(next.sheet, { maxHealth: 120, renownHp: 20, maxMagicka: 125, renownMp: 25 });
  Object.assign(next.events.carry, structuredClone(parked));
  const b = roomOf('dungeon:b');
  b.vitals.join(next, {}, 0);
  // the most of the magicka counts a night's rest too (poolCount.js poolMaxOf): 130, and two fifths of it
  assert.deepEqual([next.vitals.hp, next.vitals.m.v, next.vitals.m.max], [60, 52, 130], 'each kept its fraction');
  assert.deepEqual(b.vitals.report(next, vit(1, 0, 60, { m: 50, mm: 125, f: 10, fm: 90 }), 0), { hp: 60 });
  assert.deepEqual(next.sent, [], 'and the page that kept it is cut nothing');
  // a layer that fell leaves the counts where they stand
  const back = seatIn(store, 'dungeon:c').seat;
  Object.assign(back.sheet, { maxHealth: 100, renownHp: 0, maxMagicka: 100, renownMp: 0 });
  Object.assign(back.events.carry, structuredClone({ vit: { ...parked.vit, max: 120, lh: 20, lm: 25, hp: 60, m: { ...parked.vit.m, v: 50, max: 125 } } }));
  roomOf('dungeon:c').vitals.join(back, {}, 0);
  assert.deepEqual([back.vitals.hp, back.vitals.m.v], [60, 50]);
});
