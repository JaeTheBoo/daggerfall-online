// The terrain and the motor's client-only paths: a real PlayerMotor on a Collider standing on a synthetic height field
// (planes, slopes, sine hills, steps, holes, NaN) with a few static meshes, driven through scripted input and host ops;
// beside it direct calls of the pure functions (exteriorSurface.js, groundRay.js, the Collider's restFloor,
// surfaceHit, groundNormal and move). crates/dfo-motor/tests/terrain.rs must land on the same bits. Every float is
// written as IEEE hex; a height field is a small tree both sides evaluate the same way.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  PlayerMotor, FIXED_DT, afloatMessageStep, registerRunSpeedMod, registerFootSpeedMod, registerMoveCap, registerFlySpeedMod,
  registerFlySink, registerFlyHold,
} from '../../src/player/motor.js';
import { Collider } from '../../src/player/collider.js';
import * as ext from '../../src/player/exteriorSurface.js';
import { groundAt, groundHit, rayHit } from '../../src/player/groundRay.js';
import { WATER_MASK_TABLE } from '../../src/world/water/waterCorners.js';
import { playerTileMapIndex, convertTile } from '../../src/world/terrain/terrainSurface.js';
import { _setTimeScaleForTest } from '../../src/systems/timeScale.js';
import { inputOf, IN_DT_MAX } from '../../src/net/gsWire.js';

const here = dirname(fileURLToPath(import.meta.url));
const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => (buf.setFloat64(0, x), buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0'));
const b64 = (nums) => Buffer.from(new Float64Array(nums).buffer).toString('base64');
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

// ---- height fields --------------------------------------------------------------------------------------------------
// ['plane', a, b, c]: a x + b z + c; ['sine', amp, kx, kz, c]: c + amp sin(kx x) cos(kz z); ['steps', size, rise, c]:
// c + floor(x / size) rise; ['hole', x0, x1, z0, z1, v, F]: v inside [x0, x1) x [z0, z1), else F; ['sum', F, G].
function field(f) {
  switch (f[0]) {
    case 'plane': return (x, z) => f[1] * x + f[2] * z + f[3];
    case 'sine': return (x, z) => f[4] + f[1] * Math.sin(x * f[2]) * Math.cos(z * f[3]);
    case 'steps': return (x, z) => f[3] + Math.floor(x / f[1]) * f[2];
    case 'hole': { const g = field(f[6]); return (x, z) => (x >= f[1] && x < f[2] && z >= f[3] && z < f[4] ? f[5] : g(x, z)); }
    case 'sum': { const g = field(f[1]), h = field(f[2]); return (x, z) => g(x, z) + h(x, z); }
    default: throw new Error(f[0]);
  }
}
const enc = (f) => f.map((v) => (typeof v === 'number' ? hex(v) : Array.isArray(v) ? enc(v) : v));

const quad = (t, a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d);
function solid(t, [x0, y0, z0], [x1, y1, z1]) {
  quad(t, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
  quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
  quad(t, [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
  quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  quad(t, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}

const SCENES = {
  flat: { h: ['plane', 0, 0, 0] },
  slope: { h: ['plane', 0.3, -0.12, 1.5] },
  steep: { h: ['plane', 2.2, 0, 0] },
  hills: { h: ['sine', 2.5, 0.31, 0.17, 0.25], s: ['sum', ['sine', 2.5, 0.31, 0.17, 0.25], ['plane', 0.01, 0, 0.02]] },
  steps: { h: ['hole', -3, 3, 8, 12, -Infinity, ['hole', 6, 9, -9, -6, NaN, ['steps', 1, 0.3, 0]]] },
  cliff: { h: ['steps', 6, -5, 0] },
  bridge: { h: ['sine', 0.4, 0.5, 0.5, 0], meshes: () => {
    const t = [];
    solid(t, [-2, 0.8, 2], [2, 1.0, 10]); // a deck over the hills
    solid(t, [4, -1, -3], [4.4, 3, 3]); // a wall standing in them
    const crate = [];
    solid(crate, [-5, -0.5, -5], [-4, 0.6, -4]);
    return [{ key: 'pixel:1', tris: t }, { key: 'act:2', tris: crate }];
  } },
};
for (const s of Object.values(SCENES)) {
  s.buckets = s.meshes ? s.meshes() : [];
}

function colliderOf(scene) {
  const c = new Collider(field(scene.h), scene.s ? field(scene.s) : null);
  for (const b of scene.buckets) {
    const n = b.tris.length / 3;
    c.addMesh(b.key, b.tris, Array.from({ length: n }, (_, i) => i), IDENTITY);
  }
  return c;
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

// ---- the pure functions ---------------------------------------------------------------------------------------------
const pure = { mask: Array.from(WATER_MASK_TABLE) };
{
  const r = rng(5);
  pure.tiles = [];
  for (let t = -2; t < 64; t++) pure.tiles.push([t, ext.onShallowWaterTile(t), ext.onPathTile(t)]);
  pure.bytes = [];
  for (let t = 0; t < 256; t++) pure.bytes.push([convertTile(t), playerTileMapIndex(t)]);
  pure.coverage = [];
  for (let k = 0; k < 600; k++) {
    const raw = k < 256 ? k : Math.floor(r() * 256);
    const feet = [r(), r()];
    if (k % 7 === 0) feet[0] = 0;
    if (k % 11 === 0) feet[1] = 1;
    pure.coverage.push([raw, hex(feet[0]), hex(feet[1]), hex(ext.feetWaterCoverage(raw, feet))]);
  }
  const vals = [0, 0.5, 1, 1.5, 2, 2.0000001, 3.9, 4, 4.5, -0.1, Infinity, -Infinity, NaN];
  pure.probes = [];
  for (let k = 0; k < 400; k++) {
    const centreY = (r() - 0.3) * 6;
    const terrainY = k % 9 === 0 ? -Infinity : k % 13 === 0 ? NaN : centreY - vals[Math.floor(r() * vals.length)];
    const meshDist = k % 5 === 0 ? Infinity : vals[Math.floor(r() * vals.length)];
    const onFoot = r() < 0.6;
    const p = ext.downProbe({ centreY, terrainY, meshDist, rayDistance: ext.rayDistanceFor(onFoot) });
    pure.probes.push([hex(centreY), hex(terrainY), hex(meshDist), onFoot, p.hit, p.terrain, p.staticGeometry, hex(p.dist)]);
  }
  const W = { None: 0, Swimming: 1, WaterWalking: 2 };
  pure.water = [];
  for (const onGround of [false, true]) {
    for (let t = -1; t < 60; t++) {
      for (const ww of [false, true]) {
        for (const cov of [null, 0, 0.25, 0.5, 0.75, 1]) pure.water.push([onGround, t, ww, cov == null ? null : hex(cov), W[ext.exteriorWaterMethod({ onGround, tileIndex: t, waterWalking: ww, coverage: cov })]]);
      }
    }
  }
  pure.surfaces = [];
  for (let k = 0; k < 400; k++) {
    const inside = r() < 0.15;
    const raw = r() < 0.1 ? null : Math.floor(r() * 256);
    const tileIndex = r() < 0.2 ? Math.floor(r() * 60) - 1 : null;
    const ww = r() < 0.3;
    const probe = r() < 0.15 ? null : ext.downProbe({ centreY: 1, terrainY: r() < 0.5 ? 1 - r() * 2.5 : -Infinity, meshDist: r() < 0.5 ? r() * 3 : Infinity });
    const feet = r() < 0.2 ? null : [r(), r()];
    const s = ext.exteriorSurfaces({ inside, rawTile: raw, tileIndex, waterWalking: ww, probe, feet });
    pure.surfaces.push([inside, raw, tileIndex, ww, probe && [probe.hit, probe.terrain, probe.staticGeometry, hex(probe.dist)], feet && feet.map(hex),
      W[s.water], s.path, s.staticGeometry, s.onGround, s.tileIndex]);
  }
  pure.swim = [];
  for (const was of [false, true]) for (const sunk of [false, true]) for (const unsunk of [false, true]) for (const t of [-1, 0, 1, 5]) {
    pure.swim.push([was, sunk, unsunk, t, ext.exteriorSwimLatch(was, t).swimming, ext.exteriorSwimming({ wasSwimming: was, sunk, unsunk, tileIndex: t })]);
  }
}

// The collider's ground: restFloor, groundNormal, surfaceHit, groundAt/groundHit/rayHit and move, over every scene.
pure.ground = {};
for (const [name, scene] of Object.entries(SCENES)) {
  const c = colliderOf(scene);
  const r = rng(name.length * 31 + 7);
  const rows = { rest: [], hit: [], ray: [], move: [] };
  for (let k = 0; k < 120; k++) {
    const x = (r() - 0.5) * 24, z = (r() - 0.5) * 24;
    const n = c.groundNormal(x, z);
    rows.rest.push([hex(x), hex(z), hex(c.restFloor(x, z)), ...n.map(hex), hex(groundAt(c, x, z))]);
  }
  for (let k = 0; k < 120; k++) {
    const o = [(r() - 0.5) * 20, (r() - 0.3) * 8, (r() - 0.5) * 20];
    const a = r() * Math.PI * 2, e = (r() - 0.7) * 2.6;
    const d = k % 4 === 0 ? [0, -1, 0] : [Math.cos(e) * Math.sin(a), Math.sin(e), Math.cos(e) * Math.cos(a)];
    const max = [0.5, 2.5, 8, 30][k % 4];
    const mesh = c.raycastHit(o, d, max).dist;
    const s = c.surfaceHit(o, d, max);
    const ground = hex(s.dist) !== hex(mesh);
    rows.hit.push([o.map(hex), d.map(hex), hex(max), hex(s.dist), ground ? null : s.key ?? null, ground ? s.normal.map(hex) : null]);
    rows.ray.push([o.map(hex), d.map(hex), hex(max), hex(groundHit(o, d, max, c)), hex(rayHit(o, d, max, c))]);
  }
  for (let k = 0; k < 150; k++) {
    const feet = [(r() - 0.5) * 16, 0, (r() - 0.5) * 16];
    const f = field(scene.h)(feet[0], feet[2]);
    feet[1] = (Number.isFinite(f) ? f : 0) + (r() - 0.3) * 1.5;
    const start = feet.slice();
    const dx = (r() - 0.5) * (k % 5 === 0 ? 3 : 0.4), dz = (r() - 0.5) * (k % 5 === 0 ? 3 : 0.4);
    const dy = [0, 0, -0.05, -0.3, 0.08, -2][k % 6];
    const height = [1.8, 0.9, 0.3, 1.52][k % 4];
    const snap = k % 3 !== 0;
    const out = c.move(feet, dx, dy, dz, height, snap);
    rows.move.push([start.map(hex), hex(dx), hex(dy), hex(dz), hex(height), snap, feet.map(hex), !!out.grounded, !!out.hitCeiling, out.groundKey ?? null]);
  }
  pure.ground[name] = rows;
}

// ---- the motor ------------------------------------------------------------------------------------------------------
const BIT = { run: 1, autoRun: 2, back: 4, sneak: 8, jump: 16, up: 32, down: 64, crouch: 128 };
const bitsOf = (names = '') => names.split(/\s+/).filter(Boolean).reduce((s, n) => s | BIT[n], 0);
/** Frames from segments `{ n, f, s, keys, yaw, turn, pitch, dt, op }`: `op` runs before the segment's first frame. */
function script(segs, seed = 1) {
  const r = rng(seed);
  const frames = [], ops = [];
  let yaw = 0;
  for (const g of segs) {
    if (g.yaw != null) yaw = g.yaw;
    for (const op of g.op ?? []) ops.push([frames.length, ...op]);
    for (let i = 0; i < g.n; i++) {
      const dt = g.dt === 'jitter' ? 1 / 240 + r() * (1 / 20) : (g.dt ?? FIXED_DT);
      frames.push([Math.min(dt, IN_DT_MAX), yaw, g.pitch ?? 0, Math.min(1, Math.max(-1, g.f ?? 0)), Math.min(1, Math.max(-1, g.s ?? 0)), bitsOf(g.keys)]);
      yaw += g.turn ?? 0;
    }
  }
  return { frames, ops };
}

const STATS = { speed: 50, running: 30, swimming: 30 };
const TRACES = [
  { name: 'hills_walk', scene: 'hills', start: [0, 3, 0], ...script([
    { n: 30 }, { n: 200, f: 1, yaw: 0.4, turn: 0.01 }, { n: 120, f: 1, keys: 'run', turn: -0.02 }, { n: 40, f: 1, keys: 'run jump' },
    { n: 100, f: -1, s: 0.5, keys: 'sneak' }, { n: 2, keys: 'crouch' }, { n: 80, f: 1 }, { n: 2, keys: 'crouch' }, { n: 60, f: 1, dt: 'jitter' }]) },
  { name: 'slope_journey', scene: 'slope', start: [0, 3, 0], ...script([
    { n: 20 }, { n: 60, f: 1, yaw: Math.PI / 2 }, { n: 60, f: 1, yaw: -Math.PI / 2, op: [['time', 20]] }, { n: 40, f: 1, keys: 'run', op: [['time', 60]] },
    { n: 30, f: 1, yaw: 0.3, op: [['time', 1]] }, { n: 40, f: 1, keys: 'jump' }]) },
  { name: 'steep', scene: 'steep', start: [0, 1, 0], ...script([{ n: 20 }, { n: 80, f: 1, yaw: -Math.PI / 2 }, { n: 80, f: 1, yaw: Math.PI / 2 }, { n: 20, keys: 'jump' }]) },
  { name: 'steps_hole', scene: 'steps', start: [-6, 1, 10], ...script([
    { n: 20 }, { n: 160, f: 1, yaw: Math.PI / 2 }, { n: 60, f: 1, yaw: 0 }, { n: 40, f: -1, keys: 'run' }, { n: 120, f: 1, yaw: Math.PI / 2 + 0.2, keys: 'run' },
    { n: 60, f: 1, yaw: Math.PI, keys: 'run' }]) },
  { name: 'steps_nan', scene: 'steps', start: [4, 3, -7.5], ...script([{ n: 20 }, { n: 120, f: 1, yaw: Math.PI / 2 }, { n: 40, f: -1, keys: 'jump' }]) },
  { name: 'slow_fall', scene: 'cliff', start: [-3, 0, 0], ...script([
    { n: 20, op: [['slow', 1]] }, { n: 90, f: 1, yaw: Math.PI / 2, keys: 'run' }, { n: 30, f: 1, keys: 'jump' }, { n: 60, f: 1 },
    { n: 40, f: 1, keys: 'jump', op: [['ench', 1]] }, { n: 60, f: 1, s: 1, turn: 0.05 }, { n: 20, op: [['slow', 0]] }, { n: 60, f: -1, keys: 'run' },
    { n: 3, op: [['tech', [Math.SQRT1_2, 0, Math.SQRT1_2], 6, 3]] }, { n: 60, f: 1, op: [['slow', 1]] }]) },
  { name: 'levitate', scene: 'hills', start: [2, 3, -1], ...script([
    { n: 10 }, { n: 60, f: 1, pitch: 0.4, op: [['lev', 1]] }, { n: 40, keys: 'up' }, { n: 40, s: 1, pitch: -0.8, keys: 'down' },
    { n: 30, f: 1, op: [['mods', 'fly']] }, { n: 30, f: 1, op: [['mods', 'hold']] }, { n: 20, keys: 'crouch' }, { n: 60, op: [['lev', 0], ['mods', 'clear']] },
    { n: 2, keys: 'crouch' }, { n: 20, op: [['lev', 1]] }, { n: 40, f: 1, op: [['para', 1]] }, { n: 20, op: [['lev', 0], ['para', 0]] }]) },
  { name: 'lake', scene: 'flat', start: [0, 0, 0], ...script([
    { n: 20 }, { n: 2, keys: 'crouch' }, { n: 20 }, { n: 60, f: 1, op: [['ext', 1], ['ips', 1]] }, { n: 20, f: 1, keys: 'jump' }, { n: 40, f: 1, keys: 'run' },
    { n: 40, f: 1, op: [['ww', 1]] }, { n: 20, f: 1, op: [['ww', 0]] }, { n: 30, op: [['ext', 0]] }, { n: 30, f: 1, op: [['ext', 1]] },
    { n: 10, op: [['unsink']] }, { n: 30, f: 1, keys: 'sneak' }, { n: 30, op: [['ext', 0], ['ips', 0]] }, { n: 2, op: [['ext', 1]] }, { n: 2, op: [['ext', 0]] },
    { n: 20, op: [['lev', 1], ['ext', 1]] }, { n: 20, op: [['lev', 0]] }, { n: 40, f: 1, op: [['ext', 0], ['stand']] }]) },
  { name: 'pool_heavy', scene: 'flat', start: [0, 3, 0], ...script([
    { n: 10, op: [['water', 5], ['swim', 1]] }, { n: 60, f: 1, keys: 'up' }, { n: 40, f: 1, op: [['weight', 70]] }, { n: 30, keys: 'up', op: [['ww', 1]] },
    { n: 40, f: 1, op: [['ww', 0], ['scale', 1.6]] }, { n: 20, f: 1, op: [['scale', 0]] }, { n: 20, f: 1, op: [['para', 1]] }, { n: 20, f: 1, op: [['para', 0], ['lme', 0]] },
    { n: 20, f: 1, op: [['lme', 1], ['weight', 10]] }, { n: 40, keys: 'up', op: [['swim', 0], ['water', null]] }]) },
  { name: 'blows', scene: 'cliff', start: [-1, 0, 0], ...script([
    { n: 20 }, { n: 40, f: 1, op: [['rattle', 1.2, 0.4]] }, { n: 30, op: [['push', 3, 0.5]] }, { n: 40, op: [['push', -4, 0]] }, { n: 20, op: [['push', 0, 0]] },
    { n: 60, f: 1, keys: 'jump', op: [['down', 0.8, 0.6]] }, { n: 20, f: 1, op: [['rattle', 0.3, 0.7], ['rattle', 0.1, 0.2]] }, { n: 40, f: 1, yaw: Math.PI / 2, op: [['push', 5, 0], ['down', 0.2, 0.3]] },
    { n: 30, op: [['freeze', 0.3], ['push', 1, 1]] }, { n: 30, f: 1, op: [['tech', [0, 0, 1], 5, 4]] }, { n: 3, op: [['swim', 1], ['down', 1, 1], ['tech', [1, 0, 0], 3, 3]] },
    { n: 20, op: [['swim', 0]] }]) },
  { name: 'arena', scene: 'bridge', start: [0, 1, 6], ...script([
    { n: 10, op: [['arena', [0, 1, 6], 3, Infinity]] }, { n: 80, f: 1, yaw: 0.7, keys: 'run' }, { n: 40, f: 1, yaw: 2.4, keys: 'jump' },
    { n: 40, f: 1, yaw: -1, op: [['origin', [100.5, -3.25, -42]]] }, { n: 40, keys: 'jump', op: [['arena', [100.5, -2.25, -36], 2, 0.3]] },
    { n: 30, f: 1, op: [['arenaOff']] }, { n: 2, op: [['snap'], ['spawn', [100, 5, -40]], ['restore']] }, { n: 40 }, { n: 1, op: [['hold']] }]) },
  { name: 'mods', scene: 'flat', start: [0, 0, 0], stats: { speed: 70, running: 60, swimming: 10, jump: 1.3 }, ...script([
    { n: 30, f: 1, keys: 'run', op: [['mods', 'run']] }, { n: 30, f: 1, op: [['mods', 'foot']] }, { n: 30, f: 1, keys: 'run', op: [['mods', 'cap']] },
    { n: 40, f: 1, keys: 'jump' }, { n: 30, f: 1, keys: 'sneak', op: [['mods', 'clear']] }, { n: 30, f: 1, keys: 'run jump' },
    { n: 10, keys: 'autoRun' }, { n: 20, op: [['autorunStop']] }]) },
  { name: 'bridge_walk', scene: 'bridge', start: [0, 0.5, -2], ...script([
    { n: 20 }, { n: 200, f: 1, yaw: 0 }, { n: 60, f: 1, yaw: Math.PI / 2, keys: 'run' }, { n: 80, f: 1, yaw: -2.2, keys: 'run' }, { n: 40, f: 1, keys: 'jump' },
    { n: 60, f: 1, s: 0.4, yaw: -0.8, dt: 'jitter' }], 4) },
];

const F64 = ['pos0', 'pos1', 'pos2', 'prev0', 'prev1', 'prev2', 'velY', 'groundedTime', 'fallStart', 'landedFallDistance', 'airVelX',
  'airVelZ', 'moveSpeed', 'heightTimer', 'heightTimerMax', 'standingHeightAdjustment', 'speed', 'acc', 'alpha', 'odoH', 'odoV',
  'travel0', 'travel1', 'travel2', 'stepHitDistance', 'eyeY', 'height', 'downEye', 'pushX', 'pushZ', 'rattleLeft', 'downLeft',
  'freezeMotor', 'camFrom', 'camTo', 'slowHeld', 'slowPress0', 'slowPress1', 'origin0', 'origin1', 'origin2', 'travelAt0',
  'travelAt1', 'travelAt2'];
const BOOLS = ['grounded', 'jumping', 'falling', 'cancelMovement', 'swimming', 'isPlayerSwimming', 'isRunning', 'isSneaking', 'crouching',
  'forcedSwimCrouch', 'movingLessThanHalfSpeed', 'standing', 'antiBumpInRange', 'jumped', 'levitating', 'sunk', 'toggleSink',
  'techFlight', 'onExteriorWater', 'displayAfloat', 'autorun', 'toggleRun', 'hasArena'];
const ACTIONS = { crouch: 1, stand: 2, sink: 3, unsink: 4 };

function stateOf(m) {
  const ta = m.travelAt();
  const f = [m.pos[0], m.pos[1], m.pos[2], m._prevPos[0], m._prevPos[1], m._prevPos[2], m.velY, m.groundedTime, m.fallStart,
    m.landedFallDistance, m._airVelX, m._airVelZ, m.moveSpeed, m.heightTimer, m.heightTimerMax ?? 0.1, m.standingHeightAdjustment,
    m.speed, m._acc ?? 0, m._alpha, m.odometer.h, m.odometer.v, m.travel[0], m.travel[1], m.travel[2], m.scanner.stepHitDistance,
    m.eye[1], m.height, m._downEye(), m._pushX, m._pushZ, m._rattleLeft, m._downLeft, m.freezeMotor, m._camFrom, m._camTo,
    m._slowHeld ?? 0, m._slowPress?.[0] ?? 0, m._slowPress?.[1] ?? 0, m.origin[0], m.origin[1], m.origin[2], ta[0], ta[1], ta[2]];
  const flags = [m.grounded, m.jumping, m.falling, m.cancelMovement, m.swimming, m.isPlayerSwimming, m.isRunning, m.isSneaking,
    m.crouching, !!m.forcedSwimCrouch, m.movingLessThanHalfSpeed, m.standing, m.antiBumpInRange, m.jumped, m.levitating, m.sunk,
    m.toggleSink, m.techFlight, m.onExteriorWater, m.displayAfloatMessage, m._autorun, m._toggleRun, m.arena != null];
  const h = m.heightAction == null ? 0 : ACTIONS[m.heightAction];
  if (h == null) throw new Error(`height action ${m.heightAction}`);
  return { f, b: flags.reduce((s, v, i) => s | (v ? 1 << i : 0), 0), h, g: m.groundKey ?? null };
}

function mods(name) {
  if (name === 'run') { registerRunSpeedMod('fleet', () => 1.07); registerRunSpeedMod('odd', () => 'x'); registerRunSpeedMod('slow', () => 0.9); }
  else if (name === 'foot') registerFootSpeedMod('cell', () => 0.6);
  else if (name === 'cap') registerMoveCap('pvp', () => ({ mps: 3.1, jump: 0.8 }));
  else if (name === 'fly') { registerFlySpeedMod('dragon', () => 2.5); registerFlySink('winded', () => 0.3); registerFlySink('none', () => -1); }
  else if (name === 'hold') registerFlyHold(() => 0.4);
  else if (name === 'clear') {
    for (const k of ['fleet', 'odd', 'slow']) registerRunSpeedMod(k, null);
    registerFootSpeedMod('cell', null); registerMoveCap('pvp', null); registerFlySpeedMod('dragon', null);
    registerFlySink('winded', null); registerFlySink('none', null); registerFlyHold(null);
  }
}

function run(trace) {
  const scene = SCENES[trace.scene];
  const collider = colliderOf(scene);
  const stats = { ...(trace.stats ?? STATS) };
  const host = { weight: 0, ench: false };
  const m = new PlayerMotor(collider, stats, {
    ...(stats.jump ? { jumpBoost: () => stats.jump } : {}),
    enhancedJumping: () => host.ench,
    carriedWeight: () => host.weight,
  });
  for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = trace.start[i];
  _setTimeScaleForTest(1);
  mods('clear');
  const opsOut = [];
  const states = [];
  let was = null, lastRow = null, snap = null;
  const frames = [];
  for (const [i, [dt, yaw, pitch, f, s, bits]] of trace.frames.entries()) {
    for (const [at, kind, ...v] of trace.ops) {
      if (at !== i) continue;
      let ret = null;
      switch (kind) {
        case 'time': _setTimeScaleForTest(v[0]); break;
        case 'slow': m.slowFalling = !!v[0]; break;
        case 'ench': host.ench = !!v[0]; break;
        case 'lev': m.levitating = !!v[0]; break;
        case 'para': m.paralyzed = !!v[0]; break;
        case 'ww': m.waterWalking = !!v[0]; break;
        case 'ext': m.onExteriorWater = !!v[0]; break;
        case 'ips': m.isPlayerSwimming = !!v[0]; break;
        case 'swim': m.swimming = !!v[0]; break;
        case 'water': m.waterSurfaceY = v[0]; break;
        case 'weight': host.weight = v[0]; break;
        case 'scale': m.swimSpeedScale = v[0]; break;
        case 'lme': m.levitateMotorEnabled = !!v[0]; break;
        case 'freeze': m.freezeMotor = v[0]; break;
        case 'push': m.blowPush(v[0], v[1]); break;
        case 'rattle': m.blowRattle(v[0], v[1]); break;
        case 'down': ret = m.blowKnockDown(v[0], v[1]); break;
        case 'tech': ret = m.techniqueLaunch(v[0], v[1], v[2]); break;
        case 'arena': m.arena = { centre: v[0], radius: v[1], ...(Number.isFinite(v[2]) ? { ceilAbove: v[2] } : {}) }; break;
        case 'arenaOff': m.arena = null; break;
        case 'origin': m.offsetOrigin(v[0]); break;
        case 'mods': mods(v[0]); break;
        case 'autorunStop': m.stopAutorun(); break;
        case 'unsink': m.forceUnsink(); break;
        case 'stand': m.forceStand(); break;
        case 'hold': m.holdFrame(); break;
        case 'snap': snap = m.fallSnapshot(); ret = snap && [hex(snap.above), hex(snap.velY)]; break;
        case 'spawn': m.spawn(v[0][0], v[0][1], v[0][2]); break;
        case 'restore': m.restoreFall(snap); break;
        default: throw new Error(kind);
      }
      const enc1 = (x) => (Array.isArray(x) ? x.map(enc1) : typeof x === 'number' ? hex(x) : x);
      opsOut.push([at, kind, enc1(v), ret]);
    }
    const water = m.waterWalking;
    m.update(dt, inputOf(f, s, bits), yaw, pitch);
    const afloat = afloatMessageStep(m, water);
    const row = [hex(dt), hex(yaw), hex(pitch), hex(f), hex(s), bits];
    frames.push(row.flatMap((v, k) => (lastRow && lastRow[k] === v ? [] : [k, v])));
    lastRow = row;
    const now = stateOf(m);
    now.b |= afloat ? 1 << BOOLS.length : 0;
    const c = [];
    now.f.forEach((v, k) => { if (!was || hex(was.f[k]) !== hex(v)) c.push([k, hex(v), Number.isFinite(v) ? Number(v.toPrecision(6)) : String(v)]); });
    const st = { c };
    if (!was || was.b !== now.b) st.b = now.b;
    if (!was || was.h !== now.h) st.h = now.h;
    if (!was || was.g !== now.g) st.g = now.g;
    states.push(st);
    was = now;
  }
  _setTimeScaleForTest(1);
  mods('clear');
  return { name: trace.name, scene: trace.scene, stats: trace.stats ?? STATS, start: trace.start.map(hex), ops: opsOut, frames, states };
}

const traces = TRACES.map(run);
const out = join(here, 'fixtures', 'terrain');
mkdirSync(out, { recursive: true });
const scenes = Object.fromEntries(Object.entries(SCENES).map(([k, s]) => [k, { h: enc(s.h), s: s.s ? enc(s.s) : null, buckets: s.buckets.map((b) => ({ key: b.key, tris: b64(b.tris) })) }]));
writeFileSync(join(out, 'pure.json'), JSON.stringify(pure));
writeFileSync(join(out, 'traces.json'), JSON.stringify({ scenes, fields: F64, bools: [...BOOLS, 'afloatShown'], traces }));
const frameCount = traces.reduce((n, t) => n + t.frames.length, 0);
console.log(`terrain fixture: ${traces.length} traces, ${frameCount} frames`);
