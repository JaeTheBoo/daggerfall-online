// src/ai/foeBlows.js: the tier, makeBlow, the ground fit, the phase, the live board's queries and the verdict, driven
// over a seeded script. crates/dfo-actors/tests/blows.rs replays it on dfo_actors::ai::foe_blows.
import * as F from '../../../src/ai/foeBlows.js';
import { part, rng } from './enc.mjs';

const P = part('blows');
const R = rng(33);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const KINDS = ['lunge', 'sweep', 'slam', 'ring', 'charge', 'leap', 'aimed', 'pyre'];

for (let i = 0; i < 300; i++) {
  const e = {};
  if (R() < 0.7) e.level = pick([0, 5, 9, 10, 11, 30, NaN]);
  if (R() < 0.2) e.eliteFoe = true;
  if (R() < 0.2) e.champion = 'stalwart';
  if (R() < 0.2) e.revenant = { rank: 1 };
  e.mobileType = Math.floor(R() * 45);
  P.put('tier', [e], { tier: F.blowTier(e), throws: F.throwsBlows(e) });
}

/** The ground the fixture's collider stands on, the same in tests/blows.rs. */
const ground = (x, z) => 0.3 * x + Math.sin(z) * 0.5 + (x > 40 ? 3 : 0);
const collider = {
  raycast(o, d, max) {
    if (o[0] < -50) return null; // a hole: no ground
    const dist = o[1] - ground(o[0], o[2]);
    return dist >= 0 && dist <= max ? dist : null;
  },
};
for (let i = 0; i < 300; i++) {
  const kind = pick(KINDS), guard = pick(['poise', 'iron', 'x']), windup = pick([null, 0, -1, 0.8, NaN, 1.3]);
  const origin = [(R() - 0.5) * 140, (R() - 0.5) * 4, (R() - 0.5) * 40], yaw = (R() - 0.5) * 8, now = R() * 100;
  const b = F.makeBlow(kind, origin, yaw, now, R() < 0.5 ? F.BLOW_COLOR : null, guard, windup);
  if (R() < 0.4) b.ahead = R() * 10;
  const fitted = F.fitBlowToGround({ ...b, origin: [...b.origin] }, collider);
  P.put('make', [kind, origin, yaw, now, b.color, guard, windup, b.ahead ?? null], { b, fitted });
  for (const dt of [-0.1, 0.3, 1.0, 1.5]) {
    const c = R() < 0.3 ? { ...b, cut: b.start + R() } : b;
    P.put('phase', [c, c.start + dt], F.blowPhase(c, c.start + dt));
  }
}

// The live board: foes are small objects, keyed by id on the Rust side, stepped as the script says.
const foes = Array.from({ length: 12 }, (_, id) => ({ id, _tac: {} }));
const ops = [];
const idOf = new WeakMap();
let now = 0;
for (let step = 0; step < 700; step++) {
  now += pick([0, 0.05, 0.1, 0.2, 0.4]);
  const ai = pick(foes), r = R();
  if (r < 0.3) {
    const b = F.makeBlow(pick(KINDS), [(R() - 0.5) * 60, 0, (R() - 0.5) * 60], R() * 6, now, null, pick(['poise', 'iron']));
    if (R() < 0.15) b.cut = now + R() * 0.5;
    if (R() < 0.15) b.chainUntil = now + R() * 2;
    if (R() < 0.1) b.dashUntil = now + R() * 2;
    if (R() < 0.2) b.sand = true;
    F.setLiveBlow(ai, b);
    idOf.set(b, ai.id);
    ops.push({ op: 'set', id: ai.id, b: structuredClone(b) }); // a snapshot: the board's blows move with offsets
  } else if (r < 0.35) {
    F.setLiveBlow(ai, null);
    ops.push({ op: 'clear', id: ai.id });
  } else if (r < 0.45) {
    F.shatterBlow(ai, now);
    ops.push({ op: 'shatter', id: ai.id, now });
  } else if (r < 0.65) {
    ai._tac.seen = now;
    ops.push({ op: 'seen', id: ai.id, now });
  } else if (r < 0.8) {
    const feet = [(R() - 0.5) * 60, 0, (R() - 0.5) * 60], except = R() < 0.3 ? pick(foes) : null;
    ops.push({ op: 'near', feet, now, except: except?.id ?? null, r: F.windupNear(feet, now, except) });
  } else if (r < 0.97) {
    const near = R() < 0.2 ? null : [(R() - 0.5) * 60, 0, (R() - 0.5) * 60], range = pick([40, 10, 60]);
    const d = F.drawableBlows(now, near, range).map((x) => ({ id: idOf.get(x.blow), origin: [...x.blow.origin], phase: x.phase, nearFloor: x.nearFloor }));
    ops.push({ op: 'draw', now, near, range, r: d });
  } else {
    const o = [R() * 10, 1, -R() * 10];
    F.offsetBlows(o);
    ops.push({ op: 'offset', o });
  }
}
P.put('board', [ops], null);

for (let i = 0; i < 400; i++) {
  const ai = {};
  if (R() < 0.8) ai._blowVerdict = pick([true, false, null]);
  if (R() < 0.6) ai._blowAt = R() * 3;
  if (R() < 0.5) ai._blowFor = pick(['.', 'p1', 'p2']);
  if (R() < 0.7) ai._blowMult = pick([1.5, 1.25, 0.5]);
  ai.key = pick(['.', 'p1', 'p2']);
  const before = { ...ai };
  const now = R() < 0.1 ? null : R() * 4, classic = R() < 0.5;
  F.setBlowTargetOf((a) => a.key);
  const hit = F.blowConnects(ai, classic, now);
  const dmg = pick([0, -1, 3, 10, 0.4, 7.5]);
  const scaled = F.blowScaled(ai, dmg);
  P.put('verdict', [before, classic, now, dmg], { hit, scaled, mult: ai._blowMult ?? null });
}
console.log(`actors/blows: ${P.done()} cases`);
