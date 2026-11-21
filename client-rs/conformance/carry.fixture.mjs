// A body on a moving deck: a real PlayerMotor over a Collider whose 'deck' bucket rides a posed translation and turn
// (src/player/collider.js addMesh's providers, posesMoved) and whose 'ground' rides a plain translation. Each frame the
// host moves the deck, tells the collider, carries a body that stands or climbs on it (carryBy, carryTurn) and turns the
// view with it; once a trace the world recentres (offsetOrigin). The body walks, stands, climbs (the classic climb) and
// hangs, shimmies and mantles (the enhanced climb, which rides the deck itself: carryHold, carryMove). The host's law is
// written again in crates/dfo-motor/tests/carry.rs, which replays each trace and compares every frame's state.
// Committed: the inputs and an FNV-1a hash of each frame's state; MOTOR_FIXTURE_FULL=1 also writes the states, with
// their field names, to the git-ignored fixtures/carry-full/, where the test names the first field that differs.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Collider } from '../../src/player/collider.js';
import { PlayerMotor, FIXED_DT } from '../../src/player/motor.js';
import { inputOf, IN_DT_MAX } from '../../src/net/gsWire.js';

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
/** xorshift128 on 32-bit words: the classic climb's Math.random. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

// ---- the scene: the deck in its own frame, the ground under it ---------------------------------------------------
const quad = (t, a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d);
function solid(t, [x0, y0, z0], [x1, y1, z1]) {
  quad(t, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
  quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
  quad(t, [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
  quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  quad(t, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}
const deckTris = () => {
  const t = [];
  solid(t, [-8, -0.5, -8], [8, 0, 8]);   // the deck
  solid(t, [-4, 0, 3], [4, 2.3, 4]);     // a wall to catch and hang from (its face at z = 3)
  solid(t, [-7, 0, -5], [-4, 1.4, -3]);  // a block to mantle
  solid(t, [4, 0, -2], [7, 7, -1]);      // a tower to climb
  return t;
};
const groundTris = () => {
  const t = [];
  quad(t, [-60, -3, -60], [-60, -3, 60], [60, -3, 60], [60, -3, -60]);
  return t;
};
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const idx = (n) => Array.from({ length: n / 3 }, (_, i) => i);

// ---- the host: the deck's pose at time tt, and what it does each frame (tests/carry.rs's host is the same) --------
const DECK = { vx: 0.6, vz: 0.25, spin: 0.12, bob: 0.04, y: 0.5 };
const OFFSET = [5.5, 0, -3.25];
function poseAt(tt, base) {
  const a = DECK.spin * tt, c = Math.cos(a), s = Math.sin(a);
  return { a, T: [base[0] + DECK.vx * tt, base[1] + DECK.y + DECK.bob * Math.sin(tt * 2), base[2] + DECK.vz * tt], R: [c, 0, -s, 0, 1, 0, s, 0, c] };
}
/** A point carried by the deck from `was` to `now` (world = R b + T). */
function carried(p, was, now) {
  const x = p[0] - was.T[0], y = p[1] - was.T[1], z = p[2] - was.T[2];
  const w = was.R, n = now.R;
  const lx = w[0] * x + w[1] * y + w[2] * z, ly = w[3] * x + w[4] * y + w[5] * z, lz = w[6] * x + w[7] * y + w[8] * z;
  return [n[0] * lx + n[3] * ly + n[6] * lz + now.T[0], n[1] * lx + n[4] * ly + n[7] * lz + now.T[1], n[2] * lx + n[5] * ly + n[8] * lz + now.T[2]];
}

const BIT = { run: 1, autoRun: 2, back: 4, sneak: 8, jump: 16, up: 32, down: 64, crouch: 128 };
const bitsOf = (names = '') => names.split(/\s+/).filter(Boolean).reduce((s, n) => s | BIT[n], 0);
/** Frames [dt, yaw, forward, strafe, bits] from segments `{ n, f, s, keys, dt }`. */
function script(segs) {
  const frames = [];
  for (const g of segs) for (let i = 0; i < g.n; i++) frames.push([Math.min(g.dt ?? FIXED_DT, IN_DT_MAX), g.yaw ?? 0, g.f ?? 0, g.s ?? 0, bitsOf(g.keys)]);
  return frames;
}
const TRACES = [
  { name: 'walk', start: [0, 0.5, 0], offsetAt: 100, frames: script([
    { n: 30 }, { n: 60, f: 1 }, { n: 40, s: 1 }, { n: 40, f: -1, keys: 'run' }, { n: 6, keys: 'jump' }, { n: 40 }, { n: 30, f: 1, s: -1, dt: 1 / 40 }, { n: 30 }]) },
  { name: 'classic', climb: { climbing: 60, luck: 50, khajiit: false, enhanced: false }, start: [5.5, 0.5, -3.0], offsetAt: 150, frames: script([
    { n: 10 }, { n: 300, f: 1 }, { n: 40 }, { n: 60, f: 1, dt: 1 / 30 }, { n: 40, f: -1 }, { n: 60 }]) },
  { name: 'hang', parkour: { climbing: 40, jumping: 30 }, start: [0, 0.5, 2.3], offsetAt: 130, frames: script([
    { n: 20 }, { n: 30, keys: 'jump' }, { n: 40 }, { n: 60, s: 1 }, { n: 60, s: -1 }, { n: 20 }, { n: 4, f: 1 }, { n: 60, f: 1 }, { n: 40 }]) },
  { name: 'mantle', parkour: { climbing: 60, jumping: 40 }, start: [-5.5, 0.5, -6.0], offsetAt: 40, frames: script([
    { n: 20 }, { n: 12, f: 1 }, { n: 6, f: 1, keys: 'jump' }, { n: 60, f: 1 }, { n: 30 }, { n: 20, f: -1, keys: 'run' }, { n: 30 }]) },
  { name: 'free_climb', parkour: { climbing: 30, jumping: 20 }, start: [5.5, 0.5, -2.6], offsetAt: 200, frames: script([
    { n: 10 }, { n: 300, f: 1 }, { n: 60, f: 1, s: 1 }, { n: 40 }, { n: 4, f: -1, keys: 'jump' }, { n: 100 }]) },
];

// ---- the state each frame (tests/carry.rs builds the same, in the same order) -------------------------------------
const KINDS = ['mantle', 'vault', 'catch', 'corner', 'lower', 'leap', 'wallrun', 'reach'];
const EVENTS = ['move', 'hold', 'release', 'launch', 'gripLow'];
const n_ = (x) => (x == null ? NaN : x);
const keyOf = (k) => (k == null ? -1 : k === 'ground' ? 0 : k === 'deck' ? 1 : 2);
function stateOf(m) {
  const v = [], names = [];
  const put = (name, x) => { names.push(name); v.push(typeof x === 'boolean' ? (x ? 1 : 0) : n_(x)); };
  const put3 = (name, a) => { for (let i = 0; i < 3; i++) put(`${name}${i}`, a ? a[i] : NaN); };
  const pose = (name, c) => { put3(`${name}T`, c?.t); for (let i = 0; i < 9; i++) put(`${name}R${i}`, c?.r ? c.r[i] : NaN); };
  put3('pos', m.pos); put3('prevPos', m._prevPos);
  put('velY', m.velY); put('fallStart', m.fallStart); put('grounded', m.grounded); put('falling', m.falling); put('jumping', m.jumping);
  put('groundKey', keyOf(m.groundKey)); put('carriedYaw', m.carriedYaw); put3('origin', m.origin); put('eyeFeetY', m._eyeFeetY);
  put3('climbCarried', m._climbCarried); put('classic', !!m.climb?.isClimbing);
  const w = m._wall;
  put('wall', !!w); put('wallHang', w?.mode === 'hang'); put3('wallN', w?.normal); put('wallLip', w?.lipY); put('wallKey', w ? keyOf(w.key) : NaN);
  pose('wallCarrier', w?.carrier);
  const mv = m._pkMove;
  put('mv', !!mv); put('mvKind', mv ? KINDS.indexOf(mv.kind) : NaN); put('mvT', mv?.t); put3('mvFrom', mv?.from); put3('mvUp', mv?.up); put3('mvTo', mv?.to);
  put('mvHangLip', mv?.hang?.lipY); put3('mvHangN', mv?.hang?.normal); put('mvKey', mv ? keyOf(mv.key) : NaN); pose('mvCarrier', mv?.carrier);
  put('next', !!mv?.next);
  // what the climb's readers see (climbRigInput, climbFeel, climbSounds)
  put('onWall', m.onWall); put('hanging', m.hanging); put3('wallNormal', m.wallNormal); put('holdLip', m.climbHold?.lipY);
  put3('flight', m.climbFlight?.dir); put('grip', m.grip); put3('track', m.climbTrackPos()); put3('feet', m.bodyFeetAt());
  const cm = m.climbMove;
  put('cmSpeed', cm ? cm.speed ?? 0 : NaN); put('cmSplit', cm ? cm.split ?? 0.5 : NaN); put('cmTurn', cm ? cm.turn ?? 0 : NaN); put('cmExit', cm ? !!cm.exit : NaN);
  put('cmDur', cm?.dur); put3('cmWall', cm?.wall?.normal);
  put('events', m.climbEvents.length);
  m.climbEvents.forEach((e, i) => {
    const p = `ev${i}`;
    put(`${p}type`, EVENTS.indexOf(e.type)); put(`${p}kind`, e.kind ? KINDS.indexOf(e.kind) : NaN); put(`${p}mode`, e.mode ? (e.mode === 'hang' ? 0 : 1) : NaN);
    for (const k of ['dur', 'rise', 'split', 'speed', 'turn', 'along', 'up']) put(`${p}${k}`, e[k]);
    put(`${p}way0`, e.way?.[0]); put(`${p}way1`, e.way?.[1]); put3(`${p}normal`, e.normal); put3(`${p}dir`, e.dir);
  });
  return { v, names };
}

function runTrace(trace) {
  const col = new Collider();
  const base = [0, 0, 0];
  let ground = [0, 0, 0];
  let pose = poseAt(0, base);
  col.addMesh('ground', groundTris(), idx(18), IDENTITY, () => ground);
  const dt0 = deckTris();
  col.addMesh('deck', dt0, idx(dt0.length), IDENTITY, () => pose.T, () => pose.R, true);
  const opts = {};
  const random = Math.random;
  if (trace.climb) {
    opts.climbing = { inputs: () => ({ ...trace.climb }), tally: () => {}, say: () => {} };
    opts.travelling = () => false;
    const r = rng(7);
    Math.random = r;
  } else {
    Math.random = () => { throw new Error('the carry traces draw nothing but the classic climb'); };
  }
  if (trace.parkour) {
    const inputs = { khajiit: false, enhanced: false, fatigue: 1, load: 0, ...trace.parkour };
    opts.parkour = { enabled: () => true, leap: () => true, inputs: () => ({ ...inputs }), tally: () => {}, say: () => {}, hold: () => false };
  }
  const m = new PlayerMotor(col, { speed: 50, running: 30, swimming: 30 }, opts);
  for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = trace.start[i];
  const hashes = [], vecs = [];
  let names = null, tt = 0, events = 0, carries = 0;
  const seen = new Set();
  try {
    trace.frames.forEach(([dt, yaw, f, s, bits], k) => {
      tt += dt;
      const was = pose;
      pose = poseAt(tt, base);
      col.posesMoved();
      const p = [m.pos[0], m.pos[1], m.pos[2]];
      if ((m.grounded && m.groundKey === 'deck') || m.climb?.isClimbing || ((m.onWall || m._pkMove) && k % 3 === 0)) {
        const q = carried(p, was, pose);
        m.carryBy(q[0] - p[0], q[1] - p[1], q[2] - p[2]);
        m.carryTurn(pose.a - was.a);
        carries++;
      }
      if (k === trace.offsetAt) {
        for (let i = 0; i < 3; i++) { base[i] += OFFSET[i]; ground[i] += OFFSET[i]; }
        ground = [...ground];
        pose = poseAt(tt, base);
        col.posesMoved();
        m.offsetOrigin(OFFSET);
      }
      m.update(dt, inputOf(f, s, bits), yaw + pose.a, 0);
      events += m.climbEvents.length;
      if (m._wall) seen.add(`wall:${m._wall.mode}`);
      if (m._pkMove) seen.add(`mv:${m._pkMove.kind}`);
      if (m.climb?.isClimbing) seen.add('classic');
      if (m.grounded) seen.add(`ground:${m.groundKey}`);
      const st = stateOf(m);
      names ??= st.names;
      hashes.push(hashOf(st.v));
      if (FULL) vecs.push({ names: st.names.length === names.length ? undefined : st.names, v: st.v.map(hex) });
    });
  } finally {
    Math.random = random;
  }
  if (FULL) full[trace.name] = { names, frames: vecs };
  // each row as the entries that changed since the last: [index, value, ...]
  let last = null;
  const rows = trace.frames.map((r) => {
    const row = [hex(r[0]), hex(r[1]), hex(r[2]), hex(r[3]), r[4]];
    const d = row.flatMap((x, i) => (last && last[i] === x ? [] : [i, x]));
    last = row;
    return d;
  });
  return { name: trace.name, climb: trace.climb ?? null, parkour: trace.parkour ?? null, start: trace.start.map(hex), offsetAt: trace.offsetAt, rows,
    hashes: hashes.join(''), info: `${rows.length} frames, ${carries} carried, ${events} events; ${[...seen].sort().join(' ')}` };
}

const full = {};
const runs = TRACES.map(runTrace);
const out = join(here, 'fixtures', 'carry');
mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'carry.json'), JSON.stringify({ traces: runs.map(({ info, ...t }) => t) }));
if (FULL) {
  mkdirSync(join(here, 'fixtures', 'carry-full'), { recursive: true });
  writeFileSync(join(here, 'fixtures', 'carry-full', 'full.json'), JSON.stringify(full));
}
console.log(`carry fixture: ${runs.length} traces, ${runs.reduce((n, t) => n + t.rows.length, 0)} frames`);
for (const r of runs) console.log(`  ${r.name}: ${r.info}`);
