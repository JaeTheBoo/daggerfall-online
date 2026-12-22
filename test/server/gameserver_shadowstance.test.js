import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlayerMotor } from '../../src/player/motor.js';
import { encodeFrame, readInputBatch } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { MovementShadow } from '../../game-server/src/shadow.js';

const DUNGEON = 'dungeon:m123';
const STATS = { speed: 50, running: 30, swimming: 30 };
/** The yaw that walks +x. */
const EAST = Math.PI / 2;
const WALK = { forward: 1, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
const STAND_STILL = { ...WALK, forward: 0 };
const CROUCH = { ...WALK, crouch: true };
/** Under the slab: a crouched body fits, a standing one does not. */
const UNDER_SLAB = [12, 0, 0];

/** A floor 80 m square at y 0, with a slab 1.2 m over it across x 10..14: a crouched body passes under, a standing one stops. */
function room() {
  const floor = [-40, 0, -40, 40, 0, -40, 40, 0, 40, -40, 0, -40, 40, 0, 40, -40, 0, 40];
  const slab = [10, 1.2, -40, 14, 1.2, -40, 14, 1.2, 40, 10, 1.2, -40, 14, 1.2, 40, 10, 1.2, 40];
  const slabUnderside = [10, 1.2, -40, 14, 1.2, 40, 14, 1.2, -40, 10, 1.2, -40, 10, 1.2, 40, 14, 1.2, 40];
  return colliderOfPlace({ v: 1, room: DUNGEON, buckets: [{ key: 'floor', tris: floor }, { key: 'slab', tris: [...slab, ...slabUnderside] }] });
}

/**
 * A client motor and its shadow side by side, three frames at 60 Hz a batch. `plan(batchIndex)` names the batch's held
 * input, the input of its first frame (a key pressed there) and whether the client calls it free. With `tell` each
 * batch says how the client's body ended it, as a page does.
 */
function play({ batches, plan, tell = true }) {
  const collider = room();
  const client = new PlayerMotor(collider, STATS);
  client.spawn(0, 0, 0);
  const flags = [];
  const shadow = new MovementShadow({ level: { collider }, stats: STATS, report: (flag) => flags.push(flag) });
  /** After each batch, whether the server's body stood crouched or was on its way down. */
  const serverCrouched = [];
  let nowMs = 0;
  for (let batchIndex = 0; batchIndex < batches; batchIndex++) {
    const { input = WALK, first = input, free = false } = plan(batchIndex) ?? {};
    const frames = [];
    for (let i = 0; i < 3; i++) {
      const taken = i === 0 ? first : input;
      client.update(1 / 60, taken, EAST);
      frames.push(encodeFrame(1 / 60, taken, EAST, 0));
    }
    const stance = tell ? { c: client.crouching ? 1 : 0 } : {};
    shadow.push(readInputBatch({ t: 'in', f: frames, p: [...client.pos], w: null, free, ...stance }));
    nowMs += 50;
    shadow.step(nowMs);
    serverCrouched.push(shadow.motor.crouching || shadow.motor.heightAction === 'crouch');
  }
  return { flags, client, shadow, serverCrouched };
}

/** The reported walk: a crouch pressed in a batch the server does not step, a press to stand in one it does, then a walk. */
const crouchedWhileFree = (batchIndex) => (batchIndex === 5 ? { first: CROUCH, free: true } : batchIndex === 12 ? { first: CROUCH } : null);

test('stance: a crouch pressed in a free batch leaves a server that is not told crouched the other way, and the page is flagged ahead', () => {
  const { flags, client, shadow } = play({ batches: 40, plan: crouchedWhileFree, tell: false });
  assert.equal(client.crouching, false, 'the page stood up again');
  assert.equal(shadow.motor.crouching, true, 'the server took the press to stand as one to crouch');
  assert.ok(flags.length >= 1 && flags.every((flag) => flag.why === 'ahead'), JSON.stringify(flags));
});

test('stance: told how the body ended each batch, the server crouches with the page and stands with it, and the walk is never flagged', () => {
  const { flags, client, shadow } = play({ batches: 40, plan: crouchedWhileFree });
  assert.equal(client.crouching, false);
  assert.equal(shadow.motor.crouching, false, 'the server stood with the page');
  assert.deepEqual(flags, []);
  const mid = play({ batches: 11, plan: crouchedWhileFree });
  assert.equal(mid.shadow.motor.crouching, true, 'and crouched with it before');
});

test("stance: a press of the page's own on the frame the owed one goes makes none, so the server's body never crouches", () => {
  // the crouch is pressed and lands inside free batches; the page stands again on the first frame the server steps
  const plan = (batchIndex) => (batchIndex === 4 ? { first: CROUCH, free: true } : batchIndex < 7 && batchIndex > 4 ? { free: true } : batchIndex === 7 ? { first: CROUCH } : null);
  const { flags, client, shadow, serverCrouched } = play({ batches: 40, plan });
  assert.equal(client.crouching, false);
  assert.equal(shadow.motor.crouching, false);
  assert.deepEqual(serverCrouched.slice(7).filter(Boolean), [], 'the two presses made none');
  assert.deepEqual(flags, []);
});

test('stance: a page that says nothing owes no press, and a stand the page says of is refused where the body has no headroom', () => {
  const collider = room();
  const shadow = new MovementShadow({ level: { collider }, stats: STATS, report: () => {} });
  const still = (stance) => readInputBatch({ t: 'in', f: [0, 1, 2].map(() => encodeFrame(1 / 60, STAND_STILL, EAST, 0)), p: UNDER_SLAB, w: null, ...stance });
  let nowMs = 0;
  const step = (batch, times = 1) => {
    for (let k = 0; k < times; k++) {
      shadow.push(batch);
      shadow.step((nowMs += 50));
    }
  };
  step(still({}), 10);
  assert.equal(shadow.motor.crouching, false, 'a page that does not say leaves the body as it stepped');
  step(still({ c: 1 }), 10);
  assert.equal(shadow.motor.crouching, true, 'a page that enters crouched has its body crouched');
  step(still({ c: 0 }), 10);
  assert.equal(shadow.motor.crouching, true, 'a slab 1.2 m over the feet holds a stand, whatever the page says');
});

test('gs wire: a batch says whether its body ended crouched, and a stance of anything but 0 or 1 is refused', () => {
  const frames = [encodeFrame(1 / 60, WALK, 0, 0)];
  assert.equal(readInputBatch({ f: frames, p: [0, 0, 0], c: 1 }).crouched, true);
  assert.equal(readInputBatch({ f: frames, p: [0, 0, 0], c: 0 }).crouched, false);
  assert.equal(readInputBatch({ f: frames, p: [0, 0, 0] }).crouched, null, 'an older page says nothing');
  assert.equal(readInputBatch({ f: frames, p: [0, 0, 0], c: 2 }), null);
  assert.equal(readInputBatch({ f: frames, p: [0, 0, 0], c: true }), null);
});
