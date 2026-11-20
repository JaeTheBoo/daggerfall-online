// The player motor as the game server replays it (game-server/src/shadow.js), on a collider built as places.js
// colliderOfPlace builds one, driven through scripted input with the water set before each update. Each frame records
// the motor's whole state; crates/dfo-motor/tests/motor.rs must land on the same bits. Scenes: synthetic geometry and,
// with ARENA2 at ARENA2_PATH, a real dungeon block and interior. Geometry is base64 little-endian doubles. A frame's
// input [dt, yaw, pitch, forward, strafe, bits, water] is written as changes since the frame before; its state as one
// FNV-1a 64 digest (stateDigest), all of a trace's digests as base64 little-endian u64s. MOTOR_FIXTURE_FULL=1 also
// writes the states to the git-ignored fixtures/motor-full/ (a soak's to <dir>/full.json), where the test names the
// first field that differs.
import { mkdirSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { PlayerMotor, FIXED_DT } from '../../src/player/motor.js';
import { inputOf, IN_DT_MAX } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const here = dirname(fileURLToPath(import.meta.url));
// FNV-1a 64 over a file's UTF-8 bytes (the JSON is ASCII), as tests/motor.rs checks it.
const fnv64 = (s) => {
  let h = 0xcbf29ce484222325n;
  for (let i = 0; i < s.length; i++) h = ((h ^ BigInt(s.charCodeAt(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
  return h.toString(16).padStart(16, '0');
};
const ARENA2 = process.env.ARENA2_PATH ?? '/home/claude/dfdata/arena2';
const FULL = !!process.env.MOTOR_FIXTURE_FULL;

const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => (buf.setFloat64(0, x), buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0'));
const b64 = (nums) => Buffer.from(new Float64Array(nums).buffer).toString('base64');

// ---- geometry -------------------------------------------------------------------------------------------------------
const quad = (t, a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d);
/** A solid box's six faces. */
function solid(t, [x0, y0, z0], [x1, y1, z1]) {
  quad(t, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]); // top
  quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]); // bottom
  quad(t, [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
  quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  quad(t, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}
/** A floor of 2 m tiles at `y` over [x0, x1) x [z0, z1), leaving out what `hole` says. */
function tiles(t, y, x0, x1, z0, z1, hole = () => false) {
  for (let x = x0; x < x1; x += 2) for (let z = z0; z < z1; z += 2) if (!hole(x + 1, z + 1)) quad(t, [x, y, z], [x, y, z + 2], [x + 2, y, z + 2], [x + 2, y, z]);
}

const synth = {
  // one quad 200 m a side: its two triangles are wide (the bucket's tree), not filed in cells
  flat: () => {
    const t = [];
    quad(t, [-100, 0, -100], [-100, 0, 100], [100, 0, 100], [100, 0, -100]);
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
  room: () => {
    const t = [];
    tiles(t, 0, -6, 6, -6, 10);
    quad(t, [-6, 3, -6], [6, 3, -6], [6, 3, 10], [-6, 3, 10]); // ceiling
    solid(t, [-6.2, 0, -6], [-6, 3, 10]);
    solid(t, [6, 0, -6], [6.2, 3, 10]);
    solid(t, [-6, 0, -6.2], [6, 3, -6]);
    solid(t, [-6, 0, 10], [6, 3, 10.2]);
    solid(t, [2, 0, 0], [3, 3, 1]); // a pillar
    solid(t, [-6, 0, 3], [-1, 3, 3.3]); // the dividing wall, a doorway at -1..1 with a lintel 1.75 up
    solid(t, [1, 0, 3], [6, 3, 3.3]);
    solid(t, [-1, 1.75, 3], [1, 3, 3.3]);
    solid(t, [-5, 1.1, 6], [-2, 1.3, 9]); // a low shelf to crouch under
    const crate = [];
    solid(crate, [3, 0, 6], [4, 0.8, 7]); // a door-like key: no head dip on it
    return { buckets: [{ key: 'dungeon', tris: t }, { key: 'act:0:1', tris: crate }] };
  },
  stairs: () => {
    const t = [];
    tiles(t, 0, -10, 10, -10, 12);
    for (let i = 0; i < 8; i++) solid(t, [-2, 0, 2 + 0.4 * i], [2, 0.25 * (i + 1), 2 + 0.4 * (i + 1)]);
    solid(t, [-2, 0, 5.2], [2, 2, 9]); // the landing
    solid(t, [-6, 0, -1], [-4, 0.6, 1]); // a block too tall to step
    solid(t, [4, 0, -1], [6, 0.45, 1]); // and one just low enough
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
  ramp: () => {
    const t = [];
    tiles(t, 0, -10, 10, -10, 12);
    const h = Math.tan(Math.PI / 6) * 6;
    quad(t, [-2, 0, 2], [-2, h, 8], [2, h, 8], [2, 0, 2]); // 30 degrees
    solid(t, [-2, 0, 8], [2, h, 11]);
    quad(t, [-7, 0, 2], [-7, 3.7, 3], [-5, 3.7, 3], [-5, 0, 2]); // 75 degrees
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
  pit: () => {
    const t = [];
    tiles(t, 0, -12, 12, -12, 12);
    solid(t, [-3, 0, -3], [3, 5, 3]);
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
  pool: () => {
    const t = [];
    const inPool = (x, z) => Math.abs(x) < 4 && Math.abs(z) < 4;
    tiles(t, 0, -10, 10, -10, 10, inPool);
    tiles(t, -3, -4, 4, -4, 4);
    quad(t, [-4, -3, -4], [-4, 0, -4], [4, 0, -4], [4, -3, -4]);
    quad(t, [-4, -3, 4], [4, -3, 4], [4, 0, 4], [-4, 0, 4]);
    quad(t, [-4, -3, -4], [-4, -3, 4], [-4, 0, 4], [-4, 0, -4]);
    quad(t, [4, -3, -4], [4, 0, -4], [4, 0, 4], [4, -3, 4]);
    solid(t, [3, -3, -1], [4, -1.6, 1]); // a ledge to climb out by
    return { buckets: [{ key: 'dungeon', tris: t }], water: (x, z) => (inPool(x, z) ? -0.5 : null) };
  },
  ceil: () => {
    const t = [];
    tiles(t, 0, -6, 6, -6, 6);
    tiles(t, 2.1, -6, 6, -6, 6);
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
};

/** The static buckets of a real level, cut to the triangles near `centre` (`half` m each way in X and Z). */
function cut(level, centre, half) {
  const buckets = [];
  for (const b of level.collider._buckets.values()) {
    if (b.moves || b.r) continue;
    const tris = [];
    for (const tri of b.tris) {
      const xs = tri.map((v) => v[0]), zs = tri.map((v) => v[2]);
      if (Math.max(...xs) < centre[0] - half || Math.min(...xs) > centre[0] + half || Math.max(...zs) < centre[2] - half || Math.min(...zs) > centre[2] + half) continue;
      for (const v of tri) tris.push(v[0], v[1], v[2]);
    }
    if (tris.length) buckets.push({ key: b.key, tris });
  }
  return buckets;
}

async function realScenes() {
  if (!existsSync(join(ARENA2, 'BLOCKS.BSA'))) {
    console.log(`motor fixture: no ARENA2 at ${ARENA2}; real scenes left out`);
    return {};
  }
  const { createLevelSource } = await import('../../game-server/src/levels.js');
  const levelOf = createLevelSource(ARENA2);
  const scenes = {};
  const dungeon = await levelOf('dungeon:m187853213');
  const s = dungeon.dungeon.startMarker;
  const start = [s.x, s.y, s.z];
  const waterAt = dungeon.waterSurfaceYAt;
  scenes.dungeon = { buckets: cut(dungeon, start, 12), start, water: (x, z) => waterAt(x, z) };
  const interior = await levelOf('interior:m233992630.267');
  const enter = Array.from(interior.enter[0]);
  scenes.interior = { buckets: cut(interior, enter, 14), start: enter };
  return scenes;
}

// ---- input scripts --------------------------------------------------------------------------------------------------
/** xorshift128 on 32-bit words, for jittered frame times. */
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

/** Frames from segments `{ n, f, s, keys, yaw, turn, pitch, dt }`: `turn` is added to the yaw each frame, `dt` a
 *  number or 'jitter'. The frame times pass the wire's own clamp (gsWire.js readInputBatch). */
function script(segs, seed = 1) {
  const r = rng(seed);
  const frames = [];
  let yaw = 0;
  for (const g of segs) {
    if (g.yaw != null) yaw = g.yaw;
    for (let i = 0; i < g.n; i++) {
      const dt = g.dt === 'jitter' ? 1 / 240 + r() * (1 / 20) : (g.dt ?? FIXED_DT);
      const f = Math.min(1, Math.max(-1, g.f ?? 0)), s = Math.min(1, Math.max(-1, g.s ?? 0));
      frames.push([Math.min(dt, IN_DT_MAX), yaw, g.pitch ?? 0, f, s, bitsOf(g.keys)]);
      yaw += g.turn ?? 0;
    }
  }
  return frames;
}

const STATS = { speed: 50, running: 30, swimming: 30 };
const TRACES = [
  { name: 'flat_walk', scene: 'flat', start: [0, 0, 0], frames: script([
    { n: 20 }, { n: 60, f: 1 }, { n: 40, s: 1 }, { n: 40, f: 1, s: -1 }, { n: 40, f: -1 }, { n: 60, f: 1, turn: 0.05 },
    { n: 30, f: 0.37, s: -0.81, yaw: 2.5 }, { n: 20 }]) },
  { name: 'flat_keys', scene: 'flat', start: [3, 0.4, -2], frames: script([
    { n: 30, f: 1, keys: 'run' }, { n: 2, f: 1, keys: 'autoRun' }, { n: 40 }, { n: 2, keys: 'back' }, { n: 20, f: 1, keys: 'sneak' },
    { n: 2, f: 1, keys: 'crouch' }, { n: 40, f: 1 }, { n: 30, f: 1, keys: 'run' }, { n: 2, keys: 'crouch' }, { n: 20 },
    { n: 3, keys: 'jump' }, { n: 50 }, { n: 40, f: 1, keys: 'run jump' }, { n: 2, keys: 'crouch' }, { n: 12 },
    { n: 2, f: 1, keys: 'jump' }, { n: 40, f: 1 }, { n: 2, keys: 'crouch' }, { n: 2, keys: 'autoRun' }, { n: 30, keys: 'up down' },
    { n: 4, keys: 'back autoRun' }, { n: 20, f: 1, s: 1, keys: 'jump sneak' }]) },
  { name: 'flat_dt', scene: 'flat', start: [-5, 0, 5], frames: script([
    { n: 20, f: 1, dt: 1 / 144 }, { n: 20, f: 1, dt: 1 / 30 }, { n: 4, f: 1, dt: 0.25 }, { n: 3, f: 1, dt: 0.3 }, { n: 10, f: 1, dt: 0 },
    { n: 10, f: 1, dt: 1e-6 }, { n: 80, f: 1, s: 0.5, turn: 0.03, dt: 'jitter' }, { n: 6, f: 1, keys: 'jump', dt: 0.25 },
    { n: 40, f: -1, keys: 'run', dt: 'jitter' }]) },
  { name: 'flat_stats', scene: 'flat', stats: { speed: 100, running: 100, swimming: 100, jump: 2 }, start: [0, 0, 0], frames: script([
    { n: 30, f: 1, keys: 'run' }, { n: 50, f: 1, keys: 'run jump' }, { n: 30, keys: 'crouch' }, { n: 30, f: 1, keys: 'jump' }]) },
  { name: 'flat_slow', scene: 'flat', stats: { speed: 10, running: 0, swimming: 0 }, start: [1, 2, 1], acc: 0.01, frames: script([
    { n: 60 }, { n: 40, f: 1, keys: 'run' }, { n: 40, f: 1, keys: 'sneak' }]) },
  { name: 'room_walls', scene: 'room', start: [0, 0, -3], frames: script([
    { n: 90, f: 1, yaw: -1.2 }, { n: 60, f: 1, yaw: 0.6 }, { n: 50, f: 1, s: 1, yaw: Math.PI }, { n: 70, f: 1, yaw: 0.85, keys: 'run' },
    { n: 80, f: 1, turn: 0.04, keys: 'run' }, { n: 40, s: -1, yaw: 0.3, keys: 'run' }], 2) },
  { name: 'room_door', scene: 'room', start: [0, 0, 0], frames: script([
    { n: 90, f: 1, yaw: 0 }, { n: 60, f: -1 }, { n: 30, f: 1, yaw: 0.2, keys: 'run' }, { n: 60, f: 1, yaw: 0.6 }, { n: 60, f: -1, yaw: 0 }]) },
  { name: 'room_crouch', scene: 'room', start: [-3.5, 0, 4.5], frames: script([
    { n: 2, keys: 'crouch', yaw: 0 }, { n: 20 }, { n: 60, f: 1 }, { n: 2, keys: 'crouch' }, { n: 30 }, { n: 60, f: 1, yaw: Math.PI / 2 },
    { n: 2, keys: 'crouch' }, { n: 40 }, { n: 20, f: 1, yaw: Math.PI }, { n: 3, keys: 'jump' }, { n: 40 }]) },
  { name: 'room_crate', scene: 'room', start: [3.5, 0, 4], frames: script([{ n: 80, f: 1, yaw: 0 }, { n: 40, f: 1, keys: 'jump' }, { n: 40, f: -1 }]) },
  { name: 'ceil_jump', scene: 'ceil', start: [0, 0, 0], frames: script([{ n: 20 }, { n: 4, keys: 'jump' }, { n: 50 }, { n: 60, f: 1, keys: 'jump run' }]) },
  { name: 'stairs', scene: 'stairs', start: [0, 0, -2], frames: script([
    { n: 110, f: 1, yaw: 0 }, { n: 20 }, { n: 110, f: -1 }, { n: 50, f: 1, keys: 'run' }, { n: 40, f: 1, keys: 'run', yaw: Math.PI },
    { n: 60, f: 1, yaw: -Math.PI / 2 - 0.4 }, { n: 80, f: 1, yaw: Math.PI / 2 }, { n: 30, f: 1, keys: 'jump' }]) },
  { name: 'ramps', scene: 'ramp', start: [0, 0, -2], frames: script([
    { n: 140, f: 1, yaw: 0 }, { n: 140, f: -1 }, { n: 10, f: 1, yaw: -1.2 }, { n: 90, f: 1, yaw: -0.3, keys: 'run' }, { n: 40, f: -1 },
    { n: 40, f: 1, keys: 'jump' }]) },
  { name: 'pit_fall', scene: 'pit', start: [0, 5, 0], frames: script([
    { n: 10 }, { n: 80, f: 1, yaw: 0.3 }, { n: 60 }, { n: 60, f: -1, keys: 'run' }]) },
  { name: 'pit_jump', scene: 'pit', start: [0, 5, 0], frames: script([{ n: 20 }, { n: 60, f: 1, yaw: -2, keys: 'run jump' }, { n: 40 }]) },
  { name: 'drop_spawn', scene: 'flat', start: [0, 30, 0], frames: script([{ n: 200, f: 1, s: 0.3, turn: 0.01 }]) },
  { name: 'pool_swim', scene: 'pool', start: [0, 0, -7], frames: script([
    { n: 150, f: 1, yaw: 0 }, { n: 60, f: 1, pitch: -0.6 }, { n: 60, keys: 'down' }, { n: 80, f: 1, pitch: 0.5, keys: 'up' }, { n: 40, keys: 'up' },
    { n: 60, f: 0.5, s: 1, turn: 0.05, keys: 'crouch' }, { n: 100, f: 1, yaw: Math.PI / 2, keys: 'up' }, { n: 60, f: 1, keys: 'jump up' },
    { n: 80, f: 1, keys: 'run', dt: 'jitter' }], 3) },
  { name: 'shadow_ops', scene: 'stairs', start: [0, 0, -2], ops: [[60, 'spawn', [1, 3, 6]], [120, 'place', [-3, 0.2, -3]], [150, 'phase', [0.0123]],
    [200, 'spawn', [0, 0, 0]]], frames: script([{ n: 100, f: 1, yaw: 0, keys: 'run' }, { n: 140, f: 1, s: 1, turn: 0.02, dt: 'jitter' }], 7) },
  { name: 'pool_walk_in', scene: 'pool', start: [-8, 0, 0], frames: script([{ n: 260, f: 1, yaw: Math.PI / 2, keys: 'run' }, { n: 60, keys: 'jump' }]) },
];

/** Traces round a real scene's start: walks out each way, turning and jumping. */
function realTraces(scene, start) {
  const out = [];
  for (let k = 0; k < 3; k++) {
    out.push({ name: `${scene}_${k}`, scene, start, frames: script([
      { n: 20 }, { n: 80, f: 1, yaw: (k * 2 * Math.PI) / 3 + 0.3 }, { n: 60, f: 1, turn: 0.03, keys: 'run' }, { n: 20, f: 1, keys: 'jump' },
      { n: 60, f: 1, s: 0.5, turn: -0.05 }, { n: 30, f: -1, keys: 'sneak' }, { n: 40, f: 1, keys: 'run', dt: 'jitter' }], 10 + k) });
  }
  return out;
}

// ---- the record -----------------------------------------------------------------------------------------------------
const F64 = ['pos0', 'pos1', 'pos2', 'prev0', 'prev1', 'prev2', 'velY', 'groundedTime', 'fallStart', 'landedFallDistance', 'airVelX',
  'airVelZ', 'waterSurfaceY', 'moveForward', 'moveStrafe', 'moveYaw', 'moveSpeed', 'heightTimer', 'heightTimerMax',
  'standingHeightAdjustment', 'speed', 'acc', 'alpha', 'odoH', 'odoV', 'travel0', 'travel1', 'travel2', 'stepHitDistance', 'jfBuf', 'jfAir'];
const BOOLS = ['grounded', 'jumping', 'falling', 'cancelMovement', 'swimming', 'isPlayerSwimming', 'isRunning', 'isSneaking', 'crouching',
  'forcedSwimCrouch', 'sneakMode', 'runMode', 'toggleRun', 'autorun', 'movingLessThanHalfSpeed', 'standing', 'antiBumpInRange',
  'jumped', 'jfWas', 'hasWater'];

function stateOf(m) {
  const f = [m.pos[0], m.pos[1], m.pos[2], m._prevPos[0], m._prevPos[1], m._prevPos[2], m.velY, m.groundedTime, m.fallStart,
    m.landedFallDistance, m._airVelX, m._airVelZ, m.waterSurfaceY ?? 0, m.moveForward, m.moveStrafe, m.moveYaw, m.moveSpeed,
    m.heightTimer, m.heightTimerMax ?? 0.1, m.standingHeightAdjustment, m.speed, m._acc ?? 0, m._alpha, m.odometer.h,
    m.odometer.v, m.travel[0], m.travel[1], m.travel[2], m.scanner.stepHitDistance, m._jfBuf, m._jfAir];
  const flags = [m.grounded, m.jumping, m.falling, m.cancelMovement, m.swimming, m.isPlayerSwimming, m.isRunning, m.isSneaking,
    m.crouching, !!m.forcedSwimCrouch, m._sneakMode, m._runMode, m._toggleRun, m._autorun, m.movingLessThanHalfSpeed, m.standing,
    m.antiBumpInRange, m.jumped, m._jfWas, m.waterSurfaceY != null];
  if (m.heightAction != null && m.heightAction !== 'crouch' && m.heightAction !== 'stand') throw new Error(`height action ${m.heightAction}`);
  return { f, b: flags.reduce((s, v, i) => s | (v ? 1 << i : 0), 0), h: m.heightAction === 'crouch' ? 1 : m.heightAction === 'stand' ? 2 : 0, g: m.groundKey ?? null };
}

/** u64s as base64 of their little-endian bytes. */
function u64s(list) {
  const out = Buffer.alloc(8 * list.length);
  list.forEach((v, i) => out.writeBigUInt64LE(v, 8 * i));
  return out.toString('base64');
}
/** FNV-1a 64 over a state: each field's little-endian IEEE bytes (a NaN as the canonical one), the bool mask as a
 *  little-endian u32, the height action byte, then 0 for no ground key or 1 and the key's bytes. tests/motor.rs
 *  computes the same. */
function stateDigest(st) {
  const bytes = [];
  for (const x of st.f) {
    buf.setFloat64(0, Number.isNaN(x) ? NaN : x, true);
    for (let i = 0; i < 8; i++) bytes.push(buf.getUint8(i));
  }
  for (let i = 0; i < 4; i++) bytes.push((st.b >>> (8 * i)) & 255);
  bytes.push(st.h);
  if (st.g == null) bytes.push(0);
  else bytes.push(1, ...Buffer.from(st.g, 'utf8'));
  let h = 0xcbf29ce484222325n;
  for (const b of bytes) h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  return h;
}

/** shadow.js _water, with the level's water at the body (or none). */
function water(m, surf) {
  m.waterSurfaceY = surf;
  m.isPlayerSwimming = m.swimming = surf != null && m.pos[1] + m.height / 2 + (50 * 0.025 - 0.95) < surf;
}

let stepsRun = 0;
function run(trace, scene) {
  const collider = colliderOfPlace({ buckets: scene.buckets });
  const stats = { ...(trace.stats ?? STATS) };
  const m = new PlayerMotor(collider, stats, stats.jump ? { jumpBoost: () => stats.jump } : {});
  for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = trace.start[i];
  if (trace.acc != null) m._acc = trace.acc;
  const step = m._step.bind(m);
  m._step = (...a) => (stepsRun++, step(...a));
  const frames = [];
  const digests = [];
  const states = [];
  let lastRow = null;
  const ops = [];
  for (const [i, [dt, yaw, pitch, f, s, bits]] of trace.frames.entries()) {
    // what the shadow does to its body between frames: a fix's spawn, a batch's place, a free batch's step clock
    for (const [at, kind, v] of trace.ops ?? []) {
      if (at !== i) continue;
      if (kind === 'spawn') m.spawn(v[0], v[1], v[2]);
      else if (kind === 'place') for (let k = 0; k < 3; k++) m.pos[k] = m._prevPos[k] = v[k];
      else m._acc = v[0];
      ops.push([at, kind, v.map(hex)]);
    }
    const surf = scene.water ? scene.water(m.pos[0], m.pos[2]) : null;
    water(m, surf);
    m.update(dt, inputOf(f, s, bits), yaw, pitch);
    const row = [hex(dt), hex(yaw), hex(pitch), hex(f), hex(s), bits, surf == null ? null : hex(surf)];
    frames.push(row.flatMap((v, k) => (lastRow && lastRow[k] === v ? [] : [k, v])));
    lastRow = row;
    const now = stateOf(m);
    digests.push(stateDigest(now));
    if (FULL) states.push([now.f.map(hex), now.b, now.h, now.g]);
  }
  if (FULL) full[trace.name] = states;
  return { name: trace.name, scene: trace.scene, stats: trace.stats ?? STATS, start: trace.start.map(hex), acc: trace.acc == null ? null : hex(trace.acc), ops, frames,
    digests: u64s(digests) };
}
const full = {};

const scenes = Object.fromEntries(Object.entries(synth).map(([k, f]) => [k, f()]));
Object.assign(scenes, await realScenes());
const traces = TRACES.slice();
for (const k of ['dungeon', 'interior']) if (scenes[k]) traces.push(...realTraces(k, scenes[k].start));

// MOTOR_SOAK=<dir>: write a long run of random traces over every scene there instead (not committed; the test reads it
// with MOTOR_FIXTURES=<dir>).
const soak = process.env.MOTOR_SOAK;
if (soak) {
  traces.length = 0;
  const r = rng(99);
  const pick = (a) => a[Math.floor(r() * a.length)];
  const keys = ['', '', 'run', 'jump', 'run jump', 'sneak', 'crouch', 'autoRun', 'back', 'up', 'down', 'jump up'];
  for (let k = 0; k < Number(process.env.MOTOR_SOAK_N ?? 200); k++) {
    const scene = pick(Object.keys(scenes));
    const segs = Array.from({ length: 12 }, () => ({ n: 5 + Math.floor(r() * 60), f: pick([0, 1, -1, 0.5, r() * 2 - 1]), s: pick([0, 0, 1, -1, r() * 2 - 1]),
      keys: pick(keys), turn: (r() - 0.5) * 0.1, pitch: (r() - 0.5) * 2, dt: pick([FIXED_DT, 'jitter', 1 / 144, 0.25, 1 / 30]) }));
    segs[0].yaw = r() * 7;
    const start = scenes[scene].start ?? [r() * 6 - 3, r() * 2, r() * 6 - 3];
    traces.push({ name: `soak_${k}`, scene, start, frames: script(segs, 1000 + k) });
  }
}
// Traces over ARENA2 geometry go to fixtures/motor-arena2/ (git-ignored: game data stays out of git). The committed
// fixtures/motor/arena2.json names them with sizes and hashes, so the test knows what a fresh run must hold.
const REAL = new Set(['dungeon', 'interior']);
const write = (out, keys, list) => {
  mkdirSync(out, { recursive: true });
  const sc = JSON.stringify(Object.fromEntries(keys.map((k) => [k, scenes[k].buckets.map((b) => ({ key: b.key, tris: b64(b.tris) }))])));
  const tr = JSON.stringify({ fields: F64, bools: BOOLS, traces: list });
  writeFileSync(join(out, 'scenes.json'), sc);
  writeFileSync(join(out, 'traces.json'), tr);
  return { 'scenes.json': [sc.length, fnv64(sc)], 'traces.json': [tr.length, fnv64(tr)] };
};
const results = traces.map((t) => run(t, scenes[t.scene]));
const frames = results.reduce((n, t) => n + t.frames.length, 0);
if (FULL) {
  const dir = soak ?? join(here, 'fixtures', 'motor-full');
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, 'full.json'), JSON.stringify(full));
}
if (soak) {
  write(soak, Object.keys(scenes), results);
} else {
  const realKeys = Object.keys(scenes).filter((k) => REAL.has(k));
  write(join(here, 'fixtures', 'motor'), Object.keys(scenes).filter((k) => !REAL.has(k)), results.filter((t) => !REAL.has(t.scene)));
  if (realKeys.length) {
    const real = results.filter((t) => REAL.has(t.scene));
    const files = write(join(here, 'fixtures', 'motor-arena2'), realKeys, real);
    const manifest = { scenes: realKeys, traces: real.map((t) => [t.name, t.frames.length]), files };
    writeFileSync(join(here, 'fixtures', 'motor', 'arena2.json'), JSON.stringify(manifest, null, 1) + '\n');
  }
}
console.log(`motor fixture: ${results.length} traces, ${frames} frames, ${stepsRun} physics steps`);
