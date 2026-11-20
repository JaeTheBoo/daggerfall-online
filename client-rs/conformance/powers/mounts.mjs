// Mounts' client rules (crates/dfo-powers/src/mounts): Horse Cart and Cargo's law, its following and shafts, the
// runtime's two-wheel pose, the trailing pose cache, the wagon's wire record and transport.js's two leftovers, each
// run on the real JS and recorded for crates/dfo-powers/tests/mounts.rs. Deterministic: every draw is a seeded
// mulberry32. The following runs over a small fake world (planes and wall discs) the Rust test builds the same way.
import { powerCases } from './cases.mjs';
import * as law from '../../../src/systems/horse/horseCartLaw.js';
import * as fol from '../../../src/systems/horse/horseFollow.js';
import * as wire from '../../../src/systems/horse/horseCartWire.js';
import { solveTwoWheelPose } from '../../../src/systems/horse/horseCart.js';
import { createTrailingPoseCache } from '../../../src/systems/horse/trailingPoseCache.js';
import { isOnFoot, dismountOnTransition } from '../../../src/systems/transport.js';
import { quatLookRotation, quatFromBasis } from '../../../src/world/quat.js';

const { add, write } = powerCases();

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261121);
// inputs at four decimals keep the fixture small; the answers keep every bit
const num = (lo, hi) => Math.round((lo + R() * (hi - lo)) * 1e4) / 1e4;
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const odd = [0, -0, 1, -1, 1e-300, 2147483647.5, -2147483649, 1e10, NaN, Infinity, -Infinity];
const any = () => (R() < 0.15 ? pick(odd) : num(-50, 50));
const vec = () => [any(), any(), any()];
const fvec = (s = 50) => [num(-s, s), num(-s, s), num(-s, s)];
/** A JSON copy (undefined dropped), as the Rust side sees the answer. */
const j = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v, (_k, x) => (typeof x === 'number' && !Number.isFinite(x) ? `#num:${x}` : Object.is(x, -0) ? '#num:-0' : x))));
const tryOr = (f) => {
  try {
    return f();
  } catch (e) {
    return `throw:${e.message}`;
  }
};

// ---- transport.js
for (const m of ['Foot', 'Horse', 'Cart', 'Ship', 'Dragon'])
  for (const t of ['ToBuildingInterior', 'ToDungeonInterior', 'ToBuildingExterior', 'ToDungeonExterior', '', 'x']) {
    add('isOnFoot', [m], isOnFoot(m));
    add('dismountOnTransition', [m, t], dismountOnTransition(m, t));
  }

// ---- quat.js (the parts the pose runs on)
for (let i = 0; i < 150; i++) {
  const f = R() < 0.1 ? [0, 0, 0] : R() < 0.1 ? [0, num(-1, 1), 0] : fvec(3);
  const u = R() < 0.2 ? [0, 1, 0] : fvec(2);
  add('quatLookRotation', [f, u], quatLookRotation(f, u));
  const [r0, u0, f0] = [fvec(1), fvec(1), fvec(1)];
  add('quatFromBasis', [r0, u0, f0], quatFromBasis(r0, u0, f0));
}

// ---- horseCartLaw: vectors and conversions
for (let i = 0; i < 300; i++) {
  const a = vec(),
    b = vec();
  add('horizontalForward', [a], law.horizontalForward(a));
  add('horizontalRight', [a], law.horizontalRight(a));
  add('normalizeHeading', [a], law.normalizeHeading(a));
  add('angleBetween', [a, b], law.angleBetween(a, b));
  const m = R() < 0.2 ? pick([-1, 0, NaN, Infinity]) : num(0, 60);
  add('isWithinHorizontalDistance', [a, b, m], law.isWithinHorizontalDistance(a, b, m));
  add('horizontalDistance', [a, b], law.horizontalDistance(a, b));
  add('vdist', [a, b], law.vdist(a, b));
}
for (const v of [...odd, 3.7, -3.7, -0.5, 0.5, 2147483646.9, -2147483648.9, 123456.789])
  add('castWorldCoordinate', [v], tryOr(() => law.castWorldCoordinate(v)));
const ratios = [128, 0.5, 1, 0, -1, NaN, Infinity, 39.0625];
for (let i = 0; i < 200; i++) {
  const ratio = R() < 0.3 ? pick(ratios) : num(1, 200);
  // TAMRIEL-WIDE: world coordinates across all of Tamriel (8192 pixels of 32768 natives), past the Bay's 1000
  const pwx = R() < 0.5 ? num(0, 8192 * 32768) : num(0, 1000 * 32768),
    pwz = num(-500 * 32768, 0);
  const s = fvec(500),
    ps = fvec(500);
  add('sceneToWorld', [s, ps, pwx, pwz, ratio], tryOr(() => law.sceneToWorld(s, ps, pwx, pwz, ratio)));
  const wx = pwx + num(-1e5, 1e5),
    wz = pwz + num(-1e5, 1e5);
  add('worldToScene', [wx, wz, pwx, pwz, ps, ratio], tryOr(() => law.worldToScene(wx, wz, pwx, pwz, ps, ratio)));
  const f = vec(),
    lx = any(),
    lz = any();
  add('applyLocalOffsetToWorld', [pwx, pwz, f, lx, lz, ratio], tryOr(() => law.applyLocalOffsetToWorld(pwx, pwz, f, lx, lz, ratio)));
}

// ---- the save record
const saves = [
  null,
  {},
  'x',
  [],
  law.newSaveData(),
  { Version: 1, Mode: 2 },
  { Version: 1, Mode: 1 },
  { Version: 2, Mode: 2, HorseMode: 1, WorldX: 1000, WorldZ: -2000, HeadingX: 1, HeadingZ: 0 },
  { Version: 2, Mode: 3, HorseMode: 1, WorldX: 300000000, WorldZ: 5, HeadingX: -0.5, HeadingZ: -0.5 },
  { Version: 2, Mode: 1, HorseMode: 4 },
  { Version: 2, Mode: 2, HorseMode: 4 },
  { Version: '2', Mode: 1, HorseMode: 1 },
  { Version: [3], Mode: 3, HorseMode: 0, InteriorAccessMode: 1, InteriorAccessId: 77.9 },
  { Version: 7, Mode: 3, HorseMode: 2, InteriorAccessMode: 2, InteriorAccessId: -5.5 },
  { Version: 7, Mode: 1, InteriorAccessMode: 1, InteriorAccessId: 9 },
  { Version: 7, Mode: 2, InteriorAccessMode: 5, InteriorAccessId: 9 },
  { Version: null, Mode: 2 },
  { Version: true, Mode: 2 },
  { Version: { a: 1 }, Mode: 2 },
  { Mode: 1.5, HorseMode: '2', LastMount: 2, HorseName: '  Shadowmere  ' },
  { Mode: 2, LastMount: 9, HorseName: 'x'.repeat(40), WagonStabled: true, HorseStabled: 'true' },
  { HeadingX: '3', HeadingZ: '4', HorseHeadingX: [2], HorseHeadingZ: null, HorseName: 5 },
  { HeadingX: 0, HeadingZ: 0, HorseHeadingX: -0, HorseHeadingZ: 0, WorldX: -0, WorldZ: '12' },
  { HeadingX: 'abc', HeadingZ: {}, WorldX: 1e300, HorseWorldX: -3.9, HorseWorldZ: true },
  { Version: 2, HorseMode: 1, WorldX: '1e3', WorldZ: [7], HeadingX: 0, HeadingZ: -1 },
  { Version: 2, HorseMode: 1, WorldX: -1, WorldZ: -1, HeadingX: -0, HeadingZ: 1 },
];
for (let i = 0; i < 80; i++) {
  const r = {};
  const val = () => pick([int(-1, 6), num(-5, 5), 'x', '3', null, true, false, [1], -0, 2, 1e9]);
  for (const k of Object.keys(law.newSaveData())) if (R() < 0.7) r[k] = k === 'HorseName' ? pick(['', ' a ', 'Bucephalus', 7]) : val();
  saves.push(r);
}
saves.push({ Version: 2, Mode: 2, HorseMode: 1, WorldX: 10, WorldZ: 10 });
for (const ratio of [NaN, Infinity, -1]) add('normalizeSaveData', [saves.at(-1), ratio], tryOr(() => law.normalizeSaveData(saves.at(-1), ratio)));
for (const s of saves)
  for (const ratio of [128, pick([0.5, NaN, Infinity, 0, -2])]) add('normalizeSaveData', [s, ratio], tryOr(() => law.normalizeSaveData(s, ratio)));

// ---- names and text
const names = ['', '   ', 'Shadowmere', '  Bucephalus  ', '\u0085Rocinante\u0085', '﻿Ax﻿', 'x'.repeat(31), 'y'.repeat(32), 'a' + '😀'.repeat(20), 'a　', null, 5, 'Ébène', '\tTab\n'];
for (const n of names) {
  add('normalizeHorseName', [n], law.normalizeHorseName(n));
  for (const c of [null, 'Old', '  Keeper  ']) add('resolveHorseNameInput', [c, n], law.resolveHorseNameInput(c, n));
  for (const h of [true, false]) {
    add('reconcileHorseNameOwnership', [n, h], law.reconcileHorseNameOwnership(n, h));
    add('formatHorseSubject', [n, h], law.formatHorseSubject(n, h));
    add('formatHorseAndWagonSubject', [n, h], law.formatHorseAndWagonSubject(n, h));
  }
  add('horseTargetLabel', [n], law.horseTargetLabel(n));
}
add('hccText', [], Object.entries(law.HCC_TEXT));
add('hccConsts', [], [law.LOG_PREFIX, law.HCC_VENDOR, law.WAGON_SAVE_VERSION, law.ACTIVATION_REACH, law.HITCHED_HORSE_LOCAL_Z, law.DEPLOY_CLEARANCE, fol.HITCH_JUMP_SPEED, wire.HCC_WIRE_KIND.Following]);

// ---- persistence and the decisions
const TM = ['Foot', 'Horse', 'Cart', 'Ship'];
const WM = [0, 1, 2, 3, 7],
  HM = [0, 1, 2, 3, 4, 9];
for (const m of TM)
  for (const c of [true, false])
    for (const h of [true, false]) {
      add('resolvePersistenceDisabledState', [m, c, h], law.resolvePersistenceDisabledState(m, c, h));
      add('resolvePersistenceEnabledState', [m, c, h], law.resolvePersistenceEnabledState(m, c, h));
      for (const wm of WM)
        for (const hm of HM) {
          add('isPhysicalTransportStateValid', [c, h, wm, hm, m], law.isPhysicalTransportStateValid(c, h, wm, hm, m));
          add('canRefreshDirectCartTransport', [m, c, h, wm, hm], law.canRefreshDirectCartTransport(m, c, h, wm, hm));
        }
    }
for (const a of [true, false])
  for (const b of [true, false])
    for (const c of [true, false]) {
      add('isWagonInventoryAccessible', [a, b, c], law.isWagonInventoryAccessible(a, b, c));
      for (const d of [true, false]) add('isDungeonExitWagonAccessAllowed', [a, b, c, d], law.isDungeonExitWagonAccessAllowed(a, b, c, d));
    }
for (const m of [0, 1, 2, 3]) add('interiorAccessRequiresMapPixelMatch', [m], law.interiorAccessRequiresMapPixelMatch(m));
for (let i = 0; i < 60; i++) {
  const p = fvec(10),
    d = R() < 0.2 ? null : R() < 0.1 ? [NaN, 0, 0] : [p[0] + num(-5, 5), num(-50, 50), p[2] + num(-5, 5)];
  add('isUsableDungeonEntranceDoorPosition', [p, d], law.isUsableDungeonEntranceDoorPosition(p, d));
}
for (const wm of WM)
  for (const hm of HM)
    for (const own of [true, false]) {
      add('isHitchedTeamFollowing', [wm, hm], law.isHitchedTeamFollowing(wm, hm));
      add('isAutonomousHorseFollowing', [wm, hm], law.isAutonomousHorseFollowing({ Mode: wm, HorseMode: hm }));
      add('isDirectHitchedTeamMount', [wm, hm, own], law.isDirectHitchedTeamMount(wm, hm, own));
      for (const talk of [true, false]) add('resolveHorseActivation', [wm, hm, own, talk], law.resolveHorseActivation(wm, hm, own, talk));
      for (const t of ['horse', 'deployedWagon', 'followingWagon', 'cart', ''])
        add('hccActionRows', [t, wm, hm, own], law.hccActionRows(t, { wagonMode: wm, horseMode: hm, ownsCart: own }));
      for (const was of [true, false])
        for (const is of [true, false])
          for (const per of [true, false]) add('shouldReconcileAfterTravelOptions', [was, is, per, wm, hm], law.shouldReconcileAfterTravelOptions(was, is, per, wm, hm));
    }
for (const last of [0, 1, 2, 5])
  for (const h of [true, false]) for (const c of [true, false]) add('resolveQuickMountMode', [last, h, c], law.resolveQuickMountMode(last, h, c));
for (const m of ['steal', 'grab', 'info', 'dialogue', '']) {
  add('isHorseCommandMode', [m], law.isHorseCommandMode(m));
  add('isHorseNamingMode', [m], law.isHorseNamingMode(m));
}
for (const mode of TM)
  for (const prev of TM)
    for (const obs of [true, false])
      for (const wwp of [true, false])
        for (const c of [true, false])
          for (const h of [true, false])
            for (const hm of [0, 2]) add('resolveInteriorEntryMode', [mode, obs, prev, wwp, c, h, hm], law.resolveInteriorEntryMode(mode, obs, prev, wwp, c, h, hm));
for (const p of [true, false])
  for (const e of TM)
    for (const hm of [0, 2, 3])
      for (const h of [true, false]) {
        add('isCartInteriorDeployment', [p, e], law.isCartInteriorDeployment(p, e));
        add('shouldDeployIndependentHorseForInterior', [p, e, hm, h], law.shouldDeployIndependentHorseForInterior(p, e, hm, h));
      }
for (const v of [...odd, 5, 10, 55.5, 100, 101, -20]) {
  add('clampInteriorWagonAccessDistance', [v], law.clampInteriorWagonAccessDistance(v));
  for (const d of [0, 9, 10, 50, 100, 150, NaN, -0]) add('isWithinInteriorEntranceDistance', [d, v], law.isWithinInteriorEntranceDistance(d, v));
}
for (let i = 0; i < 120; i++) {
  const p = fvec(6),
    w = fvec(6),
    h = fvec(6);
  const run = R() < 0.5 ? null : { f: law.horizontalForward(fvec(1)), len: num(0, 4) };
  const near = run ? (to) => {
    const t = Math.min(run.len, Math.max(0, (to[0] - w[0]) * run.f[0] + (to[2] - w[2]) * run.f[2]));
    return [w[0] + run.f[0] * t, w[1], w[2] + run.f[2] * t];
  } : null;
  add('isPhysicalTeamWithinMountDistances', [p, w, h, run], law.isPhysicalTeamWithinMountDistances(p, w, h, near));
}

// ---- the ground pick
for (let i = 0; i < 150; i++) {
  const hits = [];
  for (let k = int(0, 5); k > 0; k--) hits.push({ point: [num(-1, 1), R() < 0.3 ? int(-2, 2) : num(-5, 5), num(-1, 1)], distance: R() < 0.2 ? int(0, 3) : num(0, 40), normal: R() < 0.3 ? null : fvec(1) });
  const ref = R() < 0.3 ? int(-2, 2) : num(-5, 5);
  const best = law.pickGround(hits, ref);
  add('pickGround', [hits, ref], best ? hits.indexOf(best) : null);
  const rej = (h) => h.distance > 20;
  const b2 = law.pickGround(hits, ref, rej);
  add('pickGroundReject20', [hits, ref], b2 ? hits.indexOf(b2) : null);
  const [oy, cy, cd, hb, by, bd] = [num(-2, 2), num(-2, 2), num(0, 5), R() < 0.8, num(-2, 2), num(0, 5)];
  add('isPreferredGround', [oy, cy, cd, hb, by, bd], law.isPreferredGround(oy, cy, cd, hb, by, bd));
  add('isPreferredGround', [0, 1, cd, true, -1.0005, bd], law.isPreferredGround(0, 1, cd, true, -1.0005, bd));
}

// ---- the fake world the following runs on
function world(spec) {
  const st = { t: 0, threats: [] };
  return {
    st,
    phys: {
      now: () => st.t,
      raycastAll(o, dir, max) {
        const out = [];
        if (!(dir[1] < 0)) return out;
        for (const p of spec.planes) {
          if (o[0] < p[3] || o[0] > p[4] || o[2] < p[5] || o[2] > p[6]) continue;
          const y = p[0] + p[1] * o[0] + p[2] * o[2];
          const d = o[1] - y;
          if (d >= 0 && d <= max) out.push({ point: [o[0], y, o[2]], distance: d, normal: [-p[1], 1, -p[2]] });
        }
        return out;
      },
      sphereCastClear(o, radius, dir, distance) {
        for (const k of [0.25, 0.5, 0.75, 1]) {
          const s = distance * k;
          const x = o[0] + dir[0] * s,
            z = o[2] + dir[2] * s;
          for (const w of spec.walls) {
            const dx = x - w[0],
              dz = z - w[1],
              rr = w[2] + radius;
            if (dx * dx + dz * dz < rr * rr) return false;
          }
        }
        return true;
      },
      threats: () => st.threats,
    },
  };
}
const worldSpec = (hills) => ({
  planes: [
    [0, hills ? num(-0.1, 0.1) : 0, hills ? num(-0.1, 0.1) : 0, -1e4, 1e4, -1e4, 1e4],
    [num(3, 6), 0, 0, -10, 10, 20, 30],
    [num(-3, -1), 0.05, 0, 30, 60, -1e4, 1e4],
  ],
  walls: Array.from({ length: int(1, 6) }, () => [num(-40, 40), num(-40, 40), num(0.3, 3)]),
});

// a player's walk: frames of { p, f, dt, t, threats, grounded }
function walk(n, spec, opts = {}) {
  const frames = [];
  let p = [0, 0, 0],
    yaw = num(0, 6.28),
    t = 0;
  for (let i = 0; i < n; i++) {
    const dt = R() < 0.05 ? pick([0, -0.1, 0.5, 2]) : num(1 / 70, 1 / 20);
    t += Math.max(0, dt);
    yaw += num(-0.15, 0.15);
    const speed = R() < 0.1 ? 0 : num(1, opts.fast ? 30 : 8);
    const f = [Math.sin(yaw), 0, Math.cos(yaw)];
    p = [p[0] + f[0] * speed * Math.max(0, dt), 0, p[2] + f[2] * speed * Math.max(0, dt)];
    if (R() < 0.015) p = [p[0] + num(-60, 60), 0, p[2] + num(-60, 60)];
    const g = spec.planes[0];
    p[1] = g[0] + g[1] * p[0] + g[2] * p[2];
    const threats = opts.threats && i > n / 4 && i < n / 2 ? [[p[0] + num(-12, 12), 0, p[2] + num(-12, 12)]] : [];
    const grounded = R() < 0.02 ? [[p[0] + num(25, 40), p[1], p[2]], [0, 0, 1]] : null;
    frames.push({ p: [...p], f, dt, t, threats, grounded, d: num(-1, 50), jy: num(-1, 1), zf: R() < 0.05 });
  }
  return frames;
}

// ---- HorseFollowPath on its own
for (let s = 0; s < 4; s++) {
  const spec = worldSpec(false);
  const frames = walk(80, spec);
  const path = new fol.HorseFollowPath();
  const out = [];
  for (const fr of frames) {
    const rec = path.record(fr.p, fr.f);
    const b = path.tryGetPointBehind(fr.p, fr.d);
    out.push([rec, path.count, b]);
  }
  path.offset([1.5, -2, 3]);
  out.push(j([path.points, path.lastPlayerPosition])); // copied now: the path's arrays are reused
  path.clear();
  out.push([path.count, path.tryGetPointBehind([0, 0, 0], 1)]);
  add('followPath', [frames.map((fr) => [fr.p, fr.f, fr.d])], j(out));
}

// ---- the speeds
for (let i = 0; i < 200; i++) {
  const a = pick([0, 0.18, 0.19, num(0, 20)]),
    b = pick([6, 12, num(0, 20)]),
    e = R() < 0.2,
    fd = pick([0, -1, 3, num(2, 8)]);
  add('calculateFollowSpeed', [a, b, e, fd], fol.calculateFollowSpeed(a, b, e, fd));
  const o = num(0, 7),
    ps = pick([0, 1e-46, num(0, 30)]);
  add('acceleratedFollowSpeed', [o, ps, b, fd], fol.acceleratedFollowSpeed(o, ps, b, fd));
  const p0 = fvec(5),
    p1 = fvec(5),
    dt = pick([0, -1, num(0, 0.1)]);
  add('observedPlayerSpeed', [p0, p1, dt, e], fol.observedPlayerSpeed(p0, p1, dt, !e));
  const hd = pick([NaN, -1, 0, num(0, 5), Infinity]);
  add('hitchJumpReach', [hd], fol.hitchJumpReach(hd));
}
for (const bits of Array.from({ length: 32 }, (_, k) => k)) {
  const a = [1, 2, 4, 8, 16].map((m) => (bits & m) !== 0);
  add('isQualifyingThreatState', a, fol.isQualifyingThreatState(...a));
  add('shouldEnterCombatEvasion', [a[0], bits % 3], fol.shouldEnterCombatEvasion(a[0], bits % 3));
}

// ---- the following controller, over a walk
// the seventh is penned in a wall disc while the player walks off: it is stuck, and recovers behind them
const pen = Array.from({ length: 90 }, (_, k) => ({ p: [0, 0, 0.3 * k], f: [0, 0, 1], dt: 0.1, t: 0.1 * k, threats: [], grounded: null }));
for (let s = 0; s < 7; s++) {
  const stuck = s === 6;
  const spec = stuck ? { planes: [[0, 0, 0, -1e4, 1e4, -1e4, 1e4]], walls: [[0, 0, 1.5]] } : worldSpec(s % 2 === 1);
  const { st, phys } = world(spec);
  const opts = { threats: s % 3 === 0, fast: s % 4 === 1 };
  const frames = stuck ? pen : walk(140, spec, opts);
  const c = new fol.HorseFollowController();
  let applied = null;
  const visual = {
    isInteractive: true,
    grounded: null,
    tryGetGroundedPose() {
      return this.grounded;
    },
    applyFollowingPose(pos, fwd, speed) {
      applied = [[...pos], [...fwd], speed];
    },
  };
  const fd = stuck ? 3 : pick([2, 3, 8]);
  const avoid = stuck || s % 3 === 0, // with avoidance off every tick clears it, and the progress with it
    accel = !stuck && s % 4 === 1;
  const out = [c.tick(phys, { position: [0, 0, 0], forward: [0, 0, 1] }, visual, fd, avoid, accel, 0.1)];
  const horse0 = stuck ? [0, 0, 0] : [num(-5, 5), 0, num(-5, 5)],
    heading0 = stuck ? [0, 0, 1] : [num(-1, 1), 0, num(-1, 1)];
  c.begin(phys, horse0, heading0, frames[0].p, frames[0].f);
  for (const [i, fr] of frames.entries()) {
    st.t = fr.t;
    st.threats = fr.threats;
    visual.grounded = fr.grounded ? { position: fr.grounded[0], forward: fr.grounded[1] } : null;
    applied = null;
    const ok = c.tick(phys, { position: fr.p, forward: fr.f }, visual, fd, avoid, accel && i % 50 < 40, fr.dt);
    out.push(j([ok, c.position, c.heading, c.actualHorizontalSpeed, c.isCombatEvading, c.recoveredThisTick, c.path.count, c.hasEvadeTarget, c.evadeTarget, applied]));
    if (i === 100) {
      c.offset([10, 0, -10]);
      out.push([c.position, c.path.points.length]);
    }
  }
  out.push([c.clearCombatEvasion(phys), c.isCombatEvading]);
  c.resetTransient();
  out.push([c.isInitialized, c.position, c.tick(phys, { position: [0, 0, 0], forward: [0, 0, 1] }, visual, fd, avoid, accel, 0.1)]);
  add('followController', [spec, frames, fd, avoid, accel, horse0, heading0], j(out));
}

// ---- the shafts
for (let i = 0; i < 200; i++) {
  const a = fvec(10),
    h = R() < 0.05 ? [...a] : fvec(10),
    len = num(0, 8),
    fb = R() < 0.2 ? [0, 0, 0] : fvec(1);
  add('hitchAxle', [a, h, len, fb], fol.hitchAxle(a, h, len, fb));
  const from = fvec(1),
    to = fvec(1);
  add('yawBetween', [from, to], fol.yawBetween(from, to));
  const deg = num(-400, 400);
  add('yawed', [from, deg], fol.yawed(from, deg));
  const lim = num(0, 60);
  add('clampSteer', [deg, lim], fol.clampSteer(deg, lim));
  const bogie = { wheelbase: num(1, 4), steerLimit: num(10, 50) };
  const kf = R() < 0.3 ? null : fvec(10);
  add('bogieAxle', [a, kf, h, len + bogie.wheelbase, bogie, fb], fol.bogieAxle(a, kf, h, len + bogie.wheelbase, bogie, fb));
  add('steerToward', [a, fb, h, bogie], fol.steerToward(a, fb, h, bogie));
}
for (let s = 0; s < 6; s++) {
  const spec = worldSpec(true);
  const { st, phys } = world(spec);
  const frames = walk(70, spec, { fast: s % 2 === 0 });
  const bogie = s % 2 === 0 ? { wheelbase: num(1.5, 3), steerLimit: num(15, 45) } : null;
  const length = pick([3.1, 3.8, 7.1, 7.7]);
  const hitch = new fol.WagonHitch();
  let w = { position: [0, 0, 0], rotation: [0, 0, 0, 1], active: false, lastValidPosition: [0, 0, 0], lastValidRotation: [0, 0, 0, 1], hasLastValid: false };
  if (s % 3 === 2) spec.planes[0][4] = frames[35].p[0]; // and ends under the walk
  const seed = s % 4 === 0 ? [frames[0].p[0] - 2, 0, frames[0].p[2] - 3] : null;
  const seedForward = s % 4 === 0 ? [0.3, 0, 0.9] : null;
  const out = [];
  for (const fr of frames) {
    st.t = fr.t;
    const jumped = hitch.observe(fr.p, fol.hitchJumpReach(fr.dt));
    if (jumped) w = { ...w, active: false };
    w = fol.hitchedPoseStep(phys, w, fr.p, fr.f, length, Math.max(0, fr.dt), seed, bogie, seedForward);
    out.push([jumped, w]);
  }
  hitch.offset([1, 1, 1]);
  out.push([hitch.last, hitch.observe([0, 0, 0])]);
  hitch.clear();
  out.push([hitch.last]);
  add('hitchedPose', [spec, frames, bogie, length, seed, seedForward], j(out));
}

// ---- horseCart: the two-wheel pose
for (let i = 0; i < 150; i++) {
  const l = fvec(3),
    r = R() < 0.05 ? [...l] : [l[0] + num(-2, 2), l[1] + num(-0.3, 0.3), l[2] + num(-2, 2)];
  const hd = R() < 0.05 ? law.vsub(r, l) : fvec(1),
    mid = fvec(1),
    rad = pick([0, 0.4, num(0.2, 1)]);
  add('solveTwoWheelPose', [l, r, hd, mid, rad], solveTwoWheelPose(l, r, hd, mid, rad));
}

// ---- the trailing pose cache
for (let s = 0; s < 6; s++) {
  let t = 0,
    player = [num(0, 1e6), num(-1e6, 0)];
  const warns = [];
  const ratio = pick([128, 39.0625]);
  const cache = createTrailingPoseCache({ now: () => t, log: { warn: (l) => warns.push(l) }, playerWorld: () => player, ratio: () => ratio });
  const ops = [['move', 0, player]];
  const out = [];
  for (let k = 0; k < 30; k++) {
    t += num(0, 3);
    const op = pick(['store', 'store', 'forget', 'park', 'park', 'move']);
    if (op === 'store') {
      const wpos = [player[0] + num(-3000, 3000), player[1] + num(-3000, 3000)],
        hd = fvec(1);
      ops.push([op, t, wpos, hd]);
      cache.store(wpos, hd);
    } else if (op === 'forget') {
      ops.push([op, t]);
      cache.forget();
    } else if (op === 'move') {
      player = [player[0] + num(-4000, 4000), player[1] + num(-4000, 4000)];
      ops.push([op, t, player]);
    } else {
      const behind = { wx: player[0] + num(-500, 500), wz: player[1] + num(-500, 500), heading: [0, 0, 1] };
      ops.push([op, t, behind]);
      warns.length = 0;
      out.push([cache.dismountPose(() => behind), warns.slice()]);
    }
  }
  add('trailingPoseCache', [ratio, ops], j(out));
}
for (const x of [0.25, 0.75, 1.25, 2.5, 20.05, 20.15, 1.15, 1.05, 33.333, 1e3 + 0.25, 0.05, -0.25, -0.04, 7.45, 99.95, 25])
  add('toFixed1', [x], x.toFixed(1));

// ---- the wire
const peers = ['abcd', 'p_1-2', 'x', '', 'bad id', 'z'.repeat(64), 'z'.repeat(65), 5, null];
function view() {
  const v = {};
  if (R() < 0.8)
    v.wagon = {
      kind: pick([1, 2, 3, 2.7, 0, 9]),
      position: R() < 0.1 ? pick([[1, 2], [NaN, 0, 0], [1, 2, 3, 4]]) : fvec(5000),
      rotation: R() < 0.05 ? [0, 0, 1] : quatLookRotation(fvec(1), [0, 1, 0]),
      tier: pick([0, 25, 50, 75, 90, 33.3]),
      angle: R() < 0.2 ? undefined : num(-720, 720),
      model: pick([undefined, 'cart', 'openWagon', 'caravan', 'boat']),
      hitched: R() < 0.5,
      look: R() < 0.3 ? { o: int(-1, 7), w: int(0, 5), f: num(0, 5), c: int(0, 5) } : { o: int(0, 5), w: int(0, 5), f: int(0, 5), c: int(0, 5) },
      entry: pick([undefined, 'private', 'party', 'public', 'guild', 'nope']),
      guild: pick([undefined, 'AB', 'ABCD', 'ab', 'ABCDE', 'A1']),
      passengers: pick([undefined, [], [['abcd', 0]], [['abcd', 0], ['efgh', 3]], [['abcd', 0], ['abcd', 1]], [['abcd', 4]], [['ab cd', 1]], 'x', null, [['abcd', 0], ['b', 1], ['c', 2], ['d', 3], ['e', 0]]]),
    };
  if (R() < 0.3) v.go = pick([[1, 2, 3], [1.5, 2, 3], [1, 2], [-1, 2, 3], [1200, 30, 5]]);
  if (R() < 0.3) v.declined = Array.from({ length: int(0, 12) }, () => pick(peers));
  if (R() < 0.8) v.horse = { position: R() < 0.1 ? [Infinity, 0, 0] : fvec(5000), forward: R() < 0.05 ? [1, 2] : fvec(1), walking: R() < 0.5 };
  v.name = pick([undefined, 'Shadowmere', '  Spaced   Out  ', 'x'.repeat(40), '😀', 7, '\u0001ctl', 'fuck']);
  v.look = pick([undefined, 0, 5, 6881279, 6881280, 6881285, 34406399, 34406400, -1, 2.5, 'x']);
  return v;
}
const toWire = (p) => [p[0] + 1000.5, p[1], p[2] - 77.25];
const recs = [];
for (let i = 0; i < 200; i++) {
  const v = R() < 0.03 ? null : view();
  const r = wire.hccWireRecord(v, toWire);
  add('hccWireRecord', [v], r);
  if (r) recs.push(r);
}
add('hccWireRecord', [{ wagon: null, horse: null, declined: ['bad id'] }], wire.hccWireRecord({ wagon: null, horse: null, declined: ['bad id'] }));
for (const r of [...recs, null, {}]) add('hccRecordKey', [r], wire.hccRecordKey(r));
const raws = [null, 5, [], {}, 'x', { w: null }, { h: null }, { n: 'Bob' }, { go: [1, 2, 3] }, { go: [1200, 30, 5] }, { go: [999, 499, 0] }, { go: [5, 500, 1] }, { pn: [] }, { pn: ['abcd', 'b c'] }, { pn: Array(9).fill('abcd') }];
for (const r of recs) {
  raws.push(r);
  const m = JSON.parse(JSON.stringify(r));
  const k = pick(['w', 'h', 'n', 'wk', 'wl', 'we', 'wg', 'ps', 'hc', 'wh', 'go', 'pn']);
  const bad = pick([null, 'x', 7, -1, 1.5, [], [1, 2], 1e9, true, 'ABC', 2, 3, 1296, 34406399]);
  if (k === 'w' && m.w && R() < 0.6) m.w[int(0, 9)] = pick([NaN, 1e9, 4, 0, 33, -5, 400, 3e8, 'x']);
  else if (k === 'h' && m.h && R() < 0.6) m.h[int(0, 5)] = pick([2, 0, 1e6, 'x', 1e-9]);
  else m[k] = bad;
  raws.push(JSON.parse(JSON.stringify(m)));
}
raws.push({ w: [2, 0, 0, 0, 0, 0, 0, 0.4, 0, 0] }, { w: [2, 0, 0, 0, 0, 0, 0, 1.99, 90, -30], wh: 1, wl: 1295, we: 3, wg: 'AB' }, { h: [0, 0, 0, 0, 0, 1] }, { h: [0, 1e5, 0, 1e-7, 0, 0] }, { h: [0, 0, 0, 3, 4, 1], n: 'y'.repeat(125) }, { h: [0, 0, 0, 3, 4, 1], n: 'y'.repeat(124), hc: 6881279 });
for (const r of raws) add('validHccRecord', [r], j(wire.validHccRecord(r)));
for (let i = 0; i < 100; i++) {
  const s = R() < 0.1 ? null : fvec(30),
    t = s && R() < 0.2 ? [s[0] + 25, s[1], s[2]] : fvec(30),
    dt = pick([0, -1, num(0, 0.1), 5]),
    rate = pick([12, 0, -3, num(1, 20)]),
    snap = pick([20, 0, num(1, 50)]);
  add('easeToward', [s, t, dt, rate, snap], wire.easeToward(s, t, dt, rate, snap));
}
add('easeTowardDefaults', [[0, 0, 0], [3, 4, 0], 0.05], wire.easeToward([0, 0, 0], [3, 4, 0], 0.05));
for (const n of ['Shadowmere', '  a  b ', '', 'x'.repeat(40), '\u0085', 'fuck', 'Épona', 5, null]) add('hccHorseNameOnWire', [n], wire.hccHorseNameOnWire(n));

console.log(`powers/mounts: ${write('mounts.json')} cases`);
