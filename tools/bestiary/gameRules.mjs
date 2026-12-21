// @ts-check
// The game's own rules the bestiary page shows and computes with, read from the modules that hold them, so the page
// restates none of them: the champions' and elites' multipliers, the Elite Dungeon's and the wild zone's, the hero's
// and the place's threat, the boss traits' shares, the Renown stages, the luck multiplier, the dungeons' grades, the
// metal ramp, and each Daedra's and orc's metal drop measured through Unleveled Loot's own roll.
import { CHAMPION_TRAITS, CHAMPION_HEALTH, CHAMPION_DAMAGE, CHAMPION_MIN_LEVEL } from '../../src/systems/champions.js';
import {
  ELITE_FOE_HEALTH_MULT, ELITE_FOE_DAMAGE_MULT, ELITE_FOE_ELITE_DUNGEON_HEALTH_MULT, ELITE_FOE_ELITE_DUNGEON_DAMAGE_MULT,
  ELITE_FOE_MIN_LEVEL, ELITE_FOE_SIZE, ELITE_FOE_PAD,
} from '../../src/systems/eliteFoes.js';
import { ELITE_HEALTH_SCALE, ELITE_DAMAGE_SCALE, ELITE_LOOT_DROP_MULT, ELITE_LOOT_QUALITY_MULT } from '../../src/world/spawnedDungeons.js';
import { WILD_FOE_HEALTH_MULT, WILD_FOE_DAMAGE_MULT, WILD_RING_LOOT } from '../../src/systems/wild/wildZone.js';
import { HERO_THREAT } from '../../src/systems/heroThreat.js';
import { PLACE_THREAT, ENEMY_SCALING, FOE_SHARE_FLOOR, FOE_SHARE_SPAN } from '../../src/systems/skillSoftcap.js';
import {
  BOSS_TRAITS, BOSS_TRAITS_MOST, WARD_SHARE, WARD_REGROW_S, RESIST_SHARE, WEAPON_RESIST_SHARE, CURB_SHARE, WRATH_AFTER_S, WRATH_X, THORN_SHARE,
} from '../../src/systems/bossTraits.js';
import { FOE_THORNS_SHARE_A_SECOND } from '../../src/systems/foeThorns.js';
import { RENOWN_LOOT_QUARTERS, RENOWN_LOOT_OFFLINE_QUARTERS } from '../../src/systems/renownLoot.js';
import { plainFoeLootKeep } from '../../src/scenes/hostCombat.js';
import { SIGIL_STAGES, SIGIL_CHANCE_BASE, SIGIL_CHANCE_PER } from '../../src/systems/sigil/sigil.js';
import { luckMult, DUNGEON_RARITY_TIER, dungeonFamily, rarityChances, LEGENDARIES, foundAmong, SIGNATURE_WEIGHT, BOSS_LEVEL } from '../../src/systems/loot/lootRarity.js';
import { dungeonQuality, rampMetal, METAL_RAMP_FULL, unlevelDroppedLoot } from '../../src/systems/unleveledLoot.js';
import { rollEnemyClassMaxHealth, skillsLevel } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_MAGIC_SKILL, setEnemySpells } from '../../src/systems/enemySpells.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { METALS } from './simulateLane.mjs';
import { enemyIds } from './lootGame.mjs';

/** The Luck values the bestiary is measured at, every ten. */
export const LUCK_STEPS = Object.freeze([0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100]);
/** DFRegion.DungeonTypes, by index. */
const DUNGEON_NAMES = Object.freeze(['Crypt', 'Orc Stronghold', 'Human Stronghold', 'Prison', 'Desecrated Temple', 'Mine', 'Natural Cave', 'Coven',
  'Vampire Haunt', 'Laboratory', 'Harpy Nest', 'Ruined Castle', 'Spider Nest', 'Giant Stronghold', "Dragon's Den", 'Barbarian Stronghold',
  'Volcanic Caves', 'Scorpion Nest', 'Cemetery']);
/** The dungeon kinds whose metal quality is the player's level, to a top (unleveledLoot.js dungeonQuality). */
const LEVELLED_QUALITY_KINDS = Object.freeze([2, 3, 11]);

/**
 * A Daedra's or an orc's own metal drop at each Luck, measured: `drops` calls of the death's roll for each, the share
 * of bodies it gave a piece, the share of those that were weapons, and the metal a drop takes at full level.
 * @param {() => number} random @param {number} drops
 */
function measureMetalDrops(random, drops) {
  /** @type {Record<number, { metal: string, weaponShare: number, chanceByLuck: number[] }>} */
  const found = {};
  for (const id of enemyIds()) {
    const basics = ENEMY_BASICS[id];
    if (basics.affinity !== 'Daedra' && basics.team !== 'Orcs') continue;
    const chanceByLuck = [];
    let weapons = 0, pieces = 0;
    /** @type {Record<string, number>} */
    const metals = {};
    for (const luck of LUCK_STEPS) {
      let dropped = 0;
      for (let call = 0; call < drops; call++) {
        const body = { mobileType: id, basics, items: /** @type {any[]} */ ([]) };
        unlevelDroppedLoot(body, { rolls: random, luck, level: METAL_RAMP_FULL });
        const piece = body.items.find((item) => item.group === 'Weapons' || item.group === 'Armor');
        if (!piece) continue;
        dropped++;
        pieces++;
        if (piece.group === 'Weapons') weapons++;
        const material = piece.group === 'Weapons' ? piece.material : (piece.material | 0) - 0x200;
        const name = METALS[material] ?? 'Other';
        metals[name] = (metals[name] ?? 0) + 1;
      }
      chanceByLuck.push(Math.round((10000 * dropped) / drops) / 100);
    }
    if (!pieces) continue;
    const metal = Object.entries(metals).sort((a, b) => b[1] - a[1])[0][0];
    found[id] = { metal, weaponShare: Math.round((1000 * weapons) / pieces) / 10, chanceByLuck };
  }
  return found;
}

/** Every rule the page reads. @param {{ random: () => number, metalDropCalls: number }} options */
export function gameRules({ random, metalDropCalls }) {
  const levels = Array.from({ length: 46 }, (_, level) => level);
  return {
    luckSteps: LUCK_STEPS,
    luckMultipliers: LUCK_STEPS.map((luck) => [luck, luckMult(luck)]),
    champion: {
      health: CHAMPION_HEALTH, damage: CHAMPION_DAMAGE, minimumLevel: CHAMPION_MIN_LEVEL,
      traits: CHAMPION_TRAITS.map((trait) => ({ id: trait.id, name: trait.name, text: trait.text, health: trait.health ?? 1, damage: trait.damage ?? 1, speed: trait.speed ?? 0 })),
    },
    elite: {
      health: ELITE_FOE_HEALTH_MULT, damage: ELITE_FOE_DAMAGE_MULT, eliteDungeonHealth: ELITE_FOE_ELITE_DUNGEON_HEALTH_MULT,
      eliteDungeonDamage: ELITE_FOE_ELITE_DUNGEON_DAMAGE_MULT, minimumLevel: ELITE_FOE_MIN_LEVEL, size: ELITE_FOE_SIZE, pad: ELITE_FOE_PAD,
    },
    eliteDungeon: { health: ELITE_HEALTH_SCALE, damage: ELITE_DAMAGE_SCALE, itemChance: ELITE_LOOT_DROP_MULT, rarityOdds: ELITE_LOOT_QUALITY_MULT },
    wild: { health: WILD_FOE_HEALTH_MULT, damage: WILD_FOE_DAMAGE_MULT, rings: WILD_RING_LOOT },
    heroThreat: HERO_THREAT,
    placeThreat: { from: PLACE_THREAT.from, full: PLACE_THREAT.full, wildernessDay: PLACE_THREAT.wilderness.day, wildernessNight: PLACE_THREAT.wilderness.night,
      skill: ENEMY_SCALING.veteran.skill, health: ENEMY_SCALING.veteran.health, damage: ENEMY_SCALING.veteran.damage,
      foeShareFloor: FOE_SHARE_FLOOR, foeShareSpan: FOE_SHARE_SPAN },
    bossTraits: { names: BOSS_TRAITS, most: BOSS_TRAITS_MOST, wardShare: WARD_SHARE, wardRegrowSeconds: WARD_REGROW_S, spellShare: RESIST_SHARE,
      weaponShare: WEAPON_RESIST_SHARE, curbShare: CURB_SHARE, wrathAfterSeconds: WRATH_AFTER_S, wrath: WRATH_X, thornShare: THORN_SHARE,
      thornHealthShare: FOE_THORNS_SHARE_A_SECOND },
    renownStages: SIGIL_STAGES.map((stage, index) => ({
      name: stage.name, from: stage.renown, to: SIGIL_STAGES[index + 1] ? SIGIL_STAGES[index + 1].renown - 1 : 50,
      keep: Math.round(plainFoeLootKeep(RENOWN_LOOT_QUARTERS[index]) * 10000) / 100,
    })),
    offlineStageIndex: RENOWN_LOOT_QUARTERS.indexOf(RENOWN_LOOT_OFFLINE_QUARTERS),
    sigilChance: { solo: SIGIL_CHANCE_BASE / 10, perFighter: SIGIL_CHANCE_PER / 10 },
    bossLevel: BOSS_LEVEL,
    skillByLevel: levels.map((level) => skillsLevel(level)),
    magicSkill: ENEMY_MAGIC_SKILL,
    magickaByLevel: Array.from({ length: 52 }, (_, level) => {
      const caster = { level, maxMagicka: 0 };
      setEnemySpells(caster, [], new Map());
      return caster.maxMagicka;
    }),
    metalRamp: { full: METAL_RAMP_FULL, middleByLevel: levels.map((level) => METALS[rampMetal(level)]) },
    metalDrops: measureMetalDrops(random, metalDropCalls),
    // the Legendary records a family's foes weigh SIGNATURE_WEIGHT times the rest in a pick
    signatureWeight: SIGNATURE_WEIGHT,
    legendariesByFamily: LEGENDARIES.reduce((byFamily, record) => {
      const family = foundAmong(record.id);
      if (family) (byFamily[family] ??= []).push(record.name);
      return byFamily;
    }, /** @type {Record<string, string[]>} */ ({})),
    dungeons: DUNGEON_RARITY_TIER.map((tier, type) => {
      const chances = rarityChances({ kind: 'pile', tier, luck: 50 });
      return {
        type, name: DUNGEON_NAMES[type], pileTier: tier, family: dungeonFamily(type),
        metalQuality: LEVELLED_QUALITY_KINDS.includes(type) ? null : dungeonQuality(type, 1),
        pileChances: { magicOrBetter: chances.magic / 10, rareOrBetter: chances.rare / 10, legendary: chances.legendary / 10 },
      };
    }),
  };
}

/** A class foe's health at each level 0..51 (the City Watch stands up to six above the player's 45): the least and the
 *  most rollEnemyClassMaxHealth draws. @param {number} healthPerLevel */
export function classHealthByLevel(healthPerLevel) {
  return Array.from({ length: 52 }, (_, level) => [
    rollEnemyClassMaxHealth(level, healthPerLevel, () => 0),
    rollEnemyClassMaxHealth(level, healthPerLevel, () => 0.999999),
  ]);
}
