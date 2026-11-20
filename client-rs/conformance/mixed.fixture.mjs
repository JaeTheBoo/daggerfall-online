// The lanes together: ONE real PlayerMotor built the way the client scenes build it (src/scenes/world.js and
// exterior.js: jumpBoost, enhancedJumping, carriedWeight, travelling, the classic climb's deps and the enhanced climb's),
// on a Collider standing on a synthetic ground height function, with static meshes, a mover the ActionSystem stands
// again and a deck that rides a posed translation and turn. A host feeds the fields the scenes feed (the water laws of
// the dungeon and the exterior, levitation, the slow fall, the freeze of a teleport, the transport mode) and runs the
// camera each frame as world.js does: the look filter's tick, the head bob, the motor, the mover, eyeAt, and the climb's
// feel turning the look filter. The traces cross the lanes: a walk into a climb, a switch mid-climb, a mantle into a
// ride, a swim to a climb and a catch, jumps from a mover, the deck and a wall, a freeze mid-move and mid-hold, the
// spells over a climb, a slip and a leap. crates/dfo-motor/tests/mixed.rs writes the same host again and replays it.
// Committed: the inputs and an FNV-1a hash of each frame's state; MOTOR_FIXTURE_FULL=1 also writes the states, with
// their field names, to the git-ignored fixtures/mixed-full/, where the test names the first field that differs.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Collider } from '../../src/player/collider.js';
import { PlayerMotor, FIXED_DT, TELEPORT_FREEZE_S } from '../../src/player/motor.js';
import { inputOf, IN_DT_MAX } from '../../src/net/gsWire.js';
import { trs } from '../../src/world/mat4.js';
import { ActionSystem } from '../../src/world/actionSystem.js';
import { HeadBobber } from '../../src/player/headBobber.js';
import { LookFilter } from '../../src/player/lookFilter.js';
import { createClimbFeelHost } from '../../src/player/climb/climbFeel.js';
import { floorGapAt } from '../../src/player/climb/climbPose.js';

const here = dirname(fileURLToPath(import.meta.url));
const FULL = !!process.env.MOTOR_FIXTURE_FULL;
const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => (buf.setFloat64(0, x), buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0'));
/** FNV-1a 64 over each number's little-endian IEEE bytes (a NaN as the canonical one), its low 32 bits as hex. */
function hashOf(v) {
  let h = 0xcbf29ce484222325n;
  for (const x of v) {
    buf.setFloat64(0, Number.isNaN(x) ? NaN : x, true);
    for (let i = 0; i < 8; i++) h = ((h ^ BigInt(buf.getUint8(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
  }
  return (h & 0xffffffffn).toString(16).padStart(8, '0');
}
/** FNV-1a 32 over a string's char codes: the frame's deps calls folded to one number. */
function fnv32(s) {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193) >>> 0;
  return h;
}
/** xorshift128 on 32-bit words: the classic climb's rolls. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

// ---- the world ------------------------------------------------------------------------------------------------------
// The ground: flat, a pit for the pool, and soft hills south of z = -20 (continuous at its edge).
const inPool = (x, z) => x >= -30 && x < -20 && z >= -6 && z < 6;
const inLake = (x, z) => x >= 20 && x < 32 && z >= -12 && z < -2;
function heightAt(x, z) {
  if (inPool(x, z)) return -3;
  if (z < -20 && x < 50) return 0.3 * Math.sin(x * 0.2) * (1 - Math.cos((z + 20) * 0.25));
  return 0;
}
const quad = (t, a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d);
function solid(t, [x0, y0, z0], [x1, y1, z1]) {
  quad(t, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
  quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
  quad(t, [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
  quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  quad(t, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}
const worldTris = () => {
  const t = [];
  solid(t, [-2, -1, 10], [2, 6, 14]);          // a tower to climb, its face at z = 10
  solid(t, [8, -1, 10], [12, 2.3, 11]);        // a wall to catch and hang from
  solid(t, [16, -1, 10], [19, 1.4, 13]);       // a block to mantle
  solid(t, [20, -1, -14], [32, 3, -12]);       // the lake's wall, its face at z = -12
  solid(t, [-30, -3.5, 6], [-20, 0.4, 6.5]);   // the pool's walls
  solid(t, [-30, -3.5, -6.5], [-20, 0.4, -6]);
  solid(t, [-30.5, -3.5, -6.5], [-30, 0.4, 6.5]);
  solid(t, [-20, -3.5, -6.5], [-19.5, 0.4, 6.5]);
  solid(t, [40, -1, 0], [44, 3, 4]);           // two roofs with a gap between
  solid(t, [40, -1, 7], [44, 3, 11]);
  return t;
};
const deckTris = () => {
  const t = [];
  solid(t, [-8, -0.5, -8], [8, 0, 8]);   // the deck
  solid(t, [-4, 0, 3], [4, 2.3, 4]);     // a wall on it to hang from
  return t;
};
const LIFT = { key: 'act:0:lift', tris: (() => { const t = []; solid(t, [-1, 0, -1], [1, 0.2, 1]); return t; })(), base: [-10, 0, -10, 0, 0, 0],
  translation: [0, 3, 0], rotation: [0, 0, 0], duration: 3 };
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const idx = (n) => Array.from({ length: n / 3 }, (_, i) => i);

// ---- the deck's pose at time tt (tests/mixed.rs has the same) -------------------------------------------------------
const DECK = { vx: 0.6, vz: 0.25, spin: 0.12, bob: 0.04, y: 0.5, base: [60, 0, -40] };
function poseAt(tt) {
  const a = DECK.spin * tt, c = Math.cos(a), s = Math.sin(a), b = DECK.base;
  return { a, T: [b[0] + DECK.vx * tt, b[1] + DECK.y + DECK.bob * Math.sin(tt * 2), b[2] + DECK.vz * tt], R: [c, 0, -s, 0, 1, 0, s, 0, c] };
}
function carried(p, was, now) {
  const x = p[0] - was.T[0], y = p[1] - was.T[1], z = p[2] - was.T[2];
  const w = was.R, n = now.R;
  const lx = w[0] * x + w[1] * y + w[2] * z, ly = w[3] * x + w[4] * y + w[5] * z, lz = w[6] * x + w[7] * y + w[8] * z;
  return [n[0] * lx + n[3] * ly + n[6] * lz + now.T[0], n[1] * lx + n[4] * ly + n[7] * lz + now.T[1], n[2] * lx + n[5] * ly + n[8] * lz + now.T[2]];
}

// ---- the traces -----------------------------------------------------------------------------------------------------
const BIT = { run: 1, autoRun: 2, back: 4, sneak: 8, jump: 16, up: 32, down: 64, crouch: 128 };
const bitsOf = (names = '') => names.split(/\s+/).filter(Boolean).reduce((s, n) => s | BIT[n], 0);
/** Frames [dt, lookYaw, lookPitch, forward, strafe, bits] and ops [frame, kind, ...v] from segments
 *  `{ n, f, s, keys, dt, look: [dyaw, dpitch] a frame, ops }`; a segment's ops happen before its first frame. */
function script(segs) {
  const frames = [], ops = [];
  const r = rng(3);
  for (const g of segs) {
    for (const op of g.ops ?? []) ops.push([frames.length, ...op]);
    for (let i = 0; i < g.n; i++) {
      const dt = g.dt === 'jitter' ? 1 / 240 + r() * (1 / 20) : (g.dt ?? FIXED_DT);
      frames.push([Math.min(dt, IN_DT_MAX), g.look?.[0] ?? 0, g.look?.[1] ?? 0, g.f ?? 0, g.s ?? 0, bitsOf(g.keys)]);
    }
  }
  return { frames, ops };
}
const PK_ON = ['pk', 1], PK_OFF = ['pk', 0];
const TRACES = [
  // the classic climb up the tower, over its top and on; then down off its back
  { name: 'classic_walk', start: [0, 0, 6], face: 0, ...script([
    { n: 10 }, { n: 420, f: 1 }, { n: 60, f: 1, keys: 'run' }, { n: 30 }, { n: 100, f: 1, look: [0.01, 0] }, { n: 60 }]) },
  // up the tower on the classic climb, the switch thrown mid-climb (the free climb takes it), then thrown back
  { name: 'switch_mid_climb', start: [0, 0, 6], face: 0, ...script([
    { n: 10 }, { n: 200, f: 1 }, { n: 120, f: 1, ops: [PK_ON] }, { n: 80, f: 1, ops: [PK_OFF] }, { n: 60, f: 1, ops: [PK_ON] },
    { n: 40, f: 1, keys: 'jump' }, { n: 60, keys: 'jump' }, { n: 30 }, { n: 60, f: -1, keys: 'jump', ops: [PK_OFF] }, { n: 40 }]) },
  // the hang wall: catch, shimmy, a drop and a fresh jump straight after, a catch again, a leap back off it under the
  // Jump spell, the body's turn to the wall and back
  { name: 'hang_letgo', start: [10, 0, 9.3], face: 0, pk: 1, ...script([
    { n: 20 }, { n: 20, keys: 'jump' }, { n: 40 }, { n: 50, s: 1 }, { n: 30, s: -1, look: [0.02, 0] }, { n: 20, look: [-0.02, 0] },
    { n: 3, keys: 'crouch' }, { n: 2 }, { n: 30, keys: 'jump' }, { n: 40 }, { n: 60, f: -1 }, { n: 40 },
    { n: 6, f: -1, keys: 'jump' }, { n: 20, f: -1, ops: [['ench', 1]] }, { n: 60, f: 1 }, { n: 40, ops: [['ench', 0]] }]) },
  // a mantle with Jump held through the move and the landing, then a ride off the top and a dismount
  { name: 'mantle_ride', start: [17.5, 0, 9.3], face: 0, pk: 1, ...script([
    { n: 20 }, { n: 10, f: 1 }, { n: 40, f: 1, keys: 'jump' }, { n: 40, keys: 'jump' }, { n: 20 }, { n: 30, ops: [['mode', 'Horse']] },
    { n: 60, f: 1 }, { n: 40, f: 1, keys: 'jump' }, { n: 30, ops: [['mode', 'Foot']] }, { n: 40, f: -1 }]) },
  // the lake (the exterior's water): swim to its wall, sink and rise, catch the lip out of the water and climb over
  { name: 'lake_catch', start: [26, 0, -9], face: Math.PI, pk: 1, water: 'lake', ...script([
    { n: 20 }, { n: 3, keys: 'crouch' }, { n: 30 }, { n: 200, f: 1 }, { n: 10, keys: 'jump' }, { n: 50 }, { n: 3, keys: 'crouch' }, { n: 2 }, { n: 20, keys: 'jump' }, { n: 40 },
    { n: 120, f: 1 }, { n: 40 }]) },
  // the lake again, the classic climb out of it
  { name: 'lake_classic', start: [24, 0, -5], face: Math.PI, water: 'lake', ...script([
    { n: 20 }, { n: 300, f: 1 }, { n: 60, f: 1, keys: 'run' }, { n: 30 }]) },
  // the pool (a dungeon's water): over-encumbered, the swimmer sinks by its wall and climbs out on the classic climb,
  // then the free climb out of it; the camera's pitch steers the swim
  { name: 'pool_heavy', start: [-25, -1.6, 3], face: 0, water: 'pool', ...script([
    { n: 30 }, { n: 60, f: 1, look: [0, 0.004] }, { n: 40, ops: [['weight', 70]] }, { n: 30, keys: 'up' }, { n: 300, f: 1 },
    { n: 40, f: 1, ops: [['weight', 0]] }, { n: 40 }]) },
  { name: 'pool_free', start: [-25, -1.6, -3], face: Math.PI, pk: 1, water: 'pool', ...script([
    { n: 30 }, { n: 80, f: 1 }, { n: 20, f: 1, ops: [['weight', 70]] }, { n: 200, f: 1, ops: [['weight', 0]] }, { n: 40, f: 1 }, { n: 30 }]) },
  // the lift: ride it up, mount and dismount on it moving, jump from it, and down again
  { name: 'lift', start: [-10, 0.2, -10], face: 0.3, pk: 1, ...script([
    { n: 20 }, { n: 40, ops: [['go', 'forward']] }, { n: 20, ops: [['mode', 'Horse']] }, { n: 20, f: 0.5 }, { n: 20, ops: [['mode', 'Foot']] },
    { n: 10, keys: 'jump' }, { n: 50 }, { n: 60, ops: [['go', 'reverse']] }, { n: 10, keys: 'jump' }, { n: 60, f: 1 }, { n: 40, ops: [['go', 'forward']] },
    { n: 20, keys: 'jump', dt: 'jitter' }, { n: 60, f: 1, dt: 'jitter' }]) },
  // the deck: walk, mount and dismount, jump, catch its wall and hang, let go, jump again; freeze in the hold
  { name: 'deck', start: [60, 0.5, -42], face: 0, pk: 1, deck: true, ...script([
    { n: 20 }, { n: 40, f: 1 }, { n: 20, ops: [['mode', 'Horse']] }, { n: 40, f: 0.6 }, { n: 20, ops: [['mode', 'Foot']] }, { n: 10, keys: 'jump' },
    { n: 50 }, { n: 60, f: 1, look: [0.004, 0] }, { n: 15, keys: 'jump' }, { n: 50 }, { n: 3, keys: 'crouch' }, { n: 2 }, { n: 10, keys: 'jump' },
    { n: 60 }, { n: 15, f: 1, keys: 'jump' }, { n: 40 }, { n: 60, f: -1 }]) },
  // the roofs: a run and a leap over the gap, the Jump spell thrown on in the air, the slow fall over the next leap
  { name: 'leap_spells', start: [42, 3, 0.6], face: 0, pk: 1, ...script([
    { n: 20 }, { n: 22, f: 1, keys: 'run' }, { n: 4, f: 1, keys: 'run jump' }, { n: 8, f: 1, keys: 'run', ops: [['ench', 1]] }, { n: 60, f: 1, s: 0.5 },
    { n: 30, ops: [['ench', 0]] }, { n: 30, f: -1, keys: 'run', look: [0.0, 0] }, { n: 40, ops: [['face', Math.PI, 0]] }, { n: 25, f: 1, keys: 'run' },
    { n: 4, f: 1, keys: 'run jump' }, { n: 10, f: 1, keys: 'run', ops: [['slow', 1]] }, { n: 80, f: 1 }, { n: 30, ops: [['slow', 0]] }]) },
  // a freeze (a teleport) in the middle of a mantle and in the middle of a hang
  { name: 'freeze', start: [17.5, 0, 9.3], face: 0, pk: 1, ...script([
    { n: 20 }, { n: 10, f: 1 }, { n: 8, f: 1, keys: 'jump' }, { n: 40, f: 1, ops: [['freeze', 0.5]] }, { n: 30 }, { n: 2, ops: [['tp', 10, 0, 9.3]] },
    { n: 40 }, { n: 20, keys: 'jump' }, { n: 40 }, { n: 60, ops: [['freeze', 0.5]] }, { n: 20, keys: 'jump' }, { n: 40 }, { n: 20, ops: [['tp', 0, 0, 6]] },
    { n: 40 }]) },
  // a weak climber on the tower: the slow fall over its slips, levitation over the climb and over a hold
  { name: 'slip_spells', start: [0, 0, 6], face: 0, climb: [12, 5], ...script([
    { n: 10 }, { n: 200, f: 1 }, { n: 300, f: 1, ops: [['slow', 1]] }, { n: 60, f: 1, ops: [['slow', 0]] }, { n: 80, f: 1, ops: [['lev', 1]] },
    { n: 60, f: 1, ops: [['lev', 0]] }]) },
  { name: 'hold_spells', start: [10, 0, 9.3], face: 0, pk: 1, ...script([
    { n: 20 }, { n: 20, keys: 'jump' }, { n: 30 }, { n: 30, ops: [['lev', 1]] }, { n: 60, ops: [['lev', 0]] }, { n: 20, keys: 'jump' }, { n: 30 },
    { n: 30, ops: [['travel', 1]] }, { n: 40, ops: [['travel', 0]] }, { n: 20, keys: 'jump' }, { n: 30 }, { n: 40, f: 1, ops: [['slow', 1]] },
    { n: 60, ops: [['slow', 0]] }]) },
  // a journey's pace over the classic climb
  { name: 'climb_travel', start: [0, 0, 6], face: 0, ...script([
    { n: 10 }, { n: 200, f: 1 }, { n: 30, f: 1, ops: [['travel', 1]] }, { n: 60, f: 1, ops: [['travel', 0]] }, { n: 60 }]) },
];

// ---- the host and the state each frame (tests/mixed.rs builds the same, in the same order) --------------------------
const KINDS = ['mantle', 'vault', 'catch', 'corner', 'lower', 'leap', 'wallrun', 'reach'];
const EVENTS = ['move', 'hold', 'release', 'launch', 'gripLow'];
const MODES = ['Foot', 'Horse', 'Cart', 'Ship', 'Dragon'];
const ACTIONS = ['crouch', 'stand', 'mount', 'dismount', 'sink', 'unsink'];
const n_ = (x) => (x == null ? NaN : x);
const keyOf = (k) => (k == null ? -1 : k === 'world' ? 0 : k === 'deck' ? 1 : k === LIFT.key ? 2 : 3);
function stateOf(m, cam, look, bob, bobOut, fx, calls) {
  const v = [], names = [];
  const put = (name, x) => { names.push(name); v.push(typeof x === 'boolean' ? (x ? 1 : 0) : n_(x)); };
  const put3 = (name, a) => { for (let i = 0; i < 3; i++) put(`${name}${i}`, a ? a[i] : NaN); };
  put3('pos', m.pos); put3('prevPos', m._prevPos);
  put('velY', m.velY); put('fallStart', m.fallStart); put('grounded', m.grounded); put('groundedTime', m.groundedTime); put('falling', m.falling);
  put('jumping', m.jumping); put('jumped', m.jumped); put('groundKey', keyOf(m.groundKey)); put('carriedYaw', m.carriedYaw);
  put('airVelX', m._airVelX); put('airVelZ', m._airVelZ); put('speed', m.speed); put('moveSpeed', m.moveSpeed); put('running', m.isRunning);
  put('crouching', m.crouching); put('heightAction', m.heightAction == null ? -1 : ACTIONS.indexOf(m.heightAction)); put('heightTimer', m.heightTimer);
  put('stepHit', m.scanner.stepHitDistance); put('antiBump', m.antiBumpInRange); put('cancel', m.cancelMovement); put('freeze', m.freezeMotor);
  put('swimming', m.swimming); put('playerSwimming', m.isPlayerSwimming); put('water', m.waterSurfaceY); put('extWater', m.onExteriorWater);
  put('sunk', m.sunk); put('levitating', m.levitating); put('slowFalling', m.slowFalling); put('techFlight', m.techFlight);
  put('mode', MODES.indexOf(m.transportMode)); put('riding', m.riding); put('alpha', m._alpha); put('acc', m._acc);
  const cl = m.climb;
  put('classic', !!cl?.isClimbing); put('wasClimbing', !!cl?.wasClimbing); put('slipping', !!cl?.isSlipping); put('startTimer', cl?.startTimer);
  put('continueTimer', cl?.continueTimer); put3('climbWallDir', m._climbWallDir);
  put('jumpLatch', m._pkJumpLatch); put('leftWall', m._pkLeftWall); put('pkOn', m._pkOn); put3('leap', m._pkLeap?.dir); put('offEdge', m._pkOffEdge?.t);
  put('grip', m.grip); put3('climbCarried', m._climbCarried);
  const w = m._wall;
  put('wall', !!w); put('wallHang', w?.mode === 'hang'); put3('wallN', w?.normal); put('wallLip', w?.lipY); put('wallKey', w ? keyOf(w.key) : NaN);
  const mv = m._pkMove;
  put('mv', !!mv); put('mvKind', mv ? KINDS.indexOf(mv.kind) : NaN); put('mvT', mv?.t); put3('mvFrom', mv?.from); put3('mvUp', mv?.up); put3('mvTo', mv?.to);
  put('mvKey', mv ? keyOf(mv.key) : NaN);
  put('events', m.climbEvents.length);
  m.climbEvents.forEach((e, i) => {
    const p = `ev${i}`;
    put(`${p}type`, EVENTS.indexOf(e.type)); put(`${p}kind`, e.kind ? KINDS.indexOf(e.kind) : NaN); put(`${p}mode`, e.mode ? (e.mode === 'hang' ? 0 : 1) : NaN);
    for (const k of ['dur', 'rise', 'speed', 'along', 'up']) put(`${p}${k}`, e[k]);
  });
  // the camera, as the host reads it
  put('camYaw', cam.yaw); put('camPitch', cam.pitch); put('lookYaw', look.residualYaw); put('lookPitch', look.residualPitch); put('lookTurn', look.turnYaw);
  put('bobX', bobOut[0]); put('bobY', bobOut[1]); put('bobTimer', bob.timer); put3('bobOffset', m.bobOffset);
  put3('eyeAt', m.eyeAt()); put3('feetAt', m.feetAt()); put3('bodyFeet', m.bodyFeetAt()); put('bodyYaw', m.bodyYawFor(cam.yaw)); put('eyeFeetY', m._eyeFeetY);
  put('face', m.climbFacing); put('floorGap', floorGapAt(m.collider, m.bodyFeetAt()));
  put('fxPitch', fx?.pitch); put('fxRoll', fx?.roll); put3('fxEye', fx?.eye); put('fxFov', fx?.fov); put('fxYaw', fx?.yaw);
  put('calls', fnv32(calls));
  return { v, names };
}

function runTrace(trace) {
  const col = new Collider(heightAt);
  const wt = worldTris();
  col.addMesh('world', wt, idx(wt.length), IDENTITY);
  let tt = 0;
  let pose = poseAt(0);
  if (trace.deck) {
    const dt0 = deckTris();
    col.addMesh('deck', dt0, idx(dt0.length), IDENTITY, () => pose.T, () => pose.R, true);
  }
  const actions = new ActionSystem(col);
  const local = new Float32Array(LIFT.tris);
  const lift = actions.addAction('0', 'm0', { positions: local, indices: Array.from({ length: local.length / 3 }, (_, k) => k) },
    trs(...LIFT.base), { index: 0, duration: LIFT.duration * 20, rotation: { x: 0, y: 0, z: 0 },
      translation: { x: LIFT.translation[0], y: LIFT.translation[1], z: LIFT.translation[2] }, nextObject: null });
  col.removeBucket(lift.key);
  actions.objects.delete(lift.key);
  lift.key = LIFT.key;
  actions.objects.set(lift.key, lift);
  col.addMesh(lift.key, lift.cpu.positions, lift.cpu.indices, lift.matrix);

  // the host's state, and the deps the scenes build (scenes/shared.js climbingDeps, parkourDeps), logging each call
  const host = { pk: !!trace.pk, travel: false, weight: 0, ench: false, slow: false, lev: false, climb: trace.climb ?? [60, 50] };
  let calls = '';
  const roll = rng(11);
  const climbing = {
    inputs: () => ((calls += 'I'), { climbing: host.climb[0], luck: host.climb[1], khajiit: false, enhanced: false }),
    tally: () => { calls += 'Y'; },
    say: () => { calls += 'S'; },
    rolls: () => ((calls += 'R'), roll()),
  };
  const parkour = {
    enabled: () => ((calls += 'e'), host.pk),
    leap: () => ((calls += 'l'), true),
    inputs: () => ((calls += 'i'), { climbing: 45, jumping: 40, khajiit: false, enhanced: false, fatigue: 1, load: host.weight / 120 }),
    tally: () => { calls += 't'; },
    say: () => { calls += 's'; },
    hold: () => ((calls += 'h'), false),
  };
  const random = Math.random;
  Math.random = () => { throw new Error('the mixed traces draw only the classic climb\'s rolls'); };
  const m = new PlayerMotor(col, { speed: 50, running: 40, swimming: 35 }, {
    jumpBoost: () => 1.15, enhancedJumping: () => host.ench, carriedWeight: () => host.weight,
    travelling: () => ((calls += 'T'), host.travel), climbing, parkour,
  });
  for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = trace.start[i];
  const cam = { yaw: trace.face, pitch: 0, pos: [0, 0, 0] };
  const look = new LookFilter();
  const bob = new HeadBobber();
  const feel = createClimbFeelHost(() => m, cam, look);
  let bobOut = [0, 0];
  const hashes = [], vecs = [];
  const seen = new Set();
  let names = null;
  try {
    trace.frames.forEach(([dt, dyaw, dpitch, f, s, bits], k) => {
      calls = '';
      for (const [at, kind, ...v] of trace.ops) {
        if (at !== k) continue;
        if (kind === 'pk') host.pk = !!v[0];
        else if (kind === 'travel') host.travel = !!v[0];
        else if (kind === 'weight') host.weight = v[0];
        else if (kind === 'ench') host.ench = !!v[0];
        else if (kind === 'slow') host.slow = !!v[0];
        else if (kind === 'lev') host.lev = !!v[0];
        else if (kind === 'mode') m.setTransportMode(v[0]);
        else if (kind === 'go') lift.state = v[0];
        else if (kind === 'face') { cam.yaw = v[0]; cam.pitch = v[1]; look.settle(); }
        else if (kind === 'freeze') m.freezeMotor = v[0];
        else if (kind === 'tp') { m.freezeMotor = TELEPORT_FREEZE_S; m.spawn(v[0], v[1], v[2]); }
        else throw new Error(kind);
      }
      // the deck moves, and carries a body that stands on it
      tt += dt;
      if (trace.deck) {
        const was = pose;
        pose = poseAt(tt);
        col.posesMoved();
        const p = [m.pos[0], m.pos[1], m.pos[2]];
        if ((m.grounded && m.groundKey === 'deck') || ((m.onWall || m._pkMove) && k % 3 === 0)) {
          const q = carried(p, was, pose);
          m.carryBy(q[0] - p[0], q[1] - p[1], q[2] - p[2]);
          m.carryTurn(pose.a - was.a);
          cam.yaw += pose.a - was.a;
          seen.add('carried');
        }
      }
      // the scene's fields
      m.slowFalling = host.slow;
      m.levitating = host.lev;
      if (trace.water === 'pool') {
        const surf = inPool(m.pos[0], m.pos[2]) ? 0 : null;
        m.waterSurfaceY = surf;
        m.isPlayerSwimming = m.swimming = surf != null && m.pos[1] + m.height / 2 + 50 * 0.025 - 0.95 < surf;
      } else if (trace.water === 'lake') {
        m.onExteriorWater = inLake(m.pos[0], m.pos[2]);
        m.isPlayerSwimming = m.onExteriorWater || !!m.sunk;
      }
      // the frame as world.js runs it: the look, the bob, the motor, the movers, the eye, the climb's feel
      if (dyaw || dpitch) look.add(dyaw, dpitch);
      look.tick(dt, cam, { smoothing: 0.5 });
      bobOut = bob.update(dt, cam, {
        enabled: true, health: 1, paused: false, climbing: !!m.climb?.isClimbing, grounded: !!m.grounded, swimming: !!m.isPlayerSwimming,
        running: !!m.isRunning, crouching: !!m.crouching, riding: !!m.riding, levitating: !!m.levitating, velocity: m.moveSpeed || 0,
        moving: !!(m.moveForward || m.moveStrafe), out: {},
      });
      const cy = Math.cos(cam.yaw), sy = Math.sin(cam.yaw);
      m.bobOffset = [cy * bobOut[0], bobOut[1], -sy * bobOut[0]];
      m.update(dt, inputOf(f, s, bits), cam.yaw, cam.pitch);
      actions.update(dt, m);
      cam.pos = m.eyeAt();
      feel.frame(dt);
      if (m._wall) seen.add(`wall:${m._wall.mode}`);
      if (m._pkMove) seen.add(`mv:${m._pkMove.kind}`);
      if (m.climb?.isClimbing) seen.add(m.climb.isSlipping ? 'slip' : 'classic');
      if (m.grounded) seen.add(`ground:${m.groundKey}`);
      if (m.swimming) seen.add('swim');
      if (m.sunk) seen.add('sunk');
      if (m.riding) seen.add('riding');
      if (m.jumped) seen.add(m.groundedTime === 0 && m.climb?.wasClimbing ? 'jump:wasClimbing' : 'jump');
      if (m._pkLeap) seen.add('leap');
      if (m.freezeMotor > 0 && (m._pkMove || m._wall)) seen.add('frozen-held');
      const st = stateOf(m, cam, look, bob, bobOut, feel.fx, calls);
      names ??= st.names;
      hashes.push(hashOf(st.v));
      if (FULL) vecs.push({ names: st.names.length === names.length ? undefined : st.names, v: st.v.map(hex) });
    });
  } finally {
    Math.random = random;
  }
  if (FULL) full[trace.name] = { names, frames: vecs };
  let last = null;
  const rows = trace.frames.map((r) => {
    const row = [hex(r[0]), hex(r[1]), hex(r[2]), hex(r[3]), hex(r[4]), r[5]];
    const d = row.flatMap((x, i) => (last && last[i] === x ? [] : [i, x]));
    last = row;
    return d;
  });
  const ops = trace.ops.map(([at, kind, ...v]) => [at, kind, ...v.map((x) => (typeof x === 'number' ? hex(x) : x))]);
  return { name: trace.name, start: trace.start.map(hex), face: hex(trace.face), pk: !!trace.pk, deck: !!trace.deck, water: trace.water ?? null,
    climb: (trace.climb ?? [60, 50]).map(hex), ops, rows, hashes: hashes.join(''), info: `${rows.length} frames; ${[...seen].sort().join(' ')}` };
}

const full = {};
const runs = TRACES.map(runTrace);
const out = join(here, 'fixtures', 'mixed');
mkdirSync(out, { recursive: true });
const scene = { deckBase: DECK.base.map(hex), lift: { ...LIFT, tris: LIFT.tris.map(hex), base: LIFT.base.map(hex), translation: LIFT.translation.map(hex),
  rotation: LIFT.rotation.map(hex), duration: hex(LIFT.duration) } };
writeFileSync(join(out, 'mixed.json'), JSON.stringify({ scene, traces: runs.map(({ info, ...t }) => t) }));
if (FULL) {
  mkdirSync(join(here, 'fixtures', 'mixed-full'), { recursive: true });
  writeFileSync(join(here, 'fixtures', 'mixed-full', 'full.json'), JSON.stringify(full));
}
console.log(`mixed fixture: ${runs.length} traces, ${runs.reduce((n, t) => n + t.rows.length, 0)} frames`);
for (const r of runs) console.log(`  ${r.name}: ${r.info}`);
