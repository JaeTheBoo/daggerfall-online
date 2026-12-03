// A game server that falls behind, or a network that holds a client's batches (game-server/src/shadow.js):
// a step it runs late, a queue it lets grow past QUEUE_MAX, or batches that arrive late all at once never
// turn an honest client into one it corrects, and a client that claims more time than its clock is cut.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlayerMotor } from '../../src/player/motor.js';
import { encodeFrame, readInputBatch, IN_FRAMES_MAX } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { MovementShadow, joined, QUEUE_MAX, QUEUE_FRAMES_MAX, TIME_BANK_MAX_S, TIME_WAIT_MAX_S } from '../../game-server/src/shadow.js';

const STATS = { speed: 50, running: 30, swimming: 30 };
const RUN = { forward: 1, strafe: 0, run: true };
const EAST = Math.PI / 2;
const quad = (x0, z0, x1, z1, y) => [x0, y, z0, x1, y, z0, x1, y, z1, x0, y, z0, x1, y, z1, x0, y, z1];
const level = () => ({ collider: colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'floor', tris: quad(-200, -200, 200, 200, 0) }] }) });

/** A client running east at 60 Hz and the shadow that watches it, the client sending a batch every 50 ms. */
function runner({ dt = 1 / 60 } = {}) {
  const lv = level();
  const client = new PlayerMotor(lv.collider, STATS);
  client.spawn(-150, 0, 0);
  const s = { client, flags: [], sent: [], now: 0 };
  s.shadow = new MovementShadow({ level: lv, stats: STATS, report: (f) => s.flags.push(f), enforce: true, send: (f) => s.sent.push(f) });
  s.shadow.push(readInputBatch({ f: [], p: [...client.pos], anchor: true, a: client._acc ?? 0 }));
  s.shadow.step((s.now += 50));
  /** One batch of the client's three frames, each `frameS` long, as it reaches the server. */
  s.make = (frameS = dt) => {
    const f = [];
    for (let i = 0; i < 3; i++) {
      client.update(frameS, RUN, EAST, 0);
      f.push(encodeFrame(frameS, RUN, EAST, 0));
    }
    return readInputBatch({ f, p: [...client.pos] });
  };
  /** One batch, pushed 50 ms after the last; stepped when `step`. */
  s.batch = (step = true, frameS = dt) => {
    s.shadow.push(s.make(frameS));
    if (step) s.shadow.step((s.now += 50));
  };
  /** `batches` batches the network holds while the server steps on, then hands over at once. */
  s.held = (batches) => {
    const held = [];
    for (let k = 0; k < batches; k++) {
      held.push(s.make());
      s.shadow.step((s.now += 50));
    }
    for (const b of held) s.shadow.push(b);
    s.shadow.step((s.now += 50));
  };
  /** `batches` batches the server holds while it is away, then the one late step that reads them. */
  s.late = (batches) => {
    for (let k = 0; k < batches; k++) s.batch(false);
    s.shadow.step((s.now += batches * 50));
  };
  return s;
}

test('overload: a step the server runs late replays every batch it held, and an honest run is neither flagged nor put back', () => {
  for (const held of [10, 30, QUEUE_MAX + 20]) {
    const s = runner();
    for (let k = 0; k < 20; k++) s.batch();
    s.late(held);
    for (let k = 0; k < 20; k++) s.batch();
    assert.deepEqual(s.flags, [], `${held} batches held: an honest run is not flagged`);
    assert.deepEqual(s.sent.filter((f) => f.t === 'fix'), [], `${held} batches held: nobody is put back`);
    assert.ok(Math.abs(s.shadow.motor.pos[0] - s.client.pos[0]) < 0.05, `${held} batches held: the server's body ran as far as the client's`);
  }
});

test('overload: the bank is still cut on time, and a late step banks no more than an on-time one', () => {
  // A client whose frames claim twice the time its batches took is cut and flagged ahead, as before.
  const fast = runner({ dt: 1 / 30 });
  for (let k = 0; k < 40; k++) fast.batch();
  assert.ok(fast.flags.some((f) => f.why === 'ahead'), 'a client that claims more time than its clock is flagged');
  // A late step's unspent time is not kept past the cap.
  const idle = runner();
  idle.shadow.step((idle.now += 5000));
  assert.ok(idle.shadow.bank <= TIME_BANK_MAX_S + TIME_WAIT_MAX_S, `the bank after a long late step: ${idle.shadow.bank}`);
});

test('overload: two batches become one with every frame, and a flood past the frames held lets the oldest go', () => {
  const frame = encodeFrame(1 / 60, RUN, EAST, 0);
  const a = { frames: [frame, frame], pos: [0, 0, 0], free: true, anchor: false, turn: null, fix: 0, jumps: [1], phase: null };
  const b = { frames: [frame], pos: [1, 0, 0], free: false, anchor: true, turn: [1, 0, 0, 1], fix: 0, jumps: [0], phase: 0.01 };
  assert.deepEqual(joined(a, b), { ...b, frames: [frame, frame, frame], free: true, anchor: true, turn: [1, 0, 0, 1], jumps: [1, 2] });
  assert.equal(joined({ ...a, jumps: null }, { ...b, jumps: null }).jumps, null, 'a client that never says where it jumped still says nothing');

  const s = runner();
  const full = Array.from({ length: IN_FRAMES_MAX }, () => frame);
  for (let k = 0; k < QUEUE_MAX * 4; k++) s.shadow.push({ frames: full, pos: [0, 0, 0], free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null });
  const held = s.shadow.queue.reduce((sum, q) => sum + q.frames.length, 0);
  assert.ok(s.shadow.queue.length <= QUEUE_MAX, 'the queue holds no more than QUEUE_MAX batches');
  assert.ok(held <= QUEUE_FRAMES_MAX + IN_FRAMES_MAX, `a flood is held to the frames a queue may hold: ${held}`);
});

test("late batches: a network that holds an honest client's batches, then hands them over at once, flags nobody", () => {
  for (const heldS of [0.6, 1, 1.5, TIME_WAIT_MAX_S]) {
    const s = runner();
    for (let round = 0; round < 3; round++) {
      for (let k = 0; k < 40; k++) s.batch();
      s.held(Math.round(heldS / 0.05));
    }
    for (let k = 0; k < 20; k++) s.batch();
    assert.deepEqual(s.flags, [], `held ${heldS} s: an honest run is not flagged`);
    assert.deepEqual(s.sent.filter((f) => f.t === 'fix'), [], `held ${heldS} s: nobody is put back`);
    assert.equal(s.shadow.shortS, 0, `held ${heldS} s: no time is cut`);
    assert.ok(Math.abs(s.shadow.motor.pos[0] - s.client.pos[0]) < 0.05, `held ${heldS} s: the server's body ran as far as the client's`);
  }
});

test('late batches: a hold past TIME_WAIT_MAX_S is cut, and a client that keeps sending cannot save time up', () => {
  const long = runner();
  for (let k = 0; k < 20; k++) long.batch();
  long.held(Math.round((TIME_WAIT_MAX_S + 2) / 0.05));
  // Enforced, the first flag puts the body back and the rest of the batches count for nothing.
  assert.ok(long.shadow.shortS > 0, `the time past the wait is cut: ${long.shadow.shortS} s`);
  assert.ok(long.flags.some((f) => f.why === 'ahead'), 'and the client is flagged ahead');
  assert.ok(long.sent.some((f) => f.t === 'fix' && f.why === 'ahead'), 'and put back');

  // Half the time claimed for 3 s banks nothing past TIME_BANK_MAX_S, so twice the time is cut within a second of it.
  const saver = runner();
  for (let k = 0; k < 60; k++) saver.batch(true, 1 / 120);
  assert.ok(saver.shadow.bank <= TIME_BANK_MAX_S, `a client that keeps sending banks no more: ${saver.shadow.bank}`);
  for (let k = 0; k < 30; k++) saver.batch(true, 1 / 30);
  assert.ok(saver.flags.some((f) => f.why === 'ahead'), 'a client that saved time up and spends it at twice the rate is flagged');
});
