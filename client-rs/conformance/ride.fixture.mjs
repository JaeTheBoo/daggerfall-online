// Mounts and movers, from the real JS: a PlayerMotor ridden as a horse, a cart and a tamed dragon (player/dragonRide.js
// registered on it, the hosts' levitation term set from it each frame) through scripted input; action objects
// (world/actionSystem.js addAction) rising, lowering, sliding and turning under and into the body; the late-solid gate
// (player/lateSolid.js); the hands-full carry (player/carryStep.js); the mount rig's terrain ring and look floor
// (player/mountRig.js) and the dragon's saddle rectangle (player/dragonSaddle.js). Synthetic geometry only. Every f64
// is IEEE hex; a frame's state is written as changes since the frame before. crates/dfo-motor/tests/ride.rs replays it.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { PlayerMotor, FIXED_DT, flySpeedMult, flySink, flyHold } from '../../src/player/motor.js';
import { Collider } from '../../src/player/collider.js';
import { inputOf } from '../../src/net/gsWire.js';
import { trs } from '../../src/world/mat4.js';
import { ActionSystem } from '../../src/world/actionSystem.js';
import { setCanRunOverride, setGallopGate, setRideWalk } from '../../src/systems/transport.js';
import {
  _resetDragonFlight, dragonAloft, dragonMounted, dragonCruising, onDragonFlight, setDragonCruise, setDragonWindedSource,
} from '../../src/player/dragonRide.js';
import { lateSolidsOf } from '../../src/player/lateSolid.js';
import { carryStep } from '../../src/player/carryStep.js';

const here = dirname(fileURLToPath(import.meta.url));
const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => (buf.setFloat64(0, x), buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0'));
/** The hex of a value with every NaN written as the one canonical NaN, so the sums do not hang on a NaN's payload. */
const hexC = (x) => (Number.isNaN(x) ? '7ff8000000000000' : hex(x));
const b64 = (nums) => Buffer.from(new Float64Array(nums).buffer).toString('base64');
// FNV-1a 64 over a string's UTF-8 bytes (ASCII here), as tests/ride.rs computes it.
const fnv64 = (s) => {
  let h = 0xcbf29ce484222325n;
  for (let i = 0; i < s.length; i++) h = ((h ^ BigInt(s.charCodeAt(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
  return h.toString(16).padStart(16, '0');
};
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

// ---- geometry -------------------------------------------------------------------------------------------------------
const quad = (t, a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d);
function solid(t, [x0, y0, z0], [x1, y1, z1]) {
  quad(t, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
  quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
  quad(t, [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
  quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  quad(t, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}
/** A floor of 4 m tiles at `y` over [x0, x1) x [z0, z1), leaving out the tiles `hole` names by their centre. */
function tiles(t, y, x0, x1, z0, z1, hole = () => false) {
  for (let x = x0; x < x1; x += 4) for (let z = z0; z < z1; z += 4) if (!hole(x + 2, z + 2)) quad(t, [x, y, z], [x, y, z + 4], [x + 4, y, z + 4], [x + 4, y, z]);
}
const box = (a, b) => { const t = []; solid(t, a, b); return t; };

/** A scene: static triangles and movers `{ key, tris (local), base: trs args, translation, rotation, duration }`. */
const SCENES = {
  flat: () => {
    const t = [];
    quad(t, [-600, 0, -600], [-600, 0, 600], [600, 0, 600], [600, 0, -600]);
    return { world: t, movers: [] };
  },
  yard: () => {
    const t = [];
    tiles(t, 0, -12, 12, -12, 14);
    solid(t, [-12, 0, 12], [12, 3, 12.4]); // a wall to ride into
    solid(t, [-1.5, 2.0, 6], [1.5, 3, 6.4]); // a lintel a rider does not pass under
    solid(t, [-12, 0, 6], [-1.5, 3, 6.4]);
    solid(t, [1.5, 0, 6], [12, 3, 6.4]);
    solid(t, [4, 0, -4], [6, 0.4, -2]); // a step up
    return { world: t, movers: [] };
  },
  cliff: () => {
    const t = [];
    tiles(t, 0, -30, 30, -30, 30, (x, z) => Math.abs(x) < 4 && Math.abs(z) < 4);
    solid(t, [-4, 0, -4], [4, 24, 4]);
    return { world: t, movers: [] };
  },
  lift: () => {
    const t = [];
    tiles(t, 0, -8, 8, -8, 8);
    solid(t, [-2, 4, -2], [2, 4.3, 2]); // the ceiling over the shaft
    return { world: t, movers: [{ key: 'act:0:lift', tris: box([-1, 0, -1], [1, 0.2, 1]), base: [0, 0, 0, 0, 0, 0], translation: [0, 3.5, 0], rotation: [0, 0, 0], duration: 3 }] };
  },
  crusher: () => {
    const t = [];
    tiles(t, 0, -8, 8, -8, 8);
    return { world: t, movers: [{ key: 'act:0:slab', tris: box([-1, 0, -1], [1, 0.3, 1]), base: [0, 3, 0, 0, 0, 0], translation: [0, -2.6, 0], rotation: [0, 0, 0], duration: 2 }] };
  },
  pusher: () => {
    const t = [];
    tiles(t, 0, -8, 8, -8, 8);
    solid(t, [2, 0, -2], [2.5, 3, 2]); // the wall it pushes the body into
    return { world: t, movers: [{ key: 'door:0:wall', tris: box([-0.25, 0, -1], [0.25, 2.5, 1]), base: [-2.5, 0, 0, 0, 0, 0], translation: [5, 0, 0], rotation: [0, 0, 0], duration: 2.5 }] };
  },
  turntable: () => {
    const t = [];
    tiles(t, 0, -10, 10, -10, 10);
    return { world: t, movers: [{ key: 'act:0:table', tris: box([-3, 0, -3], [3, 0.3, 3]), base: [1, 0, 0.5, 0, 15, 0], translation: [0, 0.6, 0], rotation: [0, 90, 0], duration: 4 }] };
  },
};

// ---- input ----------------------------------------------------------------------------------------------------------
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
const BIT = { run: 1, autoRun: 2, back: 4, sneak: 8, jump: 16, up: 32, down: 64, crouch: 128 };
const bitsOf = (names = '') => names.split(/\s+/).filter(Boolean).reduce((s, n) => s | BIT[n], 0);
/** Frames from segments `{ n, f, s, keys, yaw, turn, pitch, dt, ops }`; a segment's `ops` happen before its first frame. */
function script(segs, seed = 1) {
  const r = rng(seed);
  const frames = [], ops = [];
  let yaw = 0;
  for (const g of segs) {
    if (g.yaw != null) yaw = g.yaw;
    for (const op of g.ops ?? []) ops.push([frames.length, ...op]);
    for (let i = 0; i < g.n; i++) {
      const dt = g.dt === 'jitter' ? 1 / 240 + r() * (1 / 20) : (g.dt ?? FIXED_DT);
      frames.push([dt, yaw, g.pitch ?? 0, g.f ?? 0, g.s ?? 0, bitsOf(g.keys)]);
      yaw += g.turn ?? 0;
    }
  }
  return { frames, ops };
}

// The hosts' ride gates the traces may set: horse care walks the horse unless the run is asked, the gallop gate lets
// the horse run, a mod refuses the cart's run.
const GATES = {
  walk: () => setRideWalk((mode, runAsked) => mode === 'Horse' && !runAsked),
  gallop: () => setGallopGate((mode, mods) => (mode === 'Horse' ? true : null)),
  canRun: () => setCanRunOverride((mode) => (mode === 'Cart' ? false : null)),
};
const clearGates = () => { setRideWalk(null); setGallopGate(null); setCanRunOverride(null); };

const TRACES = [
  { name: 'horse_flat', scene: 'flat', start: [0, 0, 0], ...script([
    { n: 10 }, { n: 4, ops: [['mode', 'Horse']] }, { n: 60, f: 1 }, { n: 60, f: 1, keys: 'run' }, { n: 30, f: 1, s: 1, turn: 0.02 },
    { n: 3, f: 1, keys: 'jump' }, { n: 60, f: 1 }, { n: 2, keys: 'crouch' }, { n: 20, f: -1, keys: 'sneak' },
    { n: 30, f: 1, ops: [['scale', 1.6]] }, { n: 30, f: 1, keys: 'run', ops: [['scale', -2]] }, { n: 20, f: 1, ops: [['scale', NaN]] },
    { n: 30, f: 1, ops: [['mode', 'Foot']] }, { n: 30, f: 1, keys: 'run' }]) },
  { name: 'horse_gates', scene: 'flat', start: [5, 0, -3], ...script([
    { n: 5, ops: [['gates', 'walk gallop canRun'], ['mode', 'Horse']] }, { n: 60, f: 1 }, { n: 60, f: 1, keys: 'run' }, { n: 20 },
    { n: 40, f: 1, s: -1, keys: 'sneak' }, { n: 5, ops: [['mode', 'Cart']] }, { n: 60, f: 1, keys: 'run' }, { n: 10, keys: 'jump' },
    { n: 40, f: 1 }, { n: 4, ops: [['mode', 'Ship']] }, { n: 40, f: 1, keys: 'run' }, { n: 4, ops: [['mode', 'Horse']] },
    { n: 60, f: 1, turn: 0.04, dt: 'jitter' }]) },
  { name: 'cart_yard', scene: 'yard', start: [0, 0, -6], ...script([
    { n: 5, ops: [['mode', 'Cart']] }, { n: 90, f: 1, yaw: 0 }, { n: 40, f: -1 }, { n: 4, ops: [['mode', 'Horse']] },
    { n: 90, f: 1, keys: 'run' }, { n: 30, f: 1, yaw: 0.9 }, { n: 60, f: 1, yaw: 1.3, keys: 'run jump' }, { n: 20, ops: [['mode', 'Foot']] },
    { n: 60, f: 1, yaw: 0 }]) },
  { name: 'horse_crouched', scene: 'yard', start: [-3, 0, -3], ...script([
    { n: 3, keys: 'crouch' }, { n: 2, ops: [['mode', 'Horse']] }, { n: 40, f: 1 }, { n: 3, ops: [['mode', 'Foot']], keys: 'crouch' },
    { n: 40, f: 1 }, { n: 40, f: 1, yaw: 0.8, keys: 'run' }]) },
  { name: 'dragon_takeoff', scene: 'flat', start: [0, 0, 0], ...script([
    { n: 10, ops: [['mode', 'Dragon']] }, { n: 40, f: 1 }, { n: 30, keys: 'jump' }, { n: 60, f: 1, pitch: 0.4 }, { n: 40, f: 1, keys: 'up' },
    { n: 60, f: 1, pitch: -0.7, turn: 0.03 }, { n: 80, keys: 'down' }, { n: 30, f: 1 }, { n: 30, keys: 'jump', ops: [['winded', true]] },
    { n: 10, ops: [['winded', false]] }, { n: 30, keys: 'jump' }, { n: 20, ops: [['winded', true]] }, { n: 150, f: 1 },
    { n: 20, ops: [['winded', false]] }]) },
  { name: 'dragon_cruise', scene: 'flat', start: [3, 0, 3], ...script([
    { n: 10, ops: [['mode', 'Dragon']] }, { n: 5, ops: [['cruise', true]] }, { n: 150, f: 1, dt: 1 / 30 }, { n: 60, f: 1, ops: [['water', -5]] },
    { n: 10, ops: [['cruise', false]] }, { n: 200, f: 1, dt: 1 / 30 }, { n: 20, ops: [['cruise', true]] }, { n: 60, f: 1, dt: 1 / 30 },
    { n: 30, ops: [['winded', true]] }, { n: 30, ops: [['winded', false], ['water', null]] }]) },
  { name: 'dragon_catch', scene: 'cliff', start: [0, 24, 0], ...script([
    { n: 10, ops: [['mode', 'Dragon']] }, { n: 120, f: 1, yaw: 0.2 }, { n: 60, f: 1 }, { n: 4, ops: [['mode', 'Foot']] }, { n: 200, f: 1 },
    { n: 10, ops: [['mode', 'Dragon']] }, { n: 40, keys: 'jump' }, { n: 60, f: 1, pitch: 0.5 }, { n: 4, ops: [['mode', 'Horse']] },
    { n: 200, f: 1 }]) },
  { name: 'dragon_jitter', scene: 'cliff', start: [8, 0, 8], ...script([
    { n: 5, ops: [['mode', 'Dragon']] }, { n: 40, keys: 'jump', dt: 'jitter' }, { n: 80, f: 1, s: 0.5, pitch: 0.3, turn: 0.05, dt: 'jitter' },
    { n: 40, f: 1, keys: 'run', dt: 0.25 }, { n: 60, keys: 'down', dt: 'jitter' }, { n: 80, f: 1, dt: 'jitter' }], 5) },
  { name: 'carried', scene: 'yard', start: [0, 0, 0], ...script([
    { n: 20, f: 1, ops: [['carryBy', [0.3, 0.1, -0.2]]] }, { n: 5, ops: [['carryTurn', 0.25]] }, { n: 10, ops: [['carryTurn', NaN]] },
    { n: 3, keys: 'jump' }, { n: 10, ops: [['carryBy', [0, 0.5, 0]]] }, { n: 30, ops: [['pin', [2, 1, 2]]] }, { n: 20, f: 1, ops: [['mode', 'Horse']] },
    { n: 10, ops: [['carryBy', [-1, 0, 1]], ['carryTurn', -1.5]] }, { n: 30, f: 1 }]) },
  // movers: `go` starts a tween forward or back
  { name: 'lift_ride', scene: 'lift', start: [0, 0.2, 0], ...script([
    { n: 30 }, { n: 300, ops: [['go', 'act:0:lift', 'forward']] }, { n: 60, f: 1, yaw: 0 }, { n: 200 }, { n: 20, f: -1 },
    { n: 260, ops: [['go', 'act:0:lift', 'reverse']] }]) },
  { name: 'lift_horse', scene: 'lift', start: [0.3, 0.2, -0.2], ...script([
    { n: 10, ops: [['mode', 'Horse']] }, { n: 250, ops: [['go', 'act:0:lift', 'forward']] }, { n: 40, f: 1, yaw: Math.PI }, { n: 200 },
    { n: 200, f: -1, ops: [['go', 'act:0:lift', 'reverse']], dt: 'jitter' }]) },
  { name: 'lift_jump', scene: 'lift', start: [0, 0.2, 0], ...script([
    { n: 10 }, { n: 60, ops: [['go', 'act:0:lift', 'forward']] }, { n: 20, keys: 'jump' }, { n: 60 }, { n: 120, f: 1, s: 1, turn: 0.1, dt: 'jitter' }], 9) },
  { name: 'crusher', scene: 'crusher', start: [0.2, 0, 0.1], ...script([
    { n: 20 }, { n: 200, ops: [['go', 'act:0:slab', 'forward']] }, { n: 3, keys: 'crouch' }, { n: 60 }, { n: 80, f: 1, yaw: 0.4 }, { n: 100 },
    { n: 120, f: -1, ops: [['go', 'act:0:slab', 'reverse']] }]) },
  { name: 'pusher', scene: 'pusher', start: [0, 0, 0], ...script([
    { n: 10 }, { n: 240, ops: [['go', 'door:0:wall', 'forward']] }, { n: 60, s: 1, yaw: 0 }, { n: 120 }, { n: 60, f: 1, yaw: Math.PI / 2 },
    { n: 200, ops: [['go', 'door:0:wall', 'reverse']] }]) },
  { name: 'turntable', scene: 'turntable', start: [3, 0.3, 0.5], ...script([
    { n: 10 }, { n: 300, ops: [['go', 'act:0:table', 'forward']] }, { n: 60, f: 0.5, turn: 0.02 }, { n: 280, ops: [['go', 'act:0:table', 'reverse']], dt: 'jitter' },
    { n: 60, f: 1, keys: 'run' }], 4) },
];

// ---- the record -----------------------------------------------------------------------------------------------------
const F64 = ['pos0', 'pos1', 'pos2', 'prev0', 'prev1', 'prev2', 'velY', 'groundedTime', 'fallStart', 'landedFallDistance', 'airVelX',
  'airVelZ', 'speed', 'moveSpeed', 'heightTimer', 'heightTimerMax', 'acc', 'alpha', 'odoH', 'odoV', 'travel0', 'travel1', 'travel2',
  'stepHitDistance', 'eyeLevel', 'height', 'carriedYaw', 'flyMult', 'flySink', 'flyHold'];
const BOOLS = ['grounded', 'jumping', 'falling', 'cancelMovement', 'isRunning', 'isSneaking', 'crouching', 'runMode',
  'movingLessThanHalfSpeed', 'standing', 'antiBumpInRange', 'jumped', 'rideWalking', 'levitating', 'riding', 'dragonAloft',
  'dragonMounted', 'dragonCruising'];
const HEIGHT_ACTIONS = { crouch: 1, stand: 2, mount: 3, dismount: 4 };

function stateOf(m, movers) {
  const hold = flyHold();
  const f = [m.pos[0], m.pos[1], m.pos[2], m._prevPos[0], m._prevPos[1], m._prevPos[2], m.velY, m.groundedTime, m.fallStart,
    m.landedFallDistance, m._airVelX, m._airVelZ, m.speed, m.moveSpeed, m.heightTimer, m.heightTimerMax ?? 0.1, m._acc ?? 0, m._alpha,
    m.odometer.h, m.odometer.v, m.travel[0], m.travel[1], m.travel[2], m.scanner.stepHitDistance, m._eyeLevel(), m.height,
    m.carriedYaw, flySpeedMult(), flySink(), hold == null ? NaN : hold];
  for (const o of movers) f.push(o.t, matrixHash(o.matrix));
  const flags = [m.grounded, m.jumping, m.falling, m.cancelMovement, m.isRunning, m.isSneaking, m.crouching, m._runMode,
    m.movingLessThanHalfSpeed, m.standing, m.antiBumpInRange, m.jumped, m.rideWalking, m.levitating, m.riding, dragonAloft(),
    dragonMounted(), dragonCruising()];
  for (const o of movers) flags.push(o.state === 'forward' || o.state === 'reverse');
  if (m.heightAction != null && !HEIGHT_ACTIONS[m.heightAction]) throw new Error(`height action ${m.heightAction}`);
  return { f, b: flags.reduce((s, v, i) => s | (v ? 2 ** i : 0), 0), h: HEIGHT_ACTIONS[m.heightAction] ?? 0, g: m.groundKey ?? null };
}

/** A pose's 16 singles folded to one number (FNV-1a 32 over their bits), so a frame records one field for it. */
const f32 = new Float32Array(1), u32 = new Uint32Array(f32.buffer);
function matrixHash(m) {
  let h = 0x811c9dc5;
  for (let i = 0; i < 16; i++) {
    f32[0] = m[i];
    h = Math.imul(h ^ u32[0], 0x01000193) >>> 0;
  }
  return h;
}

let stepsRun = 0;
function run(trace) {
  const scene = SCENES[trace.scene]();
  const collider = new Collider();
  collider.addMesh('world', scene.world, scene.world.map((_, i) => i).slice(0, scene.world.length / 3), IDENTITY);
  const actions = new ActionSystem(collider);
  const movers = scene.movers.map((d, i) => {
    const local = new Float32Array(d.tris);
    const o = actions.addAction('0', `m${i}`, { positions: local, indices: Array.from({ length: local.length / 3 }, (_, k) => k) },
      trs(...d.base), { index: 0, duration: d.duration * 20, rotation: { x: d.rotation[0], y: d.rotation[1], z: d.rotation[2] },
        translation: { x: d.translation[0], y: d.translation[1], z: d.translation[2] }, nextObject: null });
    // addAction keys it by its namespace and place: the scene's own key is kept, the bucket moved under it
    collider.removeBucket(o.key);
    actions.objects.delete(o.key);
    o.key = d.key;
    actions.objects.set(o.key, o);
    collider.addMesh(o.key, o.cpu.positions, o.cpu.indices, o.matrix);
    return o;
  });
  _resetDragonFlight();
  const heard = [];
  onDragonFlight((what) => heard.push(what));
  let winded = false;
  setDragonWindedSource(() => winded);
  clearGates();
  const m = new PlayerMotor(collider, { speed: 55, running: 40, swimming: 30 });
  for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = trace.start[i];
  const step = m._step.bind(m);
  m._step = (...a) => (stepsRun++, step(...a));
  const frames = [], states = [], ops = [], events = [];
  let sums = '';
  let was = null, lastRow = null;
  for (const [i, [dt, yaw, pitch, f, s, bits]] of trace.frames.entries()) {
    for (const [at, kind, v, w] of trace.ops) {
      if (at !== i) continue;
      if (kind === 'mode') m.setTransportMode(v);
      else if (kind === 'scale') m.rideSpeedScale = v;
      else if (kind === 'gates') for (const g of v.split(' ')) GATES[g]();
      else if (kind === 'cruise') setDragonCruise(v);
      else if (kind === 'winded') winded = v;
      else if (kind === 'water') m.waterSurfaceY = v;
      else if (kind === 'carryBy') m.carryBy(v[0], v[1], v[2]);
      else if (kind === 'carryTurn') m.carryTurn(v);
      else if (kind === 'pin') m.pinFeet(v[0], v[1], v[2]);
      else if (kind === 'go') actions.objects.get(v).state = w;
      else throw new Error(kind);
      ops.push([at, kind, typeof v === 'number' ? hex(v) : Array.isArray(v) ? v.map(hex) : v, w ?? null]);
    }
    heard.length = 0;
    m.levitating = dragonAloft();
    m.update(dt, inputOf(f, s, bits), yaw, pitch);
    actions.update(dt, m);
    const row = [hex(dt), hex(yaw), hex(pitch), hex(f), hex(s), bits];
    frames.push(row.flatMap((v, k) => (lastRow && lastRow[k] === v ? [] : [k, v])));
    lastRow = row;
    const now = stateOf(m, movers);
    // a change is `field:hex:number`, the number to 4 digits for a reader; the hex is the value
    const c = [];
    now.f.forEach((v, k) => { if (!was || hex(was.f[k]) !== hex(v)) c.push(`${k}:${hex(v)}:${Number.isFinite(v) ? Number(v.toPrecision(4)) : String(v)}`); });
    const st = { c: c.join(' ') };
    if (!was || was.b !== now.b) st.b = now.b;
    if (!was || was.h !== now.h) st.h = now.h;
    if (!was || was.g !== now.g) st.g = now.g;
    if (heard.length) events.push([i, heard.slice()]);
    states.push(st);
    sums += fnv64(`${now.f.map(hexC).join(',')}|${now.b}|${now.h}|${now.g ?? ''}`);
    was = now;
  }
  clearGates();
  setDragonWindedSource(null);
  onDragonFlight(null);
  return { name: trace.name, scene: trace.scene, start: trace.start.map(hex), ops, frames, sums, events, states };
}

const motorScenes = Object.fromEntries(Object.keys(SCENES).map((k) => {
  const s = SCENES[k]();
  return [k, { world: b64(s.world), movers: s.movers.map((d) => ({ ...d, tris: b64(d.tris), base: d.base.map(hex),
    translation: d.translation.map(hex), rotation: d.rotation.map(hex), duration: hex(d.duration) })) }];
}));
const traces = TRACES.map(run);

// ---- the late-solid gate --------------------------------------------------------------------------------------------
/** Ops on one collider's gate: each records its answer, the gate's size and withheld keys, which keys stand, and the
 *  collider's bounds and a few insideSolid probes. A box is [min, max] local, stood by trs(...m). */
const LATE_KEYS = ['floor', 'decor:1', 'decor:2', 'decor:2:a', 'pix', 'pix:b', 'rock'];
const LATE_PROBES = [[0, 0.5, 0], [0, 1.5, 0], [3, 0.5, 3], [10, 1, 10], [-4, 0.4, 2]];
const B = (pos, height) => ({ pos, height });
const LATE_OPS = [
  ['add', 'decor:1', [[-0.5, 0, -0.5], [0.5, 0.8, 0.5]], [0, 0, 0, 0, 0, 0], B([0, 0, 0], 1.8)],
  ['add', 'decor:1', [[-0.5, 0, -0.5], [0.5, 0.8, 0.5]], [3, 0, 3, 0, 30, 0], B([0, 0, 0], 1.8)],
  ['add', 'decor:2', [[-1, 2.2, -1], [1, 2.6, 1]], [0, 0, 0, 0, 0, 0], B([0, 0, 0], 1.8)], // over the head: open beneath
  ['add', 'decor:2', [[0.3, 0, -1], [1, 1, 1]], [0, 0, 0, 0, 0, 0], B([0, 0, 0], 1.8)], // its face inside the capsule
  ['add', 'decor:2', [[0.35, 0, -1], [1, 1, 1]], [0, 0, 0, 0, 0, 0], B([0, 0, 0], 1.8)], // a face at the radius: leaned on
  ['add', 'decor:2:a', [[-3, -1, -3], [3, 4, 3]], [0, 0, 0, 0, 0, 0], B([0, 0, 0], 0.9)], // deep in a big piece: no face near
  ['add', 'rock', [[-2, 0, -2], [2, 1, 2]], [0, 0, 0, 0, 0, 0], 'guard'], // the guard names none yet
  ['settle', null],
  ['settle', B([0.1, 0, 0.1], 1.8)],
  ['add', 'rock', [[-2, 0, -2], [2, 1, 2]], [0, 0, 0, 0, 45, 0], 'guard'],
  ['add', 'pix', [[-1, 0, -1], [1, 2, 1]], [1, 0, 0, 0, 0, 0], 'guard'],
  ['add', 'pix', [[-1, 0, -1], [1, 2, 1]], [12, 0, 12, 0, 0, 0], null],
  ['add', 'pix:b', [[-1, 0, -1], [1, 2, 1]], [-1, 0, 0, 0, 0, 0], 'guard'],
  ['rename', 'pix', 'pixel'],
  ['settle', B([0, 5, 0], 1.8)],
  ['settle', B([0, 0, 0], 2.6)],
  ['settle', B([20, 0, 20], 1.8)],
  ['add', 'decor:1', [[-0.5, 0, -0.5], [0.5, 0.8, 0.5]], [20, 0, 20, 0, 0, 0], 'guard'],
  ['replace', 'decor:1', [[-0.5, 0, -0.5], [0.5, 0.8, 0.5]], [20.2, 0, 20, 0, 0, 0]],
  ['replace', 'decor:2', [[-0.5, 0, -0.5], [0.5, 0.8, 0.5]], [5, 0, 5, 0, 0, 0]],
  ['settle', B([20, 3, 20], 1.8)],
  ['add', 'rock', [[-2, 0, -2], [2, 1, 2]], [20, 0, 18, 0, 0, 0], 'guard'],
  ['remove', 'rock'],
  ['add', 'rock', [[-2, 0, -2], [2, 1, 2]], [20, 0, 18, 0, 0, 0], 'guard'],
  ['settle', B([0, 0, -9], 1.8)],
  ['remove', 'decor:2'],
];
function late() {
  const c = new Collider();
  const floor = []; tiles(floor, 0, -12, 12, -12, 12);
  c.addMesh('floor', floor, Array.from({ length: floor.length / 3 }, (_, i) => i), IDENTITY);
  const gate = lateSolidsOf(c);
  const out = [];
  const bodyHex = (b) => (b == null || typeof b === 'string' ? b : { pos: b.pos.map(hex), height: hex(b.height) });
  for (const [kind, key, boxOr, m, body] of LATE_OPS) {
    let r = null;
    let tris = null;
    if (kind === 'add' || kind === 'replace') {
      tris = box(...boxOr);
      const idx = Array.from({ length: tris.length / 3 }, (_, i) => i);
      const mat = trs(...m);
      if (kind === 'add') r = gate.add(key, tris, idx, mat, body === 'guard' ? {} : { body });
      else gate.replace(key, tris, idx, mat);
    } else if (kind === 'settle') r = gate.settle(key);
    else if (kind === 'remove') gate.remove(key);
    else if (kind === 'rename') gate.rename(key, boxOr);
    const b = c.bounds();
    out.push({ op: [kind, key, kind === 'rename' ? boxOr : boxOr && boxOr.map((p) => p.map(hex)), m ? m.map(hex) : null,
      kind === 'settle' ? bodyHex(key) : bodyHex(body)], r, size: gate.size(),
      withheld: LATE_KEYS.concat(['pixel', 'pixel:b']).filter((k) => gate.withheld(k)), stands: LATE_KEYS.concat(['pixel', 'pixel:b']).filter((k) => c._buckets.has(k)),
      bounds: b ? [...b.min, ...b.max].map(hex) : null, inside: LATE_PROBES.map((p) => c.insideSolid(p)) });
  }
  return out;
}

// ---- the carry ------------------------------------------------------------------------------------------------------
function carry() {
  const out = [];
  for (const carrying of [true, false])
    for (const sheathed of [true, false, undefined])
      for (const forced of [true, false])
        for (const ago of [0, 1499.5, 1500, 4000])
          for (const drop of [true, false]) {
            let asked = 0;
            const r = carryStep({ carrying, sheathed, forced, letGoAt: 1000 }, 1000 + ago, () => (asked++, drop));
            out.push({ st: [carrying, sheathed ?? null, forced, hex(1000 + ago), drop], r: [r.forced, r.letGoAt == null ? null : hex(r.letGoAt), !!r.sheathe, r.say ?? null, asked] });
          }
  return out;
}

// ---- the mount rig's numbers and the saddle -------------------------------------------------------------------------
const { createMountRig, setRideBar } = await import('../../src/player/mountRig.js');
const { pitchFloor } = await import('../../src/player/lookFilter.js');
const { createDragonSaddle } = await import('../../src/player/dragonSaddle.js');

async function rig() {
  let draws = [];
  const renderer = { drawScreenQuad: (_t, r) => draws.push({ ...r }), uploadTexture: () => 1, evictTexture() {} };
  const audio = { playOneShot() {}, setLoop() {} };
  const player = { transportMode: 'Foot', standing: false, grounded: true, pos: new Float32Array([0, 0, 0]), isRunning: false,
    movingLessThanHalfSpeed: false, setTransportMode(mode) { this.transportMode = mode; } };
  let pitch = 0, yaw = 0, paused = false, enhanced = { softenFollow: 0 }, ground = (x, z) => Math.sin(x * 0.7) * 2 + z * 0.15;
  const asks = [];
  const canvas = { width: 1280, height: 800 };
  const r = createMountRig({ renderer, canvas, fetchBytes: async () => { throw new Error('no art in the fixture'); }, palette: null, audio,
    player, playerEntity: { items: [] }, showOverlay() {}, paused: () => paused, lookPitch: () => pitch, lookYaw: () => yaw,
    groundHeightAt: (x, z) => { const h = ground(x, z); asks.push([x, z, h]); return h; }, enhancedRiding: () => enhanced });
  const mounts = [];
  for (const [mode, bar] of [['Horse', null], ['Dragon', null], ['Cart', null], ['Foot', null], ['Horse', 'flagged'], ['Foot', 'flagged'], ['Ship', 'flagged']]) {
    setRideBar(bar ? () => bar : null, () => {});
    const before = player.transportMode;
    r.setMode(mode);
    mounts.push([mode, bar != null, before, player.transportMode]);
  }
  setRideBar(null);
  r.setMode('Horse');
  r._setArt({ width: 320, height: 80, frames: [1, 2, 3, 4] });
  const frames = [];
  const rand = rng(21);
  for (let i = 0; i < 160; i++) {
    if (i === 30) enhanced = { softenFollow: 3.5 };
    if (i === 50) paused = true;
    if (i === 55) paused = false;
    if (i === 70) enhanced = { softenFollow: 1, terrainFollowing: false };
    if (i === 80) enhanced = { softenFollow: 0 };
    if (i === 90) ground = (x, z) => (x > 6 ? NaN : x * 0.4 - z * 0.2);
    if (i === 110) r.setMode('Cart'), r._setArt({ width: 320, height: 80, frames: [1, 2, 3, 4] });
    if (i === 130) enhanced = null;
    if (i === 140) enhanced = { softenFollow: 0.5 };
    if (i === 150) r.setMode('Foot');
    player.pos[0] += 0.13 + rand() * 0.1;
    player.pos[2] += rand() * 0.2 - 0.05;
    yaw += rand() * 0.2 - 0.08;
    pitch = Math.sin(i * 0.1) * 0.6;
    draws = [];
    asks.length = 0;
    r.frame(1 / 60);
    frames.push({ mode: player.transportMode, paused, enhanced: enhanced && { soften: hex(enhanced.softenFollow ?? 0), following: enhanced.terrainFollowing !== false },
      pos: [hex(player.pos[0]), hex(player.pos[2])], yaw: hex(yaw), pitch: hex(pitch), asks: asks.map((a) => a.map(hex)),
      drew: draws.length > 0, y: draws.length ? hex(draws[0].y) : null, angle: hex(r.terrainAngle()), floor: hex(pitchFloor()) });
  }
  return { canvas: [canvas.width, canvas.height], art: [320, 80], mounts, frames };
}

async function saddles() {
  const out = [];
  for (const [cw, ch, pw, ph] of [[1280, 800, 320, 90], [1920, 1080, 640, 157], [801, 601, 333, 77], [640, 400, 1, 3]]) {
    const draws = [];
    const s = createDragonSaddle({ renderer: { drawScreenQuad: (_t, r) => draws.push(r), uploadTexture: () => 1 },
      load: async () => ({ width: pw, height: ph }), look: () => 0 });
    s.draw({ width: cw, height: ch });
    await new Promise((res) => setTimeout(res, 0));
    s.draw({ width: cw, height: ch });
    const r = draws.at(-1);
    out.push({ in: [cw, ch, pw, ph], rect: [r.x, r.y, r.w, r.h].map(hex) });
  }
  return out;
}

// the rig asks the mount's art of fetchBytes, which has none here: its warning, said after a load fails, is held back
const warn = console.warn;
console.warn = () => {};
const rigOut = await rig();
const saddleOut = await saddles();
await new Promise((res) => setTimeout(res, 0));
console.warn = warn;
const out = join(here, 'fixtures', 'ride');
mkdirSync(out, { recursive: true });
// Committed: each frame's state as one FNV-1a 64 sum over its fields' hex. Not committed (fixtures/ride-full/, too big
// for git): every field's change, frame by frame, which tests/ride.rs reads when present to name the field that parts.
writeFileSync(join(out, 'motor.json'), JSON.stringify({ fields: F64, bools: BOOLS, scenes: motorScenes, traces: traces.map(({ states, ...t }) => t) }));
mkdirSync(join(here, 'fixtures', 'ride-full'), { recursive: true });
writeFileSync(join(here, 'fixtures', 'ride-full', 'states.json'), JSON.stringify(Object.fromEntries(traces.map((t) => [t.name, t.states]))));
writeFileSync(join(out, 'parts.json'), JSON.stringify({ late: late(), carry: carry(), rig: rigOut, saddles: saddleOut }));
const frames = traces.reduce((n, t) => n + t.frames.length, 0);
console.log(`ride fixture: ${traces.length} traces, ${frames} frames, ${stepsRun} physics steps`);
