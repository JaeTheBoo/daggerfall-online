// A client's word never exempts it: every way a modified client could ask not to be judged.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { encodeFrame, readInputBatch, CLOSE_NO_WALLS } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { MovementShadow, aboveBy, FREE_M_PER_S, freePaceOf, TIME_SLACK_S, JUMP_BANK, JUMP_REFILL_MS, AIR_GRACE_MS, OUTSIDE_M } from '../../game-server/src/shadow.js';
import { stockSheet } from '../../game-server/src/character.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { STEP_HEADROOM } from '../../src/net/realm/stepLaw.js';
import { SKILLS } from '../../src/systems/skills.js';
import { ENHANCE_SKILL_MOD } from '../../src/systems/enchantments.js';
import { ActGate, ACT_REACH_M, ACT_CHAIN_MS } from '../../game-server/src/acts.js';
import { MAGIC_LOCK_THRESHOLD } from '../../src/world/actionSystem.js';
import { TRIGGER_FLAGS } from '../../src/world/rdbLayout.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { createGsShadowHost, unmodelled } from '../../src/scenes/gsShadowHost.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const STATS = { speed: 50, running: 30, swimming: 30 };
const WALK = { forward: 1, strafe: 0 };
/** How far under the surface the capsule's middle must be to swim, as the host has it. */
const SWIM_DEPTH = 50 * 0.025 - 0.95;

/** A floor 40 m square at y 0, and a wall across x = 3 from z -20 to 20, 4 m high. */
function room() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const wallBack = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...wallBack] }] });
}

function seated(level = { collider: room() }) {
  const flags = [];
  const shadow = new MovementShadow({ level, stats: STATS, report: (f) => flags.push(f) });
  let now = 0;
  const send = (batch) => {
    shadow.push(readInputBatch({ f: [], ...batch }));
    shadow.step((now += 50));
  };
  send({ p: [0, 0, 0], anchor: true });
  return { flags, shadow, send, why: () => flags.map((f) => f.why), wait: (ms) => { now += ms; } };
}

/**
 * The flags of three seconds of free batches, twenty a second, that cover `metresPerSecond` back and forth, from a
 * seat whose sheet the room reads as `sheetOf` answers it.
 */
function freeRunFlags(metresPerSecond, sheetOf = null) {
  const { why, send, shadow } = seated();
  shadow.sheetOf = sheetOf;
  const step = metresPerSecond / 20;
  for (let b = 1; b <= 60; b++) send({ p: [b % 2 ? -step : 0, 0, 0], free: true });
  return why();
}

/** Pieces of Enhances Skill: Running the fast runner wears, enough to run past FREE_M_PER_S with room to spare. */
const FAST_RUNNER_PIECES = 40;

/** A sheet whose run passes FREE_M_PER_S: Speed 100 and FAST_RUNNER_PIECES pieces of Enhances Skill: Running. */
function fastRunnerSheet() {
  const sheet = stockSheet();
  sheet.stats.speed = 100;
  sheet._enchantMods = { skillMods: { [SKILLS.Running]: FAST_RUNNER_PIECES * ENHANCE_SKILL_MOD } };
  return sheet;
}

test('exempt: a client calling every batch free is held to a speed, and an honest ride under it stands', () => {
  assert.deepEqual(freeRunFlags(FREE_M_PER_S - 5), []);
  assert.ok(freeRunFlags(FREE_M_PER_S + 15).includes('free'));
});

test('exempt: a free batch may go as fast as its own character runs, with headroom, and never past it', () => {
  const fast = fastRunnerSheet();
  const own = freePaceOf(fast);
  assert.ok(Math.abs(own - paceOfSheet(fast).foot * STEP_HEADROOM * (1 + TIME_SLACK_S)) < 1e-9, 'its run, the relay headroom, the early frames');
  assert.ok(own > FREE_M_PER_S + 10, 'the sheet runs well past the floor');
  assert.deepEqual(freeRunFlags(FREE_M_PER_S + 5, () => fast), [], 'its own pace stands');
  assert.ok(freeRunFlags(FREE_M_PER_S + 5).includes('free'), 'a seat with no sheet is held to the floor');
  assert.ok(freeRunFlags(own + 10, () => fast).includes('free'), 'past its own pace it is put back');
  assert.equal(freePaceOf(stockSheet()), FREE_M_PER_S, "an ordinary character's run is under the floor, which holds it");
  assert.equal(freePaceOf(null), FREE_M_PER_S);
});

test('exempt: a free pace follows the sheet the seat stands, read again the moment it changes', () => {
  let sheet = fastRunnerSheet();
  const { why, send, shadow } = seated();
  shadow.sheetOf = () => sheet;
  const step = (FREE_M_PER_S + 5) / 20;
  for (let b = 1; b <= 30; b++) send({ p: [b % 2 ? -step : 0, 0, 0], free: true });
  assert.deepEqual(why(), []);
  sheet = stockSheet();
  for (let b = 31; b <= 60; b++) send({ p: [b % 2 ? -step : 0, 0, 0], free: true });
  assert.ok(why().includes('free'), 'the slower sheet holds the body at once');
});

test('exempt: free and anchored movement cannot pass a wall', () => {
  const free = seated();
  free.send({ p: [2, 0, 0], free: true });
  free.send({ p: [4, 0, 0], free: true });
  assert.deepEqual(free.why(), ['wall']);
  const anchored = seated();
  anchored.send({ p: [2, 0, 0], anchor: true });
  anchored.send({ p: [3.5, 0, 0], anchor: true });
  assert.deepEqual(anchored.why(), ['wall'], 'a short placement through a wall');
});

/** A floor 40 m square at y 0, and a beam across x = 3 from 1.2 m up to 4 m: a crouched or swimming body passes under it. */
function roomWithLintel() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const beam = [3, 1.2, -20, 3, 4, -20, 3, 4, 20, 3, 1.2, -20, 3, 4, 20, 3, 1.2, 20];
  const beamBack = [3, 1.2, -20, 3, 4, 20, 3, 4, -20, 3, 1.2, -20, 3, 1.2, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'floor', tris: floor }, { key: 'beam', tris: [...beam, ...beamBack] }] });
}

test('exempt: a batch the server did not step passes under a beam a crouched body clears, and still not through a wall (mutant: the standing chest)', () => {
  const ducked = seated({ collider: roomWithLintel() });
  ducked.send({ p: [2, 0, 0], free: true });
  ducked.send({ p: [4, 0, 0], free: true });
  ducked.send({ p: [2, 0, 0], anchor: true });
  ducked.send({ p: [3.5, 0, 0], anchor: true });
  assert.deepEqual(ducked.why(), [], 'a swimmer or a crouched body under a low ceiling is no wall');
  const walled = seated();
  walled.send({ p: [2, 0, 0], free: true });
  walled.send({ p: [4, 0, 0], free: true });
  assert.deepEqual(walled.why(), ['wall'], 'a wall to the floor stops a crouched body too');
});

test('exempt: long jumps spend a bank that refills slowly; a teleport or a load stands, a stream of them does not', () => {
  const { why, send, wait } = seated();
  // each to a place the body never stood: a place it stood before is a cause, which spends nothing (placeCause.js)
  const spots = [[15, 0, 0], [-15, 0, 0], [15, 0, -12], [-15, 0, -12], [15, 0, 12], [-15, 0, 12]];
  for (let b = 0; b < JUMP_BANK; b++) send({ p: spots[b], anchor: true });
  assert.deepEqual(why(), [], 'the bank covers a few');
  send({ p: spots[JUMP_BANK], anchor: true });
  assert.deepEqual(why(), ['jump']);
  wait(JUMP_REFILL_MS + 100);
  send({ p: spots[JUMP_BANK + 1], anchor: true });
  assert.deepEqual(why(), ['jump'], 'a refilled jump stands');
});

test('exempt: short anchors on every batch are held to the free ceiling', () => {
  const { why, send } = seated();
  for (let b = 1; b <= 40; b++) send({ p: [b % 2 ? -1.9 : 0, 0, 0], anchor: true });
  assert.ok(why().includes('free'), `${why()}`);
  assert.ok(!why().includes('jump'));
});

test('exempt: a body placed far outside the room is flagged, once as it leaves', () => {
  const { why, send } = seated();
  send({ p: [20 + OUTSIDE_M + 5, 0, 0], anchor: true });
  send({ p: [20 + OUTSIDE_M + 6, 0, 0], anchor: true });
  assert.deepEqual(why(), ['outside']);
  const first = seated();
  assert.deepEqual(first.why(), []);
  const lost = new MovementShadow({ level: { collider: room() }, stats: STATS, report: (f) => assert.equal(f.why, 'outside') });
  lost.push(readInputBatch({ f: [], p: [1000, 0, 0], anchor: true }));
  lost.step(50);
  assert.equal(lost.flags, 1, 'its first position too');
});

/** A client body with a cheat on top of honest frames, for `seconds`, in a room of its own. */
function fly(cheat, { seconds = 5, level = { collider: room() }, input = WALK } = {}) {
  const client = new PlayerMotor(level.collider, STATS);
  client.spawn(0, 0, 0);
  for (let i = 0; i < 30; i++) client.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  const flags = [];
  const shadow = new MovementShadow({ level, stats: STATS, report: (f) => flags.push(f.why) });
  let now = 0;
  shadow.push(readInputBatch({ f: [], p: [...client.pos], anchor: true }));
  shadow.step((now += 50));
  for (let b = 0; b < seconds * 20; b++) {
    const f = [];
    for (let i = 0; i < 3; i++) {
      const inp = typeof input === 'function' ? input(b, i) : input;
      client.update(1 / 60, inp, 0);
      f.push(encodeFrame(1 / 60, inp, 0, 0));
    }
    cheat(client, b, now);
    shadow.push(readInputBatch({ f, p: [...client.pos] }));
    shadow.step((now += 50));
  }
  return { flags, shadow, client };
}

test('exempt: height counts - a body rising with no cause, or hanging in the air, is flagged', () => {
  const rising = fly((c) => { c.pos[1] += 0.2; }, { input: { forward: 0, strafe: 0 } });
  assert.ok(rising.flags.includes('up'), `${rising.flags}`);
  let at = null;
  const hanging = fly((c) => { at ??= c.pos[1] + 3; c.pos[1] = at; c.velY = 0; c.grounded = false; }, { input: { forward: 0, strafe: 0 } });
  assert.ok(hanging.flags.includes('up'), `${hanging.flags}`);
});

test('exempt: a jump is honest, and a body lifted by a placement has its grace', () => {
  const jumping = fly(() => {}, { seconds: 10, input: (b, i) => ({ forward: 0.5, strafe: 0, jump: b % 30 === 0 && i === 0 }) });
  assert.deepEqual(jumping.flags, []);
  assert.ok(jumping.shadow.judged > 150);
  const { why, send, wait } = seated();
  send({ p: [0, 3, 0], anchor: true });
  send({ p: [0, 3.2, 0] });
  send({ p: [0, 3.4, 0] });
  send({ p: [0, 3.6, 0] });
  assert.ok(!why().includes('up'), 'launched: the server does not know the speed it was launched at');
  wait(AIR_GRACE_MS);
  for (let b = 1; b <= 10; b++) send({ p: [0, 3.6 + b * 0.2, 0] });
  assert.ok(why().includes('up'), 'and the grace ends');
});

test('exempt: on a home\'s loose floor a body may stand on a piece the server lacks, and may not rise on nothing', () => {
  assert.equal(aboveBy([0, 1, 0], [0, 0.9, 0], [0, 1, 0], true), 0, 'still, where the server fell away');
  assert.ok(aboveBy([0, 1, 0], [0, 1, 0], [0, 1.5, 0], true) > 0.4);
  assert.ok(aboveBy([0, 1, 0], [0, 0.5, 0], [0, 1, 0], false) > 0.4, 'a fixed floor: the server falling is the signal');
});

test('exempt: the floor of a home takes a body standing above the server, and a fixed floor does not', () => {
  const hang = (looseFloor) => {
    let at = null;
    return fly((c) => { at ??= c.pos[1] + 1; c.pos[1] = at; c.velY = 0; c.grounded = false; }, { level: { collider: room(), looseFloor }, input: { forward: 0, strafe: 0 } }).flags;
  };
  assert.deepEqual(hang(true), []);
  assert.ok(hang(false).includes('up'));
});

test('exempt: a client saying it stands a building otherwise is flagged as it starts to, and judged all the same', () => {
  const turn = [1, 0, 0, 1];
  const { why, send, shadow } = seated({ collider: room(), interior: { turn } });
  assert.deepEqual(why(), ['turn'], 'an anchor with no turn at all');
  send({ p: [0, 0, 0], anchor: true, o: turn });
  assert.equal(shadow.turnOk, true);
  send({ p: [0, 0, 0], anchor: true, o: [0, 1, -1, 0] });
  send({ p: [0, 0, 0], anchor: true, o: [0, 1, -1, 0] });
  assert.deepEqual(why(), ['turn', 'turn'], 'once as it starts');
  assert.match(shadow.summary(), /building stood otherwise$/);
  send({ p: [0, 0, 0] });
  assert.equal(shadow.judged, 1, 'its word takes it out of nothing');
});

/** Three doors in a chain and a far one, as the gate reads them. */
function doors() {
  const box = (x) => ({ min: [x - 1, 0, -1], max: [x + 1, 3, 1] });
  const near = { key: 'near', state: 'start', aabb: box(1), currentLockValue: 0 };
  const chained = { key: 'chained', state: 'start', aabb: box(100), currentLockValue: 0 };
  const far = { key: 'far', state: 'start', aabb: box(200), currentLockValue: 5 };
  const noBox = { key: 'noBox', state: 'start', matrix: new Array(16).fill(0), currentLockValue: 0 };
  const objects = new Map([near, chained, far, noBox].map((o) => [o.key, o]));
  return { objects, reachedBy: (o) => (o === near ? [chained] : []), applied: [], applyRemote(a) { this.applied.push(...a); } };
}
const rec = (key, state, more = {}) => ({ key, state, t: state === 'forward' ? 0 : 1, ...more });

test('exempt: a seat opens only what its body reaches, and what that opened sets off', () => {
  const actions = doors();
  const gate = new ActGate(actions);
  const at = [0, 1, 0];
  const heard = (r, nowMs = 0) => gate.admit([r], { at, sole: false, nowMs });
  assert.equal(heard(rec('far', 'forward')).refused.length, 1, 'too far');
  assert.equal(heard(rec('chained', 'forward')).refused.length, 1, 'not set off yet');
  assert.equal(heard(rec('near', 'forward')).admitted.length, 1);
  assert.equal(heard(rec('chained', 'forward'), ACT_CHAIN_MS - 1).admitted.length, 1, 'down the chain of what it opened');
  assert.equal(heard(rec('chained', 'forward'), ACT_CHAIN_MS + 1).refused.length, 1, 'a chain goes cold');
  assert.equal(heard(rec('far', 'start', { lock: 0 })).refused.length, 1, 'a far lock is not taken off');
  assert.equal(heard(rec('far', 'start', { lock: 9 })).admitted.length, 1, 'locking takes nothing from anyone');
  actions.objects.get('far').state = 'end';
  assert.equal(heard(rec('far', 'reverse')).admitted.length, 1, 'a far platform returns by itself');
  assert.equal(heard(rec('ghost', 'forward')).admitted.length, 0, 'no such object');
  assert.ok(metresOk(gate, at));
});
const metresOk = (gate, at) => gate.admit([rec('noBox', 'forward')], { at: [at[0] + ACT_REACH_M + 1, 0, 0], sole: false, nowMs: 0 }).refused[0].metres > ACT_REACH_M;

test('exempt: a lever listed after the far platform it moves still sets it off, measured to the lever\'s own point', () => {
  // a torch lever is a flat: no box, its place its point (`pos` while it can move, `origin` otherwise)
  const lever = { key: 'lever', state: 'start', pos: [1, 1, 0] };
  const platform = { key: 'platform', state: 'start', aabb: { min: [30, 0, -1], max: [34, 3, 1] } };
  const objects = new Map([platform, lever].map((o) => [o.key, o]));
  const actions = { objects, reachedBy: (o) => (o === lever ? [platform] : []) };
  const at = [0, 1, 0];
  const heard = (rs) => new ActGate(actions).admit(rs, { at, sole: false, nowMs: 0 });
  const both = heard([rec('platform', 'forward'), rec('lever', 'forward')]);
  assert.deepEqual(both.admitted.map((r) => r.key), ['platform', 'lever'], 'the page lists the models first');
  assert.deepEqual(both.refused, []);
  assert.equal(heard([rec('platform', 'forward')]).refused.length, 1, 'without its lever it is still too far');
  lever.pos = [ACT_REACH_M + 2, 1, 0];
  assert.equal(heard([rec('platform', 'forward'), rec('lever', 'forward')]).refused.length, 2, 'a lever out of reach arms nothing');
  const relay = { key: 'relay', state: 'start', origin: [ACT_REACH_M + 2, 1, 0] };
  objects.set('relay', relay);
  assert.ok(heard([rec('relay', 'forward')]).refused[0].metres > ACT_REACH_M, 'a flat with no box is measured to its origin');
});

test('exempt: a riddle answered or a relay pressed within reach opens what its chain sets off, however far', () => {
  // a relay's press changes no state, so it sends no record: the gate looks up the far door's chain instead
  const at = [0, 1, 0];
  const riddle = { key: 'riddle', state: 'start', origin: [1, 2, 0], triggerFlag: TRIGGER_FLAGS.Direct };
  const plate = { key: 'plate', state: 'start', origin: [-1, 0, 0], triggerFlag: TRIGGER_FLAGS.Collision01 };
  const inner = { key: 'inner', state: 'start', origin: [2, 1, 0], triggerFlag: TRIGGER_FLAGS.None };
  const trapdoor = { key: 'trapdoor', state: 'start', aabb: { min: [5, -36, 5], max: [8, -35, 8] } };
  const vault = { key: 'vault', state: 'start', aabb: { min: [60, 0, 0], max: [62, 3, 2] } };
  const objects = new Map([riddle, plate, inner, trapdoor, vault].map((o) => [o.key, o]));
  const links = new Map([[riddle, trapdoor], [plate, inner], [inner, vault], [vault, plate]]);
  const actions = { objects, reachedBy: (o) => (links.has(o) ? [links.get(o)] : []) };
  const heard = (key, body = at) => new ActGate(actions).admit([rec(key, 'forward')], { at: body, sole: false, nowMs: 0 });
  assert.equal(heard('trapdoor').admitted.length, 1, 'the riddle the body answered sets off the trap door 35 m below');
  assert.equal(heard('vault').admitted.length, 1, 'a step plate within reach, through a link the player cannot press, and round a loop');
  riddle.triggerFlag = TRIGGER_FLAGS.None;
  assert.equal(heard('trapdoor').refused.length, 1, 'a link only its chain sets off is no press of the body\'s');
  riddle.triggerFlag = 99;
  assert.equal(heard('trapdoor').refused.length, 1, 'nor one whose trigger never fires');
  riddle.triggerFlag = TRIGGER_FLAGS.Direct;
  assert.equal(heard('trapdoor', [ACT_REACH_M + 3, 1, 0]).refused.length, 1, 'a riddle out of reach sets off nothing');
  assert.equal(heard('vault', [30, 1, 0]).refused.length, 1, 'nor a plate out of reach');
  const loose = { key: 'loose', state: 'start', aabb: { min: [40, 0, 0], max: [42, 3, 2] } };
  objects.set('loose', loose);
  links.set(loose, riddle);
  assert.equal(heard('loose').refused.length, 1, 'what sets the riddle off is not set off by it');
  const button = { key: 'button', state: 'start', origin: [0, 1, 1], triggerFlag: TRIGGER_FLAGS.Direct };
  objects.set('button', button);
  links.set(button, loose);
  assert.equal(heard('loose').admitted.length, 1, 'a graph that grew is read again');
});

test('exempt: the state a seat joins with stands only in a room it has alone', () => {
  const actions = doors();
  const gate = new ActGate(actions);
  const all = [rec('far', 'end'), rec('near', 'end')];
  assert.deepEqual(gate.admit(all, { at: null, sole: true, nowMs: 0 }).admitted, all);
  assert.deepEqual(gate.admit(all, { at: null, sole: false, nowMs: 0 }), { admitted: [], refused: [], picked: 0, snaps: 0, again: 0 });
});

test('exempt: a shadow flags a door opened from afar and leaves it shut', () => {
  const actions = doors();
  const { why, shadow } = seated({ collider: room(), actions });
  shadow.act([rec('far', 'forward')], true);
  assert.deepEqual(why(), ['act']);
  assert.deepEqual(actions.applied, []);
  shadow.act([rec('near', 'forward')], false);
  assert.deepEqual(actions.applied.map((r) => r.key), ['near']);
});

test('exempt: a lock a positioned body takes off within reach is one pick, once a door; a magic lock, a far one down a chain, and an unplaced seat pick none', () => {
  const actions = doors();
  const lock = (key, value, x) => {
    const o = { key, state: 'start', aabb: { min: [x - 1, 0, -1], max: [x + 1, 3, 1] }, currentLockValue: value };
    actions.objects.set(key, o);
    return o;
  };
  lock('locked', 5, 1);
  lock('magic', MAGIC_LOCK_THRESHOLD, 1);
  const linked = lock('linked', 5, 100);
  actions.reachedBy = (o) => (o === actions.objects.get('near') ? [linked] : []);
  const gate = new ActGate(actions);
  const at = [0, 1, 0];
  const heard = (rs) => gate.admit(rs, { at, sole: true, nowMs: 0 });
  assert.equal(heard([rec('locked', 'start', { lock: 0 }), rec('locked', 'start', { lock: 0 })]).picked, 1, 'one door, one pick');
  assert.equal(heard([rec('locked', 'start', { lock: 9 })]).picked, 0, 'locking is no pick');
  actions.objects.get('locked').currentLockValue = 9;
  assert.equal(heard([rec('locked', 'start', { lock: 0 })]).picked, 0, 'nor a lock put back on and taken off again');
  const magic = heard([rec('magic', 'start', { lock: 0 })]);
  assert.deepEqual([magic.admitted.length, magic.picked], [1, 0], 'a magic lock has no pick');
  heard([rec('near', 'forward')]);
  const chained = heard([rec('linked', 'start', { lock: 0 })]);
  assert.deepEqual([chained.admitted.length, chained.picked], [1, 0], 'what a chain opens far off is no pick');
  lock('alone', 5, 1);
  const unplaced = gate.admit([rec('alone', 'start', { lock: 0 })], { at: null, sole: true, nowMs: 0 });
  assert.deepEqual([unplaced.admitted.length, unplaced.picked], [1, 0], 'a seat with no position stands its records alone, and picks none');
});

test("exempt: a shadow hands the seat's picks on, and a pick it refused hands none", () => {
  const actions = doors();
  actions.objects.set('locked', { key: 'locked', state: 'start', aabb: { min: [0, 0, -1], max: [2, 3, 1] }, currentLockValue: 5 });
  const picks = [];
  const shadow = new MovementShadow({ level: { collider: room(), actions }, stats: STATS, report: () => {}, picked: (n) => picks.push(n) });
  shadow.push(readInputBatch({ f: [], p: [0, 0, 0], anchor: true }));
  shadow.step(50);
  shadow.act([rec('far', 'start', { lock: 0 })], true);
  assert.deepEqual(picks, [], 'too far');
  shadow.act([rec('locked', 'start', { lock: 0 })], true);
  assert.deepEqual(picks, [1]);
  assert.equal(actions.applied.at(-1).key, 'locked');
});

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

test('exempt: a room with no walls is no room to stand in, and the client does not ask again', async (t) => {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => null, log: () => {} });
  t.after(() => gs.close());
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  // Past the Bay: a map id MAPS.BSA does not hold.
  const room = 'dungeon:m999999';
  const code = await new Promise((resolve) => {
    const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
    ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room })));
    ws.on('close', (c) => resolve(c));
    ws.on('message', () => {
      resolve('welcomed');
      ws.close();
    });
  });
  assert.equal(code, CLOSE_NO_WALLS);
  assert.equal(gs.rooms.get(room).players.size, 0);

  let made = 0;
  const lines = [];
  class Sock {
    constructor() {
      made++;
      Sock.last = this;
    }
    send() {}
    close() {}
  }
  let clock = 0;
  const motor = new PlayerMotor(new (colliderOfPlace({ v: 1, room, buckets: [] }).constructor)(() => -Infinity), STATS);
  motor.spawn(0, 0, 0);
  const session = { room, mintToken: async () => 'tok' };
  createGsShadowHost(motor, () => session, null, { url: 'ws://gs:1', WebSocketImpl: Sock, now: () => clock, log: (l) => lines.push(l) });
  motor.update(1 / 60, WALK, 0);
  await new Promise((r) => setImmediate(r));
  Sock.last.onclose({ code: CLOSE_NO_WALLS });
  clock = 100_000;
  motor.update(1 / 60, WALK, 0);
  await new Promise((r) => setImmediate(r));
  assert.equal(made, 1);
  assert.match(lines.at(-1), /no walls .*gs_place/);
});

test('exempt: a buff past the stats the server runs on goes as unmodelled movement, and the welcome says those stats', async (t) => {
  const motor = new PlayerMotor(room(), { speed: 80, running: 30, swimming: 30 });
  assert.equal(unmodelled(motor, { speed: 80, running: 30, swimming: 30 }), false);
  assert.equal(unmodelled(motor, { speed: 60, running: 30, swimming: 30 }), true);
  assert.equal(unmodelled(motor, { speed: 90, running: 40, swimming: 40 }), false, 'slower than it may be is plain walking');
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: room() }), seatOf: async () => ({ record: { speed: 60, running: 30, swimming: 30 }, hidden: null }), log: () => {} });
  t.after(() => gs.close());
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const welcome = await new Promise((resolve) => {
    const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
    ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: 'dungeon:m1', stats: { speed: 200, running: 30, swimming: 30 } })));
    ws.on('message', (d) => { resolve(JSON.parse(String(d))); ws.close(); });
  });
  assert.equal(welcome.stats.speed, 65, 'the record and its allowance');
});

test('exempt: honest roaming and jumping through a real dungeon raises no flag', { skip }, () => {
  const files = loadGameFiles(ARENA2);
  for (const key of ['dungeon:m131233', 'dungeon:m9570447']) {
    const level = dungeonLevel(files, key);
    const start = level.dungeon.startMarker;
    const body = new PlayerMotor(level.collider, STATS);
    body.spawn(start.x, start.y, start.z);
    for (let i = 0; i < 60; i++) body.update(1 / 60, { forward: 0, strafe: 0 }, 0);
    const why = [];
    const shadow = new MovementShadow({ level, stats: STATS, report: (f) => why.push(`${f.why} ${f.metres}`) });
    let now = 0;
    let swam = false;
    shadow.push(readInputBatch({ f: [], p: [...body.pos], anchor: true }));
    shadow.step((now += 50));
    for (let b = 0; b < 800; b++) {
      const yaw = Math.floor(b / 25) * 2.399;
      const f = [];
      for (let i = 0; i < 3; i++) {
        const input = { forward: 1, strafe: 0, run: b % 50 < 25, jump: b % 16 === 0 && i === 0 };
        // The water and the swim as the dungeon host sets them: this roam goes under.
        const surf = level.waterSurfaceYAt(body.pos[0], body.pos[2]);
        body.waterSurfaceY = surf;
        body.isPlayerSwimming = body.swimming = surf != null && body.pos[1] + body.height / 2 + SWIM_DEPTH < surf;
        swam ||= body.swimming;
        body.update(1 / 60, input, yaw);
        f.push(encodeFrame(1 / 60, input, yaw, 0));
      }
      shadow.push(readInputBatch({ f, p: [...body.pos] }));
      shadow.step((now += 50));
    }
    assert.deepEqual(why, [], key);
    assert.ok(shadow.judged > 700, `${key}: judged ${shadow.judged}`);
    if (key === 'dungeon:m9570447') assert.ok(swam, 'the castle roam swims');
  }
});
