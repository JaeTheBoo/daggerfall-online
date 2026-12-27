// What a blow on a big boss says of its bow, its hand and its body, rolled by the game server (game-server/src/bossBlows.js
// rollBossBlow; the law src/net/bossBlowLaw.js): a shaft's Piercing Shot or Volley on the record's bow, at its cooldown
// and its loose; the body's share of its health a wound-reading power sees; the piece a swing names from the record's
// pack; a siege's swing by its way and its off hand. Honest bots against the page's own numbers, and cheating ones.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossTerms, bodyShareOf, BOSS_KINDS } from '../../src/net/bossBlowLaw.js';
import { GS_SWING_WAYS } from '../../src/net/gsWire.js';
import { gsShaftTerms } from '../../src/net/gsSwingTerms.js';
import { validSiegeIn } from '../../src/net/wire.js';
import { blowTerms, setBossServed } from '../../src/scenes/gate/bossBlowTerms.js';
import { shaftOnRelayBody } from '../../src/combat/arrowFlight.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { createBossBlows, bowOf } from '../../game-server/src/bossBlows.js';
import { bowKindOf } from '../../src/combat/bowBloom.js';
import { siegeStrike } from '../../game-server/src/siegeBlows.js';
import { siegeSwingOf } from '../../server/src/siegeBlows.js';
import { duelAttackerOf, duelWeaponOf, duelStandIn, resolveDuelStrike } from '../../src/combat/duelCombat.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { healthShare } from '../../src/combat/healthShare.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { characterSave } from '../../tools/lib/playStage.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const WARDEN = { k: 'b', b: 'ruhn' };
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);
const PRESS = {};
const sum = (xs) => xs.reduce((a, b) => a + b, 0);
const quiet = async (fn) => {
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, keep);
  }
};

/** A record of `kind` folded in a fresh bridge on `rolls`; `line` a technique the bow carries, `[id, value]`. */
async function folded(kind, n, rolls, line = null) {
  const boss = createBossBlows({ arena2: ARENA2, rolls });
  const save = await characterSave(ARENA2, { name: `B${n}`, level: 10, kind });
  const ci = CI(n);
  await boss.answer({ f: 't', saves: [{ ci, rev: REV(n), save, firm: null }], blows: [], hurts: [] });
  const sheet = boss.sheets.get(ci).sheet;
  if (line) bowOf(sheet).affixes = [{ id: 'technique', param: line[0], value: line[1] }];
  return { boss, ci, sheet, clocks: boss.sheets.get(ci).clocks };
}
/** Blows of kind `r`, `extra(i)` each, on body `t(i)` at `at(i)`: each roll. */
async function rolled(b, n, r, extra, at, t = () => WARDEN) {
  const out = [];
  for (let i = 0; i < n; i++) out.push((await b.boss.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci: b.ci, r, t: t(i), at: at(i), ...extra(i) }], hurts: [] })).d[0][1]);
  return out;
}

test('the law: a shaft names its bow\'s technique and press alone; a swing its hand; a body its share of its health below whole (mutants: the shaft\'s terms; the share)', () => {
  assert.deepEqual(readBossTerms({ tc: 'pierce', tu: 3 }, BOSS_KINDS.Shaft), { tc: 'pierce', tu: 3 });
  assert.equal(readBossTerms({ tc: 'pierce', sw: 1 }, BOSS_KINDS.Shaft), null, 'a shaft has no way');
  assert.equal(readBossTerms({ hw: [120, 2] }, BOSS_KINDS.Shaft), null, 'nor a hand');
  assert.deepEqual(readBossTerms({ hw: [120, 2], hu: 'ab'.repeat(8) }, BOSS_KINDS.Melee), { hw: [120, 2], hu: 'ab'.repeat(8) });
  assert.deepEqual(readBossTerms({ hb: 1 }, BOSS_KINDS.Melee), { hb: 1 });
  for (const bad of [{ hb: 1, hw: [1, 1] }, { hw: [1] }, { hw: [1001, 0] }, { hw: [1, 16] }, { hw: [1, 1], hu: 'x' }, { hb: 2 }]) assert.equal(readBossTerms(bad, BOSS_KINDS.Melee), null, JSON.stringify(bad));
  assert.deepEqual(gsShaftTerms({ id: 'volley', use: PRESS }), gsShaftTerms({ id: 'volley', use: PRESS }));
  assert.deepEqual(gsShaftTerms(null), {});
  // the page: a shaft's claim names the technique of the shaft that met the body, where the game server rolls it
  const served = () => true;
  setBossServed(served, 'bowhand');
  try {
    shaftOnRelayBody({ technique: { id: 'pierce', use: PRESS } }, { name: 'hide' }, 0);
    assert.deepEqual(blowTerms(HIT_KINDS.Shaft, 0), gsShaftTerms({ id: 'pierce', use: PRESS }));
    shaftOnRelayBody({}, { name: 'hide' }, 0);
    assert.deepEqual(blowTerms(HIT_KINDS.Shaft, 0), {}, 'a plain shaft names none');
  } finally {
    setBossServed(null, 'bowhand', served);
  }
  assert.deepEqual(bodyShareOf(30, 120), { hs: 0.25 });
  assert.deepEqual(bodyShareOf(120, 120), {}, 'whole says nothing');
  assert.deepEqual(bodyShareOf(5, 0), {});
  const blow = { q: 0, s: 'a', ci: CI(1), r: 0, t: WARDEN, at: 1 };
  assert.equal(readBossAsk({ f: 'g', blows: [{ ...blow, hs: 0.5 }] }).blows[0].hs, 0.5);
  for (const hs of [1, -0.1, 'x', NaN]) assert.equal(readBossAsk({ f: 'g', blows: [{ ...blow, hs }] }), null, `share ${hs}`);
});

test('a Piercing Shot on the Warden, rolled on the record\'s bow: its technique weighs it at its cooldown, through each body once a press; a bow that carries none, one before its cooldown or twice on a body, rolls plain (mutants: the technique; its cooldown; once a body)', { skip: NO_DATA }, async (t) => {
  await quiet(async () => {
    const gap = 11_000, at = (i) => 10_000 + i * gap;
    const pierce = (n, value) => folded('ranger', n, seeded(3), ['pierce', value]).then((b) => rolled(b, 12, BOSS_KINDS.Shaft, (i) => ({ tc: 'pierce', tu: i + 1 }), at));
    // a technique's shaft is unstamped, as the page looses it (combat/arrowFlight.js): weighed by its line, not its draw
    const strong = sum(await pierce(1, 20)), weak = sum(await pierce(11, 10));
    const plain = sum(await rolled(await folded('ranger', 2, seeded(3), ['pierce', 20]), 12, BOSS_KINDS.Shaft, () => ({}), at));
    t.diagnostic(`12 Piercing Shots at 20%: ${strong}; at 10%: ${weak}; 12 plain shafts ${plain}`);
    assert.ok(strong > weak, `the line weighs its shafts: ${strong} against ${weak}`);
    assert.notEqual(strong, plain, 'not a plain shaft');
    // a cheat names a Piercing Shot its bow does not carry: the plain shaft, die for die
    const forged = await rolled(await folded('ranger', 3, seeded(3)), 12, BOSS_KINDS.Shaft, (i) => ({ tc: 'pierce', tu: i + 1 }), at);
    const bare = await rolled(await folded('ranger', 4, seeded(3)), 12, BOSS_KINDS.Shaft, () => ({}), at);
    assert.deepEqual(forged, bare, 'nothing its bow does not carry');
    // a press each 3 s, under its 10 s cooldown: the first and the fifth are the technique's, the rest plain
    const quick = await folded('ranger', 5, seeded(3), ['pierce', 20]);
    await rolled(quick, 8, BOSS_KINDS.Shaft, (i) => ({ tc: 'pierce', tu: i + 1 }), (i) => 10_000 + i * 3000);
    const last = quick.clocks.loose.press;
    assert.deepEqual([last.u, last.at], [5, 22_000], 'the presses at 0 s and 12 s opened; those under the cooldown never did');
    // one press through the Warden and a crystal: both the technique's; the Warden twice: the second plain, its bank its own
    const through = await folded('ranger', 6, seeded(3), ['pierce', 20]);
    const bodies = [WARDEN, { k: 'c', b: 'ruhn', m: 0 }, WARDEN];
    await rolled(through, 3, BOSS_KINDS.Shaft, () => ({ tc: 'pierce', tu: 1 }), () => 10_000, (i) => bodies[i]);
    const press = through.clocks.loose.press;
    assert.deepEqual([press.n, press.struck.size], [2, 2], 'each body once a press');
  });
});

test('a Piercing Shot between two plain shafts leaves BOW-FAST\'s stacks and their clock as they stood, as a seat\'s shot does (mutants: the technique counted)', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    const archer = await folded('ranger', 7, seeded(3), ['pierce', 20]);
    const windowMs = bowKindOf(bowOf(archer.sheet)).within * 1000;
    // the technique 400 ms after the first shaft, the second plain one just past the window from the first
    const loosed = [[10_000, {}], [10_400, { tc: 'pierce', tu: 1 }], [10_000 + windowMs + 50, {}]];
    const seen = [];
    for (const [q, [at, terms]] of loosed.entries()) {
      await archer.boss.answer({ f: 't', saves: [], blows: [{ q, s: 'a', ci: archer.ci, r: BOSS_KINDS.Shaft, t: WARDEN, at, ...terms }], hurts: [] });
      seen.push([archer.clocks.stacks, archer.clocks.loosedAt]);
    }
    assert.equal(archer.clocks.loose.press.at, 10_400, 'the second shaft was the Piercing Shot');
    assert.deepEqual(seen, [[0, 10_000], [0, 10_000], [0, 10_000 + windowMs + 50]], 'the technique left the clock at the first shaft');
  });
});

test('a Volley on the Warden: its shafts fly with one press and spend no round of the record\'s, up to its shafts; a shaft past them is plain and spends one (mutants: the volley\'s loose; its rounds)', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    const b = await folded('ranger', 7, seeded(5), ['volley', 20]);
    const out = await rolled(b, 6, BOSS_KINDS.Shaft, () => ({ tc: 'volley', tu: 1 }), () => 20_000);
    assert.ok(out.every((d) => d >= 0) && out.some((d) => d > 0), `the fall lands: ${out.join(',')}`);
    assert.equal(b.clocks.ammo?.spent ?? 0, 0, 'no round of the record\'s');
    assert.equal(b.clocks.loose.press.n, 6);
    await rolled(b, 1, BOSS_KINDS.Shaft, () => ({ tc: 'volley', tu: 1 }), () => 20_000);
    assert.equal(b.clocks.ammo.spent, 1, 'a seventh is a plain shaft of the record\'s');
  });
});

test('the body\'s share of its health, as its room holds it, is what a power reading a wound sees on the stand-in for that roll alone (mutants: the share worn)', { skip: NO_DATA }, async (t) => {
  const seen = [];
  registerFormulaOverride('calculateAttackDamage', (_a, target) => (seen.push(healthShare(target)), 10));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  await quiet(async () => {
    const b = await folded('fighter', 8, seeded(1));
    await rolled(b, 2, BOSS_KINDS.Melee, (i) => (i === 0 ? { hs: 0.25 } : {}), (i) => 10_000 + i * 3000);
  });
  assert.equal(seen[0], 0.25, 'the room\'s share');
  assert.notEqual(seen[1], 0.25, 'worn for its own roll alone');
});

test('a swing names the piece it struck with: the record\'s pack\'s piece of that kind; one its pack does not hold rolls nothing and is marked for its home to be asked again; the bare hand a fist (mutants: the hand read; the hand rolled)', { skip: NO_DATA }, async (t) => {
  const used = [];
  registerFormulaOverride('calculateAttackDamage', (_a, _t, o) => (used.push(o.weapon ?? null), 10));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  let stale = null;
  await quiet(async () => {
    const b = await folded('fighter', 9, seeded(1));
    const dagger = createWeapon(WEAPONS.Dagger, 3, () => 0.5);
    b.sheet.items.push(dagger);
    const terms = [{ hw: [dagger.templateIndex, dagger.material] }, { hb: 1 }, {}];
    await rolled(b, terms.length, BOSS_KINDS.Melee, (i) => terms[i], (i) => 10_000 + i * 3000);
    stale = await b.boss.answer({ f: 't', saves: [], blows: [{ q: 7, s: 'a', ci: b.ci, r: BOSS_KINDS.Melee, t: WARDEN, at: 40_000, hw: [WEAPONS.Claymore, 6] }], hurts: [] });
  });
  assert.equal(used[0]?.templateIndex, WEAPONS.Dagger, 'the dagger in its pack');
  assert.equal(used[1], null, 'the bare hand');
  assert.notEqual(used[2], null, 'no hand named: its held weapon');
  assert.deepEqual([stale.d, stale.st, used.length], [[[7, 0]], [7], 3], 'a piece its pack does not hold: nothing rolled, asked again');
});

test('a siege\'s swing by its way and its off hand, as its page rolls it; a shaft names neither; the off hand only for a pair (mutants: the way; the off hand; the hand named)', { skip: NO_DATA }, async () => {
  const b = await folded('fighter', 10, seeded(1));
  const weapon = equipTableOf(b.sheet)[EQUIP_SLOTS.RightHand];
  const w = duelWeaponOf(weapon);
  for (const way of ['StrikeDown', 'StrikeUp']) {
    const sw = GS_SWING_WAYS.indexOf(way);
    const page = resolveDuelStrike({ by: 'melee', a: duelAttackerOf(b.sheet, weapon), ...(w ? { w } : {}), sw: way }, duelStandIn(), { rolls: seeded(4) }).dmg;
    assert.equal(siegeStrike(b.sheet, 'melee', weapon, 0, seeded(4), { sw }), page, way);
  }
  assert.equal(siegeStrike(b.sheet, 'melee', weapon, 0, seeded(4), { off: true }), siegeStrike(b.sheet, 'melee', weapon, 0, seeded(4)), 'one blade has no off hand');
  assert.deepEqual(siegeSwingOf({ r: 0, w: 123, m: 9, sw: 2, oh: 1 }), { sw: 2, oh: 1, hw: [123, 9] });
  assert.deepEqual(siegeSwingOf({ r: 0, w: -1, m: 0 }), { hb: 1 });
  assert.deepEqual(siegeSwingOf({ r: 1, w: 130, m: 0, sw: 2 }), {});
  assert.deepEqual(validSiegeIn({ k: 'blow', to: 'n0', w: 123, m: 9, d: 4, r: 0, sw: 2, oh: 1 }), { k: 'blow', to: 'n0', w: 123, m: 9, d: 4, r: 0, sw: 2, oh: 1 });
  assert.equal(validSiegeIn({ k: 'blow', to: 'n0', w: 130, m: 0, d: 4, r: 1, sw: 2 }), null, 'a shaft has no way');
  assert.equal(validSiegeIn({ k: 'blow', to: 'n0', w: 123, m: 9, d: 4, r: 0, oh: 2 }), null);
});
