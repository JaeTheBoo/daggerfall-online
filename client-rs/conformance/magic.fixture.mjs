// The magic rules (crates/dfo-magic): spell costs, the spell maker's limits, the shop and maker prices, a school's
// potency, the cast's timing and the readied hands, alchemy and the enchanter's ladder - each run through the real JS
// over generated inputs and written down for the Rust tests to match exactly. Numbers JSON cannot carry (NaN, the
// infinities, -0) are written as strings. Nothing here reads ARENA2; the files stay out of git all the same, as every
// fixture does.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as cost from '../../src/systems/spellcost.js';
import * as maker from '../../src/systems/spell/spellMaker.js';
import * as made from '../../src/systems/spell/madeSpell.js';
import { SPELL_MAKER_EFFECTS } from '../../src/systems/spell/spellEffects.js';
import * as prices from '../../src/systems/spell/spellPrices.js';
import * as power from '../../src/systems/spell/spellPower.js';
import { calculateTradePrice } from '../../src/systems/shopStock.js';
import { chapterPriced } from '../../src/net/npcChapterLaw.js';
import { getHolidayId } from '../../src/systems/holidays.js';
import * as speed from '../../src/systems/castSpeed.js';
import * as hands from '../../src/combat/fpsSpellCasting.js';
import * as alch from '../../src/net/alchemyLaw.js';
import { POTION_RECIPES } from '../../src/systems/potionRecipes.js';
import { INGREDIENT_KEYS, COUNTER_ONLY } from '../../src/net/professionLaw.js';
import { brewFirstXp } from '../../src/net/recipeLaw.js';
import * as ench from '../../src/systems/enchanting.js';
import { spellRecordFromJson, mergeSpellRecords, registerSpellRecordsAsset, _resetSpellRecordsAssets } from '../../src/systems/spell/standardSpells.js';
import { spellsByIndexMap } from '../../src/formats/spellsStd.js';
import { rollMagnitude } from '../../src/systems/spellcast.js';
import { skillValue } from '../../src/systems/skills.js';
import { totalGoldAmount } from '../../src/systems/court.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'magic');
mkdirSync(out, { recursive: true });
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data));

/** A number as JSON can hold it. */
const n = (x) => (typeof x !== 'number' ? x : Object.is(x, -0) ? '-0' : Number.isFinite(x) ? x : String(x));
/** Every number of a value, deep, as JSON can hold it. */
const deep = (v) =>
  Array.isArray(v) ? v.map(deep) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, deep(x)])) : n(v);

// mulberry32: the generator's own dice, so the fixture is the same on every run
function dice(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = dice(0x6a91c);
const int = (lo, hi) => lo + Math.floor(R() * (hi + 1 - lo));
const pick = (list) => list[Math.floor(R() * list.length)];
const FIELDS = ['durationBase', 'durationMod', 'durationPerLevel', 'chanceBase', 'chanceMod', 'chancePerLevel', 'magnitudeBaseLow', 'magnitudeBaseHigh', 'magnitudeLevelBase', 'magnitudeLevelHigh', 'magnitudePerLevel'];
const field = () => (R() < 0.08 ? 0 : R() < 0.05 ? int(200, 70000) : R() < 0.03 ? -int(1, 9) : int(1, 120));
const someEffect = () => {
  const e = { type: R() < 0.08 ? -1 : R() < 0.04 ? 99 : int(0, 50), subType: pick([-1, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 511]) };
  for (const f of FIELDS) e[f] = field();
  return e;
};
const someSpell = () => {
  const effects = Array.from({ length: int(0, 4) }, someEffect);
  return {
    effects,
    rangeType: pick([0, 1, 2, 3, 4, 7]),
    element: int(0, 5),
    minimumCastingCost: R() < 0.1,
    pvpKitCost: R() < 0.1 ? pick([12.7, 0, 40, -3]) : undefined,
  };
};
const someSkills = () => Array.from({ length: 35 }, () => (R() < 0.05 ? int(150, 260) : int(0, 140)));

// ─── costs ──────────────────────────────────────────────────────────
{
  const cases = [];
  for (let i = 0; i < 350; i++) {
    const spell = someSpell();
    const entity = { skills: someSkills() };
    const live = entity.skills.map((_, id) => skillValue(entity, id));
    const skillOf = (id) => skillValue(entity, id);
    const row = { spell: deep(spell), live: live.map(n) };
    for (const online of [false, true]) {
      row[online ? 'on' : 'off'] = {
        effects: spell.effects.map((e) => deep(cost.effectCost(e, skillOf, { online }))),
        schools: spell.effects.map((e) => cost.effectSchool(e)),
        cast: deep(cost.calculateCastCost(spell, entity, { online })),
        classic: n(cost.classicCastingCost(spell, skillOf, { online })),
        classicItem: n(cost.classicCastingCost(spell, null, { online })),
      };
    }
    cases.push(row);
  }
  const scaled = [];
  for (let i = 0; i < 400; i++) {
    const a = [int(-50, 5000), int(0, 300), pick([100, 400]), R() < 0.5];
    scaled.push([...a, n(cost.skillScaledCost(a[0], a[1], a[2], { online: a[3] }))]);
  }
  // A player's cast: the port's modifiers over DFU's cost, then the free casts.
  const mods = [];
  for (let i = 0; i < 300; i++) {
    const answers = Array.from({ length: int(0, 3) }, () => pick([7.4, 0.2, -5, 30.5, NaN, 'throw', 12]));
    const frees = Array.from({ length: int(0, 2) }, () => pick([true, false, 'throw', 1]));
    answers.forEach((a, k) => cost.registerSpellCostMod(`m${k}`, () => { if (a === 'throw') throw new Error('x'); return a; }));
    frees.forEach((a, k) => cost.registerSpellFreeCast(`f${k}`, () => { if (a === 'throw') throw new Error('x'); return a; }));
    const spell = someSpell();
    const entity = { isPlayer: true, skills: someSkills() };
    const portMods = R() < 0.85;
    const base = cost.calculateCastCost(spell, entity, { portMods: false, online: true });
    const got = cost.calculateCastCost(spell, entity, { portMods, online: true });
    mods.push({ base: n(base.sp), answers: answers.map(n), frees, portMods, sp: n(got.sp) });
    answers.forEach((_, k) => cost.registerSpellCostMod(`m${k}`, null));
    frees.forEach((_, k) => cost.registerSpellFreeCast(`f${k}`, null));
  }
  write('cost.json', { cases, scaled, mods, table: Object.keys(cost.EFFECT_COST_TABLE) });
}

// ─── the spell maker ────────────────────────────────────────────────
{
  const allowed = [];
  for (let t = -1; t <= 50; t++)
    for (const s of [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 255]) allowed.push([t, s, maker.allowedTargetsOf(t, s), maker.allowedElementsOf(t, s)]);
  const slot = () => (R() < 0.15 ? null : R() < 0.1 ? { type: null } : { type: int(0, 47), subType: pick([0, 1, 2, 3, 255]) });
  const buttons = [];
  for (let i = 0; i < 400; i++) {
    const slots = Array.from({ length: int(0, 3) }, slot);
    buttons.push({ slots, out: maker.updateAllowedButtons(slots) });
  }
  const flags = [];
  for (let f = 0; f < 32; f++)
    for (let idx = 0; idx < 5; idx++)
      flags.push([f, idx, maker.firstAllowedIndex(f), maker.enforceSelected(idx, f), maker.cycleAllowed(idx, 1, f), maker.cycleAllowed(idx, -1, f)]);
  const settings = [];
  const keys = Object.keys(maker.SPINNER_RANGES);
  for (let i = 0; i < 250; i++) {
    const s = maker.blankEffectSettings();
    for (const k of keys) if (R() < 0.6) s[k] = int(-5, 130);
    const f = pick([...keys, 'nope']);
    const ek = pick([null, '20,255', '4,0']);
    const d = pick([1, -1, 5, -30, 0.6]);
    const v = pick([0, 1, 7, 50, 51, 99, 101, 150, -3, 2.7, 'x', '42']);
    settings.push({
      s, f, ek, d, v: typeof v === 'string' ? v : n(v),
      range: maker.spinnerRange(f, ek) ?? null,
      clamp: n(maker.clampSetting(f, typeof v === 'string' ? Number(v) : v, ek)),
      step: deep(maker.stepSetting(s, f, d, ek)),
      set: deep(maker.setSetting(s, f, v, ek)),
    });
  }
  const builds = [];
  for (let i = 0; i < 120; i++) {
    const slots = Array.from({ length: int(0, 5) }, () => {
      if (R() < 0.15) return null;
      const s = { type: pick([-1, null, int(0, 47), 20]), subType: pick([undefined, 255, 0, 1]) };
      if (R() < 0.8) {
        s.settings = {};
        for (const k of keys) if (R() < 0.5) s.settings[k] = int(1, 120);
      }
      return s;
    });
    const o = { slots, rangeType: int(0, 4), element: int(0, 4), name: pick(['', 'Bolt', 'Ash']), icon: int(-80, 150), index: -int(1, 40) };
    const spell = maker.buildCustomSpell(o);
    const entity = { skills: someSkills() };
    builds.push({
      in: o,
      spell,
      edited: slots.map((sl) => deep(maker.editedEffectCost(sl, entity))),
      live: entity.skills.map((_, id) => skillValue(entity, id)),
    });
  }
  const buys = [];
  for (let i = 0; i < 300; i++) {
    const items = [];
    if (R() < 0.8) items.push({ group: 'MiscItems', templateIndex: pick([132, 132, 131]) });
    if (R() < 0.3) items.push({ group: 'MiscItems', templateIndex: 133, value: int(0, 900) }); // a letter of credit
    const entity = { items, gold: int(0, 2000), goldPieces: int(0, 2000) };
    const slots = Array.from({ length: int(0, 3) }, () => (R() < 0.2 ? null : { type: pick([-1, null, 4]), subType: 0 }));
    const goldCost = int(0, 2500);
    const name = pick(['', '  ', 'Fire', null, ' x ']);
    const v = maker.validateSpellPurchase({ entity, slots, goldCost, name });
    buys.push({
      book: maker.hasSpellbook(entity),
      total: totalGoldAmount(entity),
      slots, goldCost, name,
      ok: v.ok, textId: v.textId ?? null, text: v.text ?? null,
    });
  }
  const someMade = () => {
    const effects = Array.from({ length: int(0, 4) }, () => {
      const e = { type: pick([int(0, 47), -1, 46, 20]), subType: pick([255, 0, 1, 2, -1, 3]) };
      for (const f of FIELDS) e[f] = R() < 0.05 ? pick([2.5, -1, 9999]) : int(0, 110);
      return e;
    });
    const s = {
      effects,
      rangeType: pick([0, 1, 2, 3, 4, 5, -1, 1.5]),
      element: pick([0, 1, 2, 3, 4, 5]),
      name: pick(['Ash', '', 'a'.repeat(70), 'tab\there', 7]),
      icon: pick([0, 68, 69, -1, 3.5, 12]),
      index: pick([-1, -7, -45000, -45001, 0, 12, 255, 256, 990, 1.5]),
    };
    if (R() < 0.3) s.noIcon = pick([true, false, 1]);
    return s;
  };
  const mades = [];
  for (let i = 0; i < 400; i++) {
    const s = someMade();
    mades.push({ s: deep(s), by: made.madeByMaker(s), held: deep(made.madeSpellHeld(s)), what: made.whatItDoes(s) });
  }
  const indexes = [-1, -44999, -45000, -45001, -46101, 0, 3, 1.5, -2.5, 'x', Number.MAX_SAFE_INTEGER, -(2 ** 60)].map((i) => [
    n(i),
    maker.isReadyMadeSpellIndex(i),
    maker.lastMadeIndexOf(i),
  ]);
  const shops = [null, { name: '!Hidden' }, { name: 'Fireball' }, {}, { name: '' }].map((s) => [s, maker.soldInShops(s)]);
  write('maker.json', { allowed, buttons, flags, settings, builds, buys, mades, indexes, shops });
  write('maker-effects.json', SPELL_MAKER_EFFECTS);
}

// ─── prices ─────────────────────────────────────────────────────────
{
  const holidays = [];
  for (let i = 0; i < 800; i++) {
    const day = R() < 0.3 ? pick([1, 2, 283, 282, 355, 356, 360, 12]) : int(1, 360);
    const m = (int(0, 400) * 360 + day - 1) * 1440 + int(0, 1439) + (R() < 0.05 ? 0.5 : 0);
    const minutes = R() < 0.03 ? -m : m;
    const region = int(0, 70);
    holidays.push([minutes, region, getHolidayId(minutes, region)]);
  }
  const presented = [];
  for (let i = 0; i < 300; i++) {
    const c = int(0, 2000) + (R() < 0.1 ? 0.5 : 0);
    const m = (int(0, 9) * 360 + pick([283, 100, 1])) * 1440 - 1440 + int(0, 1439);
    presented.push([c, m, n(prices.presentedCost(c, m))]);
  }
  presented.push([0, 282 * 1440, n(prices.presentedCost(0, 282 * 1440))]);
  const trades = [];
  for (let i = 0; i < 1000; i++) {
    const c = int(0, 80000);
    const q = int(1, 20);
    const sk = { mercantile: int(-20, 250), personality: int(-20, 250) };
    if (R() < 0.1) delete sk.personality;
    const online = R() < 0.5;
    const factor = pick([1, 1, 0.9, 1.15, 0.75, 1.3333]);
    trades.push({ c, q, sk, online, factor, trade: n(calculateTradePrice(c, q, sk, false, { online })), shop: n(prices.shopPrice(c, { quality: q, skills: sk, factor, online })) });
  }
  const chapter = [];
  for (let i = 0; i < 300; i++) {
    const p = pick([0, -4, 1, 2.5, int(0, 99999), NaN]);
    const f = pick([1, 0.5, 0.9, 1.2, 0, 1e-9]);
    chapter.push([n(p), f, n(chapterPriced(p, f))]);
  }
  write('prices.json', { holidays, presented, trades, chapter });
}

// ─── a school's potency ─────────────────────────────────────────────
{
  const climbs = [];
  for (let i = 0; i < 600; i++) {
    const skills = someSkills();
    const e = { isPlayer: R() < 0.8, skills, level: int(1, 60), servedPlayer: R() < 0.3, peer: R() < 0.1 };
    if (R() < 0.3) e.masteredSkills = [pick([22, 23, 24, 25, 26, 27])];
    if (R() < 0.1) e.mentor = { level: int(1, 30) };
    const school = pick([22, 23, 24, 25, 26, 27]);
    const online = R() < 0.7;
    const pct = Array.from({ length: int(0, 3) }, () => pick([10, -60, 0, NaN, 25.5]));
    const pierce = Array.from({ length: int(0, 3) }, () => pick([3, -2, 0, NaN, 7.5]));
    pct.forEach((v, k) => power.registerSpellPowerMod(`p${k}`, () => v));
    pierce.forEach((v, k) => power.registerSpellPierceMod(`q${k}`, () => v));
    const target = R() < 0.2 ? { isPlayer: true } : R() < 0.1 ? null : {};
    climbs.push({
      e, school, online, pct: pct.map(n), pierce: pierce.map(n), target,
      climb: n(power.fightingClimb(e, school)),
      potency: n(power.schoolPotency(e, { online, school })),
      own: power.ownSpellAt(e, target),
      mult: n(power.spellPowerMult(e, target, { online })),
      self: n(power.schoolMult(e, e, school, { self: true, online })),
      at: n(power.schoolMult(e, target, school, { online })),
      pierced: n(power.spellPierce(e, target)),
    });
    pct.forEach((_, k) => power.registerSpellPowerMod(`p${k}`, null));
    pierce.forEach((_, k) => power.registerSpellPierceMod(`q${k}`, null));
  }
  write('power.json', { climbs });
}

// ─── the cast's timing and the readied hands ────────────────────────
{
  const rates = [];
  for (let i = 0; i < 300; i++) {
    const spd = pick([0, 50, 100, 37, 250, -10, NaN, int(0, 100)]);
    const e = R() < 0.1 ? null : { stats: { speed: spd } };
    const mods = Array.from({ length: int(0, 2) }, () => pick([10, -80, 300, NaN, 4.5]));
    mods.forEach((v, k) => speed.registerCastSpeedMod(`c${k}`, () => v));
    const r = pick([1, 0, -1, 0.3, 3, NaN, Infinity, 1.25]);
    rates.push({ spd: n(spd), e: deep(e), mods: mods.map(n), speedRate: n(speed.speedCastRate(spd)), rate: n(speed.castRate(e)), r: n(r), valid: n(speed.validCastRate(r)), release: n(hands.castReleaseS(r)), end: n(hands.castEndS(r)) });
    mods.forEach((_, k) => speed.registerCastSpeedMod(`c${k}`, null));
  }
  const anims = [];
  const state = (a) => ({ frame: a.currentFrame, index: a.frameIndex, playing: a.isPlayingAnim, recovering: a.recovering, held: a.releaseHeld });
  for (let i = 0; i < 60; i++) {
    const a = new hands.SpellCastAnim();
    const ops = [];
    let fired = 0;
    for (let k = 0; k < 40; k++) {
      if (R() < 0.15) {
        const holds = R() < 0.3 ? Array.from({ length: 60 }, () => R() < 0.08) : null;
        let at = 0;
        const element = pick([0, 1, 2, 3, 4, 5, -1]);
        const rate = pick([1, 2, 0.5, 1.3, NaN]);
        const ok = a.playOneShot(element, () => fired++, { hold: holds ? () => holds[at++] : null, rate });
        ops.push({ play: element, rate: n(rate), holds, ok, fired, ...state(a) });
      } else {
        const dt = pick([0.016, 0.033, 0.1, 0.25, 0, -0.02, 0.04]);
        const released = a.tick(dt);
        ops.push({ tick: dt, released, fired, ...state(a) });
      }
    }
    anims.push(ops);
  }
  const readied = [];
  for (const sp of [null, { rangeType: 0, element: 4 }, { rangeType: 2, element: 0 }, { rangeType: 2, element: 5 }, { rangeType: 3, element: -1 }, { rangeType: 1, element: 3 }])
    for (const playing of [false, true]) readied.push([sp, playing, hands.readiedHandsFrame(sp, playing)]);
  const files = [-1, 0, 1, 2, 3, 4, 5].map((e) => [e, hands.magicAnimFilename(e)]);
  const rolls = [];
  for (let i = 0; i < 300; i++) {
    const e = someEffect();
    const lvl = int(0, 60);
    const draws = [R(), R()];
    let k = 0;
    rolls.push({ e: deep(e), lvl, draws, got: n(rollMagnitude(e, lvl, () => draws[k++])) });
  }
  write('casting.json', { rates, anims, readied, files, rolls });
}

// ─── alchemy and the enchanter's share ──────────────────────────────
{
  const potions = alch.POTIONS.map((p) => ({
    ...p,
    lasts: alch.potentLasts(p),
    able: alch.potentAble(p),
    firstXp: brewFirstXp(p),
  }));
  const keys = INGREDIENT_KEYS.map((k) => [k, alch.keyTemplate(k)]);
  const spends = [];
  for (let i = 0; i < 400; i++) {
    const p = R() < 0.05 ? null : pick(alch.POTIONS);
    let ks;
    if (p && R() < 0.6) {
      ks = p.ingredients.map((t) => pick(alch.ingredientKeys(t)));
      for (let j = ks.length - 1; j > 0; j--) {
        const q = int(0, j);
        [ks[j], ks[q]] = [ks[q], ks[j]];
      }
      if (R() < 0.2) ks[int(0, ks.length - 1)] = pick(INGREDIENT_KEYS);
    } else ks = Array.from({ length: int(0, 6) }, () => (R() < 0.1 ? pick(['p1:999', 'nope', 'p1:01', 7]) : pick(INGREDIENT_KEYS)));
    if (R() < 0.02) ks = 'notalist';
    spends.push({ id: p?.id ?? null, keys: ks, out: alch.brewSpends(p, ks) });
  }
  const brewKeys = [];
  for (let i = 0; i < 200; i++) {
    const p = R() < 0.05 ? null : pick(alch.POTIONS);
    const held = Object.fromEntries(INGREDIENT_KEYS.filter(() => R() < 0.3).map((k) => [k, int(0, 20)]));
    brewKeys.push({ id: p?.id ?? null, held, out: alch.brewKeys(p, (k) => held[k] ?? 0) });
  }
  const counts = [];
  for (let i = 0; i < 300; i++) {
    const rank = pick([0, 10, 49, 50, 51, 75, 99, 100, 120]);
    const spec = pick([null, 'brewer', 'distiller']);
    const p = R() < 0.4 ? null : pick(alch.POTIONS);
    const unbruised = pick([0, 1, 3, -2, 1.5, 30]);
    const steps = pick([0, 1, 2, -1, 0.5, 12]);
    const distiller = R() < 0.4;
    const ess = pick([0, 1, 5, 21, -3, 2.5]);
    const tier = pick([1, 2, 3, 6, 7, 2.5, null]);
    const counter = R() < 0.3;
    const own = R() < 0.3;
    counts.push({
      rank, spec, id: p?.id ?? null, unbruised, steps, distiller, ess, tier, counter, own,
      count: alch.brewCount(rank, spec, p),
      chance: alch.potentChance(rank, { distiller, unbruised, steps }),
      xp: p ? alch.brewXp(p, rank) : null,
      dxp: alch.disenchantXp(tier == null ? null : { tier, inputs: counter ? [{ key: COUNTER_ONLY[0] }] : [{ key: 'ore:iron' }] }, rank, ess, own),
      discount: alch.enchantDiscountPct(rank, pick([null, 'efficient'])),
    });
  }
  // enchantDiscountPct's spec drawn inside the call: recompute it with the spec it was asked with
  for (const c of counts) {
    c.efficient = alch.enchantDiscountPct(c.rank, 'efficient');
    c.discount = alch.enchantDiscountPct(c.rank, null);
  }
  const potent = [];
  for (let i = 0; i < 500; i++) {
    const e = { type: int(0, 40), subType: 255 };
    for (const f of FIELDS) if (R() < 0.7) e[f] = R() < 0.4 ? 1 : int(0, 60);
    if (R() < 0.05) e.magnitudeBaseLow = NaN;
    const pct = pick([25, 40, 30, 0]);
    const lvl = pick([1, 0, 12, 45, -3, NaN, 7.5]);
    potent.push({ e: deep(e), pct, lvl: n(lvl), out: deep(alch.potentEffect(e, pct, lvl)) });
  }
  const gold = [];
  for (let i = 0; i < 300; i++) {
    const g = pick([0, -10, int(0, 90000), 333.3]);
    const pct = pick([0, 10, 20, 25, 5, -5]);
    gold.push([g, pct, n(alch.enchantGold(g, pct))]);
  }
  const essence = [0, 99, 100, 250, -5, 'x', 1800, 2205.5].map((p) => [p, alch.essenceOf(p), alch.essenceOf(p, true)]);
  const tiers = [0, 50, 51, 75, 100, 125, 126, 200, 250, 251, 500].map((p) => [p, alch.potionTier(p)]);
  write('alchemy.json', { potions, keys, spends, brewKeys, counts, potent, gold, essence, tiers });
  write('potion-recipes.json', POTION_RECIPES);
  write('alchemy-data.json', {
    counterOnly: COUNTER_ONLY,
    keys,
    firstXp: Object.fromEntries(alch.POTIONS.map((p) => [p.id, brewFirstXp(p)])),
  });

  const mult = [];
  for (let m = -2; m < 12; m++) mult.push(['w', m, ench.weaponEnchantmentMultiplier(m)]);
  for (const m of [-1, 0, 0x100, 0x103, 0x200, 0x201, 0x202, 0x203, 0x204, 0x205, 0x206, 0x207, 0x208, 0x209, 0x20a, 7]) mult.push(['a', m, ench.armorEnchantmentMultiplier(m)]);
  const row = () => ({ enchantCost: pick([0, 10, 250, -1000, 1.5, undefined]), parentEnchantment: pick([0, undefined, 3]), type: pick(['SoulBound', 'CastWhenUsed']), param: pick(['a', 'b']) });
  const lists = [];
  for (let i = 0; i < 300; i++) {
    const powers = Array.from({ length: int(0, 11) }, row);
    const sides = Array.from({ length: int(0, 4) }, row);
    const basePower = pick([0, 1800, 400, 1000]);
    const group = pick(['Weapons', 'Armor', 'Jewellery']);
    const material = pick([0, 1, 7, 9, 0x209, 0x200, 99]);
    const tpl = 999990;
    const item = R() < 0.1 ? null : { group, material, templateIndex: tpl };
    if (item && R() < 0.08) item.rarity = 'aetheric';
    const lookup = () => ({ enchantmentPoints: basePower });
    const gold = int(0, 30000);
    const discountPct = pick([0, 10, 25]);
    const souls = R() < 0.5 ? null : pick([[], ['a'], ['a', 'b']]);
    lists.push({
      powers: deep(powers), sides: deep(sides), basePower, item, gold, discountPct, souls, sel: R() < 0.5,
      power: item ? ench.itemEnchantmentPower(item, lookup) : null,
      list: ench.enchantmentListCost(powers), forced: ench.enchantmentListCost(powers, { countForced: true }),
      total: ench.totalEnchantmentCost(powers, sides), goldCost: ench.totalGoldCost(powers),
    });
    const L = lists[lists.length - 1];
    L.picker = ench.openPickerDecision(L.sel, { item, powers, sideEffects: sides });
    L.refuses = item ? ench.itemMakerRefuses(item) : false;
    L.decision = ench.enchantDecision(item && { ...item }, powers, sides, { gold, discountPct, souls });
  }
  write('enchant.json', { mult, lists });
}

// ─── spell records ──────────────────────────────────────────────────
{
  const base = () => ({
    effects: [someEffect(), someEffect(), someEffect()].map((e) => ({ ...e, type: Math.max(-1, Math.min(50, e.type)) })),
    element: int(0, 4), rangeType: int(0, 4), cost: int(0, 300), name: pick(['Fireball', 'Heal']), icon: int(0, 68), index: int(0, 120),
  });
  const merges = [];
  for (let i = 0; i < 40; i++) {
    const records = Array.from({ length: int(0, 5) }, base);
    const assets = Array.from({ length: int(0, 2) }, () =>
      Array.from({ length: int(0, 4) }, () => {
        if (R() < 0.1) return pick([null, 3, 'x']);
        const it = { index: pick([...records.map((r) => r.index), int(900, 999), 'x', 'x', null, true, {}]) };
        if (R() < 0.5) it.spellName = pick(['Ash', 7]);
        if (R() < 0.5) it.element = int(0, 4);
        if (R() < 0.3) it.rangeType = int(0, 4);
        if (R() < 0.3) it.cost = int(0, 99);
        if (R() < 0.3) it.icon = int(0, 68);
        if (R() < 0.4) it.effects = Array.from({ length: int(0, 3) }, () => ({ type: pick([4, 2.5, 'x']), subType: 0, magnitudeBaseLow: pick([3, null]) }));
        return it;
      }),
    );
    const before = structuredClone(records);
    _resetSpellRecordsAssets();
    assets.forEach((items, k) => registerSpellRecordsAsset(`mod${k}`, items));
    const merged = mergeSpellRecords(records);
    merges.push({ records: before, assets, out: merged, byIndex: [...spellsByIndexMap(merged).keys()] });
  }
  _resetSpellRecordsAssets();
  const one = spellRecordFromJson({ spellName: 'Solo', index: 5 });
  write('records.json', { merges, one });
}

// ─── the item maker's tables, the kept rows and the signature spells ─
{
  const { ENCHANTMENT_COSTS, enchantmentCost, enchantmentSettings } = await import('../../src/systems/enchantmentCatalogue.js');
  const { ENCHANTMENT_TYPES } = await import('../../src/formats/magicDef.js');
  const { RARE_FLAVOURS } = await import('../../src/systems/loot/lootRarity.js');
  const { setPref } = await import('../../src/systems/uiPrefs.js');
  const { default: TEMPLATES } = await import('../../src/characters/itemTemplates.json', { with: { type: 'json' } });
  const recipeLaw = await import('../../src/net/recipeLaw.js');
  const paths = await import('../../src/systems/arcanePaths.js');
  const { calculateTradePrice: trade } = await import('../../src/systems/shopStock.js');
  const shop = await import('../../src/systems/shopStock.js');
  const rri = await import('../../src/systems/roleplayRealismItems/rriItems.js');
  const { templateByIndex } = await import('../../src/systems/item/itemTemplates.js');

  const jewels = recipeLaw.JEWELCRAFTING_RECIPES.map((r) => [r.id, r.templateIndex, r.metal, r.gem]);
  const gems = [...new Set(recipeLaw.JEWELCRAFTING_RECIPES.map((r) => r.gem).filter(Boolean))];
  write('enchanting-data.json', {
    costs: Object.fromEntries(
      Object.entries(ENCHANTMENT_COSTS).map(([k, r]) => [
        k,
        r.costs ? { costs: r.costs } : r.spells ? { spells: r.spells.map(([id, c]) => [id, c]) } : r.domain !== undefined ? { cost: r.cost, domain: r.domain } : { cost: r.cost },
      ]),
    ),
    types: ENCHANTMENT_TYPES,
    rareFlavours: Object.fromEntries(Object.entries(RARE_FLAVOURS).map(([g, l]) => [g, l.map((f) => [f.type, f.param])])),
    templatePoints: TEMPLATES.map((t) => [t.index, t.enchantmentPoints]),
    jewels,
    metals: recipeLaw.JEWEL_METALS.map((m) => [m.key, m.points]),
    gemPct: Object.fromEntries(gems.map((g) => [g, recipeLaw.gemPointsPct(g)])),
    gemcutterPoints: recipeLaw.GEMCUTTER_POINTS,
    rriArmor: Array.from({ length: 2000 }, (_, i) => i).filter((i) => rri.customItemClass(i)?.enchantmentPower),
  });
  write('paths-data.json', paths.PATHS.map((p) => [p.id, [...p.schools], p.spell.index]));

  const typeKeys = Object.keys(ENCHANTMENT_COSTS);
  const costs = [];
  for (const k of [...typeKeys, 'Nope'])
    for (const p of [undefined, -1, 0, 1, 2, 5, 10, 34, 35, 42, 43, 1.5, 'x', 4, 7, 37, 50, 53, 9999])
      costs.push({ k, p: p === undefined ? null : p, given: p !== undefined, cost: enchantmentCost(k, p), settings: enchantmentSettings(k, p)?.param ?? null });

  // pieces for the item maker
  const T = ENCHANTMENT_TYPES;
  const classic = Object.values(T).filter((v) => v >= 0);
  const row = () => {
    const e = { type: R() < 0.15 ? pick(typeKeys) : pick(classic), param: pick([-1, 0, 1, 2, 7, 16, 53, 4, 100, undefined]) };
    if (R() < 0.5) e.enchantCost = pick([0, 300, undefined]);
    if (R() < 0.15) e.parentEnchantment = pick(['SoulBound:3', 0, 2]);
    return e;
  };
  const pieces = [];
  for (let i = 0; i < 500; i++) {
    const group = pick(['Weapons', 'Armor', 'Jewellery', 'Jewellery', 'Clothing']);
    const jewel = R() < 0.5 ? pick(recipeLaw.JEWELCRAFTING_RECIPES) : null;
    const item = {
      group,
      templateIndex: jewel && R() < 0.8 ? jewel.templateIndex : pick([0, 113, 135, 140, 130, 287, 288, 600, 513, 520, 524]),
      material: pick([0, 1, 7, 9, 0x200, 0x209, undefined]),
      rarity: pick([undefined, 'rare', 'rare', 'gilded', 'legendary', 'magic', 'aetheric']),
    };
    if (jewel && R() < 0.8) {
      item.recipe = R() < 0.95 ? jewel.id : 'nope';
      item.provenance = R() < 0.9 ? '0123456789abcdef' : 'xyz';
      item.enchantmentPoints = pick([0, 500, 1800, 2400, 99999, -1, 2.5]);
      if (R() < 0.4) item.hand = pick([1, 2, 3]);
    }
    if (R() < 0.7) item.enchantments = Array.from({ length: int(0, 4) }, row);
    if (item.rarity === 'rare' && R() < 0.6) {
      const fl = pick(RARE_FLAVOURS[group] ?? RARE_FLAVOURS.Jewellery);
      item.enchantments = [{ type: fl.type, param: fl.param }, ...(R() < 0.3 ? [row()] : [])];
    }
    if (R() < 0.2) item.cursed = item.enchantments?.[1] ? { type: item.enchantments[1].type, param: item.enchantments[1].param } : { type: 21, param: 0 };
    item.isIdentified = R() < 0.85;
    if (R() < 0.05) item.magic = true;
    if (R() < 0.05) item.artifact = true;
    const out = {};
    for (const on of [false, true]) {
      setPref('lootRarity', on);
      const kept = ench.keptEnchantments(item);
      out[on ? 'on' : 'off'] = {
        rare: ench.rareKeeps(item),
        gilded: ench.gildedKeeps(item),
        kept: kept === null ? null : ench.enchantmentListCost(kept),
        decision: (({ text, ...d }) => d)(ench.enchantDecision(item, [{ enchantCost: 100 }], [], { gold: 1e9 })),
      };
    }
    pieces.push({
      item,
      jewel: ench.craftedJewelRecipe(item)?.id ?? null,
      jewelPoints: ench.craftedJewelPoints(item),
      power: ench.itemEnchantmentPower(item),
      rowCost: (item.enchantments ?? []).map((e) => ench.enchantmentRowCost(e)),
      ...out,
    });
  }
  setPref('lootRarity', false);
  // an RRI armour class's own rule, read through a lookup that gives every template 1000 points
  const rriPowers = [];
  for (let i = 0; i < 120; i++) {
    const item = { group: pick(['Armor', 'Weapons', 'Clothing']), templateIndex: pick([514, 515, 520, 526, 527, 0]), material: pick([undefined, 0, 512, 513, 519, 521, 9]) };
    rriPowers.push({ item, power: ench.itemEnchantmentPower(item, () => ({ enchantmentPoints: 1000 })) });
  }
  const jewelPcts = recipeLaw.JEWELCRAFTING_RECIPES.filter(() => R() < 0.3).map((r) => [r.id, [null, 1, 2].map((h) => recipeLaw.jewelPointsPct(r, h)), [null, 1, 2].map((h) => recipeLaw.jewelPoints(r, 1800, h))]);

  // the school a signature spell is cast in
  const casts = [];
  const MAGIC = [22, 23, 24, 25, 26, 27];
  for (let i = 0; i < 500; i++) {
    const p = pick(paths.PATHS);
    const e = {
      isPlayer: R() < 0.9,
      peer: R() < 0.05,
      skills: someSkills(),
      arcanePath: R() < 0.8 ? p.id : pick([undefined, 'nope', pick(paths.PATHS).id]),
      masteredSkills: R() < 0.85 ? [...p.schools] : [p.schools[0]],
      level: int(1, 40),
      _online: R() < 0.6,
      masterSkills: R() < 0.5,
    };
    if (R() < 0.1) e.skills = { 22: 50 };
    const spell = { path: R() < 0.9 ? p.id : pick([undefined, 'nope', pick(paths.PATHS).id]), index: R() < 0.9 ? p.spell.index : pick([3, -46101, p.spell.index - 1]) };
    const school = pick(MAGIC);
    casts.push({ e, spell, school, got: paths.pathCastSchool(e, spell, school), held: paths.pathHeld(e)?.id ?? null });
  }

  // the selling arm
  const sales = [];
  for (let i = 0; i < 800; i++) {
    const c = pick([0, 1, 2, 7, int(0, 80000)]);
    const q = int(1, 20);
    const sk = { mercantile: int(-20, 250), personality: int(-20, 250) };
    const online = R() < 0.5;
    sales.push({ c, q, sk, online, got: n(trade(c, q, sk, true, { online })) });
  }
  // the port's own templates this process registered (the game registers them as their modules load)
  const customs = Array.from({ length: 2000 }, (_, i) => i)
    .filter((i) => i >= TEMPLATES.length && templateByIndex(i))
    .map((i) => [i, templateByIndex(i).enchantmentPoints ?? null]);
  write('enchant2.json', { customs, costs, pieces, rriPowers, jewelPcts, casts, sales, consts: { share: shop.ONLINE_SALE_SHARE, weight: shop.ONLINE_SALE_SKILL_WEIGHT } });
}
