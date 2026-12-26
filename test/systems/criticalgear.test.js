// Worn Critical Strike has a limit: past +100 from gear, each point counts a quarter (systems/skills.js criticalGear).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { registerEntityFold, computeEntityMods, newMods } from '../../src/systems/entityMods.js';
import { computeEnchantmentMods, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { SKILLS, skillValue, displaySkillValue, criticalGear, CRITICAL_GEAR_WHOLE } from '../../src/systems/skills.js';
import { criticalModel } from '../../src/combat/combatStats.js';
import { pvpSpellCrit } from '../../src/combat/pvpSpellCrit.js';
import { criticalGearText } from '../../src/ui/criticalGearText.js';
import '../../src/systems/loot/lootRarity.js';
import '../../src/systems/loot/lootPowers.js';
import '../../src/systems/sigil/sigilSetPowers.js';

const CRITICAL = SKILLS.CriticalStrike;
const OVERHAUL = { overhaul: true, modules: { criticalStrikesIncreaseDamage: true } };
const STATS = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
const fighter = (trained = 60) => ({
  isPlayer: true, level: 30, career: {}, items: [], activeEffects: [], health: 100, maxHealth: 100,
  stats: Object.fromEntries(STATS.map((stat) => [stat, 50])), skills: new Array(35).fill(trained),
});

/** Runs `body` with folds registered for it alone: `gear` and `other`, each the points it gives a skill. */
function withFolds({ skill = CRITICAL, gear = 0, other = 0 }, body) {
  registerEntityFold('test-gear', () => ({ skills: { [skill]: gear } }), { gear: true });
  registerEntityFold('test-other', () => ({ skills: { [skill]: other } }));
  try { body(); } finally {
    registerEntityFold('test-gear', null);
    registerEntityFold('test-other', null);
  }
}

test('worn Critical Strike counts whole to +100, then a quarter a point', () => {
  for (const [points, counts] of [[0, 0], [15, 15], [100, 100], [101, 100], [104, 101], [180, 120], [500, 200], [813, 278]]) {
    withFolds({ gear: points }, () => {
      const entity = fighter();
      computeEntityMods(entity);
      assert.deepEqual(criticalGear(entity), { points, counts });
      assert.equal(skillValue(entity, CRITICAL), 60 + counts, `${points} worn`);
      assert.equal(displaySkillValue(entity, CRITICAL), 60 + points, 'the sheet prints every point');
    });
  }
  assert.equal(CRITICAL_GEAR_WHOLE, 100);
});

test('only gear is limited: a star, a blessing or an event counts whole beside it', () => {
  withFolds({ gear: 140, other: 120 }, () => {
    const entity = fighter();
    computeEntityMods(entity);
    assert.equal(skillValue(entity, CRITICAL), 60 + 110 + 120);
  });
  withFolds({ other: 300 }, () => {
    const entity = fighter();
    computeEntityMods(entity);
    assert.equal(skillValue(entity, CRITICAL), 360, 'and none of it is counted as worn');
    assert.deepEqual(criticalGear(entity), { points: 0, counts: 0 });
  });
});

test('no other skill has the limit', () => {
  withFolds({ skill: SKILLS.LongBlade, gear: 300 }, () => {
    const entity = fighter();
    computeEntityMods(entity);
    assert.equal(skillValue(entity, SKILLS.LongBlade), 360);
    assert.equal(skillValue(entity, CRITICAL), 60);
  });
});

test('the Enhances Skill enchantment and a rolled line are one total', () => {
  const entity = fighter();
  const enchanted = mintCondition({
    group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0,
    enchantments: Array.from({ length: 6 }, () => ({ type: ENCHANTMENT_TYPES.EnhancesSkill, param: CRITICAL })),
  });
  entity.items.push(enchanted);
  equipItem(entity, enchanted);
  computeEnchantmentMods(entity);
  assert.deepEqual(criticalGear(entity), { points: 90, counts: 90 }, 'six enchantments of +15');
  withFolds({ gear: 50 }, () => {
    computeEntityMods(entity);
    assert.deepEqual(criticalGear(entity), { points: 140, counts: 110 });
    assert.equal(skillValue(entity, CRITICAL), 170);
  });
});

test('a rolled line lands as worn, and so does every fold that reads worn pieces for a skill', () => {
  const source = (path) => readFileSync(new URL(`../../src/systems/${path}`, import.meta.url), 'utf8');
  assert.match(source('loot/lootRarity.js'), /registerEntityFold\(LOOT_RARITY_FOLD, affixFold, \{ gear: true \}\)/);
  assert.match(source('loot/lootPowers.js'), /registerEntityFold\(LOOT_POWERS, wardrobeFold, \{ gear: true \}\)/);
  assert.match(source('sigil/sigilSetPowers.js'), /registerEntityFold\(SIGIL_SETS_POWER, setFold, \{ gear: true \}\)/);
  const rolled = mintCondition({
    group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0x20, rarity: 'rare',
    affixes: [{ id: 'skill', param: CRITICAL, value: 15 }],
  });
  const entity = fighter();
  entity.items.push(rolled);
  equipItem(entity, rolled);
  const mods = computeEntityMods(entity);
  assert.equal(mods.skills[CRITICAL], 15);
  assert.equal(mods.gearSkills[CRITICAL], 15, 'a rolled line is worn');
  assert.deepEqual(newMods().gearSkills, {});
});

test('the chance, the size and a spell between players all read the counted value', () => {
  withFolds({ gear: 340 }, () => {
    const entity = fighter(100);
    computeEntityMods(entity); // 100 trained, 340 worn: 100 + 100 + 60
    const model = criticalModel(entity, OVERHAUL);
    assert.equal(model.chance, 0.65, '260 over the Luck 50 divisor of 4');
    assert.equal(Number(model.damageMult.toFixed(2)), 3.6);
    assert.deepEqual([pvpSpellCrit(entity).chance, Number(pvpSpellCrit(entity).mult.toFixed(2))], [0.65, 3.6]);
  });
});

test('the sheet says what the gear counts for, and only past the limit', () => {
  withFolds({ gear: 100 }, () => {
    const entity = fighter();
    computeEntityMods(entity);
    assert.equal(criticalGearText(entity), '');
  });
  withFolds({ gear: 300 }, () => {
    const entity = fighter();
    computeEntityMods(entity);
    assert.equal(criticalGearText(entity), 'Gear past +100 counts a quarter: +300 counts as +150.');
  });
  assert.equal(criticalGearText(null), '');
});
