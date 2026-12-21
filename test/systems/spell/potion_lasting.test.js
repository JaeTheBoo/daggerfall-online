// The potion effects that stack, each its own entry as Morrowind's are (src/systems/spell/potionEffects.js): Resist
// Common Disease, Weakness to Fire and to Poison, Blind, and Morrowind's Drain, which lasts its duration only.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { applySpell, tickActiveEffects } from '../../../src/systems/effects.js';
import { defineLiveMaxHealth, defineLiveMaxMagicka } from '../../../src/systems/chargen.js';
import { maxFatigue, liveStatTotal, FATIGUE_MULTIPLIER, killIfAnyLiveStatZero } from '../../../src/systems/statMods.js';
import { ENDABLE_KINDS, liveBundles, canEndBundle, dispelBundle } from '../../../src/systems/mysticism.js';
import { savingChance, savingThrow, wardChance, ELEMENTS, EFFECT_FLAGS } from '../../../src/systems/spellcast.js';
import { calculateSuccessfulHit } from '../../../src/combat/formulas.js';
import { pcaaoSuccessfulHit, pcaaoModules } from '../../../src/combat/pcaao.js';
import { inflictDisease } from '../../../src/systems/diseases.js';
import { resistanceRows } from '../../../src/ui/statsCard.js';
import { ENTRY_WORDS } from '../../../src/ui/hud/statusTips.js';
import {
  LASTING_EFFECT_KEYS as L,
  POTION_EFFECT_KINDS,
  lastingPotionSpec,
  blindToHit,
  weaknessOn,
  diseaseWard,
  weakerPotionRefusal,
} from '../../../src/systems/spell/potionEffects.js';

/** Settings that roll one magnitude and last `rounds`, as a mixed potion's effect will carry them. */
const fixed = (magnitude, rounds) => ({
  durationBase: rounds, durationMod: 0, durationPerLevel: 1,
  chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: magnitude, magnitudeBaseHigh: magnitude, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
});
const keyed = (key, magnitude, rounds = 5) => ({ type: -1, subType: -1, key, ...fixed(magnitude, rounds) });
const potion = (...effects) => ({ name: 'Potion', rangeType: 0, element: 4, bundleType: 'potion', effects });

const body = (over = {}) => {
  const e = {
    isPlayer: true, level: 5, maxHealth: 100, health: 100, maxMagicka: 0, magicka: 0, fatigue: 0,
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
/** The host's own sinks: each clamps as the hosts' do. */
const sinksOf = (e) => ({
  hurt: (n) => { e.health = Math.max(0, e.health - n); },
  heal: (n) => { e.health = Math.min(e.maxHealth, e.health + n); },
  restoreFatigue: (n) => { e.fatigue = Math.min(maxFatigue(e), e.fatigue + n); },
  restoreMagicka: (n) => { e.magicka = Math.min(e.maxMagicka, e.magicka + n); },
  drainFatigue: (n) => { e.fatigue = Math.max(0, e.fatigue - n); },
  drainMagicka: (n) => { e.magicka = Math.max(0, e.magicka - n); },
});
const drink = (e, bundle, sinks = sinksOf(e)) =>
  applySpell(bundle, e.level, e, sinks, () => 0.5, null, { bypassSavingThrows: true, bypassChance: true });
const entryOf = (e, kind) => e.activeEffects.find((a) => a.kind === kind);
const tickAll = (e, n) => {
  for (let i = 0; i < n; i++) tickActiveEffects(e, sinksOf(e));
};

test('the stacking keys land as their kinds; Resist Common Disease alone is a buff the player may end, and a bottle with a harm in it is never ended (mutants: a key unmapped; a harm made endable)', () => {
  assert.equal(Object.keys(L).length, 19, 'Resist Common Disease, two Weaknesses, Blind, three vitals, eight attributes, and four of potion_body.test.js');
  assert.deepEqual(lastingPotionSpec({ key: L.resistDisease }), { kind: 'resistDisease' });
  assert.deepEqual(lastingPotionSpec({ key: L.weaknessFire }), { kind: 'elementWeakness', element: 'fire' });
  assert.deepEqual(lastingPotionSpec({ key: L.weaknessPoison }), { kind: 'elementWeakness', element: 'poison' });
  assert.deepEqual(lastingPotionSpec({ key: L.blind }), { kind: 'blind' });
  assert.deepEqual(lastingPotionSpec({ key: 'TemporaryDrain-Health' }), { kind: 'tempDrainPool', pool: 'health' });
  assert.deepEqual(lastingPotionSpec({ key: 'TemporaryDrain-SpellPoints' }), { kind: 'tempDrainPool', pool: 'magicka' });
  assert.deepEqual(lastingPotionSpec({ key: 'TemporaryDrain-Luck' }), { kind: 'tempDrainAttribute', stat: 'luck' });
  assert.equal(lastingPotionSpec({ key: 'Drain-Strength' }), null, "DFU's own Drain is not one");
  assert.ok(POTION_EFFECT_KINDS.includes('resistDisease') && ENDABLE_KINDS.has('resistDisease'));
  for (const k of ['elementWeakness', 'blind', 'tempDrainAttribute', 'tempDrainPool']) assert.ok(!ENDABLE_KINDS.has(k), `${k} is a harm`);

  const e = body();
  drink(e, potion(keyed(L.resistDisease, 40)));
  drink(e, potion(keyed(L.resistDisease, 40), keyed(L.blind, 10)));
  const [plain, mixed] = liveBundles(e);
  assert.equal(canEndBundle(plain), true);
  assert.equal(canEndBundle(mixed), false, 'a bottle that also blinds is not the player\'s to end');
  assert.equal(weakerPotionRefusal(potion(keyed(L.blind, 1)), e, 1, true), '', 'a harmful bottle is drunk');
});

test('a temporary Drain of an attribute lowers it for its duration, stacks, and is gone at its end; one past the stat takes it to a live 0, which kills as any harm to a stat does (mutants: the drain unread; the drain held at a live 1)', () => {
  const e = body();
  drink(e, potion(keyed(L.drainStrength, 20, 3)));
  assert.equal(liveStatTotal(e, 'strength'), 30);
  drink(e, potion(keyed(L.drainStrength, 15, 3)));
  assert.equal(liveStatTotal(e, 'strength'), 15, 'two drains stack');
  assert.equal(liveStatTotal(e, 'agility'), 50, 'only its own attribute');
  assert.equal(killIfAnyLiveStatZero(e, sinksOf(e), 1), false, 'a live 15 kills no one');
  tickAll(e, 3);
  assert.equal(liveStatTotal(e, 'strength'), 50, 'both ended');
  assert.equal(e.activeEffects.length, 0);

  const drunk = body();
  drink(drunk, potion(keyed(L.drainStrength, 80, 3)));
  assert.equal(liveStatTotal(drunk, 'strength'), 0, 'past the stat: a live 0');
  assert.equal(killIfAnyLiveStatZero(drunk, sinksOf(drunk), 1), true, 'and a live 0 kills');
  assert.equal(drunk.health, 0);
});

test('a temporary Drain of a vital takes its points at once and gives them back at its end, fatigue in 64ths, through the host\'s sinks; one of health past the body takes its last point through the damage door and kills (mutants: nothing taken; the last point written; no death past it; the door unasked; nothing given back; past the maximum; fatigue counted in points; the dead revived)', () => {
  const e = body();
  drink(e, potion(keyed(L.drainHealth, 30, 3)));
  assert.equal(e.health, 70);
  assert.equal(entryOf(e, 'tempDrainPool').taken, 30);
  tickAll(e, 3);
  assert.equal(e.health, 100, 'given back');

  const low = body();
  low.health = 10;
  const blows = [];
  drink(low, potion(keyed(L.drainHealth, 30, 3)), { ...sinksOf(low), hurt: (n) => { blows.push(n); low.health = Math.max(0, low.health - n); } });
  assert.equal(low.health, 0, 'past the body: it kills');
  assert.deepEqual(blows, [21], 'the last point and the rest through the damage door, which raises the death');
  assert.equal(entryOf(low, 'tempDrainPool').taken, 10);
  tickAll(low, 3);
  assert.equal(low.health, 0, 'the dead regain nothing');

  const warded = body();
  warded.health = 10;
  drink(warded, potion(keyed(L.drainHealth, 30, 3)), { ...sinksOf(warded), hurt: () => {} });
  assert.equal(warded.health, 1, 'a ward that takes the blow: the drinker lives');
  assert.equal(entryOf(warded, 'tempDrainPool').taken, 9);
  tickAll(warded, 3);
  assert.equal(warded.health, 10, 'and gets back what was taken');

  const doorless = body();
  doorless.health = 10;
  drink(doorless, potion(keyed(L.drainHealth, 30, 3)), { ...sinksOf(doorless), hurt: undefined });
  assert.equal(doorless.health, 0, 'no damage door (the game server\'s count): written down to 0');

  const healed = body();
  drink(healed, potion(keyed(L.drainHealth, 30, 3)));
  healed.health = 95;
  tickAll(healed, 3);
  assert.equal(healed.health, 100, 'never past the maximum');

  const dead = body();
  drink(dead, potion(keyed(L.drainHealth, 30, 3)));
  dead.health = 0;
  tickAll(dead, 3);
  assert.equal(dead.health, 0, 'the dead regain nothing');

  const tired = body();
  const full = tired.fatigue;
  drink(tired, potion(keyed(L.drainFatigue, 10, 3)));
  assert.equal(tired.fatigue, full - 10 * FATIGUE_MULTIPLIER);
  tickAll(tired, 3);
  assert.equal(tired.fatigue, full);

  const mage = body();
  const mp = mage.magicka;
  assert.ok(mp > 20);
  drink(mage, potion(keyed(L.drainMagicka, 20, 3)));
  assert.equal(mage.magicka, mp - 20);
  tickAll(mage, 3);
  assert.equal(mage.magicka, mp);
});

test('Dispel Magic gives a temporary Drain\'s points back as its end does (mutant: no give-back on the dispel door)', () => {
  const e = body();
  drink(e, potion(keyed(L.drainHealth, 30, 9)));
  assert.equal(e.health, 70);
  dispelBundle(e, entryOf(e, 'tempDrainPool').bundleId, { selfCast: true });
  assert.equal(e.health, 100);
});

test('Weakness takes its per cent off the save against its own element only, after an immunity, and the Stats page shows it (mutants: the weakness unread; the element ignored; the immunity broken)', () => {
  const e = body();
  const fire = () => savingChance(ELEMENTS.Fire, EFFECT_FLAGS.Fire, e).chance;
  const poison = () => savingChance(ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Poison, e).chance;
  const disease = () => savingChance(ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Disease, e).chance;
  const [f0, p0, d0] = [fire(), poison(), disease()];
  drink(e, potion(keyed(L.weaknessFire, 20)));
  assert.equal(weaknessOn(e, ['fire']), 20);
  assert.equal(fire(), f0 - 20);
  assert.equal(poison(), p0, 'fire only');
  drink(e, potion(keyed(L.weaknessPoison, 15)));
  assert.equal(poison(), p0 - 15);
  assert.equal(disease(), d0, 'Weakness to Poison is not to disease');
  drink(e, potion(keyed(L.weaknessFire, 80)));
  assert.equal(fire(), 5, 'the save never falls below 5');
  assert.equal(resistanceRows(e).find((r) => r.label === 'Fire').save, 5, 'the Stats page reads the same law');

  const immune = body({ raceTemplate: { immunityFlags: EFFECT_FLAGS.Fire } });
  drink(immune, potion(keyed(L.weaknessFire, 50)));
  assert.equal(savingChance(ELEMENTS.Fire, EFFECT_FLAGS.Fire, immune).immune, true, 'a race\'s immunity stands');
});

test('Resist Common Disease turns a disease away whole by its chance, in the first roll beside Resist Poison, and only a disease (mutants: the ward unread; the ward on poison; the throw blind to it; the Stats page blind to it)', () => {
  const e = body();
  drink(e, potion(keyed(L.resistDisease, 60)));
  assert.equal(diseaseWard(e), 60);
  assert.equal(wardChance(e, ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Disease), 60);
  assert.equal(wardChance(e, ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Poison), 0, 'not a poison');
  assert.equal(savingThrow(ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Disease, e, 0, () => 0.59), 0, 'a roll under the ward');
  assert.ok(savingThrow(ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Disease, e, 0, () => 0.99) > 0, 'a roll over it meets the throw');
  assert.ok(savingThrow(ELEMENTS.DiseaseOrPoison, EFFECT_FLAGS.Poison, e, 0, () => 0.59) > 0, 'a poison meets no ward');
  assert.equal(resistanceRows(e).find((r) => r.label === 'Disease').ward, 60);
  assert.equal(resistanceRows(e).find((r) => r.label === 'Poison').ward, 0);

  drink(e, potion(keyed(L.resistDisease, 40)));
  for (const r of [0, 0.5, 0.99]) assert.equal(inflictDisease(e, [0], { rolls: () => r }), null, 'at 100 no disease is caught');
  const open = body();
  assert.ok(inflictDisease(open, [0], { rolls: () => 0.99 }), 'without it the same roll catches one');
});

test('Blind takes its points off the striker\'s chance to hit, summed, at most 50, under the overhaul\'s roll too (mutants: Blind unread; no ceiling; the overhaul blind to it)', () => {
  const e = body();
  drink(e, potion(keyed(L.blind, 30)));
  drink(e, potion(keyed(L.blind, 40)));
  assert.equal(blindToHit(e), 50, '70 held to 50');
  const foe = { isPlayer: false, level: 1, skills: 30, stats: { agility: 50, luck: 50 }, armorValues: new Array(7).fill(100), activeEffects: [] };
  const striker = (blind) => ({
    isPlayer: true, level: 5, skills: 50, stats: { strength: 50, agility: 50, luck: 50, speed: 50 },
    activeEffects: blind ? [{ kind: 'blind', magnitude: blind }] : [],
  });
  const hits = (blind) => {
    let n = 0;
    for (let i = 0; i < 100; i++) if (calculateSuccessfulHit(striker(blind), foe, 40, 0, () => i / 100)) n++;
    return n;
  };
  const [seen, h30, h50, h70] = [hits(0), hits(30), hits(50), hits(70)];
  assert.ok(seen - h30 >= 25, `Blind 30 costs hits (${seen} sighted, ${h30} blind)`);
  assert.ok(h50 < h30);
  assert.equal(h70, h50, 'past 50 it takes no more');
  // the physical-combat overhaul's core, on by default, rolls its own chance and reads Blind the same way
  const overhaul = (blind) => {
    let n = 0;
    for (let i = 0; i < 100; i++) if (pcaaoSuccessfulHit(striker(blind), foe, 40, 0, () => i / 100, pcaaoModules())) n++;
    return n;
  };
  assert.ok(overhaul(0) - overhaul(30) >= 25, `the overhaul's roll (${overhaul(0)} sighted, ${overhaul(30)} blind)`);
});

test('the tips say what each stacking entry does (mutant: the fatigue tip in 64ths)', () => {
  assert.equal(ENTRY_WORDS.resistDisease({ magnitude: 60 }), 'Lowers your chance to catch a disease by 60%.');
  assert.equal(ENTRY_WORDS.elementWeakness({ element: 'fire', magnitude: 20 }), 'Lowers your resistance to fire by 20%.');
  assert.equal(ENTRY_WORDS.elementWeakness({ element: 'poison', magnitude: 15 }), 'Lowers your resistance to poison by 15%.');
  assert.equal(ENTRY_WORDS.blind({ magnitude: 70 }), 'Lowers your chance to hit by 50%.');
  assert.equal(ENTRY_WORDS.tempDrainAttribute({ stat: 'strength', magnitude: 11 }), 'Lowers Strength by 11 until it ends.');
  assert.equal(ENTRY_WORDS.tempDrainPool({ pool: 'health', taken: 30 }), 'Holds back 30 health. It returns when this ends.');
  assert.equal(ENTRY_WORDS.tempDrainPool({ pool: 'fatigue', taken: 640 }), 'Holds back 10 fatigue. It returns when this ends.');
  assert.equal(ENTRY_WORDS.tempDrainPool({ pool: 'magicka', taken: 20 }), 'Holds back 20 magicka. It returns when this ends.');
});
