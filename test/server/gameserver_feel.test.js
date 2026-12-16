// What a thread's seats feel of a fight (game-server/src/seatFeel.js): its buckets, where each measure starts and
// stops, the line a worker says, and the round trip a page asks.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import {
  FeelHistogram,
  ThreadFeel,
  SeatFeel,
  roundTripAnswer,
  ROUND_TRIPS_HZ,
  FEEL_EDGES,
} from '../../game-server/src/seatFeel.js';
import { seatPlayer, seatFrame } from '../../game-server/src/seats.js';
import { RoomTable, Room } from '../../game-server/src/rooms.js';
import { holdWindup, HOLD_MARGIN_MS } from '../../game-server/src/windups.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { Collider } from '../../src/player/collider.js';

const DUNGEON = 'dungeon:m123';
/** The worker's line, its fields in order. */
const LINE =
  /^worker 3 feel: seats (\d+) answer p50 (\S+) p99 (\S+) ms \((\d+)\) verdict p50 (\S+) p99 (\S+) ms queue p50 (\S+) p99 (\S+) ms held (\d+) hold p50 (\S+) p99 (\S+) ms fixes (\d+) harms (\d+) out p50 (\S+) p99 (\S+) max (\d+) B\/s a seat$/;

test('seat feel: a sample lands in its bucket, and a share reads as the top of the bucket it falls in', () => {
  const hist = new FeelHistogram([1, 10, 100]);
  assert.equal(hist.at(0.5), null);
  for (const value of [0.5, 2, 3, 50, 400]) hist.add(value);
  hist.add(-1);
  hist.add(Number.NaN);
  assert.equal(hist.n, 5, 'no number, and no time below nought, is no sample');
  assert.deepEqual([hist.at(0.2), hist.at(0.5), hist.at(0.8), hist.at(0.99)], [1, 10, 100, 400]);
  hist.clear();
  assert.deepEqual([hist.n, hist.most, hist.at(0.5)], [0, 0, null]);
  assert.ok(
    FEEL_EDGES.every((edge, k) => k === 0 || edge > FEEL_EDGES[k - 1]),
    'the edges rise',
  );
});

test("seat feel: a blow, shot or cast waits from its arrival to the seat's next foes frame, a take to its next loot frame", () => {
  const clock = { at: 0 };
  const thread = new ThreadFeel();
  const seat = new SeatFeel(thread, () => clock.at);
  seat.sent({ t: 'foes' });
  assert.equal(thread.answer.n, 0, 'a frame no blow waits on answers nothing');
  seat.arrived('hit');
  clock.at = 10;
  seat.arrived('cast');
  clock.at = 70;
  seat.sent({ t: 'loot' });
  seat.sent({ t: 'foes' });
  seat.arrived('claim');
  clock.at = 95;
  seat.sent({ t: 'loot' });
  seat.arrived('in');
  seat.sent({ t: 'foes' });
  assert.equal(thread.answer.n, 2, 'one answer for the oldest waiting, one for the take');
  assert.equal(thread.answer.most, 70);
  seat.sent({ t: 'harm' });
  seat.sent({ t: 'fix' });
  assert.deepEqual([thread.harms, thread.fixes], [1, 1]);
});

test("seat feel: a frame's verdict is timed for a blow, shot, cast or take alone", () => {
  const clock = { at: 0 };
  const thread = new ThreadFeel();
  const seat = new SeatFeel(thread, () => clock.at);
  seat.arrived('in');
  clock.at = 3;
  seat.judged(0);
  assert.equal(thread.verdict.n, 0);
  seat.arrived('hit');
  clock.at = 3.2;
  seat.judged(3);
  seat.judged(3);
  assert.equal(thread.verdict.n, 1, 'once a frame');
  assert.ok(Math.abs(thread.verdict.most - 0.2) < 1e-9);
});

test("seat feel: a seat's movement is read by its oldest batch's wait as its shadow steps, and a held wind-up by its hold", () => {
  const thread = new ThreadFeel();
  const feel = thread.seat(() => 0);
  const shadow = { queue: [{ at: 960 }, { at: 990 }], step() {} };
  const room = new Room(DUNGEON);
  room.players.set('acct', { account: 'acct', name: 'T', send() {}, close() {}, shadow, feel });
  room.step(1000);
  room.players.set('other', { account: 'other', name: 'U', send() {}, close() {}, shadow: { queue: [], step() {} } });
  room.step(1050);
  assert.deepEqual(
    [thread.queue.n, thread.queue.most],
    [2, 90],
    'the seat with no feel is not read, and an empty queue is none',
  );
  const foe = (kind) => ({ ai: { _tac: { state: 'windup', blow: { kind, start: 0, land: 0.5 } } } });
  holdWindup(foe('sweep'), { lagMs: 60, feel });
  holdWindup(foe('aimed'), { lagMs: 60, feel });
  holdWindup(foe('sweep'), { feel });
  assert.deepEqual(
    [thread.held, thread.hold.most],
    [1, 60 + HOLD_MARGIN_MS],
    'an aimed shot and a seat with no lag are not held',
  );
});

test('seat feel: the line says each measure and every count, per seat its bytes a second, then starts over; no seat, no line', () => {
  const thread = new ThreadFeel();
  assert.equal(thread.line('worker 3', [], 10_000), null);
  const one = { feel: thread.seat(() => 0) };
  const two = { feel: thread.seat(() => 0) };
  one.feel.bytes = 20_000;
  two.feel.bytes = 50_000;
  thread.answer.add(40);
  thread.verdict.add(0.04);
  thread.queue.add(25);
  thread.hold.add(160);
  thread.held = 1;
  thread.harms = 7;
  const line = thread.line('worker 3', [one, two, { feel: null }], 10_000);
  const read = LINE.exec(line);
  assert.ok(read, line);
  assert.deepEqual(read.slice(1), [
    '2',
    '40',
    '40',
    '1',
    '0.04',
    '0.04',
    '25',
    '25',
    '1',
    '160',
    '160',
    '0',
    '7',
    '2000',
    '5000',
    '5000',
  ]);
  assert.deepEqual([one.feel.bytes, thread.answer.n, thread.held, thread.harms], [0, 0, 0, 0]);
  assert.match(
    thread.line('worker 3', [one], 10_000),
    /answer p50 - p99 - ms \(0\).* out p50 0 p99 0 max 0 B\/s a seat$/,
  );
});

test("seat feel: a seated player's frames are counted as they go, its verdicts timed, and its welcome says it answers a round trip", async () => {
  const rooms = new RoomTable({ placeOf: () => ({ collider: new Collider(() => -Infinity) }) });
  const thread = new ThreadFeel();
  const sent = [];
  const conn = { send: (frame) => sent.push(frame), close() {}, open: () => true };
  const seat = seatPlayer({
    rooms,
    conn,
    roomKey: DUNGEON,
    who: { s: 'acct', n: 'Tester' },
    hello: { tok: 't' },
    log: () => {},
    clock: () => 0,
    feel: thread,
  });
  await seat.welcomed;
  assert.equal(sent[0].t, 'welcome');
  assert.equal(sent[0].rt, 1);
  assert.ok(seat.feel instanceof SeatFeel);
  seat.send({ t: 'harm', i: 1, dmg: 0 });
  assert.equal(thread.harms, 1);
  seatFrame(rooms, seat, JSON.stringify({ t: 'claim', w: { k: 'corpse:1', g: 1, lv: 1 } }));
  assert.equal(thread.verdict.n, 1);
  const plain = seatPlayer({
    rooms,
    conn,
    roomKey: DUNGEON,
    who: { s: 'acct2', n: 'Other' },
    hello: { tok: 't' },
    log: () => {},
    clock: () => 0,
  });
  assert.equal(plain.feel, null, 'a thread with no tally gives its seats none');
  assert.equal(plain.send, conn.send);
});

test('seat feel: a round trip ask is answered as asked; any other frame is not one', () => {
  assert.equal(roundTripAnswer('{"t":"rt","n":7}'), '{"t":"rt","n":7}');
  assert.equal(roundTripAnswer('{"t":"rt","n":65535}'), '{"t":"rt","n":65535}');
  assert.equal(roundTripAnswer('{"t":"rt","n":65536}'), null);
  assert.equal(roundTripAnswer('{"t":"rt","n":-1}'), null);
  assert.equal(roundTripAnswer('{"t":"rt","n":1,"x":2}'), null);
  assert.equal(roundTripAnswer('{"t":"in","f":[]}'), null);
});

test('game server: the main thread answers a round trip ask at once, at most ROUND_TRIPS_HZ banked', async (t) => {
  const { subtle } = globalThis.crypto;
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
  const publicKey = await importPublicKeyB64(raw, { subtle });
  const gs = await createGameServer({
    port: 0,
    publicKey,
    placeOf: () => ({ collider: new Collider(() => -Infinity) }),
    log: () => {},
  });
  t.after(() => gs.close());
  const tok = await mintToken({ s: 'acct-rt', n: 'Tester', k: 'linked', ad: 'gs' }, pair.privateKey, {
    subtle,
    nowS: Math.floor(Date.now() / 1000),
  });
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const frames = [];
  const welcomed = new Promise((resolve) => {
    ws.on('message', (data) => {
      const frame = JSON.parse(String(data));
      frames.push(frame);
      if (frame.t === 'welcome') resolve(undefined);
    });
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: DUNGEON })));
  await welcomed;
  for (let n = 1; n <= ROUND_TRIPS_HZ + 2; n++) ws.send(`{"t":"rt","n":${n}}`);
  await new Promise((resolve) => setTimeout(resolve, 200));
  const answers = frames.filter((frame) => frame.t === 'rt').map((frame) => frame.n);
  assert.deepEqual(
    answers,
    Array.from({ length: ROUND_TRIPS_HZ }, (_, k) => k + 1),
  );
  ws.close();
});
