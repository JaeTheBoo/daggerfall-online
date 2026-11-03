// A game server that falls behind (game-server/src/shadow.js): a step it runs late, or a queue it
// lets grow past QUEUE_MAX, never turns an honest client into one it corrects, and a client that
// claims more time than its clock is cut as before.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlayerMotor } from '../../src/player/motor.js';
import { encodeFrame, readInputBatch, IN_FRAMES_MAX } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { MovementShadow, joined, QUEUE_MAX, QUEUE_FRAMES_MAX, TIME_BANK_MAX_S } from '../../game-server/src/shadow.js';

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
  /** One batch of 50 ms of the client's frames, pushed; stepped when `step`. */
  s.batch = (step = true) => {
    const f = [];
    for (let i = 0; i < 3; i++) {
      client.update(dt, RUN, EAST, 0);
      f.push(encodeFrame(dt, RUN, EAST, 0));
    }
    s.shadow.push(readInputBatch({ f, p: [...client.pos] }));
    if (step) s.shadow.step((s.now += 50));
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
  assert.ok(idle.shadow.bank <= TIME_BANK_MAX_S, `the bank after a long late step: ${idle.shadow.bank}`);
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
