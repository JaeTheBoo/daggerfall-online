// src/ai/blowShapes.js and src/ai/tells.js over scripted and seeded inputs; crates/dfo-actors/tests/ai.rs replays them.
import * as S from '../../../src/ai/blowShapes.js';
import * as T from '../../../src/ai/tells.js';
import { weaponSkillUsed } from '../../../src/characters/weapons.js';
import { getItemHands, ITEM_HANDS } from '../../../src/characters/equipTable.js';
import { part, rng } from './enc.mjs';

const P = part('ai');
const Q = part('tells');
const R = rng(21);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const maybe = (p, f) => (R() < p ? f() : undefined);
const NUMS = [0, -0, 1, 2, 3, 0.5, 2.5, -1, NaN, Infinity, 1e-9, 1500, 700, 200, 199.99, 60];
const num = () => (R() < 0.3 ? pick(NUMS) : (R() - 0.3) * 200);

/** A foe entity with every field the tell law reads, each present or not. */
function foe() {
  if (R() < 0.1) return null;
  const e = {};
  if (R() < 0.3) e.eliteFoe = R() < 0.8 ? true : 'yes';
  if (R() < 0.3) e.elite = R() < 0.8 ? true : 1;
  if (R() < 0.3) e.champion = pick([true, 'stalwart', 'swift']);
  if (R() < 0.4) {
    const r = {};
    if (R() < 0.8) r.rank = pick([0, 1, 2, 3, 4, 5, 2.5, NaN, -1]);
    if (R() < 0.5) {
      r.edge = {};
      for (const k of ['poise', 'iron', 'feint', 'track']) if (R() < 0.4) r.edge[k] = pick([0, 0.5, 1.5, -1, 1 / 3]);
      if (R() < 0.3) r.edge.wind = [0.7, 1.6];
    }
    if (R() < 0.5) {
      r.p2 = {};
      for (const k of ['iron', 'windup', 'chainMax', 'cooldown']) if (R() < 0.4) r.p2[k] = pick([0, 0.5, 0.7, 2, -1]);
    }
    e.revenant = r;
  }
  if (R() < 0.8) e.maxHealth = pick([0, 1, 18, 74, 250, 1000, NaN, -5]);
  if (R() < 0.5) e.healthMult = pick([0, 1, 1.5, 2.5, -1, NaN]);
  return e;
}

// ---- blowShapes.js ----
for (const k of Object.keys(S.BLOW)) P.put('blow', [k], S.BLOW[k]);
for (let t = -2; t < 300; t++) {
  P.put('family', [t], { family: S.blowFamily(t), extra: S.extraShapesOf(t) });
}
for (const t of [65535, 65536 + 128, 1 << 31, 384, 511, 1000]) P.put('family', [t], { family: S.blowFamily(t), extra: S.extraShapesOf(t) });
for (let i = 0; i < 400; i++) {
  const t = R() < 0.8 ? Math.floor(R() * 45) : pick([128, 129, 131, 132, 140, 145, 65535]);
  const e = foe();
  P.put('shapes', [t, e], S.blowShapesOf(t, e));
}
const KINDS = [...Object.keys(S.BLOW), 'bogus'];
for (let i = 0; i < 3000; i++) {
  const b = { kind: pick(KINDS), origin: [num() / 10, 0, num() / 10], yaw: (R() - 0.5) * 8 };
  if (R() < 0.6) b.ahead = R() * 12;
  const px = b.origin[0] + (R() - 0.5) * 20, pz = b.origin[2] + (R() - 0.5) * 20;
  P.put('inBlow', [b, px, pz], S.inBlow(b, px, pz));
}
for (let i = 0; i < 2000; i++) {
  const x = i < 20 ? pick([-1, 1, 0, -0, 0.5, -0.5, 1e-300, NaN, 2]) : (R() * 2 - 1) * (R() < 0.2 ? 1e-8 : 1);
  P.put('acos', [x], Math.acos(x));
}

// ---- tells.js ----
for (let i = 0; i < 1000; i++) {
  const e = foe(), w = num() * 10;
  Q.put('poise', [e, w], {
    cls: T.weightClass(w), stagger: T.staggerSeconds(w), kind: T.kindHealth(e), special: T.poiseSpecial(e),
    poise: T.poiseOf(e, w), rank: T.revenantRank(e), higher: T.higherTier(e), elite: T.isElite(e), whole: T.wholeSet(e),
    feint: T.feintChance(e), track: T.trackShare(e), chainMax: T.chainMax(e),
  });
}
const WEAPONS = [null, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 999, 'x'];
for (const kind of ['melee', 'arrow', 'spell', 'fall']) for (const t of WEAPONS) for (const flags of [0, 1, 2, 3, 4, 7]) {
  const weapon = t === null ? null : { group: 'Weapons', templateIndex: t };
  const opts = { kind, weapon, claws: !!(flags & 1), round: !!(flags & 2), peer: !!(flags & 4) };
  const skill = weapon && Number.isInteger(t) ? weaponSkillUsed(t) : null;
  let both = false;
  try { both = weapon ? getItemHands(weapon) === ITEM_HANDS.Both : false; } catch { both = false; }
  Q.put('blowK', [kind, weapon ? { skill: skill ?? null, both } : null, opts.claws, opts.round, opts.peer], T.blowK(opts));
}
for (let i = 0; i < 1000; i++) {
  const o = R() < 0.05 ? null : [num() / 10, 0, num() / 10];
  const f = R() < 0.05 ? null : [num() / 10, 0, num() / 10];
  const yaw = R() < 0.05 ? NaN : (R() - 0.5) * 8;
  Q.put('behind', [o, yaw, f], T.behind(o, yaw, f));
  const d = num(), k = pick([0, 0.5, 1, 1.15, -1, NaN]), back = R() < 0.5, weak = R() < 0.5;
  Q.put('weight', [d, k, back, weak], T.blowWeight(d, k, { back, weak }));
  const s = pick([0, 0.1, 0.15, 0.2, -0.1, NaN, R()]), l = pick([0, 0.1, 0.2, 0.19, NaN, R()]), red = R() < 0.2;
  Q.put('glint', [s, l, red], T.glintStrength(s, l, red));
}
for (let i = 0; i < 1000; i++) {
  const e = foe(), kind = pick(KINDS), w = num() * 10, roll = R();
  const guard = T.blowGuard(kind, w, e, roll);
  const perfect = R() < 0.5;
  const base = pick([0.5, 0.7, 0.9, 1.2]), wr = R() < 0.2 ? null : R(), floor = pick([T.TELL.TELL_MIN_WINDUP, T.TELL.CHAIN_FLOOR]);
  const fam = pick(['blade', 'brute', 'beast', null]), since = pick([0, 2, 3, 5, Infinity]);
  const shapes = pick([[], ['lunge'], ['sweep', 'lunge'], ['slam', 'sweep', 'ring'], ['lunge', 'sweep', 'charge', 'leap']]);
  const prev = pick(KINDS);
  const yaw = (R() - 0.5) * 8, want = (R() - 0.5) * 20, dt = pick([0, 0.016, 0.05, 1, -1, R()]);
  const croll = R();
  Q.put('pattern', [e, kind, w, roll, perfect, base, wr, floor, fam, since, shapes, prev, yaw, want, dt, croll], {
    guard, punish: T.punishSeconds(kind, guard, perfect),
    windup: T.windupSeconds(base, e, { guard, roll: wr, floor }),
    feints: T.feints(fam, e, since), chains: T.chains(fam, e, shapes), next: T.chainShape(prev, shapes),
    track: T.trackYaw(yaw, want, dt), cooldown: T.blowCooldown(e, croll),
  });
}
console.log(`actors/ai: ${P.done()} + ${Q.done()} cases`);
