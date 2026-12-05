// @ts-check
// Each enemy's own numbers for the bestiary's Stats tab, read off a foe built as the game builds one
// (characters/enemy/enemyEntity.js makeEnemyEntity, the mods' edits of its row applied there): health, attacks,
// armour, how it moves, its career's attributes and tolerances, its spells, the rider its hits carry, the sprite it
// is drawn from, and for a foe with a kit the weapons and armour it carries at each level.
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS, enemyDisplayName } from '../../src/characters/enemy/enemyBasics.js';
import { equipEnemy } from '../../src/scenes/hostCombat.js';
import { equipmentVariantFor } from '../../src/combat/enemyEquipment.js';
import { damageModifier } from '../../src/combat/formulas.js';
import { careerTolerance, EFFECT_FLAGS } from '../../src/systems/spellcast.js';
import { enemySpellIndices } from '../../src/systems/enemySpells.js';
import { CLASSIC_HIT_ARM } from '../../src/systems/diseases.js';
import { readSpellsStd, spellsByIndexMap } from '../../src/formats/spellsStd.js';
import { dexProperties } from '../../src/systems/enemyExpansion/dexInstall.js';
import { foeFamily } from '../../src/systems/loot/lootRarity.js';
import { enemyLootTableKey } from '../../src/systems/loot/loot.js';
import { enemyIds } from './lootGame.mjs';
import { classHealthByLevel } from './gameRules.mjs';
import { eliteEligible } from '../../src/systems/eliteFoes.js';
import { championTraitFor, CHAMPION_MIN_LEVEL } from '../../src/systems/champions.js';

const TOLERANCES = Object.freeze(['Fire', 'Frost', 'Shock', 'Poison', 'Magic', 'Paralysis', 'Disease']);
const ATTRIBUTES = Object.freeze(['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck']);
/** The levels a kit is sampled at, and the levels a class caster's spell list steps at (a new list every 3, to 18). */
export const KIT_LEVELS = Object.freeze([1, 5, 10, 15, 20, 25, 30, 35, 40, 45]);
const SPELL_LEVELS = Object.freeze([1, 3, 6, 9, 12, 15, 18]);
const METAL_WORD = /^(Iron|Steel|Silver|Elven|Dwarven|Mithril|Adamantium|Ebony|Orcish|Daedric) /;

/** A foe's attacks as [min, max, chance of the swing], the first always swung; a second or third that does no damage
 *  is no attack. */
function attacksOf(row) {
  const attacks = [];
  if (row.minDamage != null || row.maxDamage != null) attacks.push([row.minDamage ?? 0, row.maxDamage ?? 0, null]);
  if (row.minDamage2 != null && row.maxDamage2 > 0) attacks.push([row.minDamage2, row.maxDamage2, row.chanceForAttack2 ?? null]);
  if (row.minDamage3 != null && row.maxDamage3 > 0) attacks.push([row.minDamage3, row.maxDamage3, row.chanceForAttack3 ?? null]);
  return attacks;
}

/** What a kitted foe carries at a level, over `samples` builds: the weapons by share, the average of its seven armour
 *  values, and its weapon's average damage span. */
function kitAt(id, career, level, samples, random, player) {
  /** @type {Record<string, number>} */
  const weapons = {};
  let armourSum = 0, minimumSum = 0, maximumSum = 0, armed = 0;
  for (let sample = 0; sample < samples; sample++) {
    const foe = makeEnemyEntity(id, ENEMY_BASICS[id], career, level, random);
    foe.items = [];
    equipEnemy(foe, id, level, random, { player });
    armourSum += foe.armorValues.reduce((sum, value) => sum + value, 0) / foe.armorValues.length;
    if (foe.weapon) {
      const name = String(foe.weapon.name ?? 'Weapon').replace(METAL_WORD, '');
      weapons[name] = (weapons[name] ?? 0) + 1;
      armed++;
      minimumSum += foe.weapon.minDamage ?? 0;
      maximumSum += foe.weapon.maxDamage ?? 0;
    } else {
      weapons['Bare hands'] = (weapons['Bare hands'] ?? 0) + 1;
    }
  }
  const tenth = (value) => Math.round(value * 10) / 10;
  return {
    level,
    armour: tenth(armourSum / samples),
    weapons: Object.entries(weapons).sort((a, b) => b[1] - a[1]).slice(0, 5).map(([name, count]) => [name, tenth((100 * count) / samples)]),
    damage: armed ? [tenth(minimumSum / armed), tenth(maximumSum / armed)] : null,
  };
}

/**
 * Every enemy's row. `readArena2` reads SPELLS.STD for the spells' names.
 * @param {{ careerOf: (id: number) => any, readArena2: (name: string) => Uint8Array, random: () => number, kitSamples: number }} game
 */
export function enemyStatRows({ careerOf, readArena2, random, kitSamples }) {
  const spellsByIndex = spellsByIndexMap(readSpellsStd(readArena2('SPELLS.STD')));
  const spellName = (index) => spellsByIndex.get(index)?.name ?? `Spell ${index}`;
  const player = { isPlayer: true, level: 15, gender: 'male', items: [], stats: { luck: 50 }, activeEffects: [], skills: new Array(35).fill(40), career: { luck: 50 } };
  return enemyIds().map((id) => {
    const career = careerOf(id);
    const foe = makeEnemyEntity(id, ENEMY_BASICS[id], career, 15, random);
    const row = foe.basics;
    const custom = dexProperties(id);
    // how far above the player a class foe stands (the City Watch's three to six), over a few builds
    const levelsAbove = foe.isClass
      ? Array.from({ length: 64 }, () => makeEnemyEntity(id, ENEMY_BASICS[id], career, 10, random).level - 10)
      : [0];
    const atChampionLevel = { ...foe, level: Math.max(CHAMPION_MIN_LEVEL, foe.level) };
    return {
      id,
      name: enemyDisplayName(id),
      isClass: foe.isClass,
      levelAbovePlayer: [Math.min(...levelsAbove), Math.max(...levelsAbove)],
      canBeElite: eliteEligible(foe, { checkLevel: false }),
      canBeChampion: championTraitFor(atChampionLevel, 0) != null,
      level: foe.isClass ? null : row.level,
      health: foe.isClass ? null : [row.minHealth, row.maxHealth],
      healthPerLevel: career?.hitPointsPerLevel ?? null,
      healthByLevel: foe.isClass && career ? classHealthByLevel(career.hitPointsPerLevel) : null,
      attacks: foe.isClass ? null : attacksOf(row),
      extraSwingChances: [row.chanceForAttack4 ?? null, row.chanceForAttack5 ?? null],
      armourValue: foe.isClass ? null : row.armorValue,
      metalToHit: row.minMetalToHit ?? -1,
      behaviour: row.behaviour ?? 'General',
      affinity: row.affinity ?? '',
      team: row.team ?? '',
      family: foeFamily(id),
      lootTable: enemyLootTableKey(id, row.lootTableKey ?? '-'),
      ranged: !!(row.hasRangedAttack1 || row.hasRangedAttack2 || custom?.hasRangedAttack),
      opensDoors: !!row.canOpenDoors,
      seesInvisible: !!row.seesThroughInvisibility,
      changesForm: !!(row.hasSeducerTransform1 || row.hasSeducerTransform2),
      attributes: career ? Object.fromEntries(ATTRIBUTES.map((name) => [name, career[name]])) : null,
      tolerances: career ? Object.fromEntries(TOLERANCES.map((name) => [name, careerTolerance(career, EFFECT_FLAGS[name])])) : null,
      regeneration: career?.regeneration ?? 0,
      rapidHealing: career?.rapidHealing ?? 0,
      // a class foe swings a weapon, so the monster hit riders (diseases.js onMonsterHit) are never its own
      hitRider: foe.isClass ? 0 : (CLASSIC_HIT_ARM[id] ?? (custom?.onHitEffect || 0)),
      strengthBonus: foe.isClass && career ? damageModifier(career.strength) : 0,
      spells: foe.isClass ? null : enemySpellIndices(foe).map(spellName),
      spellsByLevel: foe.isClass ? SPELL_LEVELS.map((level) => [level, enemySpellIndices({ ...foe, level }, level).map(spellName)]) : null,
      kit: equipmentVariantFor(foe.careerIndex, foe.isClass, () => 0) !== null
        ? KIT_LEVELS.map((level) => kitAt(id, career, level, kitSamples, random, player))
        : null,
      sprite: {
        male: row.maleTexture ?? null,
        female: row.femaleTexture ?? null,
        hasIdle: !!row.hasIdle,
        hasSpellAnimation: !!row.hasSpellAnimation,
        attackFrames: row.primaryAttackAnimFrames ?? null,
        rangedFrames: row.rangedAttackAnimFrames ?? null,
        rangedFirst: !!row.hasRangedAttack1,
        rangedSecond: !!row.hasRangedAttack2,
      },
    };
  });
}
