// The guns and the bow's own laws, driven through the real JS (src/combat/gun/*.js, src/combat/bowBloom.js,
// src/combat/arrowFlight.js): scripted shots, pulls, springs, shakes and holds, every state recorded. The Rust tests in
// crates/dfo-combat/tests/gun.rs replay each script and compare every number bit for bit. A number that JSON cannot
// carry exactly (-0, Infinity, NaN) is written as its string.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createGunMachine } from '../../src/combat/gun/gunMachine.js';
import { createPair, PAIR_TRIGGER } from '../../src/combat/gun/pistolPair.js';
import {
  GUN_FEEL, PISTOLET_FEEL, thunderlockReloadSeconds, muzzleGlow, MUZZLE_CURVE, THUNDERLOCK_MUZZLE_CURVE, gunPitch,
  createRecoil, createScreenShake, shakeNoise, reloadDip, armGunPose, armKickMatrix, ARM_GUN_FEEL,
  GUN_TICK_SECONDS, GUN_COOLDOWN_SECONDS, PISTOLET_TICK_SECONDS, PISTOLET_COOLDOWN_SECONDS, RELOAD_CLOSE_LEAD,
} from '../../src/combat/gun/gunFeel.js';
import { cellRect, unionBox, unionDrawRect, SHEET_GRID, FIRE_FRAMES } from '../../src/combat/gun/gunSheet.js';
import { stripCellRect, PISTOL_STRIP } from '../../src/combat/gun/pistolStrip.js';
import { THUNDERLOCK_STRIP } from '../../src/combat/gun/thunderlockStrip.js';
import { placeSprite } from '../../src/combat/gun/gunPlacement.js';
import { rifleStanceStep } from '../../src/combat/gun/rifleStance.js';
import {
  bowBloomShot, bowBloomNow, bowFastStacks, bowFastShot, bowShotStamp, bowFastDamage, bowKindOf, _resetBowBloomForTests,
} from '../../src/combat/bowBloom.js';
import {
  stickable, groundEntry, stuckArrowSetBack, techniquePierces, shaftSequence, lodgeShaft,
} from '../../src/combat/arrowFlight.js';

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures/combat/gun');
mkdirSync(out, { recursive: true });
const enc = (k, v) =>
  typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? (Object.is(v, -0) ? '-0' : String(v)) : v;
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data, enc) + '\n');

/** xorshift128 on 32-bit words, the seeded stream both sides draw. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
const DTS = [1 / 60, 1 / 30, 1 / 144, 0.05, 0.1, 0.25, 0.0123, 0];

// ---- the gun machine ----------------------------------------------------------------------------------------------
const machineCase = (opts, seed) => {
  const m = createGunMachine(opts);
  const r = rng(seed);
  const steps = [];
  for (let i = 0; i < 250; i++) {
    const roll = r();
    let act;
    if (roll < 0.08) act = { k: 'fire', ok: m.fire() };
    else if (roll < 0.12) { m.trigger = !m.trigger; act = { k: 'trigger', on: m.trigger }; }
    else { const dt = DTS[Math.floor(r() * DTS.length)]; act = { k: 'step', dt, ev: m.step(dt) }; }
    steps.push({ ...act, state: m.state, frame: m.frame, shots: m.shots, t: m._t, cool: m._cool, hit: m._hitThisShot, cooled: m.cooledMs });
  }
  return { opts, steps };
};
write('machine.json', [
  machineCase({}, 1),
  machineCase({ fps: GUN_FEEL.fps, cooldownMs: GUN_FEEL.reloadMs, hitFrame: 1, frames: 7 }, 2),
  machineCase({ fps: 12, cooldownMs: 1400, hitFrame: 1, frames: 6 }, 3),
  machineCase({ fps: 30, cooldownMs: 100, hitFrame: 3, frames: 4 }, 4),
].map(({ opts, steps }) => ({ fps: opts.fps ?? 14, cooldownMs: opts.cooldownMs ?? 1700, hitFrame: opts.hitFrame ?? 1, frames: opts.frames ?? FIRE_FRAMES, steps })));

// ---- the pistols' pair --------------------------------------------------------------------------------------------
const mstate = (m) => [m.state, m.frame, m.shots, m._t, m._cool];
const pairCase = (trigger, lead, seed) => {
  const p = createPair({ trigger, lead, fps: PISTOLET_FEEL.fps, cooldownMs: PISTOLET_FEEL.reloadMs, hitFrame: 1 });
  const r = rng(seed);
  const steps = [];
  for (let i = 0; i < 160; i++) {
    const roll = r();
    let act;
    if (roll < 0.15) { const button = r() < 0.5 ? 0 : 2; act = { k: 'pull', button, pick: p.pick(button), fired: p.pull(button) }; }
    else if (roll < 0.2) { const h = r() < 0.5 ? 'R' : 'L'; act = { k: 'fireHand', h, fired: p.fireHand(h) }; }
    else { const dt = DTS[Math.floor(r() * DTS.length)]; const ev = p.step(dt); act = { k: 'step', dt, ev: [ev.R, ev.L] }; }
    steps.push({ ...act, R: mstate(p.R), L: mstate(p.L), t: p.t, last: p.last, lastEnd: p.lastEnd, order: p.order, lastShot: p.lastShot, hands: p.hands() });
  }
  return { trigger, lead, steps };
};
write('pair.json', [
  pairCase(PAIR_TRIGGER.Alternate, 'R', 5), pairCase(PAIR_TRIGGER.Alternate, 'L', 6), pairCase(PAIR_TRIGGER.Single, 'R', 7),
  pairCase(PAIR_TRIGGER.Volley, 'L', 8), pairCase(PAIR_TRIGGER.PerHand, 'R', 9),
]);

// ---- the feel ---------------------------------------------------------------------------------------------------------
const speeds = [-50, 0, 1, 25, 49.5, 50, 51, 75, 99, 100, 150, 200, 300, 1e9, NaN, Infinity, -Infinity];
const r = rng(10);
const recoilTrace = (opts, seed) => {
  const rc = createRecoil(opts); const q = rng(seed); const steps = [];
  for (let i = 0; i < 200; i++) {
    if (q() < 0.1) { const a = q() * 6; rc.punch(a); steps.push({ k: 'punch', a, x: rc.x, y: rc.y }); }
    else { const dt = DTS[Math.floor(q() * DTS.length)]; const o = rc.step(dt); steps.push({ k: 'step', dt, ox: o.x, oy: o.y, vx: rc.vx, vy: rc.vy }); }
  }
  return { kick: rc.kick, stiff: rc.stiff, damp: rc.damp, back: rc.back, steps };
};
const shakeTrace = (opts, seed) => {
  const s = createScreenShake(opts); const q = rng(seed); const steps = [];
  for (let i = 0; i < 200; i++) {
    if (q() < 0.1) { const a = q() * 0.8; s.punch(a); steps.push({ k: 'punch', a, trauma: s.trauma }); }
    else { const dt = DTS[Math.floor(q() * DTS.length)]; const o = s.step(dt); steps.push({ k: 'step', dt, x: o.x, y: o.y, rot: o.rot, trauma: s.trauma, t: s.t }); }
  }
  return { amount: s.amount, decay: s.decay, freq: s.freq, rot: s.rot, steps };
};
const shares = [null, -0.1, 0, 0.01, 0.1, 0.2, 0.3, 0.5, 0.74, 0.75, 0.9, 0.99, 1, 1.2, NaN];
const kicks = [0, 1e-4, 1e-3, -2e-3, 0.5, 3, 5, -1, NaN, Infinity];
const rifle = [];
for (let n = 0; n < 6; n++) {
  const q = rng(20 + n); let s = n % 2 ? null : { w: 0.5, ready: 0.2, since: 3, free: undefined };
  const steps = [];
  for (let i = 0; i < 150; i++) {
    const inp = { wanted: q() < 0.6, shooting: q() < 0.1, combat: q() < 0.1, free: q() < 0.8, dt: DTS[Math.floor(q() * DTS.length)] * (q() < 0.05 ? -1 : 1) };
    s = rifleStanceStep(s, inp);
    steps.push({ in: inp, w: s.w, ready: s.ready, since: s.since, free: s.free });
  }
  rifle.push({ start: n % 2 ? null : { w: 0.5, ready: 0.2, since: 3 }, steps });
}
write('feel.json', {
  consts: { GUN_TICK_SECONDS, GUN_COOLDOWN_SECONDS, PISTOLET_TICK_SECONDS, PISTOLET_COOLDOWN_SECONDS, RELOAD_CLOSE_LEAD, GUN_FEEL, PISTOLET_FEEL, ARM_GUN_FEEL },
  reload: speeds.map((s) => [s, thunderlockReloadSeconds(s)]),
  glow: [-1, 0, 1, 2, 3, 5, 6, 7, 1.5].flatMap((f) => [true, false].map((on) => [on, f, muzzleGlow(on, f), muzzleGlow(on, f, MUZZLE_CURVE), muzzleGlow(on, f, THUNDERLOCK_MUZZLE_CURVE)])),
  pitch: Array.from({ length: 40 }, () => { const v = r(); return [v, gunPitch(() => v), gunPitch(() => v, PISTOLET_FEEL)]; }),
  noise: Array.from({ length: 60 }, (_, i) => { const p = (i - 10) * 0.731, seed = [1, 1.7, 2.3][i % 3]; return [p, seed, shakeNoise(p, seed)]; }),
  recoil: [recoilTrace({}, 11), recoilTrace({ kick: 3, back: 0.4 }, 12), recoilTrace({ stiff: 900, damp: 10 }, 13)],
  shake: [shakeTrace({}, 14), shakeTrace({ amount: 20, rot: 2.5 }, 15)],
  dip: shares.map((s) => [s, reloadDip(s)]),
  pose: kicks.flatMap((k) => shares.map((s) => { const p = armGunPose(k, s); return [k, s, p.pitch, p.back, p.down]; })),
  matrix: kicks.slice(0, 7).flatMap((k) => [0.3, 0.9].map((s) => { const p = armGunPose(k, s); return [k, s, 70, Array.from(armKickMatrix(p, 70))]; })),
  rifle,
});

// ---- the sheet ---------------------------------------------------------------------------------------------------------
const rects = [];
for (const [w, h] of [[960, 400], [961, 401], [1000, 333], [3, 2], [0, 0], [1234.5, 77.7]])
  for (let i = 0; i < 8; i++) rects.push([i, w, h, cellRect(i, w, h), cellRect(i, w, h, { cols: 4, rows: 3, badgeGutter: 0.125 })]);
const boxes = [];
const q = rng(30);
for (let n = 0; n < 30; n++) {
  const list = Array.from({ length: Math.floor(q() * 6) }, () => (q() < 0.2 ? null : { x: Math.floor(q() * 100), y: Math.floor(q() * 100) - 20, w: Math.floor(q() * 80) + 1, h: Math.floor(q() * 80) + 1 }));
  const u = unionBox(list);
  const anchorRect = { x: q() * 300, y: q() * 200, w: q() * 200 + 1, h: q() * 100 + 1 };
  const anchor = { x: Math.floor(q() * 50), y: Math.floor(q() * 50), w: Math.floor(q() * 60) + 1, h: Math.floor(q() * 60) + 1 };
  boxes.push({ list, union: u, anchorRect, anchor, draw: u ? unionDrawRect(anchorRect, anchor, u) : null });
}
const places = [];
for (const align of [0, 1, 2]) for (const flip of [false, true]) for (const offset of [0, 0.1, 0.33]) for (const widthPct of [0.49, 0.62, 1.05])
  places.push({ in: { canvasW: 320, canvasH: 200, frameW: 160, frameH: 98, widthPct, align, offset, flip, offsetHeight: -8 }, out: placeSprite({ canvasW: 320, canvasH: 200, frameW: 160, frameH: 98, widthPct, align, offset, flip, offsetHeight: -8 }) });
places.push({ in: { canvasW: 1920, canvasH: 1080, frameW: 88, frameH: 113, widthPct: 0.62, align: 1, offset: 0, flip: false, offsetHeight: 0 }, out: placeSprite({ canvasW: 1920, canvasH: 1080, frameW: 88, frameH: 113 }) });
write('sheet.json', {
  grid: SHEET_GRID, fireFrames: FIRE_FRAMES, rects, boxes, places,
  strips: [PISTOL_STRIP, THUNDERLOCK_STRIP].map((s) => ({ ...s, cells: [0, 1, 5, 6, 9].map((i) => stripCellRect(i, s)) })),
});

// ---- the bow's bloom --------------------------------------------------------------------------------------------------
const bloom = [];
for (let n = 0; n < 4; n++) {
  _resetBowBloomForTests();
  const q2 = rng(40 + n); let now = 10;
  const steps = [];
  for (let i = 0; i < 120; i++) {
    now += [0.05, 0.2, 0.5, 0.8, 1.1, 2, 4][Math.floor(q2() * 7)];
    const tpl = [null, 129, 130, 131][Math.floor(q2() * 4)];
    const kind = tpl == null && q2() < 0.5 ? null : bowKindOf(tpl == null ? null : { templateIndex: tpl });
    const raw = [q2() * 2 - 1, q2() * 2 - 1, q2() * 2 - 1];
    const l = Math.hypot(...raw) || 1;
    const dir = q2() < 0.1 ? [0, q2() < 0.5 ? 1 : -1, 0] : raw.map((v) => v / l);
    const rolls = [q2(), q2()];
    let k = 0;
    const rand = () => rolls[k++];
    const before = bowBloomNow(now);
    const shot = bowBloomShot(dir, now, rand, kind);
    const stamp = bowShotStamp(tpl == null ? null : { templateIndex: tpl }, now + 0.001);
    steps.push({ now, tpl, kindGiven: kind != null, dir, rolls, used: k, before, shot, after: bowBloomNow(now + 0.3), stamp });
  }
  bloom.push(steps);
}
_resetBowBloomForTests();
const fast = [];
for (const [stacks, since] of [[0, 0.1], [3, 0.5], [4, 0.2], [2, 0.75], [2, 0.7499], [1, 1], [1, 1.2], [0, Infinity], [5, 0]])
  fast.push([stacks, since, bowFastStacks(stacks, since), bowFastStacks(stacks, since, bowKindOf({ templateIndex: 129 })), bowFastStacks(stacks, since, bowKindOf({ templateIndex: 130 }))]);
const fastShots = [];
for (const [now, tpl] of [[1, 129], [1.5, 129], [1.6, 130], [3, 130], [3.5, null], [3.6, 131], [3.7, 131], [3.8, 131], [3.9, 131], [4, 131]])
  fastShots.push([now, tpl, bowFastShot(now, tpl == null ? null : bowKindOf({ templateIndex: tpl }))]);
const dmg = [];
for (const fastV of [0, 1, 2, 3, 4, 5, -1, 2.7, NaN, Infinity, null]) for (const pull of [1, 1.5, 0, -1, NaN, null]) for (const d of [0, 1, 7, 13.5, 100, -3])
  dmg.push([fastV, pull, d, bowFastDamage({ fast: fastV, pull }, d)]);
write('bloom.json', { bloom, fast, fastShots, dmg });

// ---- the arrow ----------------------------------------------------------------------------------------------------------
const kinds = [];
for (const fromPlayer of [false, true]) for (const visual of [false, true]) for (const summoned of [false, true]) for (const gun of [false, true])
  kinds.push({ fromPlayer, visual, summoned, gun, stick: stickable({ fromPlayer, visual, summoned, weapon: gun ? { templateIndex: 560 } : { templateIndex: 129 } }) });
const c = { heightAt: (x, z) => 0.1 * x - 0.05 * z + 1 };
const entries = [];
const q3 = rng(50);
for (let i = 0; i < 40; i++) {
  const a = [q3() * 20 - 10, q3() * 6 - 1, q3() * 20 - 10], b = [a[0] + q3() * 2 - 1, a[1] - q3() * 3, a[2] + q3() * 2 - 1];
  entries.push([a, b, groundEntry(a, b, c)]);
}
const setBack = [null, [0, 0, 0, 0], [0, 0, 1, 2], [0.1, -0.2, 0.5, 0.4], [0, 0, -1, -1]].map((bd) => [bd, stuckArrowSetBack(bd)]);
const pierce = [];
for (const pierceN of [undefined, 0, 1, 2, 3]) {
  const m = { technique: pierceN === undefined ? null : { pierce: pierceN } };
  const seq = [];
  for (const [ref, q] of [[1, 5], [2, 6], [3, 8], [4, 9]]) seq.push([ref, techniquePierces(m, ref), q, shaftSequence(m, q)]);
  pierce.push({ pierce: pierceN ?? null, seq });
}
const shSeq = [];
for (const q of [0, 1, 2, 0x7fffffff, 0x80000000, -5]) { const m = { technique: { pierce: 3, struck: [1], seq: (q - 1) & 0x7fffffff } }; shSeq.push([q, shaftSequence(m, q)]); }
const lodge = [];
const q4 = rng(60);
for (let i = 0; i < 40; i++) {
  const items = q4() < 0.8 ? [] : null; const gun = q4() < 0.2, summoned = q4() < 0.2;
  const rolls = [q4()]; let k = 0;
  const did = lodgeShaft({ weapon: gun ? { templateIndex: 562 } : { templateIndex: 130 }, summoned }, { entity: { items } }, () => rolls[k++]);
  lodge.push({ items: items != null, gun, summoned, roll: rolls[0], used: k, did });
}
write('arrow.json', { kinds, entries, setBack, pierce, shSeq, lodge });
