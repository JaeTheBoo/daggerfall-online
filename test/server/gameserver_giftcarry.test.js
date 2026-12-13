// A judged session's gift that comes while its character holds no live seat (game-server/src/giftCarry.js): kept on
// the character's carries and taken by its count at its next join, once, as its page ran the hours' rounds meanwhile.
// A gift the judge answers twice (a page that asks again after a lost answer asks on the same session's seed, which
// names the gift) is taken once, whether it came kept or live, so a page that raises its count for it twice is cut.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { existsSync } from 'node:fs';
import { WebSocket } from 'ws';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { parkVitals } from '../../game-server/src/vitalsCarry.js';
import { seatWord } from '../../game-server/src/seatWords.js';
import { giftWaits, giftKnown, giftTaken, GIFTS_TAKEN_KEPT, GIFTS_WAITING_MAX } from '../../game-server/src/giftCarry.js';
import { carryOut, carryIn, carryKeyOf } from '../../game-server/src/seatEvents.js';
import { createRoomPool, workerOf, JOIN } from '../../game-server/src/pool.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { createLevelSource } from '../../game-server/src/levels.js';
import { giftIdOf } from '../../game-server/src/actVerdict.js';
import { stockSheet } from '../../game-server/src/character.js';
import { careerRegen } from '../../game-server/src/careerHeal.js';
import { REGENERATION_FLAGS } from '../../src/systems/specialAdvantages.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const HOURS = 180;
/** A session short enough that a 400-health career that regenerates everywhere is not full from 100 at its end. */
const SESSION = 15;
/** What that session gives it: 2% a round to 204, past half, then 1% (passiveSpecials.js regenerateOverRounds). */
const GAIN = 13 * 8 + 2 * 4;

/** A room counting under enforce with no bank, a foe beside the origin so no rest pays. */
function roomOf(key) {
  const room = { log: () => {}, key, nowMs: 0, foes: [{ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } }], rest: new Map(), bodies: [], wallMs: () => Date.now() };
  room.vitals = new RoomVitals(room, { mode: 'enforce', bank: 'off' });
  return room;
}
/** A seat of the one character, its carries `carry`: 400 health, a career that regenerates everywhere. */
function seatOf(room, carry) {
  const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 400, health: 400 });
  sheet.career = { ...sheet.career, regeneration: REGENERATION_FLAGS.general };
  const sent = [];
  return { account: 'acct-h', ci: 'rh', name: 'Hale', rid: 'relay-h', roomKey: room.key, sheet, sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), events: { carry }, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
}
const vit = (n, w, h) => ({ n, w, h, hm: 400, m: null, mm: null, f: null, fm: null, u: [], g: [] });
const cuts = (seat) => seat.sent.filter((f) => f.t === 'vit' && f.c).reduce((a, f) => a + f.c, 0);

/**
 * The character falls to `health` in one room and leaves it, a Regenerate of `regenPerSecond` still running on its
 * count when one is given; its carries are kept, as a room table keeps them.
 */
function leftAt(health = 100, regenPerSecond = 0) {
  const carry = {};
  const a = roomOf('dungeon:a');
  const seat = seatOf(a, carry);
  a.vitals.join(seat, { vt: true, signed: 5 }, 0);
  a.vitals.report(seat, vit(1, 0, health), 1000);
  assert.equal(seat.vitals.hp, health);
  if (regenPerSecond > 0) [seat.vitals.regenTo, seat.vitals.regenPerS] = [1e9, regenPerSecond];
  seat.left = true;
  assert.equal(parkVitals(a, seat, Date.now(), 1000), true);
  return carry;
}
/** The character's next seat, in another room, joined on `carry`. */
function joins(carry) {
  const b = roomOf('dungeon:b');
  const seat = seatOf(b, carry);
  b.vitals.join(seat, { vt: true, signed: 5 }, 0);
  return { b, seat, rooms: new Map([[b.key, { foes: b }]]) };
}

test('gift carry: a session judged with no live seat is kept and its rounds taken at the next join, once; the page that ran them is not cut (mutants: the gift kept, taken at the join)', () => {
  const carry = leftAt();
  assert.equal(giftWaits(carry, { minutes: SESSION, id: 'g1' }), true, 'kept for the next join');
  assert.equal(giftWaits(carry, { minutes: SESSION, id: 'g1' }), false, 'answered again, it is kept once');
  assert.equal(giftWaits(carry, { minutes: SESSION }), false, 'a gift with no id names no session to keep');
  const { b, seat } = joins(carry);
  assert.ok(Math.abs(seat.vitals.hp - (100 + GAIN)) < 1, `the session's rounds raised the count: ${seat.vitals.hp}`);
  assert.equal(carry.gifts, null, 'taken');
  assert.ok(giftKnown(carry, 'g1'));
  // the honest page ran the same rounds while it had no seat
  b.vitals.report(seat, vit(1, 0, 100 + GAIN), 1000);
  assert.equal(cuts(seat), 0);
  // a count fresh from its record stands full: a kept gift is spent on it, raising nothing past the most
  const fresh = { gifts: [{ minutes: SESSION, id: 'g9' }] };
  const { seat: whole } = joins(fresh);
  assert.deepEqual([whole.vitals.hp, fresh.gifts, giftKnown(fresh, 'g9')], [400, null, true]);
  // nor on one near its most with a Regenerate still running: the session's rounds of it fill the count and stop there
  const near = leftAt(390, 1);
  giftWaits(near, { minutes: SESSION, id: 'g5' });
  assert.equal(joins(near).seat.vitals.hp, 400);
  // a dead count takes none, and a gift its character took already, come back with the carries, is not taken again
  const dead = leftAt();
  Object.assign(dead.vit, { dead: true, hp: 0 });
  giftWaits(dead, { minutes: SESSION, id: 'g3' });
  assert.equal(joins(dead).seat.vitals.hp, 0);
  const twice = leftAt();
  Object.assign(twice, { gifts: [{ minutes: SESSION, id: 'g4' }], giftsTaken: ['g4'] });
  assert.equal(joins(twice).seat.vitals.hp, 100);
});

test('gift carry: a page that raises its count for a session twice is cut to one, whether the second answer came kept or live; another session pays (mutants: the gift taken twice, live or kept)', () => {
  const carry = leftAt();
  giftWaits(carry, { minutes: SESSION, id: 'g1' });
  const { b, seat, rooms } = joins(carry);
  const was = seat.vitals.hp;
  // the judge's answer again, now to the live seat: the same session's gift
  assert.equal(seatWord(rooms, seat, { k: 'gift', minutes: SESSION, id: 'g1' }), false, 'taken already');
  b.vitals.report(seat, vit(1, 0, was + GAIN), 2000);
  // the career's own heal for the 2 s since the join stands, credited at its most (careerHeal.js)
  const ownHeal = careerRegen(seat.sheet, 400, 2);
  assert.ok(cuts(seat) >= GAIN - ownHeal - 1, `the second raise is cut: ${cuts(seat)}`);
  assert.ok(Math.abs(seat.vitals.hp - was - ownHeal) < 1);
  // a second leave and the same gift kept again: still taken once
  const c2 = leftAt();
  giftTaken(c2, 'g1');
  assert.equal(giftWaits(c2, { minutes: SESSION, id: 'g1' }), false, 'a gift taken live is kept no more');
  // the next session is its own gift, taken once live too
  assert.equal(seatWord(rooms, seat, { k: 'gift', minutes: SESSION, id: 'g2' }), true);
  assert.equal(seatWord(rooms, seat, { k: 'gift', minutes: SESSION, id: 'g2' }), false);
});

test('gift carry: the kept gifts and the taken ones cross threads with the carries, each list bounded (mutants: the carries out, in)', () => {
  const c = { gifts: null, giftsTaken: null };
  for (let k = 0; k < GIFTS_WAITING_MAX + 3; k++) giftWaits(c, { minutes: 1, id: `w${k}` });
  for (let k = 0; k < GIFTS_TAKEN_KEPT + 5; k++) giftTaken(c, `t${k}`);
  assert.equal(c.gifts.length, GIFTS_WAITING_MAX);
  assert.equal(c.giftsTaken.length, GIFTS_TAKEN_KEPT);
  assert.ok(!giftKnown(c, 't0') && giftKnown(c, `t${GIFTS_TAKEN_KEPT + 4}`), 'the oldest let go');
  const fresh = carryIn({}, 0);
  Object.assign(fresh, { gifts: c.gifts, giftsTaken: c.giftsTaken });
  const back = carryIn(structuredClone(carryOut(fresh, 0)), 0);
  assert.deepEqual([back.gifts, back.giftsTaken], [c.gifts, c.giftsTaken]);
  assert.deepEqual([carryIn({}, 0).gifts, carryIn({ gifts: 'x' }, 0).gifts], [null, null], 'none, or no list, is none');
});

test('gift carry: the judge names a session’s gift by its seed, the same on an ask again, another for the next session (mutants: the id)', () => {
  const [a, b] = ['ab'.repeat(32), 'cd'.repeat(32)];
  assert.equal(giftIdOf({ r: a }), giftIdOf({ r: a }));
  assert.notEqual(giftIdOf({ r: a }), giftIdOf({ r: b }));
  assert.ok(!giftIdOf({ r: a }).includes(a.slice(0, 16)), 'the seed itself stays with the judge');
  assert.equal(giftIdOf({}), undefined);
});

test('gift carry: through the room workers, a gift kept while no worker holds the seat goes to the next join with its carries (mutants: the pool kept, the join takes it)', async (t) => {
  const workers = [];
  const pool = createRoomPool({
    count: 2, log: () => {}, reportMs: 1e9, onEvent: () => {}, carryWaitMs: 60_000,
    start: () => {
      const w = Object.assign(new EventEmitter(), { got: [], postMessage: (q) => { for (let i = 0; i < q.length; i += 3) w.got.push(q.slice(i, i + 3)); }, terminate: async () => {} });
      workers.push(w);
      return w;
    },
  });
  t.after(() => pool.close());
  const WHO = { s: 'acct-h', n: 'Hale', rc: 1, ci: `r${'h'.repeat(20)}` };
  const room = ['dungeon:m999990', 'dungeon:m999991', 'dungeon:m999992'].find((r) => workerOf(r, 2) === 0);
  const turn = () => new Promise((resolve) => setTimeout(resolve, 40));
  const ws = () => ({ close() {} });
  const first = pool.join({ ws: ws(), room, who: WHO, hello: { tok: 't' } });
  await turn();
  const id = workers[0].got[0][1];
  first.leave();
  workers[0].emit('message', { q: [], logs: [], carries: [[id, carryKeyOf(WHO.s, WHO.ci), { vit: { at: Date.now(), hp: 100 }, giftsTaken: ['p0'] }]] });
  await turn();
  assert.equal(pool.gifted(WHO.ci, { minutes: HOURS, id: 'p1' }), true);
  assert.equal(pool.gifted(WHO.ci, { minutes: HOURS, id: 'p1' }), false, 'kept once');
  assert.equal(pool.gifted(WHO.ci, { minutes: HOURS, id: 'p0' }), false, 'nor one its last seat took');
  assert.equal(pool.gifted(`r${'x'.repeat(20)}`, { minutes: HOURS, id: 'p1' }), false, 'a character with no carries keeps none');
  pool.join({ ws: ws(), room, who: WHO, hello: { tok: 't' } });
  await turn();
  const join = workers[0].got.filter(([k]) => k === JOIN).at(-1);
  assert.deepEqual(join[2].carry.gifts, [{ minutes: HOURS, id: 'p1' }]);
  assert.equal(join[2].carry.vit.hp, 100, 'with the rest of its carries');
});

test('gift carry over a real socket: a gift judged between two seats is taken at the rejoin once; the same gift again is not (mutants: the server keeps it)', { skip, timeout: 120_000 }, async (t) => {
  const { subtle } = globalThis.crypto;
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = await importPublicKeyB64(Buffer.from(new Uint8Array(await subtle.exportKey('raw', keys.publicKey))).toString('base64url'), { subtle });
  const ROOT = new URL('../../', import.meta.url);
  const CEMETERY = 'dungeon:m131233';
  const gs = await createGameServer({ port: 0, host: '127.0.0.1', publicKey, placeOf: createLevelSource(ARENA2, ROOT, { reach: 'all' }), log() {}, workers: 0, setup: { reach: 'all' }, reportMs: Infinity, enforce: true, foes: true, vitals: 'enforce', bank: 'off', onEvent: () => {} });
  t.after(() => gs.close());
  const CI = `r${'d'.repeat(20)}`;
  const tok = await mintToken({ s: 'acct-g', n: 'Gale', k: 'linked', ad: 'gs', rc: 1, ci: CI, lv: 3 }, keys.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const until = async (ok) => {
    for (let k = 0; k < 300 && !ok(); k++) await new Promise((resolve) => setTimeout(resolve, 10));
    return ok();
  };
  const room = () => gs.rooms.get(CEMETERY);
  const sit = async () => {
    const ws = new WebSocket(`ws://127.0.0.1:${gs.port}/play`);
    t.after(() => ws.terminate());
    await new Promise((resolve, reject) => ws.once('open', resolve).once('error', reject));
    const welcome = new Promise((resolve) => ws.on('message', (data) => JSON.parse(String(data)).t === 'welcome' && resolve(undefined)));
    ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, stats: { speed: 50, running: 30, swimming: 30 }, vt: 1 }));
    await welcome;
    assert.ok(await until(() => [...(room()?.players.values() ?? [])].some((s) => !s.left)));
    return { ws, seat: [...room().players.values()].find((s) => !s.left) };
  };
  const one = await sit();
  one.ws.send(JSON.stringify({ t: 'vit', n: 1, w: 0, h: 40, hm: 100 }));
  assert.ok(await until(() => one.seat.vitals?.heard === true && one.seat.vitals.hp === 40));
  // a Regenerate the server credited runs on past the hours: they run three hours of it out on the count
  const L = one.seat.vitals;
  [L.regenTo, L.regenPerS] = [room().foes.nowMs + 1e9, 0.01];
  one.ws.close();
  assert.ok(await until(() => one.seat.left === true));
  assert.equal(gs.judged(CI, { minutes: HOURS, id: 's1' }), true, 'kept for the next seat');
  assert.equal(gs.judged(CI, { minutes: HOURS, id: 's1' }), false, 'answered again, kept once');
  const two = await sit();
  const raised = 40 + HOURS * 5 * 0.01;
  assert.ok(Math.abs(two.seat.vitals.hp - raised) < 0.5, `taken at the join: ${two.seat.vitals.hp} of ${raised}`);
  gs.judged(CI, { minutes: HOURS, id: 's1' });
  assert.ok(Math.abs(two.seat.vitals.hp - raised) < 0.5, 'and once');
});
