// The potion effects Daggerfall Unity's engine has no class for (src/systems/spell/potionEffects.js): Fortify of a vital,
// of the maximum magicka and of the attack, one of each in force, and online a potion's Fortify of an attribute too.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { applySpell, tickActiveEffects } from '../../../src/systems/effects.js';
import { defineLiveMaxHealth, defineLiveMaxMagicka } from '../../../src/systems/chargen.js';
import { maxFatigue, liveStatTotal } from '../../../src/systems/statMods.js';
import { endBundle, ENDABLE_KINDS } from '../../../src/systems/mysticism.js';
import { calculateAttackDamage } from '../../../src/combat/formulas.js';
import { ENTRY_WORDS } from '../../../src/ui/hud/statusTips.js';
import { useItem } from '../../../src/systems/useItem.js';
import { TEMPLATES } from '../../../src/systems/item/itemKinds.js';
import { POTION_RECIPES, potionRecipeKey } from '../../../src/systems/potions.js';
import { createPlayerMagic } from '../../../src/scenes/hostMagic.js';
import {
  POTION_EFFECT_KEYS as K,
  POTION_EFFECT_KINDS,
  potionEffectOf,
  onePotionSpec,
  fortifiedBlow,
  weakerPotionRefusal,
  weakerPotionText,
} from '../../../src/systems/spell/potionEffects.js';

/** Settings that roll one magnitude and last `rounds`, as a mixed potion's effect will carry them. */
const fixed = (magnitude, rounds) => ({
  durationBase: rounds, durationMod: 0, durationPerLevel: 1,
  chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: magnitude, magnitudeBaseHigh: magnitude, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
});
const keyed = (key, magnitude, rounds = 5) => ({ type: -1, subType: -1, key, ...fixed(magnitude, rounds) });
const fortifyStat = (sub, magnitude, rounds = 5) => ({ type: 9, subType: sub, ...fixed(magnitude, rounds) });
const potion = (...effects) => ({ name: 'Potion', rangeType: 0, element: 4, bundleType: 'potion', effects });

const body = (over = {}) => {
  const e = {
    isPlayer: true, level: 1, maxHealth: 100, health: 100, maxMagicka: 0, magicka: 0, fatigue: 0,
    career: { abilityFlagsAndSpellPointsBitfield: 0x1000 },
    stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 },
    activeEffects: [], spells: [], items: [], ...over,
  };
  defineLiveMaxHealth(e);
  defineLiveMaxMagicka(e);
  e.magicka = e.maxMagicka;
  e.fatigue = maxFatigue(e);
  return e;
};
/** The host's own sinks: each raise clamps at the maximum, as the hosts' do. */
const sinksOf = (e) => ({
  heal: (n) => { e.health = Math.min(e.maxHealth, e.health + n); },
  restoreFatigue: (n) => { e.fatigue = Math.min(maxFatigue(e), e.fatigue + n); },
  restoreMagicka: (n) => { e.magicka = Math.min(e.maxMagicka, e.magicka + n); },
});
const drink = (e, bundle, ctx = {}) =>
  applySpell(bundle, e.level, e, sinksOf(e), () => 0.5, null, { bypassSavingThrows: true, bypassChance: true, ...ctx });
const entryOf = (e, kind) => e.activeEffects.find((a) => a.kind === kind);

test('the five keys land as their kinds, and a Fortify of an attribute takes the one-potion rule only when asked (mutants: a key unmapped; the attribute rule always on)', () => {
  assert.deepEqual(potionEffectOf({ key: K.fortifyHealth }), { kind: 'fortifyPool', pool: 'health' });
  assert.deepEqual(potionEffectOf({ key: K.fortifyFatigue }), { kind: 'fortifyPool', pool: 'fatigue' });
  assert.deepEqual(potionEffectOf({ key: K.fortifyMagicka }), { kind: 'fortifyPool', pool: 'magicka' });
  assert.deepEqual(potionEffectOf({ key: K.fortifyMaxMagicka }), { kind: 'fortifyMaxMagicka', pool: null });
  assert.deepEqual(potionEffectOf({ key: K.fortifyAttack }), { kind: 'fortifyAttack', pool: null });
  assert.equal(potionEffectOf({ key: 'Heal-SpellPoints' }), null, 'a key this module does not own');
  assert.equal(onePotionSpec(fortifyStat(0, 5), false), null, 'offline a potion Fortify of an attribute lands as DFU lands it');
  assert.deepEqual(onePotionSpec(fortifyStat(6, 5), true), { kind: 'fortifyAttribute', pool: null, stat: 'speed' });
  assert.equal(onePotionSpec({ type: 9, subType: 8, ...fixed(5, 5) }, true), null, 'no ninth attribute');
  for (const k of POTION_EFFECT_KINDS) assert.ok(ENDABLE_KINDS.has(k), `${k}: a player may end it as any buff`);
});

test('Fortify Health raises the maximum and the current amount by a per cent; a weaker one is refused, a stronger or equal one replaces with its full duration (mutants: the weaker landing; the equal refused; the gain not given; the old entry kept beside the new)', () => {
  const e = body();
  let out = drink(e, potion(keyed(K.fortifyHealth, 24, 5)));
  assert.equal(out.fortified, 1);
  assert.equal(e.maxHealth, 124, '24% of 100');
  assert.equal(e.health, 124, 'the current amount rises by what the maximum gained');
  assert.equal(entryOf(e, 'fortifyPool').given, 24);
  assert.equal(entryOf(e, 'fortifyPool').roundsRemaining, 4, 'the first round ran as it landed');

  out = drink(e, potion(keyed(K.fortifyHealth, 10, 9)));
  assert.equal(out.refused, 1, 'a weaker potion is refused');
  assert.equal(e.maxHealth, 124);
  assert.equal(e.activeEffects.filter((a) => a.kind === 'fortifyPool').length, 1);
  assert.equal(entryOf(e, 'fortifyPool').magnitude, 24, 'the one in force stands');

  e.health = 100;
  out = drink(e, potion(keyed(K.fortifyHealth, 30, 7)));
  assert.equal(out.fortified, 1);
  assert.equal(e.activeEffects.filter((a) => a.kind === 'fortifyPool').length, 1, 'replaced, never stacked');
  assert.equal(e.maxHealth, 130);
  assert.equal(e.health, 106, 'raised by the 6 the maximum gained over the old potion');
  assert.equal(entryOf(e, 'fortifyPool').given, 30, 'all it gave, the old potion\'s share included');
  assert.equal(entryOf(e, 'fortifyPool').roundsRemaining, 6, 'its own full duration');

  out = drink(e, potion(keyed(K.fortifyHealth, 30, 12)));
  assert.equal(out.fortified, 1, 'an equal potion replaces');
  assert.equal(e.health, 106, 'and gives nothing more');
  assert.equal(entryOf(e, 'fortifyPool').given, 30);
  assert.equal(entryOf(e, 'fortifyPool').roundsRemaining, 11, 'but runs its full duration');
});

test('on expiry a Fortify of a vital takes back what it gave, never below 1, never above the maximum; a body at nothing stays there (mutants: no settle at expiry; the floor lost; the clamp lost)', () => {
  const run = (hurtTo) => {
    const e = body();
    drink(e, potion(keyed(K.fortifyHealth, 24, 3)));
    e.health = hurtTo;
    for (let i = 0; i < 3; i++) tickActiveEffects(e, sinksOf(e));
    return e;
  };
  const full = run(124);
  assert.equal(full.activeEffects.length, 0, 'expired');
  assert.equal(full.maxHealth, 100);
  assert.equal(full.health, 100, '124 less the 24 it gave');
  assert.equal(run(60).health, 36, '60 less 24');
  assert.equal(run(10).health, 1, 'never below 1');
  assert.equal(run(0).health, 0, 'a body at nothing stays there');
  const early = body();
  drink(early, potion(keyed(K.fortifyHealth, 24, 3)));
  tickActiveEffects(early, sinksOf(early));
  tickActiveEffects(early, sinksOf(early));
  assert.equal(early.health, 124, 'nothing falls back while it runs');
});

test('Fortify Fatigue and Fortify Magicka raise their own maximum and current amount by a per cent of it (mutants: fatigue maximum unread; magicka maximum unread)', () => {
  const e = body();
  assert.equal(maxFatigue(e), 6400, '(STR 50 + END 50) x 64');
  drink(e, potion(keyed(K.fortifyFatigue, 15)));
  assert.equal(maxFatigue(e), 7360, '15% of 6400 on top');
  assert.equal(e.fatigue, 7360);
  const m = body();
  const before = m.maxMagicka;
  assert.ok(before > 0);
  drink(m, potion(keyed(K.fortifyMagicka, 10)));
  assert.equal(m.maxMagicka, before + Math.round(before / 10));
  assert.equal(m.magicka, m.maxMagicka);
});

test('Fortify Maximum Magicka adds a per cent of Intelligence to the maximum only; Fortify Magicka is a per cent of the whole; at its end the magicka past the maximum goes (mutants: the INT term unread; the current raised; no clamp at the end)', () => {
  const e = body();
  const before = e.maxMagicka;
  drink(e, potion(keyed(K.fortifyMaxMagicka, 50, 2)));
  assert.equal(e.maxMagicka, before + 25, '50% of Intelligence 50');
  assert.equal(e.magicka, before, 'the current amount is not raised');
  drink(e, potion(keyed(K.fortifyMagicka, 10, 9)));
  assert.equal(e.maxMagicka, before + 25 + Math.round((before + 25) / 10), 'Fortify Magicka is of the maximum with it');
  e.magicka = e.maxMagicka;
  tickActiveEffects(e, sinksOf(e));
  tickActiveEffects(e, sinksOf(e));
  assert.equal(entryOf(e, 'fortifyMaxMagicka'), undefined, 'expired');
  assert.equal(e.maxMagicka, before + Math.round(before / 10));
  assert.ok(e.magicka <= e.maxMagicka, 'the magicka past the new maximum goes');
});

test('ending or dispelling the bundle settles it as expiry does (mutant: no settle on the dispel door)', () => {
  const e = body();
  drink(e, potion(keyed(K.fortifyHealth, 24)));
  assert.equal(e.health, 124);
  assert.ok(endBundle(e, entryOf(e, 'fortifyPool').bundleId), 'the player may end it');
  assert.equal(e.maxHealth, 100);
  assert.equal(e.health, 100);
});

test('Fortify Attack lays a per cent on every landed blow at the tail of either core; no entry, no change (mutants: the rider dropped; the per cent misread)', () => {
  assert.equal(fortifiedBlow({ activeEffects: [{ kind: 'fortifyAttack', magnitude: 24 }] }, 50), 62);
  assert.equal(fortifiedBlow({ activeEffects: [{ kind: 'fortifyAttack', magnitude: 24 }] }, 0), 0, 'a miss stays a miss');
  assert.equal(fortifiedBlow({ activeEffects: [] }, 50), 50);
  assert.equal(fortifiedBlow({ activeEffects: [{ kind: 'fortifyAttack', magnitude: 24, ended: true }] }, 50), 50);
  const striker = (effects) => ({ isPlayer: true, level: 1, skills: 50, stats: { strength: 50, agility: 50, luck: 50 }, activeEffects: effects });
  const foe = () => ({ isPlayer: false, level: 1, skills: 30, stats: { agility: 50, luck: 50 }, armor: 0 });
  const opts = { weapon: null, toHitMod: 1000, rolls: () => 0.5, dfRand: () => 0 };
  const plain = calculateAttackDamage(striker([]), foe(), opts);
  assert.ok(plain > 0, `the fists land (${plain})`);
  const fortified = calculateAttackDamage(striker([{ kind: 'fortifyAttack', magnitude: 50, roundsRemaining: 5 }]), foe(), opts);
  assert.equal(fortified, Math.max(1, Math.round(plain * 1.5)));
});

test('online a potion\'s Fortify of an attribute is one at a time and a spell beside it does not add: the stronger counts; offline potions add as DFU\'s do (mutants: the rule offline; the potion adding to the spell)', () => {
  const e = body();
  drink(e, potion(fortifyStat(0, 10)), { onePotion: true });
  assert.equal(drink(e, potion(fortifyStat(0, 5)), { onePotion: true }).refused, 1, 'the weaker refused');
  drink(e, potion(fortifyStat(0, 15)), { onePotion: true });
  assert.equal(e.activeEffects.filter((a) => a.kind === 'fortifyAttribute').length, 1);
  assert.equal(liveStatTotal(e, 'strength'), 65);
  const spell = { name: 'Might', rangeType: 0, element: 4, effects: [fortifyStat(0, 20)] };
  applySpell(spell, 1, e, sinksOf(e), () => 0.5, { entity: e, sinks: sinksOf(e) }, {});
  assert.equal(liveStatTotal(e, 'strength'), 70, 'the spell\'s 20 counts, the potion\'s 15 does not add');
  assert.match(ENTRY_WORDS.fortifyAttribute(entryOf(e, 'fortifyAttribute'), e), /stronger Fortify spell/);

  const off = body();
  drink(off, potion(fortifyStat(0, 10)));
  drink(off, potion(fortifyStat(0, 5)));
  assert.equal(liveStatTotal(off, 'strength'), 65, 'offline two potions add, as before');
});

test('a spell outranked by an online potion says so (mutant: the spell\'s line for a potion)', () => {
  const e = body();
  const spell = { name: 'Might', rangeType: 0, element: 4, effects: [fortifyStat(0, 5)] };
  applySpell(spell, 1, e, sinksOf(e), () => 0.5, { entity: e, sinks: sinksOf(e) }, {});
  drink(e, potion(fortifyStat(0, 15)), { onePotion: true });
  const spellEntry = e.activeEffects.find((a) => a.kind === 'fortifyAttribute' && !a.onePotion);
  assert.match(ENTRY_WORDS.fortifyAttribute(spellEntry, e), /stronger Fortify potion/);
});

test('the tips say what each new entry does', () => {
  assert.equal(ENTRY_WORDS.fortifyPool({ pool: 'health', magnitude: 24 }), 'Raises your maximum health by 24%.');
  assert.equal(ENTRY_WORDS.fortifyPool({ pool: 'fatigue', magnitude: 50 }), 'Raises your maximum fatigue by 50%.');
  assert.equal(ENTRY_WORDS.fortifyPool({ pool: 'magicka', magnitude: 8 }), 'Raises your maximum magicka by 8%.');
  assert.equal(ENTRY_WORDS.fortifyMaxMagicka({ magnitude: 50 }), 'Adds 50% of your Intelligence to your maximum magicka.');
  assert.equal(ENTRY_WORDS.fortifyAttack({ magnitude: 24 }), 'Your blows deal 24% more damage.');
});

test('a bottle is kept when every effect in it is weaker than its kind in force; anything else in it is drunk (mutants: a mixed bottle kept; an equal one kept; the rule offline)', () => {
  const e = body();
  drink(e, potion(keyed(K.fortifyHealth, 24)));
  assert.equal(weakerPotionRefusal(potion(keyed(K.fortifyHealth, 10)), e, 1, false), weakerPotionText());
  assert.equal(weakerPotionRefusal(potion(keyed(K.fortifyHealth, 24)), e, 1, false), '', 'equal is drunk');
  assert.equal(weakerPotionRefusal(potion(keyed(K.fortifyHealth, 10), { type: 10, subType: 8, ...fixed(20, 1) }), e, 1, false), '', 'a bottle that also heals is drunk');
  drink(e, potion(fortifyStat(0, 10)), { onePotion: true });
  assert.equal(weakerPotionRefusal(potion(fortifyStat(0, 5)), e, 1, true), weakerPotionText());
  assert.equal(weakerPotionRefusal(potion(fortifyStat(0, 5)), e, 1, false), '', 'offline it is drunk as DFU drinks it');
  assert.equal(weakerPotionRefusal(potion(), e, 1, true), '', 'an empty bottle is no refusal');
});

test('a refused bottle stays in the pack; a drunk one leaves it (mutant: the bottle taken before the drink answers)', () => {
  const bottle = () => ({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, potionRecipeKey: 7 });
  const kept = bottle(), pack = [kept];
  const out = useItem(kept, pack, { drinkPotion: () => ({ refused: 'No.' }) });
  assert.equal(out.kind, 'refused');
  assert.equal(out.text, 'No.');
  assert.equal(pack.length, 1);
  const drunk = bottle(), pack2 = [drunk];
  assert.equal(useItem(drunk, pack2, { drinkPotion: () => 'Healing' }).kind, 'potion');
  assert.equal(pack2.length, 0);
});

test('the real drink door: online, a weaker Orc Strength is refused and kept; a stronger one lands as the one in force (mutants: the door not asking; the online rule not passed)', () => {
  const was = Object.getOwnPropertyDescriptor(globalThis, 'location');
  const player = body({ level: 2, skills: new Array(35).fill(30) });
  const said = [];
  const magic = createPlayerMagic({ renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch() {} },
    audio: { playOneShot() {}, play3d() {}, playOneShotId() {}, play3dId() {} }, getTexture: async () => null, uploadRecord() {}, uploadRecordFrame() {},
    collider: { raycast: () => Infinity }, playerEntity: player, playerSinks: sinksOf(player), say: (l) => said.push(l), surfacePlayer() {},
    foes: () => [], foeSinks: () => ({}), absorbCtx: () => ({ inside: true, day: false }), rolls: () => 0.5 });
  const orc = potionRecipeKey(POTION_RECIPES.find((r) => r.name === 'orcStrength').ingredients);
  try {
    Object.defineProperty(globalThis, 'location', { value: { search: '?online' }, configurable: true, writable: true });
    assert.equal(magic.drinkPotion(orc), 'Orc Strength');
    const first = entryOf(player, 'fortifyAttribute');
    assert.equal(first.onePotion, true, 'online it lands under the rule');
    assert.equal(first.magnitude, 1 + 14 * 2, 'DFU\'s Orc Strength at level 2');
    player.level = 1;
    assert.deepEqual(magic.drinkPotion(orc), { refused: weakerPotionText() }, 'a weaker one, at a lower level, is refused');
    player.level = 3;
    assert.equal(magic.drinkPotion(orc), 'Orc Strength');
    assert.equal(player.activeEffects.filter((a) => a.kind === 'fortifyAttribute').length, 1);
    assert.equal(entryOf(player, 'fortifyAttribute').magnitude, 1 + 14 * 3);
  } finally {
    if (was) Object.defineProperty(globalThis, 'location', was);
    else delete globalThis.location;
  }
});
