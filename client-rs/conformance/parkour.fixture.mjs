// The enhanced climb's laws (src/player/parkour.js) over synthetic geometry: every exported sense*/plan*/helper called
// directly, each probe a chain (the ledge, then what the motor asks of it: the vault, the clamber, the over-hang, the
// hand-hold, the catch, the leaps, the eave, the edge, the wall run, the drop). crates/dfo-motor/tests/parkour.rs runs
// the same chains and compares every number's bits. Then a real PlayerMotor with parkour deps runs scripted input over
// the same course, its whole state recorded each frame. A number is written as its IEEE hex; a string (a bucket key, a
// refusal's reason) as itself. Committed: inputs and hashes of the answers; the answers themselves go to the
// git-ignored fixtures/parkour-full/, where the test reads them to show a mismatch. PK_DEBUG=<trace> prints a trace.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as P from '../../src/player/parkour.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const here = dirname(fileURLToPath(import.meta.url));
const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => (buf.setFloat64(0, x), buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0'));
const b64 = (nums) => Buffer.from(new Float64Array(nums).buffer).toString('base64');
/** Numbers to hex, all the way down. */
const enc = (v) => {
  if (typeof v === 'number') return hex(v);
  if (v == null) return null;
  if (Array.isArray(v)) return v.map(enc);
  if (typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, enc(x)]));
  return v;
};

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
/** A prism along x over [x0, x1] whose (z, y) profile is the convex polygon `pts`, capped at both ends. */
function prism(t, x0, x1, pts) {
  for (let i = 0; i < pts.length; i++) {
    const [za, ya] = pts[i], [zb, yb] = pts[(i + 1) % pts.length];
    quad(t, [x0, ya, za], [x0, yb, zb], [x1, yb, zb], [x1, ya, za]);
  }
  for (let i = 1; i + 1 < pts.length; i++) {
    t.push(x0, pts[0][1], pts[0][0], x0, pts[i][1], pts[i][0], x0, pts[i + 1][1], pts[i + 1][0]);
    t.push(x1, pts[0][1], pts[0][0], x1, pts[i + 1][1], pts[i + 1][0], x1, pts[i][1], pts[i][0]);
  }
}
function tiles(t, y, x0, x1, z0, z1) {
  for (let x = x0; x < x1; x += 8) for (let z = z0; z < z1; z += 8) quad(t, [x, y, z], [x, y, z + 8], [x + 8, y, z + 8], [x + 8, y, z]);
}

/** The course: features along x, each with its near face at z = 2 (approached looking +z), on a tiled floor. */
function course() {
  const b = (key, f) => {
    const t = [];
    f(t);
    return { key, tris: t };
  };
  return [
    b('floor', (t) => tiles(t, 0, -24, 88, -8, 16)),
    b('rail', (t) => solid(t, [-18, 0, 2], [-14, 1.0, 2.15])),
    b('block', (t) => solid(t, [-12, 0, 2], [-8, 1.4, 6])),
    b('wall', (t) => solid(t, [-6, 0, 2], [-2, 2.3, 6])),
    b('sill', (t) => {
      solid(t, [0, 0, 2], [4, 6, 6]);
      solid(t, [0, 2.3, 1.85], [4, 2.4, 2]);
      solid(t, [0, 3.5, 1.85], [4, 3.6, 2]);
    }),
    b('crest', (t) => prism(t, 6, 10, [[2, 0], [2, 2.2], [2.4, 0.6], [2.4, 0]])),
    b('eave', (t) => {
      solid(t, [12, 0, 2.4], [16, 3, 6]);
      prism(t, 12, 16, [[2.0, 3.0], [4.2, 4.6], [4.2, 3.0]]);
    }),
    b('platform', (t) => solid(t, [18, 0, 2], [24, 3, 8])),
    b('table', (t) => solid(t, [26, 0.9, 2], [28, 0.93, 4])),
    b('crack', (t) => {
      solid(t, [30, 0, 2], [34, 1.6, 4]);
      solid(t, [30, 1.625, 2], [34, 2.2, 4]);
    }),
    b('roof', (t) => {
      solid(t, [36, 0, 2], [42, 3, 8]);
      solid(t, [36, 3, 7.8], [42, 3.9, 8]);
    }),
    b('pair', (t) => {
      solid(t, [44, 0, 2], [46, 2.3, 6]);
      solid(t, [47.5, 0, 2], [49.5, 2.3, 6]);
    }),
    b('tower', (t) => {
      solid(t, [52, 0, 2], [56, 7, 6]);
      solid(t, [52, 2.3, 1.85], [56, 2.4, 2]);
      solid(t, [52, 3.5, 1.85], [56, 3.6, 2]);
      solid(t, [52, 4.6, 1.85], [56, 4.7, 2]);
    }),
    b('slope', (t) => prism(t, 58, 62, [[2, 0], [2, 1.5], [3.2, 2.1], [6, 2.1], [6, 0]])),
    b('steep', (t) => prism(t, 64, 68, [[2, 0], [2, 1.2], [3, 2.63], [3, 0]])),
    b('seam', (t) => {
      solid(t, [76, 0, 2], [80, 6, 6]);
      solid(t, [77.6, 2.0, 1.7], [80, 4.0, 2]);
    }),
    b('cliff', (t) => solid(t, [82, 0, 2], [86, 8, 6])),
    b('stairs', (t) => {
      solid(t, [70, 0, 1.5], [74, 0.3, 2]);
      solid(t, [70, 0, 2], [74, 1.4, 6]);
    }),
  ];
}

// ---- the chains -----------------------------------------------------------------------------------------------------
const ledgeOut = (L) =>
  L.ok
    ? { lipY: L.lipY, rise: L.rise, normal: L.normal, into: L.into, face: L.face, depth: L.depth, faceKey: L.faceKey,
        mantle: L.mantle ? { up: L.mantle.up, top: L.mantle.top, crouch: !!L.mantle.crouch, split: L.mantle.split, arc: L.mantle.arc, key: L.mantle.key ?? null } : null,
        why: L.why, crest: !!L.crest }
    : { why: L.why };
const overOut = (o) => (o ? { up: o.up, over: o.over, depth: o.depth, floorY: o.floorY, key: o.key ?? null } : null);
const gripOut = (g) => (g ? { lipY: g.lipY, normal: g.normal, face: g.face, feet: g.feet, key: g.key ?? null, eave: !!g.eave } : null);
const moveOut = (m) =>
  m
    ? { kind: m.kind, from: m.from, up: m.up, to: m.to, split: m.split, arc: m.arc, dur: m.dur, crouch: !!m.crouch, stand: !!m.stand,
        exit: m.exit ?? null, exitVy: m.exitVy ?? 0, hang: m.hang ? { normal: m.hang.normal, lipY: m.hang.lipY } : null,
        wall: m.wall ? m.wall.normal : null, bill: m.bill !== false, key: m.key ?? null, next: moveOut(m.next ?? null) }
    : null;
/** A move's path sampled, then shifted and carried by a turned pose (offsetMove, carryMove on a copy). */
function moveRide(m) {
  const pts = [0, 0.1, 0.37, 0.5, 0.8, 1, 1.3].map((t) => P.movePoint(m, t));
  const copy = structuredClone(m);
  P.offsetMove(copy, [0.25, -1.5, 3.75]);
  const c2 = structuredClone(m);
  const c = Math.cos(0.3), s = Math.sin(0.3);
  P.carryMove(c2, { t: [1, 0.5, -2], r: null }, { t: [1.2, 0.4, -2.3], r: [c, 0, -s, 0, 1, 0, s, 0, c] });
  return { pts, offset: moveOut(copy), carried: moveOut(c2) };
}

const OPTS = (low, high, height = 1.8, footing = false) => ({ low, high, radius: 0.35, stand: 1.8, crouch: 0.9, height, footing });

function chain(c, feet, dir, opts, skill, jumping) {
  const out = {};
  const L = P.senseLedge(c, feet, dir, opts);
  out.ledge = ledgeOut(L);
  if (L.ok) {
    const vault = P.senseVault(c, feet, L, opts);
    const over = P.senseOver(c, feet, L, opts, P.PARKOUR_OVER_DROP);
    const over2 = P.senseOver(c, feet, L, opts, P.PARKOUR_HANG_DROP + P.PARKOUR_VAULT_CLEAR);
    const oh = P.senseOverHang(c, feet, L, opts);
    Object.assign(out, { vault: overOut(vault), over: overOut(over), over2: overOut(over2), overHang: oh ? { up: oh.up, over: oh.over, grip: gripOut(oh.grip) } : null });
    if (L.mantle) {
      const m = P.planMantle(feet, L, skill);
      out.mantle = moveOut(m);
      out.mantleRide = moveRide(m);
    }
    if (over) out.clamber = moveOut(P.planClamber(feet, L, over, skill));
    if (vault) out.vaultMove = moveOut(P.planVault(feet, L, vault, jumping, 2.75));
    if (vault) out.vaultSlow = moveOut(P.planVault(feet, L, vault, jumping, 0));
    if (oh) {
      const m = P.planOverHang(feet, L, oh, skill);
      out.overHangMove = moveOut(m);
      out.overHangRide = moveRide(m);
    }
    const g = P.senseGrip(c, L.face, L.normal, L.lipY, opts);
    out.grip = gripOut(g);
    out.gripPlain = gripOut(P.senseGrip(c, L.face, L.normal, L.lipY, opts, false, false));
    if (g) {
      out.catchClear = P.catchClear(c, feet, g, 1.8);
      const m = P.planCatch(feet, g);
      out.catch = moveOut(m);
      out.catchRide = moveRide(m);
      out.moveClear = P.moveClear(c, m, 0.9);
      out.eaveLedge = ledgeOut(P.senseEaveLedge(c, g.feet, g, opts));
      out.hang = hangChain(c, g, skill, jumping);
    }
  }
  out.eaveAhead = gripOut(P.senseEaveAhead(c, feet, dir, opts));
  const run = P.senseWallRun(c, feet, dir, P.wallRunHeight(skill, jumping), opts.high + P.PARKOUR_AIR_REACH, opts);
  out.wallRun = run ? { up: run.up, to: run.to, grip: gripOut(run.grip), normal: run.normal, key: run.key ?? null } : null;
  if (run) out.wallRunMove = moveOut(P.planWallRun(feet, run));
  out.drop = P.senseDrop(c, feet, dir, 0.35, P.PARKOUR_RUNLEAP_EDGE);
  const contact = (reach) => {
    const w = P.wallContact(c, feet, dir, opts.height, 0.35, reach);
    return w ? { dist: w.dist, normal: w.normal, key: w.key ?? null } : null;
  };
  out.contact = [contact(P.PARKOUR_CONTACT), contact(P.PARKOUR_WALL_REACH)];
  const e = P.senseEdge(c, feet, dir, opts);
  out.edge = e ? gripOut(e.grip) : null;
  if (e) out.lower = moveOut(P.planLower(feet, e.grip, skill));
  out.fits = [P.capsuleFits(c, feet, 1.8), P.capsuleFits(c, feet, 0.9), P.bandsClear(c, feet, 1.8)];
  return out;
}

/** From a hang under `g`: the hold asked again along the lip (the shimmy's asks), a corner's move, and the leaps. */
function hangChain(c, g, skill, jumping) {
  const opts = OPTS(0, 0);
  const n = g.normal, back = 0.35 + P.PARKOUR_HANG_GAP;
  const face = [g.feet[0] - n[0] * back, 0, g.feet[2] - n[2] * back];
  const out = {};
  out.along = [-0.6, -0.2, 0.15, 0.5, 1.1].map((d) => {
    const at = [face[0] - n[2] * d, 0, face[2] + n[0] * d];
    return [gripOut(P.senseGrip(c, at, n, g.lipY, opts)), gripOut(P.senseGrip(c, at, n, g.lipY, opts, false))];
  });
  const mid = [g.feet[0] + n[0] * 0.3, g.feet[1] + 0.05, g.feet[2] + n[2] * 0.3];
  out.corner = moveOut(P.planCorner(g.feet, mid, g, skill, 117));
  const held = { face: [face[0], g.lipY, face[2]], normal: n, lipY: g.lipY, feet: g.feet };
  const leap = (way, reach, side) => {
    const h = P.senseLeapHold(c, g.feet, held, way, reach, opts, side);
    return h ? { grip: gripOut(h), up: h.up, split: h.split, move: moveOut(P.planLeap(g.feet, h, jumping)) } : null;
  };
  out.leapUp = leap('up', P.leapUpReach(jumping), 0);
  out.leapRight = leap('side', P.leapSideReach(jumping), 1);
  out.leapLeft = leap('side', P.leapSideReach(jumping), -1);
  out.wallAbove = !!P.wallContact(c, [g.feet[0], g.lipY + P.PARKOUR_LIP_FOLLOW, g.feet[2]], [-n[0], 0, -n[2]], 1.8, 0.35, P.PARKOUR_WALL_REACH);
  out.crest = P.crestTop(c, [g.feet[0], 0, g.feet[2]], [-n[0], 0, -n[2]], back, g.lipY - 0.1, g.lipY + 0.1);
  return out;
}

/** Probes: feet before each feature looking at it, on the ground and in the air, and atop the high ones looking off. */
function probes() {
  const list = [];
  const FEATURES = [-16, -10, -4, 2, 8, 14, 21, 27, 32, 39, 45, 47, 54, 60, 66, 72];
  const yawOf = (a) => [Math.sin(a), 0, Math.cos(a)];
  let k = 0;
  for (const xc of FEATURES) {
    for (const dx of [0, 0.7]) {
      for (const z of [1.25, 1.55]) {
        for (const a of [0, 0.4, -0.7]) {
          k++;
          const skill = [0, 35, 80, 100][k % 4], jumping = [10, 60, 100][k % 3];
          const reach = P.parkourReach(skill, [0, 0.8][k % 2]);
          const feet = [xc + dx, 0, z];
          list.push({ feet, dir: yawOf(a), opts: OPTS(0.5, reach, k % 5 === 0 ? 0.9 : 1.8, true), skill, jumping });
          for (const y of [[0.45, 1.1][k % 2]]) list.push({ feet: [xc + dx, y, z], dir: yawOf(a), opts: OPTS(P.PARKOUR_AIR_LOW, reach + P.PARKOUR_AIR_REACH), skill, jumping });
          // a hang's band (the climb up from a hang)
          list.push({ feet: [xc + dx, 0.75, z + 0.25], dir: yawOf(a), opts: OPTS(P.PARKOUR_HANG_DROP - 0.3, P.PARKOUR_HANG_DROP + 0.2), skill, jumping });
        }
      }
    }
  }
  // atop the platform, the roof and the block, walking off each edge
  for (const [x, y, z, a] of [[21, 3, 2.3, Math.PI], [20, 3, 2.42, Math.PI + 0.3], [23.5, 3, 4, Math.PI / 2], [18.4, 3, 5, -Math.PI / 2],
    [39, 3, 7.3, 0], [37, 3, 7.3, 0.3], [39, 3, 2.3, Math.PI], [-10, 1.4, 2.3, Math.PI], [-10, 1.4, 5.7, 0], [21, 3, 7.5, 0], [-4, 2.6, 2.4, Math.PI],
    [8, 0, 3.0, Math.PI], [60, 2.1, 3.4, Math.PI], [60, 2.1, 5.6, 0]]) {
    for (const s of [0, 60]) list.push({ feet: [x, y, z], dir: yawOf(a), opts: OPTS(0.5, P.parkourReach(s), 1.8, true), skill: s, jumping: 100 - s });
    list.push({ feet: [x, y, z], dir: yawOf(a), opts: OPTS(0.5, 2.1, 0.9, true), skill: 50, jumping: 50 });
  }
  return list;
}

const laws = () => {
  const xs = [-10, 0, 1e-9, 12.5, 37, 50, 99.99, 100, 101, 140, 175, 200, NaN];
  const out = [];
  for (const s of xs) {
    for (const t of [0, 0.3, 0.75, 1, 1.4]) {
      out.push({
        in: [s, t],
        out: [P.parkourReach(s, t), P.parkourCatchHold(s), P.gripSeconds(s, t), P.shimmySpeed(s, s), P.freeClimbSpeed(4.2 + t, s, t > 0.5, s),
          P.freeStartSeconds(s), P.mantleDuration(t * 2 - 0.5, s), P.vaultDuration(t * 2 - 0.5, s), P.lowerDuration(s), P.leapSideReach(s),
          P.leapUpReach(s), P.leapSpeed(s), P.ejectLaunch(s).out, P.ejectLaunch(s).up, P.runLeapLaunch(s, 20 - t).along, P.runLeapLaunch(s, 20 - t).up,
          P.wallRunHeight(s, t * 100)],
        skill: [P.parkourSkill({ climbing: s, khajiit: t > 0.5, enhanced: t > 0.9 }), P.jumpingSkill({ jumping: s })],
      });
    }
  }
  return out;
};
const CONSTS = { facingDot: P.PARKOUR_FACING_DOT, topMinNy: P.PARKOUR_TOP_MIN_NY, topRun: P.PARKOUR_TOP_RUN, cornerLook: P.PARKOUR_CORNER_LOOK,
  faceFollow: P.PARKOUR_FACE_FOLLOW, edgeFloorNy: P.PARKOUR_EDGE_FLOOR_NY, wallMaxNy: P.PARKOUR_WALL_MAX_NY };

/** The canonical text of an encoded value - keys sorted - and its FNV-1a 64, as tests/parkour.rs writes and hashes it. */
const canon = (v) =>
  v === null || typeof v !== 'object'
    ? JSON.stringify(v)
    : Array.isArray(v)
      ? `[${v.map(canon).join(',')}]`
      : `{${Object.keys(v).sort().map((k) => `${JSON.stringify(k)}:${canon(v[k])}`).join(',')}}`;
const fnv64 = (s) => {
  let h = 0xcbf29ce484222325n;
  for (let i = 0; i < s.length; i++) h = ((h ^ BigInt(s.charCodeAt(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
  return h.toString(16).padStart(16, '0');
};

const buckets = course();
const collider = colliderOfPlace({ buckets });
const list = probes();
const outs = list.map((p) => enc(chain(collider, p.feet, p.dir, p.opts, p.skill, p.jumping)));
// committed: each probe's input and the hash of its whole answer; the answers themselves go to parkour-full/
// (git-ignored, for reading a mismatch)
const input = (p) => enc([...p.feet, ...p.dir, p.opts.low, p.opts.high, p.opts.height, p.skill, p.jumping]).concat(p.opts.footing);
const outDir = join(here, 'fixtures', 'parkour');
const fullDir = join(here, 'fixtures', 'parkour-full');
mkdirSync(outDir, { recursive: true });
mkdirSync(fullDir, { recursive: true });
writeFileSync(join(outDir, 'scenes.json'), JSON.stringify({ course: buckets.map((b) => ({ key: b.key, tris: b64(b.tris) })) }));
writeFileSync(join(outDir, 'pure.json'), JSON.stringify({ consts: enc(CONSTS), laws: enc(laws()), cases: list.map((p, i) => [input(p), fnv64(canon(outs[i]))]) }));
writeFileSync(join(fullDir, 'pure.json'), JSON.stringify(outs));

const tally = {};
for (const o of outs) for (const [k, v] of Object.entries(o)) if (v != null && v !== false && !(k === 'ledge' && !v.lipY)) tally[k] = (tally[k] ?? 0) + 1;
console.log(`parkour fixture: ${list.length} probes; answered: ${JSON.stringify(tally)}`);

// ---- the motor's lane: a real PlayerMotor with parkour deps through scripted input -----------------------------------
const { PlayerMotor, FIXED_DT } = await import('../../src/player/motor.js');
const { inputOf, IN_DT_MAX } = await import('../../src/net/gsWire.js');

const BIT = { run: 1, autoRun: 2, back: 4, sneak: 8, jump: 16, up: 32, down: 64, crouch: 128 };
const bitsOf = (names = '') => names.split(/\s+/).filter(Boolean).reduce((s, n) => s | BIT[n], 0);
/** Frames from segments `{ n, f, s, keys, yaw, turn, dt, off }` (`off`: the lane's switch answers no). */
function script(segs) {
  const frames = [];
  let yaw = 0;
  for (const g of segs) {
    if (g.yaw != null) yaw = g.yaw;
    for (let i = 0; i < g.n; i++) {
      frames.push([Math.min(g.dt ?? FIXED_DT, IN_DT_MAX), yaw, g.f ?? 0, g.s ?? 0, bitsOf(g.keys), g.off ? 0 : 1]);
      yaw += g.turn ?? 0;
    }
  }
  return frames;
}
const N = Math.PI;
const TRACES = [
  { name: 'mantle', start: [-10, 0, 0.9], frames: script([{ n: 20 }, { n: 12, f: 1 }, { n: 6, f: 1, keys: 'jump' }, { n: 60, f: 1 }, { n: 30 }]) },
  { name: 'mantle_skilled', inputs: { climbing: 90, jumping: 40 }, start: [-11, 0, 1.1], frames: script([{ n: 20 }, { n: 4, f: 1, keys: 'jump' }, { n: 50, f: 1 }]) },
  { name: 'vault', start: [-16, 0, -2], frames: script([{ n: 10 }, { n: 30, f: 1, keys: 'run' }, { n: 8, f: 1, keys: 'run jump' }, { n: 60, f: 1, keys: 'run' }, { n: 30 }]) },
  { name: 'clamber', start: [-15, 0, 1.25], frames: script([{ n: 20 }, { n: 6, keys: 'jump' }, { n: 80 }]) },
  { name: 'catch_hang', inputs: { climbing: 40, jumping: 30 }, start: [-4, 0, 1.3], frames: script([
    { n: 20 }, { n: 30, keys: 'jump' }, { n: 40 }, { n: 60, s: 1 }, { n: 40 }, { n: 80, s: -1 }, { n: 20 }, { n: 4, f: 1 }, { n: 60, f: 1 }, { n: 40 }]) },
  { name: 'hang_corner', inputs: { climbing: 70, jumping: 30 }, start: [-2.6, 0, 1.3], frames: script([
    { n: 20 }, { n: 30, keys: 'jump' }, { n: 20 }, { n: 160, s: 1 }, { n: 20 }, { n: 100, s: -1 }, { n: 30 }]) },
  { name: 'hang_drop', inputs: { climbing: 60, jumping: 0 }, start: [-4.5, 0, 1.3], frames: script([{ n: 20 }, { n: 30, keys: 'jump' }, { n: 30 }, { n: 2, keys: 'crouch' }, { n: 60 }]) },
  { name: 'hang_eject', inputs: { climbing: 50, jumping: 90 }, start: [-3.5, 0, 1.3], frames: script([
    { n: 20 }, { n: 30, keys: 'jump' }, { n: 30 }, { n: 3, f: -1 }, { n: 3, f: -1, keys: 'jump' }, { n: 90 }]) },
  { name: 'hang_down', inputs: { climbing: 45, jumping: 0 }, start: [-5, 0, 1.3], frames: script([{ n: 20 }, { n: 30, keys: 'jump' }, { n: 30 }, { n: 90, f: -1 }, { n: 30 }]) },
  { name: 'leap_side', inputs: { climbing: 50, jumping: 80 }, start: [45.4, 0, 1.3], frames: script([
    { n: 20 }, { n: 30, keys: 'jump' }, { n: 30 }, { n: 4, s: 1 }, { n: 4, s: 1, keys: 'jump' }, { n: 80 }, { n: 4, f: 1 }, { n: 60, f: 1 }]) },
  { name: 'lower', start: [21, 3, 3.2], frames: script([
    { n: 20 }, { n: 2, keys: 'crouch' }, { n: 20 }, { n: 80, f: 1, yaw: N }, { n: 30 }, { n: 4, f: 1 }, { n: 60, f: 1 }, { n: 20 }]) },
  { name: 'lower_drop', start: [22, 3, 3.0], frames: script([
    { n: 20 }, { n: 2, keys: 'crouch' }, { n: 20 }, { n: 60, f: 1, yaw: N }, { n: 30 }, { n: 2, keys: 'crouch' }, { n: 80 }]) },
  { name: 'over_hang', start: [39, 3, 7.0], frames: script([{ n: 20, yaw: 0 }, { n: 6, keys: 'jump' }, { n: 120 }, { n: 4, f: 1 }, { n: 60, f: 1 }]) },
  { name: 'run_leap', inputs: { climbing: 10, jumping: 70 }, start: [21, 3, 3], frames: script([
    { n: 10, yaw: 0 }, { n: 30, f: 1, keys: 'run' }, { n: 6, f: 1, keys: 'run jump' }, { n: 120, f: 1 }]) },
  { name: 'late_leap', start: [20, 3, 4], frames: script([{ n: 10, yaw: 0 }, { n: 34, f: 1, keys: 'run' }, { n: 4, f: 1, keys: 'run jump' }, { n: 100 }]) },
  { name: 'wall_run', inputs: { climbing: 60, jumping: 60 }, start: [21, 0, -4], frames: script([
    { n: 10, yaw: 0 }, { n: 40, f: 1, keys: 'run' }, { n: 6, f: 1, keys: 'run jump' }, { n: 60, f: 1 }, { n: 60, f: 1, keys: 'jump' }, { n: 40 }]) },
  { name: 'free_climb', inputs: { climbing: 30, jumping: 20 }, start: [2.5, 0, 1.0], frames: script([
    { n: 10, yaw: 0 }, { n: 300, f: 1 }, { n: 60, f: 1, s: 1 }, { n: 40 }, { n: 60, f: -1 }, { n: 120, f: 1 }, { n: 6, keys: 'crouch' }, { n: 60 }]) },
  { name: 'free_climb_tower', inputs: { climbing: 100, jumping: 50 }, start: [53, 0, 1.0], frames: script([
    { n: 10, yaw: 0 }, { n: 500, f: 1 }, { n: 4, f: 1, keys: 'jump' }, { n: 200, f: 1 }]) },
  { name: 'free_climb_tired', inputs: { climbing: 0, jumping: 0, fatigue: 0.1, load: 0.9 }, start: [84, 0, 1.0], frames: script([
    { n: 10, yaw: 0 }, { n: 400, f: 1 }, { n: 100, s: -1 }, { n: 200 }]) },
  { name: 'leap_up', inputs: { climbing: 75, jumping: 80 }, start: [54, 0, 1.3], frames: script([
    { n: 20 }, { n: 30, keys: 'jump' }, { n: 30 }, { n: 4, keys: 'jump' }, { n: 80 }, { n: 4, keys: 'jump' }, { n: 80 }, { n: 60, f: 1 }]) },
  { name: 'sidestep', inputs: { climbing: 60, jumping: 10 }, start: [77.5, 0, 1.0], frames: script([
    { n: 10, yaw: 0 }, { n: 400, f: 1 }, { n: 60, f: 1, s: 1 }, { n: 100, f: 1 }]) },
  { name: 'free_climb_jumps', inputs: { climbing: 70, jumping: 70 }, start: [83, 0, 1.0], frames: script([
    { n: 10, yaw: 0 }, { n: 60, f: 1 }, { n: 20, f: 1 }, { n: 4, s: 1, keys: 'jump' }, { n: 60 }, { n: 60, f: 1 }, { n: 4, f: -1, keys: 'jump' }, { n: 100 }]) },
  { name: 'free_rest', inputs: { climbing: 35, jumping: 35, fatigue: 0.6 }, start: [85, 0, 1.0], frames: script([
    { n: 10, yaw: 0 }, { n: 90, f: 1 }, { n: 120 }, { n: 40, s: -1 }, { n: 60, f: -1 }, { n: 40 }]) },
  { name: 'crest', start: [8, 0, 1.0], frames: script([{ n: 10, yaw: 0 }, { n: 6, f: 1, keys: 'jump' }, { n: 120, f: 1 }, { n: 60 }]) },
  { name: 'eave', inputs: { climbing: 80, jumping: 50 }, start: [14, 0, 1.6], frames: script([
    { n: 10, yaw: 0 }, { n: 30, f: 1 }, { n: 200, f: 1 }, { n: 30, keys: 'jump' }, { n: 100, f: 1 }]) },
  { name: 'switch_off', inputs: { climbing: 60, jumping: 0 }, start: [-4, 0, 1.3], frames: script([{ n: 20 }, { n: 30, keys: 'jump' }, { n: 20 }, { n: 20, off: true }, { n: 40 }]) },
  { name: 'jitter', inputs: { climbing: 55, jumping: 55 }, start: [-10, 0, 0.6], frames: script([
    { n: 20, dt: 1 / 30 }, { n: 20, f: 1, keys: 'jump', dt: 1 / 144 }, { n: 40, f: 1, dt: 0.25 }, { n: 60, dt: 1 / 45 }]) },
];

const F64S = ['pos0', 'pos1', 'pos2', 'velY', 'groundedTime', 'fallStart', 'airVelX', 'airVelZ', 'moveForward', 'moveStrafe', 'moveSpeed',
  'heightTimer', 'heightTimerMax', 'standingHeightAdjustment', 'speed', 'grip', 'wallTally', 'pace', 'quiet', 'mvT', 'mvDur', 'mvFrom0', 'mvFrom1',
  'mvFrom2', 'mvUp0', 'mvUp1', 'mvUp2', 'mvTo0', 'mvTo1', 'mvTo2', 'mvSpeed', 'mvTurn', 'wallN0', 'wallN2', 'wallLip', 'wallPast', 'wallGap',
  'wallCornerRefused', 'wallCorner', 'stepWant', 'stepGone', 'stepDir', 'sideKey', 'sideS', 'fcT', 'offT', 'armT', 'leap0', 'leap2', 'odoH', 'odoV'];
const BOOLS2 = ['grounded', 'jumping', 'falling', 'isRunning', 'crouching', 'standing', 'movingLessThanHalfSpeed', 'jumpLatch', 'jumpWas', 'said',
  'onWall', 'seek', 'stuck', 'down', 'upRefused', 'warned', 'armAir', 'pkOn', 'leftWall', 'dropReq', 'crouchRestore', 'offOk', 'offOkSet'];
const q = (v) => (v == null ? NaN : v);
function stateOf2(m) {
  const mv = m._pkMove, w = m._wall, st = w?.sidestep;
  const f = [m.pos[0], m.pos[1], m.pos[2], m.velY, m.groundedTime, m.fallStart, m._airVelX, m._airVelZ, m.moveForward, m.moveStrafe, m.moveSpeed,
    m.heightTimer, m.heightTimerMax ?? 0.1, m.standingHeightAdjustment, m.speed, m.grip, m._wallTally, m._pkPace ?? 0, m._pkQuiet, q(mv?.t), q(mv?.dur),
    q(mv?.from[0]), q(mv?.from[1]), q(mv?.from[2]), q(mv?.up[0]), q(mv?.up[1]), q(mv?.up[2]), q(mv?.to[0]), q(mv?.to[1]), q(mv?.to[2]), q(mv && (mv.speed ?? 0)),
    q(mv && (mv.turn ?? 0)), q(w?.normal[0]), q(w?.normal[2]), q(w?.lipY), q(w?.past), q(w?.gap), q(w && (w.cornerRefused ?? 0)), q(w?.corner), q(st?.want), q(st?.gone),
    q(st?.dir), q(m._pkSide?.key), q(m._pkSide?.s), q(m._fcStart?.t), q(m._pkOffEdge?.t), q(m._pkArm?.t), q(m._pkLeap?.dir[0]), q(m._pkLeap?.dir[2]),
    m.odometer.h, m.odometer.v];
  const b = [m.grounded, m.jumping, m.falling, m.isRunning, m.crouching, m.standing, m.movingLessThanHalfSpeed, m._pkJumpLatch, m._pkJumpWas, m._pkSaid,
    !!w, !!w?.seek, !!w?.stuck, !!w?.down, !!w?.upRefused, !!w?.warned, !!m._pkArm?.air, m._pkOn, m._pkLeftWall, m._pkDropReq, m._pkCrouchRestore,
    !!m._pkOffEdge?.ok, m._pkOffEdge?.ok != null];
  const parkoured = m.parkoured == null ? '' : [].concat(m.parkoured).join(',');
  const s = [m.heightAction ?? '', mv?.kind ?? '', w?.mode ?? '', parkoured, w?.key ?? '', m.groundKey ?? '', mv?.key ?? '', mv?.next ? mv.next.kind : ''];
  return { f, b: b.reduce((s, v, i) => s + (v ? 2 ** i : 0), 0), s };
}

const mv0 = (m) => (m._pkMove ? `mv ${m._pkMove.kind} ${m._pkMove.t.toFixed(2)}` : '');
function runTrace(trace) {
  const inputs = { climbing: 25, jumping: 25, khajiit: false, enhanced: false, fatigue: 1, load: 0, ...(trace.inputs ?? {}) };
  let calls = '';
  let on = true;
  const deps = {
    enabled: () => ((calls += 'e'), on),
    leap: () => ((calls += 'l'), true),
    inputs: () => ((calls += 'i'), { ...inputs }),
    tally: () => (calls += 't'),
    say: (line) => (calls += `s(${line})`),
    hold: () => ((calls += 'h'), false),
  };
  const m = new PlayerMotor(collider, { speed: 50, running: 30, swimming: 30 }, { parkour: deps });
  for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = trace.start[i];
  const frames = [], states = [], lines = [];
  let was = null, lastRow = null;
  const kinds = new Set();
  for (const [dt, yaw, f, s, bits, enabled] of trace.frames) {
    on = !!enabled;
    calls = '';
    m.update(dt, inputOf(f, s, bits), yaw, 0);
    const row = [hex(dt), hex(yaw), hex(f), hex(s), bits, enabled];
    frames.push(row.flatMap((v, k) => (lastRow && lastRow[k] === v ? [] : [k, v])));
    lastRow = row;
    const now = stateOf2(m);
    if (now.s[3]) for (const k of now.s[3].split(',')) kinds.add(k);
    if (now.s[2]) kinds.add(`wall:${now.s[2]}`);
    if (now.s[1]) kinds.add(`mv:${now.s[1]}`);
    if (m._wall?.sidestep) kinds.add("sidestep");
    if (m._wall?.past != null) kinds.add("past");
    if (m._wall?.stuck) kinds.add("stuck");
    if (calls.includes("s(")) kinds.add("say");
    if (calls.includes("t")) kinds.add("tally");
    const c = [];
    now.f.forEach((v, i) => { if (!was || hex(was.f[i]) !== hex(v)) c.push([i, hex(v)]); });
    const st = { c };
    if (!was || was.b !== now.b) st.b = now.b;
    const sc = [];
    now.s.forEach((v, i) => { if (!was || was.s[i] !== v) sc.push([i, v]); });
    if (sc.length) st.s = sc;
    if (calls) st.d = calls;
    states.push(st);
    lines.push(line({ ...now, d: calls }));
    if (process.env.PK_DEBUG === trace.name) console.log(states.length - 1, [...m.pos].map((v) => v.toFixed(3)).join(' '), m.grounded ? 'G' : '-', now.s.join('|'), m._wall ? `lip ${m._wall.lipY}` : '', mv0(m), `grip ${m.grip.toFixed(3)}`);
    was = now;
  }
  return { name: trace.name, inputs: enc(inputs), start: trace.start.map(hex), frames, states, lines, kinds: [...kinds].sort() };
}

const line = (st) => `${st.f.map(hex).join(',')}|${st.b}|${st.s.join(';')}|${st.d}`;
const runs = TRACES.map(runTrace);
// committed: each trace's input and, every 50 frames, the hash of the frames' canonical state lines so far (as
// tests/parkour.rs writes them); the states themselves go to parkour-full/ (git-ignored, for reading a mismatch)
const committed = runs.map(({ kinds, lines, states, ...t }) => {
  const marks = [];
  let text = '';
  lines.forEach((l, i) => {
    text += l + '\n';
    if ((i + 1) % 50 === 0 || i + 1 === lines.length) marks.push([i, fnv64(text)]);
  });
  return { ...t, marks };
});
writeFileSync(join(outDir, 'traces.json'), JSON.stringify({ fields: F64S, bools: BOOLS2, traces: committed }));
writeFileSync(join(fullDir, 'traces.json'), JSON.stringify({ fields: F64S, bools: BOOLS2, traces: runs.map(({ kinds, lines, ...t }) => t) }));
for (const r of runs) console.log(`  ${r.name}: ${r.frames.length} frames; ${r.kinds.join(' ')}`);
