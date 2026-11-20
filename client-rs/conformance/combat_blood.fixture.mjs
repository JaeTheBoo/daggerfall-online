// Blood as data and timing (src/combat/blood/: bloodSwitch.js, bloodDecals.js, bloodBleed.js, bloodGibs.js and
// bloodArt.js's drying), driven over scripted inputs and a seeded stream. Each case is `{ f, a, r }`: the law, its
// inputs and the JS's answer; crates/dfo-combat/tests/blood.rs replays them and compares every number bit for bit.
// Numbers JSON cannot hold are written as strings: "NaN", "Inf", "-Inf", "-0".
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { getPref, setPref } from '../../src/systems/uiPrefs.js';
import * as S from '../../src/combat/blood/bloodSwitch.js';
import * as D from '../../src/combat/blood/bloodDecals.js';
import * as B from '../../src/combat/blood/bloodBleed.js';
import * as G from '../../src/combat/blood/bloodGibs.js';
import { dryStage, wetAt } from '../../src/combat/blood/bloodArt.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'combat', 'blood');

const enc = (v) => {
  if (typeof v === 'number') {
    if (Number.isNaN(v)) return 'NaN';
    if (v === Infinity) return 'Inf';
    if (v === -Infinity) return '-Inf';
    if (Object.is(v, -0)) return '-0';
    return v;
  }
  if (Array.isArray(v)) return v.map(enc);
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, enc(x)]));
  return v === undefined ? null : v;
};
const cases = [];
const put = (f, a, r) => cases.push({ f, a: enc(a), r: enc(r) });

/** xorshift128 on 32-bit words: the seeded stream the Rust test runs too. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
const R = rng(11);
const NUMS = [0, -0, 1, -1, 0.5, 2, 24.9, 25, 26, 50, 99, 100, 101, 149, 150, 174.9, 175, 200, 1e-9, 1e9, NaN, Infinity, -Infinity];
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const num = () => (R() < 0.3 ? pick(NUMS) : (R() - 0.2) * 400);

// ---- bloodSwitch.js ----------------------------------------------------------------------------------------------
// run-all shares one process: hand the prefs back as they were found
const gore0 = getPref(S.BLOOD_GORE_PREF), blood0 = getPref(S.BLOOD_PREF);
for (const p of ['light', 'normal', 'heavy', 'abattoir', 'bogus', null, 7]) {
  setPref(S.BLOOD_GORE_PREF, p);
  put('gore', [typeof p === 'string' ? p : null], { gore: S.bloodGore(), capacity: S.bloodCapacity(), density: S.bloodDensity() });
}
for (const off of [false, true]) for (const param of [null, 'off', 'on']) {
  setPref(S.BLOOD_PREF, off ? false : true);
  put('marksOn', [off, param], S.bloodMarksOn(param == null ? '' : `?blood=${param}`));
}
setPref(S.BLOOD_GORE_PREF, gore0);
setPref(S.BLOOD_PREF, blood0);

// ---- bloodDecals.js ----------------------------------------------------------------------------------------------
for (let i = 0; i < 400; i++) {
  const dmg = num(), max = pick([0, 1, 10, 50, 100, -5, NaN, num()]), dens = pick([0, 0.5, 1, 2, -1, NaN, Infinity]);
  put('damagePercent', [dmg, max], D.damagePercent(dmg, max));
  const pct = num();
  put('ladderRate', [pct], D.ladderRate(pct));
  const rate = num();
  put('scaleRate', [rate, dens], D.scaleRate(rate, dens));
  put('bloodRate', [dmg, max, dens], D.bloodRate(dmg, max, dens));
  put('markSize', [rate], D.markSize(rate));
  put('sprayCount', [rate], D.sprayCount(rate));
  put('sprayRadius', [rate], D.sprayRadius(rate));
  const u = pick([0, 0.25, 0.5, 0.75, 1, -1, 2, R(), NaN]);
  put('sprayScale', [u], D.sprayScale(u));
  put('isOverkill', [dmg, max], D.isOverkill(dmg, max));
  const heavy = R() < 0.5;
  put('burst', [heavy, dens], { rate: D.burstRate(heavy, dens), count: D.burstCount(heavy, dens), reach: D.burstReach(heavy, dens) });
  const flown = num(), reach = num();
  put('streakFor', [flown, reach], D.streakFor(flown, reach));
  put('impactStretch', [flown, reach], D.impactStretch(flown, reach));
}
{
  const r = rng(99);
  for (let i = 0; i < 60; i++) {
    const idx = pick([0, 1, 5]), rate = num();
    put('dropSize', [idx, rate, 99], D.dropSize(idx, rate, r));
  }
}
const STATES = ['Idle', 'StrikeDown', 'StrikeDownLeft', 'StrikeLeft', 'StrikeRight', 'StrikeDownRight', 'StrikeUp', null, 'constructor'];
for (let i = 0; i < 150; i++) {
  const n = [num() / 100, num() / 100, num() / 100];
  if (i < 6) n.splice(0, 3, ...[[0, -1, 0], [0, 1, 0], [0, 0, 0], [0.1, -0.9, 0], [1e-7, 0, 0], [0, -0.7, 0.71]][i]);
  put('isCeilingNormal', [n], D.isCeilingNormal(n));
  const st = pick(STATES), fw = R() < 0.1 ? null : n;
  put('swingThrow', [st, fw], D.swingThrow(st, fw));
  const tmpl = pick([null, 126, 120]), relay = R() < 0.2, fp = R() < 0.5, mh = pick([null, 0, 50, NaN]), dmg = num();
  const h = D.bloodHit(dmg, mh == null ? null : { maxHealth: mh, relayHealth: relay }, { fromPlayer: fp, weapon: tmpl == null ? null : { templateIndex: tmpl }, swing: st, forward: fw });
  put('bloodHit', [dmg, mh, relay, fp, tmpl, st, fw], { damage: h.damage, maxHealth: h.maxHealth, fromPlayer: h.fromPlayer, heavy: h.heavy, throw: h.throw });
}
for (let i = -2; i < 14; i++) put('looksUp', [i], D.looksUp(i));
for (const bi of [null, 0, 1, 2, 3]) put('marksBlood', [bi], D.marksBlood(bi));

// ---- bloodBleed.js -----------------------------------------------------------------------------------------------
for (let i = 0; i < 300; i++) {
  const h = num(), m = pick([0, 100, 50, NaN, num()]), th = pick([0.5, 0.25, 1, 0.01]);
  put('bleedShare', [h, m, th], B.bleedShare(h, m, th));
  const s = pick([0, 0.01, 0.083, 0.084, 0.5, 1, -1, NaN, R()]);
  put('bleedDrops', [s], B.bleedDrops(s));
  const t = num() / 10;
  put('poolSizeAt', [t], B.poolSizeAt(t));
}
// a ledger over scripted bodies: walking, wounded, dying; the waits are the seeded stream's
{
  const bodies = [0, 1, 2, 3].map((id) => ({ id, feet: [id * 3, 0, 0], bloodIndex: id === 3 ? 2 : id === 2 ? null : 0, strides: id !== 1, dead: false, corpse: false, wound: false, health: 100, maxHealth: 100 }));
  const step = rng(6);
  const frames = [];
  for (let f = 0; f < 450; f++) {
    const dt = pick([0.016, 0.033, 0.1, 0, -1]);
    for (const b of bodies) {
      b.feet = [b.feet[0] + (step() - 0.3) * 0.4, b.feet[1], b.feet[2] + (step() - 0.5) * 0.4];
      if (f === 300 && b.id === 0) b.feet = [b.feet[0] + 50, 0, 0]; // a teleport
      if (step() < 0.05) b.health = Math.max(1, b.health - step() * 40);
      b.wound = step() < 0.03;
      if (f === 400 && b.id === 1) b.dead = true;
      if (f === 410 && b.id === 1) b.corpse = true;
      if (f === 500 && b.id === 0) b.health = 100;
    }
    const view = bodies.map((b) => ({ ...b, feet: [...b.feet] }));
    frames.push({ dt, bodies: view, events: [] });
  }
  // the JS keys its ledger by the body object: stable keys, each frame's view through `view`
  const ledger2 = B.createBleedLedger({ rng: rng(5) });
  const keys = bodies.map((b) => ({ id: b.id }));
  for (const fr of frames) {
    const byKey = new Map(keys.map((k, i) => [k, fr.bodies[i]]));
    fr.events = ledger2.tick(fr.dt, keys, (k) => byKey.get(k)).map((e) => ({ kind: e.kind, body: e.body.id, pos: e.pos, forward: e.forward ?? null, bloodIndex: e.bloodIndex ?? null, count: e.count ?? null, share: e.share ?? null }));
  }
  put('bleedLedger', [5, frames.map((f) => ({ dt: f.dt, bodies: f.bodies }))], frames.map((f) => f.events));
}

// ---- bloodGibs.js ------------------------------------------------------------------------------------------------
{
  const r = rng(3);
  for (const count of [10, 3, 0, -1, 2.7, NaN, Infinity, 130]) {
    const gibs = G.throwGibs([1, 2, 3], r, count);
    const trace = [];
    for (let f = 0; f < 90; f++) {
      const dt = pick([0.016, 0.033, 0.02, 0.0199999999, 0.1, 0]);
      const row = gibs.map((g) => {
        const s = G.gibStep(g, dt);
        if (s && s.to[1] < -2) G.gibLand(g, [s.to[0], -2, s.to[2]]);
        else if (s) G.gibFly(g, s);
        return s;
      });
      trace.push({ dt, steps: row.slice(0, 2), gibs: gibs.slice(0, 4).map((g) => ({ ...g, pos: [...g.pos], vel: [...g.vel] })) });
    }
    put('gibs', [3, count], { first: gibs.length, trace });
  }
  const d = G.dripFrom([4, 5, 6]);
  put('dripFrom', [[4, 5, 6]], d);
  put('gibSprayOrigin', [[4, 5, 6]], G.gibSprayOrigin(d));
}

// ---- bloodArt.js: drying -----------------------------------------------------------------------------------------
for (const age of [...NUMS, 22.5, 22.4999, 45, 179.9, 180, 1000]) put('dryStage', [age], dryStage(age));
for (const st of [...NUMS, 3, 4, 7, 8, 9]) put('wetAt', [st], wetAt(st));

mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'blood.json'), JSON.stringify(cases));
