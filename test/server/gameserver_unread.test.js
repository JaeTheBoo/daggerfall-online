// A seat whose record is not read in time (game-server/src/seatUnread.js): no claim stands. Its body runs on the
// stock body's motor stats, and where the server runs the foes it stands out of the fight and the loot. Its read goes
// on and is asked again; when the record comes, its sheet, its level, its body's stats and its count are the record's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { existsSync } from 'node:fs';
import { recordStats, CLAIM_ALLOWANCE } from '../../game-server/src/character.js';
import { holdUnread, unreadStats, STOCK_MOTOR, UNREAD_ASKS_MS } from '../../game-server/src/seatUnread.js';
import { openPassGate, holdUnpassed } from '../../game-server/src/seatPassGate.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { Collider } from '../../src/player/collider.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const CEMETERY = 'dungeon:m131233';
const CI = 'r0123456789abcdef0123';
const FAST = { speed: 1000, running: 1000, swimming: 1000, jump: 3 };

/** A record of a character whose Running is 41, as the seat source reads it. */
async function record() {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  e.skills = new Array(Math.max(...Object.values(SKILLS)) + 1).fill(30);
  e.skills[SKILLS.Running] = 41;
  e.level = 7;
  return recordStats(JSON.stringify(snapshotPlayer(e)));
}
/** A seat with no record, its body on `stats`, that keeps the frames it is sent. */
function unreadSeat(stats = { ...STOCK_MOTOR }) {
  const sent = [];
  return { name: 'Ann', sheetFrom: 'claim', sheet: null, left: false, sent, send: (f) => sent.push(f), shadow: { motor: { stats } } };
}
/** A clock of timers run by hand: each is kept with its wait. */
function timers() {
  const due = [];
  return { due, later: (fn, ms) => due.push({ fn, ms }), run: async () => { const t = due.shift(); await t.fn(); await new Promise((r) => setImmediate(r)); return t.ms; } };
}

test('unread: a seat with no record runs on the stock body\'s stats, a claim under them standing and one over held there', () => {
  const stats = { ...FAST };
  const over = [];
  unreadStats(stats, FAST, over);
  assert.deepEqual(stats, { ...STOCK_MOTOR });
  assert.equal(over.length, 4, 'each said');
  const slow = { speed: 20, running: 10, swimming: 5 };
  unreadStats(slow, { speed: 20, running: 10, swimming: 5 }, []);
  assert.deepEqual(slow, { speed: 20, running: 10, swimming: 5 }, 'a slowed body stays slow');
});

test('unread: out of the fight and the loot until a record is asked again and comes; then its sheet, level, body and count are the record\'s', async () => {
  const rec = await record();
  const seat = unreadSeat();
  const clock = timers();
  const asks = [];
  let rejoined = 0;
  const answers = [null, { record: null }, { record: rec }];
  const vitals = new RoomVitals({ key: 'dungeon:1', log: () => {}, nowMs: 0 });
  assert.equal(holdUnread(seat, { read: { record: null }, ci: CI, served: true, again: async () => (asks.push(1), answers.shift()), claim: FAST, rejoin: () => rejoined++, later: clock.later }), true);
  assert.equal(seat.unserved, true);
  assert.equal(vitals.refuses(seat, 'hit'), true, 'its blows are refused');
  assert.equal(vitals.refuses(seat, 'take'), true, 'and its takes');
  assert.deepEqual([await clock.run(), await clock.run()], UNREAD_ASKS_MS.slice(0, 2), 'asked again, waiting longer each time');
  assert.equal(seat.unserved, true, 'two asks with no record');
  await clock.run();
  assert.equal(asks.length, 3);
  assert.deepEqual([seat.unserved, seat.unread, seat.sheetFrom, seat.sheet, seat.level, rejoined], [false, false, 'record', rec.sheet, 7, 1]);
  assert.equal(vitals.refuses(seat, 'hit'), false, 'in the fight');
  assert.equal(seat.shadow.motor.stats.running, 41 + CLAIM_ALLOWANCE.running, "its body runs on the record's stats");
  assert.deepEqual(seat.sent.at(-1), { t: 'stats', stats: { ...seat.shadow.motor.stats } }, 'and its page is told');
  assert.equal(clock.due.length, 0, 'no more asks');
});

test('unread: a seat held for its record and for its pass stands in the fight only when both came, whichever comes first', async () => {
  const rec = await record();
  for (const recordFirst of [true, false]) {
    const seat = unreadSeat();
    const clock = timers();
    seat.passOf = async (pass) => (pass === 'good' ? 'relay0001' : null);
    openPassGate(seat, () => 0);
    holdUnread(seat, { read: { record: null }, ci: CI, served: true, again: async () => ({ record: rec }), claim: FAST, rejoin: () => {}, later: clock.later });
    holdUnpassed(seat, () => 0, () => {});
    assert.equal(seat.unserved, true);
    if (recordFirst) {
      await clock.run();
      assert.equal(seat.unserved, true, 'its record came: the pass holds it yet');
      await seat.passOf('good');
    } else {
      await seat.passOf('good');
      assert.equal(seat.unserved, true, 'its pass opened: the record holds it yet');
      await clock.run();
    }
    assert.equal(seat.unserved, false, `in the fight (${recordFirst ? 'record' : 'pass'} first)`);
  }
});

test('unread: a late answer of the first read ends the wait; a seat with no realm character, one that left and one past its asks wait on', async () => {
  const rec = await record();
  const late = unreadSeat();
  let ok;
  const answer = new Promise((r) => (ok = r));
  holdUnread(late, { read: { record: null, late: answer }, ci: CI, served: true, again: async () => assert.fail('no ask while the first read goes on'), claim: FAST, rejoin: () => {} });
  late.sheetFrom = 'record';
  ok({ record: rec });
  await new Promise((r) => setImmediate(r));
  assert.deepEqual([late.unserved, late.unread], [false, false]);
  const none = timers();
  const guest = unreadSeat();
  holdUnread(guest, { read: null, ci: null, served: true, again: async () => assert.fail('nothing to ask'), claim: FAST, rejoin: () => {}, later: none.later });
  assert.deepEqual([guest.unserved, none.due.length], [true, 0], 'no record to ask for: out of the fight');
  const gone = unreadSeat();
  const left = timers();
  holdUnread(gone, { read: null, ci: CI, served: true, again: async () => assert.fail('a seat that left asks nothing'), claim: FAST, rejoin: () => {}, later: left.later });
  gone.left = true;
  await left.run();
  const never = unreadSeat();
  const each = timers();
  holdUnread(never, { read: null, ci: CI, served: false, again: async () => ({ record: null }), claim: FAST, rejoin: () => assert.fail('no count to join'), later: each.later });
  assert.equal(never.unserved, undefined, 'a room whose foes the server does not run holds no seat out');
  for (let k = 0; k < UNREAD_ASKS_MS.length; k++) await each.run();
  assert.deepEqual([each.due.length, never.unread], [0, true], 'asked as often as the waits, then no more');
});

/** A game server reading seats with `seatOf`, and a socket of a realm character that says `hello` to `room` and keeps its frames. */
async function served(t, seatOf, room, opts = {}) {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const publicKey = await importPublicKeyB64(raw, { subtle });
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: new Collider(() => -Infinity) }), seatOf, log: () => {}, ...opts });
  t.after(() => gs.close());
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', rc: 1, ci: CI }, kp.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  t.after(() => ws.close());
  const frames = [];
  ws.on('message', (d) => frames.push(JSON.parse(String(d))));
  ws.on('error', () => {});
  await new Promise((r) => ws.on('open', r));
  ws.send(JSON.stringify({ t: 'hello', tok, room, id: 'relay0001', vt: 1, stats: FAST }));
  return { gs, ws, frames };
}
const until = async (ok, ms = 8000) => {
  for (const end = Date.now() + ms; Date.now() < end && !ok(); ) await new Promise((r) => setTimeout(r, 20));
  return ok();
};

test("game server: a seat welcomed with no record runs at the stock body's pace whatever it claims, and at its record's once the record comes", async (t) => {
  const rec = await record();
  let ok;
  const late = new Promise((r) => (ok = r));
  const { frames } = await served(t, async () => ({ record: null, hidden: null, late }), 'dungeon:m123');
  assert.ok(await until(() => frames.some((f) => f.t === 'welcome')));
  assert.deepEqual(frames.find((f) => f.t === 'welcome').stats, { ...STOCK_MOTOR }, 'the stock body, not the claim');
  ok({ record: rec });
  assert.ok(await until(() => frames.some((f) => f.t === 'stats')), 'the record came');
  const told = frames.find((f) => f.t === 'stats').stats;
  assert.equal(told.running, 41 + CLAIM_ALLOWANCE.running, "the record's Running, and the allowance");
});

test('game server: where the server runs the foes, a seat with no record sees them and stands out of the fight until a new ask reads its record', { skip, timeout: 60_000 }, async (t) => {
  const rec = await record();
  const answers = [{ record: null, hidden: null }, { record: rec, hidden: null }];
  const files = loadGameFiles(ARENA2);
  const { gs, frames } = await served(t, async () => answers.shift() ?? { record: rec, hidden: null }, CEMETERY, { placeOf: () => dungeonLevel(files, CEMETERY), foes: true });
  assert.ok(await until(() => frames.some((f) => f.t === 'welcome')));
  assert.equal(frames.find((f) => f.t === 'welcome').foes, true, "its page plays the server's foes, never its own");
  const room = gs.rooms.get(CEMETERY);
  const seat = [...room.players.values()][0];
  assert.deepEqual([seat.unserved, room.foes.vitals.out(seat)], [true, true], 'out of the fight');
  assert.ok(await until(() => seat.unserved === false, 10_000), 'asked again, its record read: in the fight');
  assert.deepEqual([seat.sheetFrom, seat.level, room.foes.vitals.out(seat)], ['record', 7, false]);
});
