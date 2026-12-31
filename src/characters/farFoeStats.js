// @ts-check
// How a strong foe is tougher in a dungeon far from a city, kind by kind. One that hardly hurts strikes harder, and one
// with little health has more. Every value grows with the dungeon's far grade (systems/dungeon/farDungeon.js) and with
// the player's level, as the chances of farFoes.js do, and is whole at the farthest grade and FAR_FOES_FULL_LEVEL. A
// common creature has no row and stays as it was. Only the foe is raised: a player's hit on one always lands whole.
// Not a DFU member.
import { EXPANSION_FOES, farShareAt } from './farFoes.js';
import { MOBILE_TYPES } from './mobile/mobileTypes.js';
import { FAR_GRADE_MAX } from '../systems/dungeon/farDungeon.js';
import { foeMarks, notePlayerScale } from '../systems/foeStrength.js';
import { raiseFoeHealth } from '../systems/harderFoes.js';

const { Vampire, VampireAncient, Lich, AncientLich, OrcWarlord, DaedraLord, Daedroth, Dragonling } = MOBILE_TYPES;
const { Wraith, Lamia, Mummy, IronAtronach, FleshAtronach, IceAtronach, FireAtronach, Gargoyle } = MOBILE_TYPES;
const { FrostDaedra, FireDaedra, DaedraSeducer, OrcShaman, Mage, Sorcerer, Healer, Battlemage } = MOBILE_TYPES;
const { Spellsword, Nightblade, Knight, Warrior, Barbarian, Archer, Ranger, Bard, Rogue, Burglar } = MOBILE_TYPES;
const { Acrobat, Thief, Assassin, Monk } = MOBILE_TYPES;
const { GloomWraith, Ogre, Minotaur, FireDaemon, HellHound, Medusa, Druid, RogueDruid } = EXPANSION_FOES;
const { NecromancerAcolyte, WitchDefender, RoyalKnight, NecromancerGlaivier, Guard } = EXPANSION_FOES;
const { NecromancerAssassin, DarkSlayer, DireGhoul } = EXPANSION_FOES;

/**
 * @typedef {{ health: number, blows: number }} FarStats
 * `health` and `blows` what the foe's health and its blows are multiplied by.
 */
/** @returns {Readonly<FarStats>} */
const stats = (/** @type {number} */ health, /** @type {number} */ blows) => Object.freeze({ health, blows });

/**
 * Each strong and high-end kind at the farthest grade and the full level, by its MobileTypes id.
 * @type {Readonly<Record<number, Readonly<FarStats>>>}
 */
export const FAR_STATS = Object.freeze({
  // heavy hitters: their blows are hard enough
  [Vampire]: stats(1.25, 1),
  [VampireAncient]: stats(1, 1),
  [Lich]: stats(1.25, 1),
  [AncientLich]: stats(1.25, 1),
  [GloomWraith]: stats(1.25, 1),
  [OrcWarlord]: stats(1.25, 1),
  [DaedraLord]: stats(1.25, 1),
  [Daedroth]: stats(1.25, 1),
  [Dragonling]: stats(1.25, 1),
  [Wraith]: stats(1.25, 1),
  [Ogre]: stats(1.5, 1),
  [Minotaur]: stats(1, 1),
  [Lamia]: stats(1.5, 1),
  // walls: slow, and too soft a blow to fear
  [Mummy]: stats(1.25, 2.5),
  [IronAtronach]: stats(1.5, 2),
  [FleshAtronach]: stats(1, 2.5),
  [IceAtronach]: stats(1.5, 2.5),
  [FireAtronach]: stats(1.5, 2),
  [Gargoyle]: stats(1.5, 2),
  // casters: their spells are strong already, so only what they do up close grows
  [FrostDaedra]: stats(1.25, 1.25),
  [FireDaedra]: stats(1.25, 1.25),
  [FireDaemon]: stats(1.25, 1.5),
  [DaedraSeducer]: stats(1.5, 1.5),
  [OrcShaman]: stats(1.5, 1.5),
  [HellHound]: stats(1.25, 2),
  [Medusa]: stats(1.5, 1),
  [Mage]: stats(1, 1.75),
  [Sorcerer]: stats(1, 1.75),
  [Healer]: stats(1, 1.75),
  [Druid]: stats(1.5, 2),
  [RogueDruid]: stats(1.25, 2),
  [NecromancerAcolyte]: stats(1, 2),
  [WitchDefender]: stats(1, 2.5),
  [Battlemage]: stats(1, 1),
  [Spellsword]: stats(1, 1.5),
  [Nightblade]: stats(1.25, 1.5),
  // fighters
  [Knight]: stats(1, 1.5),
  [Warrior]: stats(1, 1.5),
  [RoyalKnight]: stats(1, 1.5),
  [NecromancerGlaivier]: stats(1, 1.5),
  [Guard]: stats(1, 1.5),
  [Barbarian]: stats(1, 1),
  [Archer]: stats(1, 1.75),
  [Ranger]: stats(1, 1.75),
  [Bard]: stats(1, 1.5),
  // skirmishers: quick, with light blows
  [Rogue]: stats(1, 1.5),
  [Burglar]: stats(1, 2),
  [Acrobat]: stats(1, 2),
  [Thief]: stats(1, 2.5),
  [Assassin]: stats(1, 2),
  [NecromancerAssassin]: stats(1, 1.5),
  [Monk]: stats(1, 1.25),
  [DarkSlayer]: stats(1, 1.25),
  [DireGhoul]: stats(1.5, 2.5),
});

/**
 * What every strong foe's health is multiplied by at the full level, in a dungeon of any grade, over its row and its
 * marks. A player's hit is never limited, so a fight that is too short is answered here.
 */
export const FAR_HEALTH = 2;
/** What FAR_HEALTH comes to for a player of `level`: it grows as the rows do. @param {number} level */
const farHealthAt = (level) => 1 + (FAR_HEALTH - 1) * farShareAt(level);

/**
 * What a foe of kind `type` has in a dungeon of far grade `grade` for a player of `level`, or null where it is as it
 * was: near a city, under the first level, or a common creature.
 * @param {number} type @param {number} grade @param {number} level
 * @returns {FarStats | null}
 */
export function farStatsOf(type, grade, level) {
  const whole = FAR_STATS[type];
  const share = (Math.min(grade, FAR_GRADE_MAX) / FAR_GRADE_MAX) * farShareAt(level);
  if (!whole || !(share > 0)) return null;
  const grown = (/** @type {number} */ value) => 1 + (value - 1) * share;
  return { health: grown(whole.health), blows: grown(whole.blows) };
}

/**
 * Stands `entity` at what its kind has here, over its marks and its scaling. An elite's or a champion's own raise
 * counts toward it, so the larger of the two stands and never both, and FAR_HEALTH goes over either. What harder
 * enemies added to its health already (heroThreat.js HARDER_THREAT) counts toward the whole in the same way. The raise
 * answers the place and the player, as the hero's threat does, so the foe teaches what it taught before
 * (foeStrength.js).
 * @param {any} entity @param {number} type @param {number} grade @param {number} level
 */
export function wearFarStats(entity, type, grade, level) {
  const here = entity ? farStatsOf(type, grade, level) : null;
  if (!here) return;
  const marks = foeMarks(entity);
  const added = entity.heroRaise?.worn ?? 1;
  const health = Math.max(1, (Math.max(1, here.health / marks.health) * farHealthAt(level)) / added);
  const blows = Math.max(1, here.blows / marks.blows);
  raiseFoeHealth(entity, health);
  entity.damageScale = (entity.damageScale ?? 1) * blows;
  // its spells leave this part of the scale out (combat/foeHeavyHarm.js spellScaleOf)
  entity.farBlows = blows;
  notePlayerScale(entity, { blows });
}
