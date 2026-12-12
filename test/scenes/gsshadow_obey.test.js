// The client's half of a correcting game server (src/scenes/gsShadowHost.js): it obeys a fix only when
// the welcome said the server corrects, through the motor's own spawn, and tells the server its jumps.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { createGsShadowHost, unmodelled, jumpBase } from '../../src/scenes/gsShadowHost.js';
import { JUMP_SPELL_MULTIPLIER } from '../../src/systems/skills.js';
import { trs } from '../../src/world/mat4.js';
import { setPracticeHome, setPracticeServed, servedCounts } from '../../src/systems/practiceDoor.js';
import { SKILLS } from '../../src/systems/skills.js';
import { MovementShadow } from '../../game-server/src/shadow.js';
import { readInputBatch } from '../../src/net/gsWire.js';
import { createSwimMovement } from '../../src/scenes/deepWater/deepWatersSwimMove.js';

const DUNGEON = 'dungeon:m123';
const STATS = { speed: 50, running: 30, swimming: 30 };
const IDLE = { forward: 0, strafe: 0 };
const WALK = { forward: 1, strafe: 0 };

const floor = () => colliderOfPlace({ v: 1, room: DUNGEON, buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });

class FakeSocket {
  static last = null;
  constructor(url) {
    this.url = url;
    this.sent = [];
    FakeSocket.last = this;
  }
  send(s) { this.sent.push(JSON.parse(s)); }
  close() {}
}

/** A host on a fake socket, welcomed with `welcome`; `tick` is one motor update a batch later. */
async function hosted({ welcome = {}, modes = null, room = DUNGEON, motor = new PlayerMotor(floor(), STATS), start = [0, 0, 0] } = {}) {
  motor.spawn(...start);
  let clock = 0;
  const lines = [];
  const applied = [];
  modes ??= { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [], applyRemote: (a) => applied.push(a) } } };
  const session = { room, mintToken: async () => 'tok' };
  const host = createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log: (l) => lines.push(l) });
  const spawned = [];
  const own = motor.spawn;
  motor.spawn = (...p) => {
    spawned.push(p);
    return own(...p);
  };
  motor.update(1 / 60, IDLE, 0);
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  const hear = (frame, on = sock) => on.onmessage({ data: JSON.stringify(frame) });
  hear({ t: 'welcome', stats: STATS, ...welcome });
  const tick = (input = IDLE, ms = 100) => {
    clock += ms;
    motor.update(1 / 60, input, 0);
  };
  tick();
  return { host, motor, sock, hear, tick, lines, applied, spawned, session, ins: () => sock.sent.filter((f) => f.t === 'in') };
}

test('client host: a fix is obeyed only when the welcome said the server corrects', async () => {
  const plain = await hosted();
  assert.equal(plain.host.enforce, false);
  plain.hear({ t: 'fix', n: 1, p: [5, 0, 5], why: 'wall' });
  plain.tick(WALK);
  assert.deepEqual(plain.spawned, [], 'a server that only reports moves nobody');
  assert.equal(plain.host.fixN, 0);
  assert.equal(plain.ins().at(-1).n, undefined, 'and its batches carry no stamp');
  const ruled = await hosted({ welcome: { enforce: true } });
  assert.equal(ruled.host.enforce, true);
  assert.match(ruled.lines.join('\n'), /shadowing dungeon:m123: the server corrects movement/);
  ruled.hear({ t: 'fix', n: 1, p: [5, 0, 5], why: 'wall' });
  ruled.tick(WALK);
  assert.deepEqual(ruled.spawned, [[5, 0, 5]]);
  assert.equal(ruled.host.fixN, 1);
});

test('client host: a fix stands the body through the spawn, from rest, and no fall is billed for the move', async () => {
  const h = await hosted({ welcome: { enforce: true }, start: [0, 12, 0] });
  for (let i = 0; i < 20; i++) h.tick(IDLE, 0);
  assert.ok(h.motor.velY < -3, 'falling hard');
  h.hear({ t: 'fix', n: 1, p: [2, 0.5, 2], why: 'up' });
  let atSpawn = null;
  const spawn = h.motor.spawn;
  h.motor.spawn = (...p) => {
    const r = spawn(...p);
    atSpawn = { velY: h.motor.velY, falling: h.motor.falling, fallStart: h.motor.fallStart };
    return r;
  };
  let billed = 0;
  for (let i = 0; i < 30; i++) {
    h.tick(IDLE, 0);
    billed = Math.max(billed, h.motor.landedFallDistance ?? 0);
  }
  assert.deepEqual(atSpawn, { velY: 0, falling: false, fallStart: 0.5 });
  assert.ok(billed < 1, `the half metre from the fix, never the twelve: ${billed}`);
  assert.ok(Math.abs(h.motor.pos[0] - 2) < 1e-9 && Math.abs(h.motor.pos[2] - 2) < 1e-9);
});

test('client host: the batch after a fix carries its number, frames from after it alone, and no anchor', async () => {
  const h = await hosted({ welcome: { enforce: true } });
  for (let i = 0; i < 5; i++) h.tick(WALK, 0);
  h.hear({ t: 'fix', n: 3, p: [1, 0, 1], why: 'ahead' });
  h.tick(WALK, 100);
  const last = h.ins().at(-1);
  assert.equal(last.n, 3);
  assert.equal(last.f.length, 1, 'the five frames from before it went with it');
  assert.equal(last.anchor, false, "the spawn is the fix's own, not a placement to tell of");
  assert.match(h.lines.at(-1), /\[gs\] the server put you back \(ahead\)/);
  h.tick(WALK, 100);
  assert.equal(h.ins().at(-1).n, 3, 'every batch after');
  h.hear({ t: 'fix', n: 0, p: [1, 0, 1] });
  h.hear({ t: 'fix', n: 4, p: [1, 0] });
  h.tick(WALK, 100);
  assert.equal(h.host.fixN, 3, 'a malformed fix is not obeyed');
});

test("client host: in a building, a fix is in the building's own frame", async () => {
  const origin = trs(100, 5, -40, 0, 0, 0);
  const modes = { mode: 'interior', interiorCtx: { origin, actions: { collectSaveData: () => [] } } };
  const h = await hosted({ welcome: { enforce: true }, modes, room: 'interior:m123.456', start: [101, 5, -42] });
  h.hear({ t: 'fix', n: 1, p: [1, 0, -2], why: 'wall' });
  h.tick();
  assert.deepEqual(h.spawned, [[101, 5, -42]]);
});

test("client host: a state frame stands the room's doors as the server has them, only under enforce", async () => {
  const state = { t: 'state', a: [{ key: 'act:0:7', state: 'start', t: 0 }] };
  const plain = await hosted();
  plain.hear(state);
  assert.deepEqual(plain.applied, []);
  const ruled = await hosted({ welcome: { enforce: true } });
  ruled.hear(state);
  assert.deepEqual(ruled.applied, [state.a]);
});

test('client host: a fix from a socket it has left is not obeyed', async () => {
  const h = await hosted({ welcome: { enforce: true } });
  const old = h.sock;
  h.session.room = 'dungeon:m124';
  h.tick();
  await new Promise((r) => setImmediate(r));
  const fresh = FakeSocket.last;
  assert.notEqual(fresh, old);
  fresh.onopen();
  h.hear({ t: 'welcome', stats: STATS, enforce: true }, fresh);
  h.hear({ t: 'fix', n: 1, p: [5, 0, 5], why: 'wall' }, old);
  h.tick();
  assert.deepEqual(h.spawned, []);
  assert.equal(h.host.fixN, 0);
});

test('client host: a batch the server does not replay carries the motor step clock, and a plain one does not', async () => {
  const h = await hosted();
  const [anchored] = h.ins();
  assert.equal(anchored.anchor, true);
  assert.equal(anchored.a, h.motor._acc);
  h.tick(WALK, 100);
  assert.equal('a' in h.ins().at(-1), false);
  h.motor.levitating = true;
  h.tick(WALK, 100);
  assert.deepEqual([h.ins().at(-1).free, h.ins().at(-1).a], [true, h.motor._acc]);
});

test('client host: while a batch goes free the page counts its motion, since the server never steps it (mutants: the door unwired)', async () => {
  setPracticeHome(true);
  try {
    const h = await hosted();
    // the room is served: its foes host's door, said here for a room with no foes live
    setPracticeServed(() => true);
    h.tick(WALK, 100);
    assert.equal(servedCounts(SKILLS.Running), true, 'a batch the server steps');
    h.motor.levitating = true;
    h.motor.update(1 / 60, WALK, 0);
    assert.equal(servedCounts(SKILLS.Running), false, 'a frame it cannot replay');
  } finally {
    setPracticeServed(null);
    setPracticeHome(false);
  }
});

test('client host: each batch says which of its frames the body jumped on', async () => {
  const h = await hosted();
  for (let i = 0; i < 12; i++) h.tick(IDLE, 0);
  h.tick(IDLE, 100);
  assert.deepEqual(h.ins().at(-1).j, [], 'none');
  h.tick(IDLE, 0);
  h.tick({ ...IDLE, jump: true }, 0);
  h.tick({ ...IDLE, jump: true }, 100);
  assert.deepEqual(h.ins().at(-1).j, [1], 'the second of three: the key held on into the air is no jump');
});

test('client host: the hello claims the jump boost without a Jump spell, and a body past it moves free', async () => {
  const opts = { jumpBoost: () => 1.25 + JUMP_SPELL_MULTIPLIER, enhancedJumping: () => true };
  const motor = new PlayerMotor(floor(), STATS, opts);
  assert.ok(Math.abs(jumpBase(motor) - 1.25) < 1e-9);
  assert.equal(jumpBase(new PlayerMotor(floor(), STATS)), 1, 'no boost of its own');
  const h = await hosted({ motor: new PlayerMotor(floor(), STATS, { jumpBoost: () => 1.4 }) });
  assert.equal(h.sock.sent[0].stats.jump, 1.4);
  const held = { ...STATS, jump: 1.4 };
  assert.equal(unmodelled(h.motor, held), false);
  assert.equal(unmodelled(h.motor, { ...held, jump: 1.3 }), true, 'a boost the server does not run');
  assert.equal(unmodelled(motor, { ...held, jump: 2 }), true, 'a Jump spell');
});

test('client host: a flight, a push, a slow fall, water walking, a fast swim and a swim stroke are movement the server does not model', () => {
  const ways = [
    (m) => { m.techFlight = {}; },
    (m) => { m._pkLeap = {}; },
    (m) => { m._pushX = 2; },
    (m) => { m._pushZ = -2; },
    (m) => { m.slowFalling = true; },
    (m) => { m.waterWalking = true; m.waterSurfaceY = 1; },
    (m) => { m.swimming = true; m.swimSpeedScale = 1.5; },
    (m) => { m.movedByStroke = true; },
  ];
  for (const [i, way] of ways.entries()) {
    const motor = new PlayerMotor(floor(), STATS);
    assert.equal(unmodelled(motor), false);
    way(motor);
    assert.equal(unmodelled(motor), true, `way ${i}`);
  }
  const wading = new PlayerMotor(floor(), STATS);
  wading.waterWalking = true;
  wading.waterSurfaceY = null;
  assert.equal(unmodelled(wading), false, 'water walking with no water under it');
});

test('client host: a record the server read after the welcome says the stats its body runs on, and a body within them moves free no longer', async () => {
  const h = await hosted({ motor: new PlayerMotor(floor(), { speed: 90, running: 30, swimming: 30 }) });
  h.tick(WALK, 100);
  assert.equal(h.ins().at(-1).free, true, 'past the stock body the welcome held');
  h.hear({ t: 'stats', stats: { speed: 95, running: 30, swimming: 30 } });
  h.tick(WALK, 100);
  assert.equal(h.ins().at(-1).free, false, "within the record's");
});

/** A frame of a 60 Hz page, in milliseconds and in seconds. */
const FRAME_MS = 1000 / 60;
const FRAME_S = 1 / 60;
/** How far under the surface the capsule's middle must be to swim, as the dungeon host has it. */
const SWIM_DEPTH = 50 * 0.025 - 0.95;

test('client host: a swim stroke goes free, so the server that replays the motor raises no flag on a swimmer who strokes (mutant: the stroke kept off the unmodelled list)', async () => {
  const surface = 3;
  const host = await hosted();
  const motor = host.motor;
  const flags = [];
  const shadow = new MovementShadow({ level: { collider: floor(), waterSurfaceYAt: () => surface }, stats: STATS, report: (flag) => flags.push(flag.why) });
  const stroke = createSwimMovement({ settings: () => ({ swimSpeedMultiplier: 1, enableSwimStroke: true }), collider: () => motor.collider });
  const swimmer = { fatigue: 6400, stats: { strength: 50, endurance: 50 } };
  let heard = 0;
  let serverNow = 0;
  for (let frame = 0; frame < 300; frame++) {
    // the dungeon host's order: the water before the motor, the stroke after it
    motor.waterSurfaceY = surface;
    motor.isPlayerSwimming = motor.swimming = motor.pos[1] + motor.height / 2 + SWIM_DEPTH < surface;
    const run = Math.floor(frame / 30) % 2 === 1;
    host.tick({ ...WALK, run }, FRAME_MS);
    stroke.update({
      now: frame * FRAME_S, dt: FRAME_S, player: motor, entity: swimmer, anySwimming: motor.swimming, outdoorSwimming: false, loadGrace: false,
      input: { ...WALK, up: false, down: false, run }, yaw: 0, pitch: 0, lookDir: [0, 0, 1], cameraY: 0, oceanY: null, seafloorY: () => null,
    });
    for (const batch of host.ins().slice(heard)) shadow.push(readInputBatch(batch));
    heard = host.ins().length;
    shadow.step((serverNow += FRAME_MS));
  }
  assert.ok(swimmer.fatigue <= 6400 - 4 * 160, 'the swimmer stroked at least four times');
  assert.ok(motor.pos[2] > 10, `and swam on: ${motor.pos[2].toFixed(2)} m`);
  assert.deepEqual(flags, [], 'no stroke stood the page ahead of the replay');
  assert.ok(shadow.free > 0, 'the stroke went free');
  assert.ok(shadow.judged >= host.ins().length / 3, `and the swim between strokes was replayed: ${shadow.judged} of ${host.ins().length}`);
});
