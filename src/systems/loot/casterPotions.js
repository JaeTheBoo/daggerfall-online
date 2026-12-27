// @ts-check
// A caster's potions, online: only a spellcaster's body holds a potion, as strong as the foe is hard. The foe's level
// sets the grade (net/potionGrades.js), an elite steps it up one and a champion or a boss two, and none passes Expert,
// so only a player Master brews stronger. Each family draws its potions by weight from what its kind would carry. The
// game server and the page roll it with a body's own finds (foeParts.js carryFoeFinds).
import { MOBILE_TYPES as M } from '../../characters/mobile/mobileTypes.js';
import { EXPANSION_KINDS as X } from '../foeLoreNames.js';
import { gradedPotion, TOP_GRADE } from '../../net/potionGrades.js';
import { mixGoodOf } from '../../net/mixLaw.js';
import { mixedPotionOf } from '../alchemyItems.js';

/** One family's potions: each effect and its weight. @param {...[string, number]} rows */
const family = (...rows) => Object.freeze(rows);
/** Each family's potions by weight, the most common first. @type {Readonly<Record<string, ReadonlyArray<[string, number]>>>} */
export const CASTER_POTIONS = Object.freeze({
  wizards: family(['restoreMagicka', 5], ['restoreHealth', 3], ['fortifyIntelligence', 1], ['fortifyMaximumMagicka', 1], ['resistMagicka', 1], ['fortifyWillpower', 1]),
  nightblades: family(['restoreMagicka', 3], ['restoreHealth', 3], ['invisibility', 2], ['chameleon', 2], ['nightEye', 1]),
  necromancers: family(['restoreMagicka', 4], ['restoreHealth', 2], ['nightEye', 2], ['fortifyWillpower', 1], ['resistCommonDisease', 1], ['resistFrost', 1]),
  healers: family(['restoreHealth', 5], ['curePoison', 2], ['cureCommonDisease', 2], ['restoreFatigue', 2], ['fortifyHealth', 1]),
  wiseFolk: family(['restoreHealth', 4], ['restoreFatigue', 3], ['curePoison', 2], ['resistPoison', 1], ['waterBreathing', 1], ['nightEye', 1]),
  liches: family(['restoreMagicka', 4], ['restoreHealth', 2], ['fortifyMaximumMagicka', 2], ['resistFrost', 2], ['resistMagicka', 1], ['fortifyIntelligence', 1], ['nightEye', 1]),
});

/** The casters by mobile type, each its family. @type {ReadonlyMap<number, string>} */
export const CASTER_FAMILY = Object.freeze(
  new Map(/** @type {Array<[number, string]>} */ ([
    ...[M.Mage, M.Spellsword, M.Battlemage, M.Sorcerer, X.SpellswordRider].map((type) => [type, 'wizards']),
    [M.Nightblade, 'nightblades'],
    ...[X.NecromancerAcolyte, X.NecromancerGlaivier, X.NecromancerAssassin].map((type) => [type, 'necromancers']),
    [M.Healer, 'healers'],
    ...[X.Druid, X.RogueDruid, X.WitchDefender, M.OrcShaman].map((type) => [type, 'wiseFolk']),
    ...[M.Lich, M.AncientLich].map((type) => [type, 'liches']),
  ])),
);

/** The casters that always roll as a champion: the Ancient Lich, a boss. */
export const CASTER_BOSSES = Object.freeze(/** @type {Set<number>} */ (new Set([M.AncientLich])));
/** A caster's chance in 100 of a potion, and how many it then holds, by its rank among foes. */
export const CASTER_POTION_CHANCE = Object.freeze({ plain: 30, elite: 45, champion: 60 });
export const CASTER_POTION_COUNT = Object.freeze({ plain: 1, elite: 1, champion: 2 });
/** How many grades an elite and a champion step up from their level's. */
export const CASTER_GRADE_STEP = Object.freeze({ plain: 0, elite: 1, champion: 2 });
/** Each grade's least foe level, Novice first. */
export const CASTER_GRADE_LEVELS = Object.freeze([1, 10, 20, 30]);

/**
 * A caster's rank among foes: a champion (a boss always), an elite, or plain.
 * @param {number} mobileType @param {{ eliteFoe?: unknown, elite?: unknown, champion?: unknown }} foe
 * @returns {'plain' | 'elite' | 'champion'}
 */
export const casterRank = (mobileType, foe) =>
  CASTER_BOSSES.has(mobileType) || foe.champion ? 'champion' : foe.eliteFoe || foe.elite ? 'elite' : 'plain';

/**
 * The grade a caster of `level` and `rank` brews at: its level's, stepped up by its rank, never past Expert.
 * @param {number} level @param {'plain' | 'elite' | 'champion'} rank
 */
export function casterGrade(level, rank) {
  const byLevel = CASTER_GRADE_LEVELS.filter((least) => (Number(level) || 0) >= least).length - 1;
  return Math.min(TOP_GRADE, Math.max(0, byLevel) + CASTER_GRADE_STEP[rank]);
}

/**
 * One potion's effect drawn by weight from `family`'s potions strong enough to count at `grade`. One roll.
 * @param {string} family @param {number} grade @param {() => number} rolls
 */
function drawEffect(family, grade, rolls) {
  const open = CASTER_POTIONS[family].filter(([effect]) => gradedPotion(effect, grade) !== null);
  const total = open.reduce((sum, [, weight]) => sum + weight, 0);
  let left = rolls() * total;
  for (const [effect, weight] of open) if ((left -= weight) < 0) return effect;
  return open[open.length - 1]?.[0] ?? null;
}

/**
 * The potions a caster's body holds, bare: `{ effect, grade }` each. One roll for its chance and one for each potion's
 * effect; a foe that is no caster rolls nothing.
 * @param {number} mobileType @param {{ level?: number, eliteFoe?: unknown, elite?: unknown, champion?: unknown }} foe
 * @param {() => number} rolls
 * @returns {Array<{ effect: string, grade: number }>}
 */
export function rollCasterPotions(mobileType, foe, rolls) {
  const family = CASTER_FAMILY.get(mobileType);
  if (!family) return [];
  const rank = casterRank(mobileType, foe);
  if (!(rolls() * 100 < CASTER_POTION_CHANCE[rank])) return [];
  const grade = casterGrade(foe.level ?? 1, rank);
  const potions = [];
  for (let n = 0; n < CASTER_POTION_COUNT[rank]; n++) {
    const effect = drawEffect(family, grade, rolls);
    if (effect) potions.push({ effect, grade });
  }
  return potions;
}

/**
 * A caster's potions, minted: each a mixed potion of its one effect, worth its grade's gold.
 * @param {number} mobileType @param {{ level?: number, eliteFoe?: unknown, elite?: unknown, champion?: unknown }} foe
 * @param {() => number} rolls
 */
export function mintCasterPotions(mobileType, foe, rolls) {
  return rollCasterPotions(mobileType, foe, rolls).flatMap(({ effect, grade }) => {
    const potion = gradedPotion(effect, grade);
    const item = potion && mixedPotionOf(mixGoodOf(potion.record, 1, potion.value));
    return item ? [item] : [];
  });
}
