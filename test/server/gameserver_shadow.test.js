import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { encodeFrame, inputOf, readInputBatch, readStats, placeFileName, placeOfCollider, IN_FRAMES_MAX } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { MovementShadow, aheadBy, AHEAD_FLAG_M, SETTLE_MS, JUMP_BANK } from '../../game-server/src/shadow.js';
import { createGameServer, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import { createGsShadowHost, PLACEMENTS, roomFrame, unmodelled, GS_TOKEN_ROOM } from '../../src/scenes/gsShadowHost.js';
import { trs, multiply } from '../../src/world/mat4.js';
import { executeConsoleCommand } from '../../src/systems/consoleCommands.js';

const { subtle } = globalThis.crypto;
const DUNGEON = 'dungeon:m123';
const STATS = { speed: 50, running: 30, swimming: 30 };
/** The yaw that walks +x, into the wall. */
const EAST = Math.PI / 2;
const WALK = { forward: 1, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };

/** A floor 40 m square at y 0, and a wall across x = 3 from z -20 to 20, 4 m high. */
function room() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const wallBack = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: DUNGEON, buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...wallBack] }] });
}

/** Walks a client motor and its shadow side by side for `batches` batches of 3 frames at 60 Hz. */
function walk({ batches, clientStats = STATS, cheat = null, dtClaim = 1 / 60, input = WALK, yaw = 0, held = null, sent = WALK }) {
  const collider = room();
  const client = new PlayerMotor(collider, clientStats);
  client.spawn(0, 0, 0);
  const flags = [];
  const shadow = new MovementShadow({ level: { collider }, stats: STATS, report: (f) => flags.push(f) });
  if (held) shadow.held = held;
  let now = 0;
  for (let b = 0; b < batches; b++) {
    const frames = [];
    for (let i = 0; i < 3; i++) {
      client.update(1 / 60, input, yaw);
      frames.push(encodeFrame(dtClaim, held ? sent : input, yaw, 0));
    }
    if (cheat) cheat(client, b);
    shadow.push(readInputBatch({ t: 'in', f: frames, p: [...client.pos], w: null }));
    now += 50;
    shadow.step(now);
  }
  return { flags, client, shadow };
}

test('gs wire: a frame carries the input the motor took, and a malformed batch is refused', () => {
  const f = encodeFrame(1 / 60, { ...WALK, run: true, jump: true }, 1.5, -0.2);
  assert.deepEqual(inputOf(f[3], f[4], f[5]), { ...WALK, run: true, jump: true });
  assert.equal(readInputBatch({ f: [f], p: [1, 2, 3], w: null }).frames[0][0], 1 / 60);
  assert.equal(readInputBatch({ f: [[...f.slice(0, 5), 256]], p: [0, 0, 0] }), null, 'bits past the eight inputs');
  assert.equal(readInputBatch({ f: [f], p: [0, NaN, 0] }), null);
  assert.equal(readInputBatch({ f: Array(IN_FRAMES_MAX + 1).fill(f), p: [0, 0, 0] }), null);
  assert.equal(readInputBatch({ f: [[5, 0, 0, 9, -9, 0]], p: [0, 0, 0] }).frames[0].join(), '0.25,0,0,1,-1,0', 'dt and axes held to range');
  assert.deepEqual(readStats({ speed: 5000, running: 'x' }), { speed: 1000, running: 30, swimming: 30 });
  assert.equal(placeFileName('dungeon:m1:2'), 'dungeon_m1_2.json');
});

test('gs wire: a place file holds the fixed buckets, and the server builds the same walls from it', () => {
  const collider = room();
  collider.addMesh('door', [0, 0, 0, 1, 0, 0, 0, 1, 0], [0, 1, 2], [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1], () => [0, 0, 0]);
  const place = placeOfCollider(DUNGEON, collider);
  assert.deepEqual(place.buckets.map((b) => b.key), ['floor', 'wall'], 'the door moves, so it stays out');
  const rebuilt = colliderOfPlace(JSON.parse(JSON.stringify(place)));
  assert.ok(Math.abs(rebuilt.raycast([0, 1, 0], [1, 0, 0], 10) - 3) < 1e-3, 'a ray east meets the wall 3 m out');
  assert.equal(rebuilt.raycast([0, 1, 0], [0, 0, 1], 10), Infinity, 'and nothing stands north');
});

test('shadow: aheadBy counts only ground the client covered past the server', () => {
  assert.equal(aheadBy([0, 0, 0], [1, 0, 0], [0.5, 0, 0]), 0, 'held back by something the server lacks');
  assert.equal(aheadBy([0, 0, 0], [1, 0, 0], [1, 0, 0]), 0);
  assert.ok(Math.abs(aheadBy([0, 0, 0], [1, 0, 0], [2, 0, 0]) - 0.99) < 1e-9);
  assert.equal(aheadBy([0, 0, 0], [1, 0, 0], [0, 0, 1]), 0, 'as far, another way: round furniture the server lacks');
  assert.equal(aheadBy([0, 0, 0], [1, 0, 0], [1, 0.4, 0]), 0, 'up a step the server lacks');
});

test('shadow: an honest walk into a wall and along the floor is never flagged', () => {
  const { flags, client } = walk({ batches: 60, yaw: EAST });
  assert.ok(client.pos[0] > 2.6 && client.pos[0] < 3, 'the client walked up to the wall and stopped');
  assert.deepEqual(flags, []);
});

test('shadow: a faster client than its stats allow is flagged within a second', () => {
  const { flags } = walk({ batches: 20, clientStats: { ...STATS, speed: 100 }, yaw: Math.PI });
  assert.ok(flags.length >= 1, 'flagged');
  assert.ok(flags[0].metres > AHEAD_FLAG_M);
});

test('shadow: a client that steps through the wall is flagged at once', () => {
  const { flags, client } = walk({ batches: 30, yaw: EAST, cheat: (c, b) => { if (b === 20) c.pos[0] = 3.5; } });
  assert.ok(client.pos[0] > 3, 'the client stands past the wall');
  assert.equal(flags.length, 1);
  assert.equal(flags[0].why, 'wall', 'its straight way went through the wall');
});

test('shadow: frames claiming more time than has passed are cut, and the client shows ahead', () => {
  const { flags, shadow } = walk({ batches: 20, dtClaim: 1 / 30, cheat: (c) => { c.update(3 / 60, WALK, 0); } });
  assert.ok(shadow.shortS > 0.5, 'the claimed time past the clock was not replayed');
  assert.ok(flags.length >= 1);
});

test('shadow: a seat the server holds moves by no input: a page that walks on is put back, one that stands is not, and a free batch carries it nowhere', () => {
  // the page walks as if nothing held it, saying the keys it holds: the server's body took none, so the page is ahead
  const walked = walk({ batches: 20, yaw: Math.PI, held: () => true });
  assert.ok(walked.flags.length >= 1 && walked.flags.every((f) => f.why === 'ahead'), JSON.stringify(walked.flags));
  // the page stands, as its own paralysis has it, whatever keys its frames say
  const still = { ...WALK, forward: 0 };
  const stood = walk({ batches: 20, yaw: Math.PI, held: () => true, input: still });
  assert.deepEqual(stood.flags, []);
  assert.deepEqual([...stood.shadow.motor.pos].map((v) => Math.round(v * 100)), [0, 0, 0], 'the keys it said moved nothing');
  // a hold that ends: the same walk is honest again
  let on = true;
  const freed = walk({ batches: 20, yaw: Math.PI, held: () => on, input: still, cheat: (_c, b) => { if (b === 5) on = false; } });
  assert.deepEqual(freed.flags, []);
  // a free batch, which the server does not replay: 2 m is no levitation's drift for a held body, and it is put back
  const collider = room();
  const fixes = [];
  const flags = [];
  const shadow = new MovementShadow({ level: { collider }, stats: STATS, report: (f) => flags.push(f), enforce: true, send: (f) => fixes.push(f) });
  shadow.held = () => true;
  shadow.push(readInputBatch({ f: [], p: [0, 0, 0] }));
  shadow.push(readInputBatch({ f: [encodeFrame(1 / 60, WALK, 0, 0)], p: [2, 0, 0], free: true }));
  shadow.step(50);
  assert.deepEqual(flags.map((f) => f.why), ['free']);
  assert.deepEqual([[...shadow.motor.pos].map(Math.round), fixes.at(-1)?.t], [[0, 0, 0], 'fix']);
});

test('shadow: a hold’s grace: the steps that came inside it are replayed with their own input, none that came after it is, and the hook is asked by each batch’s arrival', () => {
  const still = { ...WALK, forward: 0 };
  /** A page that walks its first `walkFor` batches and then stands, held from 2000 with `grace` ms of its own steps. */
  const run = (walkFor, grace, says = null) => {
    const collider = room();
    const client = new PlayerMotor(collider, STATS);
    client.spawn(0, 0, 0);
    const [flags, fixes, asked, ends] = [[], [], [], []];
    let arrived = 0;
    const shadow = new MovementShadow({ level: { collider }, stats: STATS, report: (f) => flags.push(f), enforce: true, send: (f) => fixes.push(f), clock: () => arrived });
    shadow.held = (at) => asked.push(at) > 0 && at > 2000 + grace;
    for (let b = 0; b < 60; b++) {
      const input = b < walkFor ? WALK : still;
      const frames = [];
      for (let i = 0; i < 3; i++) {
        client.update(1 / 60, input, Math.PI);
        frames.push(encodeFrame(1 / 60, says ?? input, Math.PI, 0));
      }
      // the batch comes 20 ms before the step that replays it
      arrived = (b + 1) * 50 - 20;
      shadow.push(readInputBatch({ t: 'in', f: frames, p: [...client.pos], w: null, ...(fixes.length ? { n: fixes.length } : {}) }));
      ends.push([...client.pos]);
      shadow.step((b + 1) * 50);
    }
    return { flags, fixes, asked, ends, shadow };
  };
  // an honest page: the hold landed at 2000, it heard 300 ms later and stood. With no grace it is put back
  const cm = (p) => [Math.round(p[0] * 100), Math.round(p[2] * 100)];
  assert.equal(run(46, 0).flags[0].why, 'ahead', 'the fault the grace is for');
  const honest = run(46, 300);
  assert.deepEqual([honest.flags, honest.fixes], [[], []], 'its own steps, taken before it could know');
  assert.deepEqual(honest.asked.slice(0, 3), [80, 80, 80], 'asked by when the batch came, not by the step that replays it');
  // a page that walks on through the hold, saying its keys: put back to where it stood as the grace ended
  const walked = run(60, 300, WALK);
  assert.ok(walked.flags.length >= 1 && walked.flags.every((f) => f.why === 'ahead'), JSON.stringify(walked.flags));
  assert.deepEqual(cm(walked.fixes[0].p), cm(walked.ends[45]), 'no step past the grace is taken: the batch that came at 2280 is the last');
  // with no clock of its own, the shadow asks by the step's time
  const collider = room();
  const asked = [];
  const plain = new MovementShadow({ level: { collider }, stats: STATS, report: () => {} });
  plain.held = (at) => asked.push(at) < 0;
  plain.push(readInputBatch({ f: [], p: [0, 0, 0] }));
  plain.push(readInputBatch({ f: [encodeFrame(1 / 60, WALK, 0, 0)], p: [0, 0, 0] }));
  plain.push(readInputBatch({ f: [encodeFrame(1 / 60, WALK, 0, 0)], p: [1, 0, 0], free: true }));
  plain.step(50);
  assert.deepEqual(asked, [50, 50]);
  // a free batch, which the server does not replay: inside the grace it is any free batch, past it the held body's
  const flags = [];
  let arrived = 0;
  const free = new MovementShadow({ level: { collider }, stats: STATS, report: (f) => flags.push(f), clock: () => arrived });
  free.held = (at) => at > 300;
  free.push(readInputBatch({ f: [], p: [0, 0, 0] }));
  arrived = 300;
  free.push(readInputBatch({ f: [encodeFrame(1 / 60, WALK, 0, 0)], p: [2, 0, 0], free: true }));
  free.step(350);
  assert.deepEqual(flags, []);
  arrived = 301;
  free.push(readInputBatch({ f: [encodeFrame(1 / 60, WALK, 0, 0)], p: [0, 0, 0], free: true }));
  free.step(400);
  assert.deepEqual(flags.map((f) => f.why), ['free']);
});

test('shadow: a free or anchored batch within its limits moves the server to the client', () => {
  const collider = room();
  const flags = [];
  const shadow = new MovementShadow({ level: { collider }, stats: STATS, report: (f) => flags.push(f) });
  shadow.push(readInputBatch({ f: [], p: [0, 0, 0] }));
  shadow.push(readInputBatch({ f: [encodeFrame(1 / 60, WALK, 0, 0)], p: [2, 0, 0], free: true }));
  // a long placement where the server knows its cause (placeCause.js): one it ordered
  shadow.causes.grant([-10, 0, 5], 0);
  shadow.push(readInputBatch({ f: [encodeFrame(1 / 60, WALK, 0, 0)], p: [-10, 0, 5], anchor: true }));
  shadow.step(50);
  assert.deepEqual(flags, []);
  assert.deepEqual([...shadow.motor.pos], [-10, 0, 5]);
});

test(`shadow: a jump or the first placement leaves the body unsettled ${SETTLE_MS} ms and until a checked batch moves it`, () => {
  const collider = room();
  const flags = [];
  const shadow = new MovementShadow({ level: { collider }, stats: STATS, report: (f) => flags.push(f) });
  const stand = (p, more = {}) => ({ f: [encodeFrame(1 / 60, { ...WALK, forward: 0 }, 0, 0)], p, ...more });
  const at = (ms, batch = null) => {
    if (batch) shadow.push(readInputBatch(batch));
    shadow.step(ms);
    return shadow.unsettled;
  };
  assert.equal(at(50, stand([0, 0, 0])), true, 'the first placement is a jump from nowhere');
  assert.equal(at(100, stand([0, 0, 0])), true, 'checked since, but not yet stood long enough');
  assert.equal(at(50 + SETTLE_MS - 1, stand([0, 0, 0])), true);
  assert.equal(at(50 + SETTLE_MS, stand([0, 0, 0])), false, 'stood its time, and checked');
  assert.equal(at(1100, stand([1.5, 0, 0], { anchor: true })), false, 'an anchor no further than a jump is checked');
  assert.equal(at(1150, stand([1.6, 0, 0.2], { free: true })), false, 'and so is a free batch');
  shadow.causes.grant([-10, 0, 5], 2000);
  assert.equal(at(2000, stand([-10, 0, 5], { anchor: true })), true, 'a long anchor is a jump, though its cause is known');
  assert.equal(at(2000 + SETTLE_MS + 500), true, 'no checked batch since, however long it stands');
  assert.equal(at(2000 + SETTLE_MS + 550, stand([-10, 0, 5])), false, 'the first checked batch past its time settles it');
  assert.deepEqual(flags, []);
});

test('shadow: under enforce, a jump the bank refused puts the body back and leaves it settled', () => {
  const collider = room();
  const sent = [];
  const shadow = new MovementShadow({ level: { collider }, stats: STATS, report: () => {}, enforce: true, send: (f) => sent.push(f) });
  const stand = (p, more = {}) => ({ f: [encodeFrame(1 / 60, { ...WALK, forward: 0 }, 0, 0)], p, ...more });
  let t = 50;
  shadow.push(readInputBatch(stand([0, 0, 0])));
  shadow.step(t);
  for (t += SETTLE_MS; shadow.unsettled && t < 10 * SETTLE_MS; t += 50) {
    shadow.push(readInputBatch(stand([0, 0, 0])));
    shadow.step(t);
  }
  assert.equal(shadow.unsettled, false, 'the first placement, stood its time');
  for (let k = 0; k < JUMP_BANK; k++) {
    const there = k % 2 ? [0, 0, 0] : [-10, 0, 5];
    shadow.push(readInputBatch(stand(there, { anchor: true })));
    shadow.step((t += 50));
    for (const end = t + SETTLE_MS; t <= end; t += 50) {
      shadow.push(readInputBatch(stand(there)));
      shadow.step(t);
    }
    assert.equal(shadow.unsettled, false, `jump ${k + 1} of the bank, stood its time`);
    // the next is back to a place the body stood: a cause, which spends nothing
    shadow.causes.stood.length = 0;
  }
  shadow.push(readInputBatch(stand([-10, 0, 5], { anchor: true })));
  shadow.step((t += 50));
  assert.ok(sent.some((f) => f.t === 'fix' && f.why === 'jump'), 'the bank is spent: the jump is put back');
  assert.equal(shadow.unsettled, false, 'the body stays where it stood, settled');
  assert.deepEqual([...shadow.motor.pos].map(Math.round), [0, 0, 0]);
});

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const tokenFor = (privateKey, s) => mintToken({ s, n: 'Tester', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });

test('game server: a seat gets a shadow on the room walls, takes `in` batches, and is closed on a bad one', async (t) => {
  const { privateKey, publicKey } = await keys();
  const walls = room();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: walls }), log: () => {} });
  t.after(() => gs.close());
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const frames = [];
  const closedWith = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcomed = new Promise((resolve) => ws.on('message', (d) => { frames.push(JSON.parse(String(d))); resolve(); }));
  ws.on('open', async () => ws.send(JSON.stringify({ t: 'hello', tok: await tokenFor(privateKey, 'acct-one'), room: DUNGEON, stats: STATS })));
  await welcomed;
  assert.deepEqual([frames[0].t, frames[0].stats], ['welcome', STATS]);
  const seat = gs.rooms.get(DUNGEON).players.get('acct-one');
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, WALK, 0, 0)], p: [0, 0, 0], w: null }));
  await new Promise((r) => setTimeout(r, 120));
  assert.equal(seat.shadow.anchored, true, 'the first batch anchored the shadow');
  ws.send(JSON.stringify({ t: 'in', f: [[1, 0, 0, 0, 0, 999]], p: [0, 0, 0] }));
  assert.equal(await closedWith, CLOSE_BAD_FRAME);
});

test('game server: door records go to the room level, and a malformed act frame is closed', async (t) => {
  const { privateKey, publicKey } = await keys();
  const heard = [];
  const level = { collider: room(), actions: { applyRemote: (a) => heard.push(a), update() {}, objects: new Map() } };
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => level, log: () => {} });
  t.after(() => gs.close());
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const closedWith = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcomed = new Promise((resolve) => ws.once('message', resolve));
  ws.on('open', async () => ws.send(JSON.stringify({ t: 'hello', tok: await tokenFor(privateKey, 'acct-one'), room: DUNGEON })));
  await welcomed;
  ws.send(JSON.stringify({ t: 'act', a: [{ key: 'act:0:1', state: 'forward' }] }));
  await new Promise((r) => setTimeout(r, 60));
  assert.deepEqual(heard, [[{ key: 'act:0:1', state: 'forward' }]]);
  ws.send(JSON.stringify({ t: 'act', a: 'open' }));
  assert.equal(await closedWith, CLOSE_BAD_FRAME);
});

test('shadow: a door or platform moving near the player leaves the batch unjudged, and one at rest does not', () => {
  for (const [state, flagged] of [['forward', 0], ['start', 1]]) {
    const collider = room();
    const actions = { objects: new Map([['wall', { key: 'wall', state }]]) };
    const flags = [];
    const shadow = new MovementShadow({ level: { collider, actions }, stats: STATS, report: (f) => flags.push(f) });
    const client = new PlayerMotor(collider, STATS);
    client.spawn(2.6, 0, 0);
    let now = 0;
    for (let b = 0; b < 4; b++) {
      if (b === 2) client.pos[0] = 3.5;
      shadow.push(readInputBatch({ f: [encodeFrame(1 / 60, WALK, EAST, 0)], p: [...client.pos] }));
      shadow.step((now += 50));
    }
    assert.equal(flags.length, flagged, `the wall ${state}`);
  }
});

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

test('client host: off without ?gs; with it, a hello per dungeon room, batches of the motor updates, a placement anchors', async () => {
  assert.equal(createGsShadowHost({}, () => null, null, { url: null }), null);
  const motor = new PlayerMotor(room(), STATS);
  motor.spawn(0, 0, 0);
  let clock = 0;
  const lines = [];
  const relayed = [];
  // The game server's token is minted under its one room, which spends a token once in all its rooms.
  const session = { room: DUNGEON, mintToken: async (r) => (r === GS_TOKEN_ROOM ? 'tok' : null), sendAct: (data) => relayed.push(data) };
  const doors = [{ key: 'act:0:7', state: 'end' }];
  const modes = { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => doors } } };
  const host = createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log: (l) => lines.push(l) });
  assert.equal(host.url, 'ws://gs:8790/play');
  for (const name of PLACEMENTS) if (motor[name]) assert.notEqual(motor[name], PlayerMotor.prototype[name], `${name} is wrapped`);
  motor.update(1 / 60, WALK, 0);
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  assert.deepEqual([sock.sent[0].t, sock.sent[0].room, sock.sent[0].stats.speed], ['hello', DUNGEON, 50]);
  sock.onmessage({ data: JSON.stringify({ t: 'welcome' }) });
  assert.match(lines[0], /\[gs\] on: .*ws:\/\/gs:8790\/play/, 'the flag says it took');
  assert.match(lines.at(-1), /shadowing dungeon:m123/);
  assert.deepEqual(sock.sent[1], { t: 'act', a: doors }, 'the level door state goes up on the welcome');
  session.sendAct({ k: 'loc', a: [{ key: 'act:0:7', state: 'reverse' }] });
  assert.equal(relayed.length, 1, 'the relay still hears the change');
  assert.deepEqual(sock.sent[2], { t: 'act', a: [{ key: 'act:0:7', state: 'reverse' }] }, 'and so does the server');
  const ins = () => sock.sent.filter((f) => f.t === 'in');
  clock = 100;
  motor.update(1 / 60, WALK, 0);
  assert.equal(ins()[0].anchor, true, 'the first batch after a welcome anchors');
  clock = 200;
  motor.update(1 / 60, WALK, 0);
  assert.equal(ins()[1].anchor, false);
  motor.spawn(1, 0, 1);
  clock = 300;
  motor.update(1 / 60, WALK, 0);
  assert.equal(ins()[2].anchor, true, 'a spawn anchors the next batch');
  assert.equal(ins()[2].c, 0, 'a batch says its body ended it standing');
  motor.crouching = true;
  clock = 400;
  motor.update(1 / 60, WALK, 0);
  assert.equal(ins()[3].c, 1, 'or crouched');
});

test('client host: a building goes up in its own frame - the place of the door taken off, its turn on the batch that anchors', async () => {
  assert.deepEqual(roomFrame({ mode: 'dungeon' }), { at: [0, 0, 0], turn: null });
  assert.equal(roomFrame({ mode: 'interior', interiorCtx: null }), null, 'not yet built');
  const origin = multiply(trs(100, 5, -40, 0, 0, 0), trs(0, 0, 0, 0, 90, 0));
  const modes = { mode: 'interior', interiorCtx: { origin, actions: { collectSaveData: () => [] } } };
  const turn = roomFrame(modes).turn;
  assert.deepEqual(roomFrame(modes).at, [100, 5, -40]);
  const motor = new PlayerMotor(room(), STATS);
  motor.spawn(101, 5, -42);
  let clock = 0;
  const session = { room: 'interior:m123.456', mintToken: async () => 'tok' };
  createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log: () => {} });
  motor.update(1 / 60, WALK, 0);
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  sock.onmessage({ data: JSON.stringify({ t: 'welcome' }) });
  const ins = () => sock.sent.filter((f) => f.t === 'in');
  clock = 100;
  motor.update(1 / 60, WALK, 0);
  clock = 200;
  motor.update(1 / 60, WALK, 0);
  const [first, second] = ins();
  for (const [k, at] of [100, 5, -40].entries()) assert.ok(Math.abs(first.p[k] - (motor._prevPos[k] - at)) < 0.5, `axis ${k} in the room's frame`);
  assert.deepEqual(first.o, turn, 'the anchoring batch says how the building stands');
  assert.equal(second.o, undefined, 'the rest do not');
  assert.equal(second.free, false, 'a plain walk is judged');
});

test('client host: a plain walk is movement the server models; a levitation or a climb is not', () => {
  const motor = new PlayerMotor(room(), STATS);
  assert.equal(unmodelled(motor), false);
  motor.levitating = true;
  assert.equal(unmodelled(motor), true);
});

test('client host: gs_place refuses outside a dungeon or a building', () => {
  createGsShadowHost(new PlayerMotor(room(), STATS), () => ({ room: 'world:1,2' }), null, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, log: () => {} });
  assert.equal(executeConsoleCommand('gs_place'), 'Stand in a dungeon or a building first.');
});
