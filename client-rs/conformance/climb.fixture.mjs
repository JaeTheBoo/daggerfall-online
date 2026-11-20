// Wall climbing, as the JS client runs it: a real PlayerMotor with the climbing deps the scenes pass (scenes/shared.js
// climbingDeps), over synthetic walls, through scripted input; and the climb's three laws - the camera's (ClimbFeel),
// the body's (ClimbPose, fed climbRigInput) and the ear's numbers (ClimbSounds) - fed both the motor and synthetic
// climb frames (the hang, the shimmy, the moves) that the enhanced climb's motor would hand them.
// Every callback's answer is recorded (the deps' inputs, Math.random's draws, the travel switch, the sounds' dice and
// the effort voice) so crates/dfo-motor/tests/climb.rs can feed Rust the same. Each frame's whole state is flattened to
// numbers and kept as an FNV-1a 64 hash of their IEEE bits; CLIMB_FULL=1 also writes the flat vectors to
// fixtures/climb-full/ (git-ignored), which the Rust test reads to name the first number that differs.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { PlayerMotor, FIXED_DT } from '../../src/player/motor.js';
import { CLIMBING_MODE_TEXT } from '../../src/player/climbing.js';
import { ClimbFeel } from '../../src/player/climb/climbFeel.js';
import { ClimbPose, climbRigInput } from '../../src/player/climb/climbPose.js';
import { ClimbSounds, CLIMB_SFX } from '../../src/player/climb/climbSounds.js';
import { inputOf, IN_DT_MAX } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const here = dirname(fileURLToPath(import.meta.url));
const FULL = !!process.env.CLIMB_FULL;

const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => (buf.setFloat64(0, x), buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0'));
const b64 = (nums) => Buffer.from(new Float64Array(nums).buffer).toString('base64');
/** FNV-1a 64 over each number's IEEE bits, little-endian, NaN as the one quiet NaN, kept to its low 32 bits as 8 hex
 *  digits (tests/climb.rs hashes the same). */
function hashOf(v) {
  let h = 0xcbf29ce484222325n;
  for (const x of v) {
    buf.setFloat64(0, Number.isNaN(x) ? NaN : x, true);
    for (let i = 0; i < 8; i++) h = ((h ^ BigInt(buf.getUint8(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
  }
  return (h & 0xffffffffn).toString(16).padStart(8, '0');
}
/** xorshift128 on 32-bit words. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

// ---- the flat vectors (tests/climb.rs builds the same, in the same order) --------------------------------------------
const opt = (v, a, n) => (a ? v.push(1, ...a) : v.push(0, ...new Array(n).fill(0)));
const MOVE_KINDS = ['catch', 'reach', 'mantle', 'vault', 'lower', 'corner', 'leap', 'wallrun'];
const kindCode = (k) => MOVE_KINDS.indexOf(k);
const SOUNDS = Object.keys(CLIMB_SFX);
const KEYS = Object.values(CLIMB_SFX).flat();
const MODES = [null, 'hang', 'climb', 'move', 'flight'];

function motorVec(m, keys) {
  const v = [m.pos[0], m.pos[1], m.pos[2], m._prevPos[0], m._prevPos[1], m._prevPos[2], m.velY, m.groundedTime, m.fallStart,
    m.landedFallDistance, m._airVelX, m._airVelZ, m.waterSurfaceY ?? 0, m.moveForward, m.moveStrafe, m.moveYaw, m.moveSpeed,
    m.heightTimer, m.heightTimerMax ?? 0.1, m.standingHeightAdjustment, m.speed, m._acc ?? 0, m._alpha, m.odometer.h,
    m.odometer.v, m.travel[0], m.travel[1], m.travel[2], m.scanner.stepHitDistance, m._jfBuf, m._jfAir];
  for (const b of [m.grounded, m.jumping, m.falling, m.cancelMovement, m.swimming, m.isPlayerSwimming, m.isRunning, m.isSneaking,
    m.crouching, !!m.forcedSwimCrouch, m._sneakMode, m._runMode, m._toggleRun, m._autorun, m.movingLessThanHalfSpeed, m.standing,
    m.antiBumpInRange, m.jumped, m._jfWas, m.waterSurfaceY != null]) v.push(b ? 1 : 0);
  if (m.heightAction != null && m.heightAction !== 'crouch' && m.heightAction !== 'stand') throw new Error(`height action ${m.heightAction}`);
  v.push(m.heightAction === 'crouch' ? 1 : m.heightAction === 'stand' ? 2 : 0, m.groundKey == null ? -1 : keys.indexOf(m.groundKey));
  const c = m.climb;
  v.push(c.isClimbing ? 1 : 0, c.wasClimbing ? 1 : 0, c.isSlipping ? 1 : 0, c.startTimer, c.continueTimer, c.showModeMessage ? 1 : 0);
  opt(v, c.lastHorizontal, 2);
  opt(v, m._climbWallDir, 3);
  opt(v, m._bodyYaw == null ? null : [m._bodyYaw], 1);
  opt(v, m._bodyYawOff == null ? null : [m._bodyYawOff], 1);
  return v;
}

function feelVec(f) {
  const o = f.out;
  const v = [o.pitch, o.roll, o.eye[0], o.eye[1], o.eye[2], o.fov, o.yaw, f.t, f.eyeY, f.eyeV, f.pitchS, f.pitchV, f.rollS, f.rollV,
    f.fovS, f.fovV, f.turnLeft, f.turnTau, f.climbPhase, f.shimmyPhase, f.shimmySide, f.bobS, f.bobV];
  opt(v, f.prev, 3);
  opt(v, f.move && [kindCode(f.move.kind), f.move.dur, f.move.rise, f.move.turn, f.move.side, f.move.speed], 6);
  return v;
}

function limbVec(v, l) {
  opt(v, l.at, 3);
  opt(v, l.fingers, 3);
  opt(v, l.palm, 3);
  opt(v, l.toe, 3);
  v.push(l.w);
  opt(v, l.pole, 3);
  v.push(l.curl, l.shrug, l.hang, l.releaseAtReach ? 1 : 0);
}
function poseVec(p) {
  const o = p.out;
  const v = [o.w, ...o.offset, o.fit.up, o.fit.down, o.swing.pitch, o.swing.roll, o.lean.pitch, o.lean.roll];
  for (const l of [o.hands.L, o.hands.R, o.feet.L, o.feet.R]) limbVec(v, l);
  opt(v, o.look.at, 3);
  v.push(o.look.w);
  opt(v, o.frame && [...o.frame.n, ...o.frame.into, ...o.frame.right], 9);
  v.push(p.t, p.w);
  opt(v, p.prevFeet, 3);
  v.push(p.travel, ...p.travelDir, p.still, p.swingAmp, p.swingT);
  opt(v, p.moveRef && [p.moveRef.id ?? -1], 1);
  if (p.moveStart) {
    v.push(1);
    opt(v, p.moveStart.L, 3);
    opt(v, p.moveStart.R, 3);
    opt(v, p.moveStart.normal, 3);
  } else v.push(0, ...new Array(12).fill(0));
  opt(v, p.lastNormal, 3);
  for (const k of ['L', 'R', 'FL', 'FR']) {
    const s = p.settle[k];
    v.push(s.v, s.prev);
    opt(v, s.cycle == null ? null : [s.cycle], 1);
  }
  opt(v, p.hangLip == null ? null : [p.hangLip], 1);
  v.push(MODES.indexOf(p.prevMode));
  for (const k of ['L', 'R', 'FL', 'FR']) opt(v, p.cur[k], 3);
  return v;
}

function soundsVec(s, plays) {
  const v = [s.t];
  opt(v, s.prev, 3);
  if (s.cues) {
    v.push(1, s.cues.length);
    for (const c of s.cues) v.push(c[0], c[1] == null ? -1 : SOUNDS.indexOf(c[1]), c[2], c[3], c[4]);
  } else v.push(0, 0);
  v.push(s.climbPhase, s.shimmyPhase, s.trickleAt, s.lastStrain);
  for (const n of SOUNDS) v.push(s.last.has(n) ? KEYS.indexOf(s.last.get(n)) : -1);
  v.push(plays.length);
  for (const p of plays) v.push(...p);
  return v;
}

/** The sounds' bus and effort voice: every play recorded; the voice draws once and answers by it. */
function soundsOf(seed) {
  const r = rng(seed);
  const draws = [];
  const plays = [];
  const strains = [];
  const rand = () => { const x = r(); draws.push(hex(x)); return x; };
  const audio = { playOneShot: (key, vol, pitch) => plays.push([typeof key === 'number' ? 100 + key : KEYS.indexOf(key), vol, pitch]) };
  const strain = (rolls) => {
    const x = rolls();
    const voice = x < 0.7 ? { clip: Math.floor(x * 10), pitchLift: x < 0.35 ? x * 0.2 : undefined } : x < 0.85 ? null : { clip: -1 };
    strains.push(voice == null ? null : [voice.clip, voice.pitchLift == null ? null : hex(voice.pitchLift)]);
    return voice;
  };
  let on = true;
  const sounds = new ClimbSounds({ audio, strain, rand, on: () => on, install: false });
  return { sounds, draws, plays, strains, setOn: (v) => (on = v) };
}

// ---- part one: the motor on the wall -------------------------------------------------------------------------------
const quad = (t, a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d);
function solid(t, [x0, y0, z0], [x1, y1, z1]) {
  quad(t, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
  quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
  quad(t, [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
  quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  quad(t, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}
function tiles(t, y, x0, x1, z0, z1, hole = () => false) {
  for (let x = x0; x < x1; x += 2) for (let z = z0; z < z1; z += 2) if (!hole(x + 1, z + 1)) quad(t, [x, y, z], [x, y, z + 2], [x + 2, y, z + 2], [x + 2, y, z]);
}
/** One quad 40 m a side: its two triangles are wide (the bucket's tree), not filed in cells. */
const floor = (t) => quad(t, [-20, 0, -20], [-20, 0, 20], [20, 0, 20], [20, 0, -20]);
const synth = {
  // a 4 m wall facing -z, and a 10 m tower beside it
  wall: () => {
    const t = [];
    floor(t);
    solid(t, [-4, 0, 3], [4, 4, 4]);
    solid(t, [6, 0, 3], [8, 10, 5]);
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
  // the face juts out 0.6 m at 2.5 m, then goes on up
  overhang: () => {
    const t = [];
    floor(t);
    solid(t, [-4, 0, 3], [4, 2.5, 4]);
    solid(t, [-4, 2.5, 2.4], [4, 3.2, 4]);
    solid(t, [-4, 3.2, 3], [4, 6, 4]);
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
  // an inner corner (x = 1, z = 3), a pillar's outer edges, and a wall cut at 30 degrees
  corner: () => {
    const t = [];
    floor(t);
    solid(t, [-4, 0, 3], [1, 5, 4]);
    solid(t, [1, 0, -2], [2, 5, 4]);
    solid(t, [-7, 0, -7], [-5, 5, -5]);
    const s = Math.sin(Math.PI / 6), c = Math.cos(Math.PI / 6);
    quad(t, [4, 0, -6], [4 + 4 * c, 0, -6 + 4 * s], [4 + 4 * c, 5, -6 + 4 * s], [4, 5, -6]);
    return { buckets: [{ key: 'dungeon', tris: t }, { key: 'act:0:2', tris: (() => { const a = []; solid(a, [-9, 0, 6], [-8, 3, 9]); return a; })() }] };
  },
  // a 2 m step, a 1 m ledge, then 3 m more
  ledge: () => {
    const t = [];
    floor(t);
    solid(t, [-4, 0, 3], [4, 2, 4]);
    solid(t, [-4, 0, 4], [4, 5, 5.5]);
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
  // a wall with a ceiling at 3 m running into it
  ceiling: () => {
    const t = [];
    floor(t);
    solid(t, [-4, 0, 3], [4, 6, 4]);
    solid(t, [-4, 3, -3], [4, 3.2, 3]);
    return { buckets: [{ key: 'dungeon', tris: t }] };
  },
  // a pool with a quay wall to climb out by
  pool: () => {
    const t = [];
    const inPool = (x, z) => Math.abs(x) < 4 && Math.abs(z) < 4;
    tiles(t, 0, -10, 10, -10, 10, inPool);
    tiles(t, -3, -4, 4, -4, 4);
    quad(t, [-4, -3, -4], [-4, 0, -4], [4, 0, -4], [4, -3, -4]);
    quad(t, [-4, -3, 4], [4, -3, 4], [4, 0, 4], [-4, 0, 4]);
    quad(t, [-4, -3, -4], [-4, -3, 4], [-4, 0, 4], [-4, 0, -4]);
    quad(t, [4, -3, -4], [4, 0, -4], [4, 0, 4], [4, -3, 4]);
    solid(t, [-2, 0, 6], [2, 1.5, 7]);
    return { buckets: [{ key: 'dungeon', tris: t }], water: (x, z) => (inPool(x, z) ? -0.5 : null) };
  },
};

const BIT = { run: 1, autoRun: 2, back: 4, sneak: 8, jump: 16, up: 32, down: 64, crouch: 128 };
const bitsOf = (names = '') => names.split(/\s+/).filter(Boolean).reduce((s, n) => s | BIT[n], 0);
/** Frames from segments `{ n, f, s, keys, yaw, turn, pitch, dt, skill, travel }`: `skill` changes the deps' answers
 *  from that segment on, `travel` the journey switch. */
function script(segs, seed = 1) {
  const r = rng(seed);
  const frames = [];
  let yaw = 0, skill = null, travel = false;
  for (const g of segs) {
    if (g.yaw != null) yaw = g.yaw;
    if (g.skill) skill = g.skill;
    if (g.travel != null) travel = g.travel;
    for (let i = 0; i < g.n; i++) {
      const dt = g.dt === 'jitter' ? 1 / 240 + r() * (1 / 20) : (g.dt ?? FIXED_DT);
      frames.push({ dt: Math.min(dt, IN_DT_MAX), yaw, pitch: g.pitch ?? 0, f: g.f ?? 0, s: g.s ?? 0, bits: bitsOf(g.keys), skill, travel });
      yaw += g.turn ?? 0;
    }
  }
  return frames;
}

const SKILL = { climbing: 60, luck: 50, khajiit: false, enhanced: false };
const MASTER = { climbing: 100, luck: 60, khajiit: false, enhanced: false };
const POOR = { climbing: 5, luck: 0, khajiit: false, enhanced: false };
const TRACES = [
  { name: 'wall_up', scene: 'wall', start: [0, 0, 1.5], seed: 1, frames: script([
    { n: 10, yaw: 0, skill: MASTER }, { n: 600, f: 1 }, { n: 60 }]) },
  { name: 'wall_skill', scene: 'wall', start: [-2, 0, 1.5], seed: 2, frames: script([
    { n: 10, yaw: 0, skill: SKILL }, { n: 160, f: 1 }, { n: 120, f: 1, s: 0.4 }, { n: 80, f: 1, s: -1 }, { n: 60, f: 1 },
    { n: 30, f: -1 }, { n: 100, f: 1 }, { n: 40 }, { n: 200, f: 1, skill: { climbing: 150, luck: 80, khajiit: true, enhanced: false } }, { n: 40 }], 2) },
  { name: 'wall_poor', scene: 'wall', start: [2, 0, 1.6], seed: 3, frames: script([
    { n: 5, yaw: 0, skill: POOR }, { n: 400, f: 1 }, { n: 100, f: 1, s: 0.2 }, { n: 60, f: 1, s: -0.3, dt: 'jitter' }, { n: 20 }], 3) },
  { name: 'wall_enhanced', scene: 'wall', start: [0, 0, 1.6], seed: 4, frames: script([
    { n: 5, yaw: 0, skill: { climbing: 40, luck: 100, khajiit: false, enhanced: true } }, { n: 300, f: 1 }, { n: 100, f: 1, turn: 0.004 },
    { n: 100, f: 1, turn: -0.02, dt: 'jitter' }, { n: 40 }], 4) },
  { name: 'wall_down', scene: 'wall', start: [-1, 0, 1.6], seed: 5, frames: script([
    { n: 5, yaw: 0, skill: MASTER }, { n: 200, f: 1 }, { n: 1, f: -1 }, { n: 1, f: 1 }, { n: 60, f: -1, keys: 'run' }, { n: 120, f: 1 },
    { n: 10, f: 1, keys: 'crouch' }, { n: 80, f: 1, keys: 'jump' }, { n: 30, f: 1, s: 1 }, { n: 60, keys: 'jump' }, { n: 40 }], 5) },
  { name: 'tower_fall', scene: 'wall', start: [7, 10, 2.4], seed: 6, frames: script([
    { n: 2, yaw: 0, skill: SKILL }, { n: 300, f: 1 }, { n: 60 }, { n: 300, f: 1, skill: POOR }], 6) },
  { name: 'tower_jump', scene: 'wall', start: [7, 0, 1.2], seed: 7, frames: script([
    { n: 20, yaw: 0, skill: MASTER }, { n: 30, f: 1, keys: 'jump' }, { n: 300, f: 1 }, { n: 60, f: 1, s: 1, keys: 'run' }, { n: 80 }], 7) },
  { name: 'wall_angle', scene: 'wall', start: [-3, 0, 1.6], seed: 8, frames: script([
    { n: 5, yaw: 0.6, skill: MASTER }, { n: 200, f: 1 }, { n: 200, f: 1, yaw: 0.2 }, { n: 100, f: 1, yaw: -0.25 }, { n: 300, f: 1, yaw: 0 }], 8) },
  { name: 'overhang', scene: 'overhang', start: [0, 0, 1.4], seed: 9, frames: script([
    { n: 5, yaw: 0, skill: MASTER }, { n: 500, f: 1 }, { n: 100, f: 1, keys: 'run' }, { n: 60 }], 9) },
  { name: 'corner_in', scene: 'corner', start: [-0.5, 0, 1.5], seed: 10, frames: script([
    { n: 5, yaw: Math.PI / 4, skill: MASTER }, { n: 400, f: 1 }, { n: 200, f: 1, turn: 0.01 }, { n: 40 }], 10) },
  { name: 'corner_out', scene: 'corner', start: [-3.6, 0, -3.6], seed: 11, frames: script([
    { n: 5, yaw: -3 * Math.PI / 4, skill: MASTER }, { n: 400, f: 1 }, { n: 60, f: 1, yaw: Math.PI }, { n: 300, f: 1, yaw: -Math.PI / 2 }], 11) },
  { name: 'corner_slant', scene: 'corner', start: [5.2, 0, -6.6], seed: 12, frames: script([
    { n: 5, yaw: -Math.PI / 6, skill: MASTER }, { n: 400, f: 1 }, { n: 100, f: 1, s: 0.5, dt: 'jitter' }, { n: 300, f: 1, yaw: 0.5 }], 12) },
  { name: 'corner_crate', scene: 'corner', start: [-8.5, 0, 4.2], seed: 13, frames: script([
    { n: 5, yaw: 0, skill: MASTER }, { n: 300, f: 1 }, { n: 60 }], 13) },
  { name: 'ledge', scene: 'ledge', start: [0, 0, 1.6], seed: 14, frames: script([
    { n: 5, yaw: 0, skill: MASTER }, { n: 300, f: 1 }, { n: 30 }, { n: 500, f: 1 }, { n: 40 }], 14) },
  { name: 'ceiling', scene: 'ceiling', start: [0, 0, 1.6], seed: 15, frames: script([
    { n: 5, yaw: 0, skill: MASTER }, { n: 400, f: 1 }, { n: 100, f: 1, s: 1 }, { n: 60, f: 1, keys: 'jump' }, { n: 60 }], 15) },
  { name: 'pool', scene: 'pool', start: [0, -3, 2.5], seed: 16, frames: script([
    { n: 5, yaw: 0, skill: POOR }, { n: 600, f: 1 }, { n: 200, f: 1, skill: SKILL }, { n: 300, f: 1, keys: 'up', skill: MASTER }, { n: 60 }], 16) },
  { name: 'travel', scene: 'wall', start: [1, 0, 1.6], seed: 17, frames: script([
    { n: 5, yaw: 0, skill: MASTER }, { n: 150, f: 1 }, { n: 40, f: 1, travel: true }, { n: 60, f: 1, travel: false }, { n: 30, f: 1, travel: true },
    { n: 200, f: 1, travel: false }, { n: 20, dt: 0.25 }, { n: 60, f: 1, dt: 0.1 }], 17) },
];

const scenes = Object.fromEntries(Object.entries(synth).map(([k, f]) => [k, f()]));
const full = {};

function runMotor(trace) {
  const scene = scenes[trace.scene];
  const collider = colliderOfPlace({ buckets: scene.buckets });
  const keys = scene.buckets.map((b) => b.key);
  let calls = null;
  let cur = null;
  let travel = false;
  const answers = []; // the distinct inputs answers
  const answerOf = (a) => {
    const s = JSON.stringify(a);
    let i = answers.findIndex((x) => JSON.stringify(x) === s);
    if (i < 0) { answers.push(a); i = answers.length - 1; }
    return i;
  };
  const deps = {
    inputs: () => { const a = { ...cur }; calls.k += 'i'; calls.a.push(answerOf([a.climbing, a.luck, a.khajiit, a.enhanced])); return a; },
    tally: () => { calls.k += 't'; },
    say: (line) => { if (line !== CLIMBING_MODE_TEXT) throw new Error(`say ${line}`); calls.k += 's'; },
  };
  const m = new PlayerMotor(collider, { speed: 50, running: 30, swimming: 30 }, {
    climbing: deps, travelling: () => { calls.k += 'v'; calls.a.push(travel ? 1 : 0); return travel; } });
  for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = trace.start[i];
  const r = rng(1000 + trace.seed);
  const random = Math.random;
  Math.random = () => { const x = r(); calls.k += 'r'; calls.a.push(hex(x)); return x; };
  const feel = new ClimbFeel();
  const pose = new ClimbPose();
  const snd = soundsOf(trace.seed);
  const frames = [], hashes = [], vecs = [];
  let lastRow = null, lastCalls = null, climbed = 0;
  try {
    for (const fr of trace.frames) {
      cur = fr.skill;
      travel = fr.travel;
      calls = { k: '', a: [] };
      const surf = scene.water ? scene.water(m.pos[0], m.pos[2]) : null;
      m.waterSurfaceY = surf;
      m.isPlayerSwimming = m.swimming = surf != null && m.pos[1] + m.height / 2 + (50 * 0.025 - 0.95) < surf;
      m.update(fr.dt, inputOf(fr.f, fr.s, fr.bits), fr.yaw, fr.pitch);
      feel.update(fr.dt, m, fr.yaw);
      pose.update(fr.dt, climbRigInput(m, fr.yaw));
      snd.plays.length = 0;
      snd.sounds.update(fr.dt, m);
      if (m.climb.isClimbing) climbed++;
      const row = [hex(fr.dt), hex(fr.yaw), hex(fr.pitch), hex(fr.f), hex(fr.s), fr.bits, surf == null ? null : hex(surf)];
      const c = JSON.stringify(calls);
      const d = row.flatMap((v, k) => (lastRow && lastRow[k] === v ? [] : [k, v]));
      frames.push(c === lastCalls ? d : [...d, -1, calls.k, calls.a]);
      lastRow = row;
      lastCalls = c;
      const v = [...motorVec(m, keys), ...feelVec(feel), ...poseVec(pose), ...soundsVec(snd.sounds, snd.plays)];
      hashes.push(hashOf(v));
      if (FULL) vecs.push(v.map(hex));
    }
  } finally {
    Math.random = random;
  }
  if (snd.draws.length) throw new Error('the motor traces sound nothing');
  if (FULL) full[trace.name] = vecs;
  return { name: trace.name, scene: trace.scene, start: trace.start.map(hex), seed: trace.seed, answers, climbed, frames, hashes: hashes.join('') };
}

// ---- part two: the laws on synthetic climb frames -------------------------------------------------------------------
/** A climb's frames, as the enhanced motor hands them to its readers: `{ dt, yaw, pos, track, onWall, hanging, normal,
 *  lipY, grip, events, move, flight, velY, classic, bodyYaw, floor, on }`. Builders below append phases. */
function lawScript(seed, build) {
  const r = rng(seed);
  const frames = [];
  const st = { dt: FIXED_DT, yaw: 0, pos: [0, 0, 0], carried: [0, 0, 0], onWall: false, hanging: false, normal: null, lipY: null, grip: 1,
    move: null, flight: null, velY: 0, classic: false, bodyYaw: null, floor: Infinity, on: true, jitter: false };
  let moveId = 0;
  const round = (x) => Math.round(x * 1000) / 1000; // short decimals in the fixture
  const api = {
    r,
    st,
    /** n frames, `each(i, n)` setting what changes; events on the first. */
    phase(n, each = null, events = []) {
      for (let i = 0; i < n; i++) {
        if (each) each(i, n);
        const dt = st.jitter ? round(1 / 240 + r() * 0.06) : st.dt;
        if (st.move) st.move.t = Math.min(1, st.move.t + dt / st.move.dur);
        frames.push({ dt, yaw: st.yaw, pos: st.pos.map(round), track: st.carried.some((c) => c) ? st.pos.map((p, k) => round(p - st.carried[k])) : null, onWall: st.onWall,
          hanging: st.hanging, normal: st.normal, lipY: st.lipY, grip: round(st.grip), events: i === 0 ? events : [], move: st.move,
          moveT: st.move?.t ?? null, flight: st.flight, velY: st.velY, classic: st.classic, bodyYaw: st.bodyYaw, floor: st.floor, on: st.on });
      }
    },
    /** A move begun: its object (the motor's - its identity is the move's) and its event. */
    begin(m, speed = 0) {
      const move = { id: ++moveId, t: 0, ...m };
      st.move = move;
      return { type: 'move', kind: m.kind, dur: m.dur, rise: m.to[1] - m.from[1], split: m.split ?? 0.5, speed, turn: m.turn ?? 0,
        way: [m.to[0] - m.from[0], m.to[2] - m.from[2]], normal: m.hang ? [...m.hang.normal] : m.wall ? [...m.wall.normal] : null };
    },
  };
  build(api);
  return frames;
}

const N0 = [0, 0, -1];   // a wall facing -z (the body at -z of it, facing +z)
const NX = [1, 0, 0];
const SCRIPTS = [
  // a catch onto a lip, the hang, the shimmy right then left, the grip failing, and the fall
  { name: 'hang_shimmy', seed: 21, build: (a) => {
    const { st } = a;
    a.phase(10);
    st.pos = [0, 1, -0.4];
    st.velY = -6;
    a.phase(1, null, [a.begin({ kind: 'catch', dur: 0.25, from: [0, 1.4, -0.4], to: [0, 1.2, -0.39], hang: { normal: N0, lipY: 3.0 }, speed: 6.5 }, 6.5)]);
    a.phase(15);
    st.move = null; st.onWall = true; st.hanging = true; st.normal = N0; st.lipY = 3.0; st.velY = 0;
    a.phase(30, null, [{ type: 'hold', mode: 'hang', normal: [...N0] }]);
    a.phase(90, () => { st.pos[0] += 0.02; st.grip -= 0.004; });
    a.phase(40, () => { st.pos[0] -= 0.031; st.lipY = 3.0 + 0.002 * Math.sin(st.pos[0]); });
    a.phase(17, (i) => { if (i < 9) st.pos[0] -= 0.01; st.grip -= 0.01; });
    a.phase(30, (i) => { st.grip = Math.max(0.05, st.grip - 0.002); }, [{ type: 'gripLow' }]);
    st.jitter = true;
    a.phase(160, () => { st.pos[0] += 0.006; st.grip = Math.max(0, st.grip - 0.002); });
    st.jitter = false;
    st.grip = 0;
    st.onWall = false; st.hanging = false;
    a.phase(1, null, [{ type: 'release', mode: 'hang', normal: [...N0] }]);
    st.normal = null; st.lipY = null;
    a.phase(80, () => { st.pos[1] -= 0.05; st.grip = Math.min(1, st.grip + 0.01); });
  } },
  // a free climb up, across, down and a stop mid-reach; a mantle over the top; a step-up off the ground
  { name: 'free_climb', seed: 22, build: (a) => {
    const { st } = a;
    a.phase(5);
    st.onWall = true; st.normal = [0.6, 0, -0.8]; st.lipY = null; st.floor = 0.3;
    a.phase(1, null, [{ type: 'hold', mode: 'climb', normal: [0.6, 0, -0.8] }]);
    a.phase(80, () => { st.pos[1] += 0.03; st.floor = Math.min(1.05, st.floor + 0.02); });
    a.phase(7, () => { st.pos[1] += 0.03; });
    a.phase(20);
    a.phase(60, () => { st.pos[0] += 0.02 * 0.8; st.pos[2] += 0.02 * 0.6; st.pos[1] += 0.005; });
    a.phase(50, () => { st.pos[1] -= 0.025; st.grip -= 0.01; });
    st.carried = [0, 0.5, 0];
    a.phase(30, () => { st.pos[1] += 0.03; st.carried[1] += 0.03; });
    st.pos = [st.pos[0] + 3, st.pos[1], st.pos[2]]; // a recentre: no travel
    a.phase(10, () => { st.pos[1] += 0.03; });
    const f = [...st.pos];
    st.onWall = false; st.normal = null;
    a.phase(1, null, [{ type: 'release', mode: 'climb', normal: [0.6, 0, -0.8] },
      a.begin({ kind: 'mantle', dur: 0.8, from: f, up: [f[0], f[1] + 1.5, f[2]], to: [f[0] - 0.24, f[1] + 1.5, f[2] + 0.32], split: 0.55 })]);
    a.phase(60, (i, n) => { st.pos[1] = f[1] + 1.5 * Math.min(1, i / 30); });
    st.move = null;
    st.grip = 1;
    a.phase(20);
    const g = [...st.pos];
    a.phase(1, null, [a.begin({ kind: 'mantle', dur: 0.4, from: g, up: [g[0], g[1] + 0.5, g[2]], to: [g[0], g[1] + 0.5, g[2] + 0.5], split: 0.4, exit: true })]);
    a.phase(30, () => { st.pos[2] += 0.01; });
    st.move = null;
    a.phase(30);
    const h = [...st.pos];
    a.phase(1, null, [a.begin({ kind: 'mantle', dur: 0.6, from: h, up: [h[0], h[1] + 1.3, h[2]], to: [h[0], h[1] + 1.3, h[2] + 0.4] })]);
    a.phase(50, () => { st.pos[1] += 0.02; });
    st.move = null;
    a.phase(40);
  } },
  // a vault, a lower into a hang, a corner round it, a leap to another lip, a launch and a flight, a wall run
  { name: 'moves', seed: 23, build: (a) => {
    const { st } = a;
    a.phase(5);
    a.phase(1, null, [a.begin({ kind: 'vault', dur: 0.5, from: [0, 0, 0], up: [0, 1.1, 0.6], to: [0, 0, 1.6], split: 0.45 })]);
    a.phase(40, () => { st.pos[2] += 0.04; st.pos[1] = 0.6 * Math.sin(Math.PI * Math.min(1, st.move?.t ?? 1)); });
    st.move = null;
    a.phase(2);
    a.phase(1, null, [a.begin({ kind: 'vault', dur: 0.2, from: [0, 0, 1.6], up: [0, 1, 2], to: [0, 0, 3], split: 0.5 })]);
    a.phase(14);
    st.move = null;
    a.phase(20);
    const p = [...st.pos];
    a.phase(1, null, [a.begin({ kind: 'lower', dur: 0.9, from: p, to: [p[0], p[1] - 1.8, p[2] + 0.5], hang: { normal: [0, 0, 1], lipY: p[1] } })]);
    a.phase(60, () => { st.pos[1] -= 0.03; st.pos[2] += 0.008; }, []);
    st.move = null; st.onWall = true; st.hanging = true; st.normal = [0, 0, 1]; st.lipY = p[1];
    a.phase(20, null, [{ type: 'hold', mode: 'hang', normal: [0, 0, 1] }]);
    a.phase(15, () => { st.pos[0] -= 0.02; });
    const q = [...st.pos];
    a.phase(1, null, [a.begin({ kind: 'corner', dur: 0.6, from: q, to: [q[0] - 0.6, q[1], q[2] - 0.6], up: [q[0] - 0.5, q[1] + 0.1, q[2] - 0.2],
      hang: { normal: [-1, 0, 0], lipY: st.lipY }, turn: -Math.PI / 2 })]);
    a.phase(40, () => { st.pos[0] -= 0.015; st.pos[2] -= 0.015; });
    st.move = null; st.normal = [-1, 0, 0];
    a.phase(20, null, [{ type: 'hold', mode: 'hang', normal: [-1, 0, 0] }]);
    const l = [...st.pos];
    a.phase(1, null, [{ type: 'release', mode: 'hang', normal: [-1, 0, 0] },
      a.begin({ kind: 'leap', dur: 0.7, from: l, to: [l[0], l[1] + 0.8, l[2] - 2.5], hang: { normal: [-1, 0, 0], lipY: st.lipY + 0.8 } }, 3)]);
    st.onWall = false; st.hanging = false;
    a.phase(50, () => { st.pos[2] -= 0.05; st.pos[1] += 0.016; });
    st.move = null; st.onWall = true; st.hanging = true; st.lipY += 0.8;
    a.phase(30, null, [{ type: 'hold', mode: 'hang', normal: [-1, 0, 0] }]);
    st.onWall = false; st.hanging = false; st.normal = null; st.lipY = null;
    st.flight = { dir: [0.8, 0, 0.6] };
    a.phase(1, null, [{ type: 'release', mode: 'hang', normal: [-1, 0, 0] }, { type: 'launch', dir: [0.8, 0, 0.6], along: 4, up: 3 }]);
    a.phase(50, (i) => { st.pos[0] += 0.06; st.pos[2] += 0.045; st.velY = 3 - i * 0.2; st.pos[1] += st.velY / 60; });
    st.flight = { dir: [0, 0, 0] };
    a.phase(5);
    st.flight = null; st.velY = 0;
    a.phase(10);
    const w = [...st.pos];
    a.phase(1, null, [a.begin({ kind: 'wallrun', dur: 0.8, from: w, to: [w[0], w[1] + 2.2, w[2] + 0.3], hang: { normal: N0, lipY: w[1] + 3.9 } })]);
    a.phase(50, () => { st.pos[1] += 0.045; });
    st.move = null; st.onWall = true; st.hanging = true; st.normal = N0; st.lipY = w[1] + 3.9;
    a.phase(20, null, [{ type: 'hold', mode: 'hang', normal: [...N0] }]);
    const x = [...st.pos];
    st.onWall = false; st.hanging = false; st.normal = null; st.lipY = null;
    a.phase(1, null, [a.begin({ kind: 'wallrun', dur: 0.5, from: x, to: [x[0], x[1] + 1.4, x[2]], wall: { normal: NX } })]);
    a.phase(30, () => { st.pos[1] += 0.04; });
    st.move = null; st.onWall = true; st.normal = NX;
    a.phase(30, () => { st.pos[1] += 0.01; }, [{ type: 'hold', mode: 'climb', normal: [...NX] }]);
    const y = [...st.pos];
    a.phase(1, null, [a.begin({ kind: 'reach', dur: 0.3, from: y, to: [y[0], y[1] + 0.4, y[2]], hang: { normal: NX, lipY: y[1] + 2.2 } }, 1.5)]);
    st.onWall = false; st.normal = null;
    a.phase(25);
    st.move = null; st.onWall = true; st.hanging = true; st.normal = NX; st.lipY = y[1] + 2.2;
    a.phase(30, null, [{ type: 'hold', mode: 'hang', normal: [...NX] }]);
    // the sounds switched off a while, a move chained onto another, and the motor stalled frames
    st.on = false;
    a.phase(20, () => { st.pos[2] += 0.02; });
    st.on = true;
    const z = [...st.pos];
    st.onWall = false; st.hanging = false;
    a.phase(1, null, [{ type: 'release', mode: 'hang', normal: [...NX] }, a.begin({ kind: 'mantle', dur: 0.5, from: z, up: [z[0], z[1] + 1.2, z[2]], to: [z[0] - 0.4, z[1] + 1.2, z[2]] })]);
    a.phase(10);
    const z2 = [...st.pos];
    a.phase(1, null, [a.begin({ kind: 'vault', dur: 0.4, from: z2, up: [z2[0], z2[1] + 0.9, z2[2]], to: [z2[0] - 1.5, z2[1], z2[2]] })]);
    st.dt = 0.3;
    a.phase(3);
    st.dt = 0;
    a.phase(3);
    st.dt = FIXED_DT;
    st.move = null;
    a.phase(40);
  } },
  // the classic climb as the body reads it (DFU's own: no hold, the wall the body faces), and its let-go
  { name: 'classic', seed: 24, build: (a) => {
    const { st } = a;
    a.phase(5);
    st.classic = true; st.bodyYaw = 0.3; st.floor = 0.5;
    a.phase(100, (i) => { st.pos[1] += 0.02; st.yaw += 0.01; st.bodyYaw += 0.005; st.floor = Math.min(2, st.floor + 0.01); });
    st.jitter = true;
    a.phase(60, () => { st.pos[1] += 0.01; });
    st.jitter = false;
    st.classic = false;
    a.phase(80);
  } },
];

function runLaws(sc) {
  const frames = lawScript(sc.seed, sc.build);
  const feel = new ClimbFeel();
  const pose = new ClimbPose();
  const snd = soundsOf(sc.seed);
  const hashes = [], vecs = [], rows = [];
  let lastRow = null;
  const s = (x) => (x == null ? null : Object.is(x, -0) ? '-0' : String(x)); // String(-0) is '0'
  const arr = (a) => (a ? a.map(s) : null);
  const moveOf = (m) => m && { id: m.id, kind: m.kind, dur: s(m.dur), speed: s(m.speed), split: s(m.split), exit: m.exit ?? null, turn: s(m.turn),
    from: arr(m.from), up: arr(m.up), to: arr(m.to), hang: m.hang ? { normal: arr(m.hang.normal), lipY: s(m.hang.lipY) } : null,
    wall: m.wall ? { normal: arr(m.wall.normal) } : null };
  const eventOf = (e) => {
    const o = { type: e.type };
    for (const k of ['kind', 'mode']) if (e[k] != null) o[k] = e[k];
    for (const k of ['dur', 'rise', 'split', 'speed', 'turn', 'along', 'up']) if (e[k] != null) o[k] = s(e[k]);
    for (const k of ['way', 'normal', 'dir']) if (e[k] !== undefined) o[k] = arr(e[k]);
    return o;
  };
  const seen = new Set();
  for (const f of frames) {
    if (f.move) f.move.t = f.moveT; // the motor's own object, its clock as this frame has it
    const player = {
      pos: f.pos, climbEvents: f.events, climbMove: f.move, onWall: f.onWall, hanging: f.hanging, wallNormal: f.normal,
      climbHold: f.onWall ? { mode: f.hanging ? 'hang' : 'climb', lipY: f.lipY } : null, climbFlight: f.flight, grip: f.grip, velY: f.velY,
      climb: { isClimbing: f.classic }, bodyFeetAt: () => f.pos, bodyYawFor: (v) => f.bodyYaw ?? v, climbTrackPos: () => f.track ?? f.pos,
      collider: { surfaceHit: () => ({ dist: f.floor }) },
    };
    feel.update(f.dt, player, f.yaw);
    pose.update(f.dt, climbRigInput(player, f.yaw));
    snd.setOn(f.on);
    snd.plays.length = 0;
    snd.sounds.update(f.dt, player);
    const row = { dt: s(f.dt), yaw: s(f.yaw), pos: arr(f.pos), track: arr(f.track), onWall: f.onWall, hanging: f.hanging, normal: arr(f.normal),
      lipY: s(f.lipY), grip: s(f.grip), velY: s(f.velY), classic: f.classic, bodyYaw: s(f.bodyYaw), floor: s(f.floor), on: f.on,
      flight: f.flight ? { dir: arr(f.flight.dir) } : null, moveT: s(f.moveT), move: f.move ? f.move.id : null };
    const d = {};
    for (const k of Object.keys(row)) if (!lastRow || JSON.stringify(lastRow[k]) !== JSON.stringify(row[k])) d[k] = row[k];
    if (f.events.length) d.events = f.events.map(eventOf);
    if (f.move && !seen.has(f.move.id)) { seen.add(f.move.id); d.newMove = moveOf(f.move); }
    rows.push(d);
    lastRow = row;
    const v = [...feelVec(feel), ...poseVec(pose), ...soundsVec(snd.sounds, snd.plays)];
    hashes.push(hashOf(v));
    if (FULL) vecs.push(v.map(hex));
  }
  if (FULL) full[sc.name] = vecs;
  return { name: sc.name, frames: rows, hashes: hashes.join(''), draws: snd.draws, strains: snd.strains };
}

const motor = TRACES.map(runMotor);
const laws = SCRIPTS.map(runLaws);
const out = join(here, 'fixtures', 'climb');
mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'scenes.json'), JSON.stringify(Object.fromEntries(Object.entries(scenes).map(([k, sc]) => [k, sc.buckets.map((b) => ({ key: b.key, tris: b64(b.tris) }))]))));
writeFileSync(join(out, 'motor.json'), JSON.stringify(motor));
writeFileSync(join(out, 'laws.json'), JSON.stringify(laws));
if (FULL) {
  mkdirSync(join(here, 'fixtures', 'climb-full'), { recursive: true });
  writeFileSync(join(here, 'fixtures', 'climb-full', 'full.json'), JSON.stringify(full));
}
const nm = motor.reduce((n, t) => n + t.frames.length, 0), nl = laws.reduce((n, t) => n + t.frames.length, 0);
console.log(`climb fixture: ${motor.length} motor traces (${nm} frames, ${motor.reduce((n, t) => n + t.climbed, 0)} climbing), ${laws.length} law scripts (${nl} frames)`);
for (const t of motor) console.log(`  ${t.name}: ${t.climbed}/${t.frames.length} climbing`);
