// @ts-check
// How a strong foe is tougher in a dungeon far from a city, kind by kind. A foe that dies before it strikes takes more
// hits to fell, one that hardly hurts strikes harder, and one with little health has more. Every value grows with the
// dungeon's far grade (systems/dungeon/farDungeon.js) and with the player's level, as the chances of farFoes.js do, and
// is whole at the farthest grade and FAR_FOES_FULL_LEVEL. A common creature has no row and stays as it was.
// Not a DFU member.
import { EXPANSION_FOES, farShareAt } from './farFoes.js';
import { MOBILE_TYPES } from './mobile/mobileTypes.js';
import { isTwoHandedMelee } from './equipTable.js';
import { FAR_GRADE_MAX } from '../systems/dungeon/farDungeon.js';
import { foeMarks, notePlayerScale } from '../systems/foeStrength.js';
import { isChampionFoe, isEliteFoe } from '../systems/eliteFoes.js';

const { Vampire, VampireAncient, Lich, AncientLich, OrcWarlord, DaedraLord, Daedroth, Dragonling } = MOBILE_TYPES;
const { Wraith, Lamia, Mummy, IronAtronach, FleshAtronach, IceAtronach, FireAtronach, Gargoyle } = MOBILE_TYPES;
const { FrostDaedra, FireDaedra, DaedraSeducer, OrcShaman, Mage, Sorcerer, Healer, Battlemage } = MOBILE_TYPES;
const { Spellsword, Nightblade, Knight, Warrior, Barbarian, Archer, Ranger, Bard, Rogue, Burglar } = MOBILE_TYPES;
const { Acrobat, Thief, Assassin, Monk } = MOBILE_TYPES;
const { GloomWraith, Ogre, Minotaur, FireDaemon, HellHound, Medusa, Druid, RogueDruid } = EXPANSION_FOES;
const { NecromancerAcolyte, WitchDefender, RoyalKnight, NecromancerGlaivier, Guard } = EXPANSION_FOES;
const { NecromancerAssassin, DarkSlayer, DireGhoul } = EXPANSION_FOES;

/**
 * @typedef {{ hits: number, health: number, blows: number }} FarStats
 * `hits` the fewest hits that fell the foe, `health` and `blows` what its health and its blows are multiplied by.
 */
/** @returns {Readonly<FarStats>} */
const stats = (/** @type {number} */ hits, /** @type {number} */ health, /** @type {number} */ blows) =>
  Object.freeze({ hits, health, blows });

/**
 * Each strong and high-end kind at the farthest grade and the full level, by its MobileTypes id.
 * @type {Readonly<Record<number, Readonly<FarStats>>>}
 */
export const FAR_STATS = Object.freeze({
  // heavy hitters: they need the time to strike, not harder blows
  [Vampire]: stats(7, 1.25, 1),
  [VampireAncient]: stats(8, 1, 1),
  [Lich]: stats(6, 1.25, 1),
  [AncientLich]: stats(7, 1.25, 1),
  [GloomWraith]: stats(7, 1.25, 1),
  [OrcWarlord]: stats(8, 1.25, 1),
  [DaedraLord]: stats(8, 1.25, 1),
  [Daedroth]: stats(6, 1.25, 1),
  [Dragonling]: stats(6, 1.25, 1),
  [Wraith]: stats(5, 1.25, 1),
  [Ogre]: stats(6, 1.5, 1),
  [Minotaur]: stats(6, 1, 1),
  [Lamia]: stats(5, 1.5, 1),
  // walls: slow, and too soft a blow to fear
  [Mummy]: stats(8, 1.25, 2.5),
  [IronAtronach]: stats(8, 1.5, 2),
  [FleshAtronach]: stats(8, 1, 2.5),
  [IceAtronach]: stats(8, 1.5, 2.5),
  [FireAtronach]: stats(7, 1.5, 2),
  [Gargoyle]: stats(8, 1.5, 2),
  // casters: their spells are strong already, so only what they do up close grows
  [FrostDaedra]: stats(7, 1.25, 1.25),
  [FireDaedra]: stats(7, 1.25, 1.25),
  [FireDaemon]: stats(7, 1.25, 1.5),
  [DaedraSeducer]: stats(6, 1.5, 1.5),
  [OrcShaman]: stats(6, 1.5, 1.5),
  [HellHound]: stats(5, 1.25, 2),
  [Medusa]: stats(6, 1.5, 1),
  [Mage]: stats(5, 1, 1.75),
  [Sorcerer]: stats(5, 1, 1.75),
  [Healer]: stats(5, 1, 1.75),
  [Druid]: stats(5, 1.5, 2),
  [RogueDruid]: stats(5, 1.25, 2),
  [NecromancerAcolyte]: stats(5, 1, 2),
  [WitchDefender]: stats(6, 1, 2.5),
  [Battlemage]: stats(6, 1, 1),
  [Spellsword]: stats(6, 1, 1.5),
  [Nightblade]: stats(6, 1.25, 1.5),
  // fighters
  [Knight]: stats(8, 1, 1.5),
  [Warrior]: stats(8, 1, 1.5),
  [RoyalKnight]: stats(8, 1, 1.5),
  [NecromancerGlaivier]: stats(8, 1, 1.5),
  [Guard]: stats(8, 1, 1.5),
  [Barbarian]: stats(6, 1, 1),
  [Archer]: stats(6, 1, 1.75),
  [Ranger]: stats(6, 1, 1.75),
  [Bard]: stats(6, 1, 1.5),
  // skirmishers: quick, with light blows
  [Rogue]: stats(6, 1, 1.5),
  [Burglar]: stats(6, 1, 2),
  [Acrobat]: stats(6, 1, 2),
  [Thief]: stats(6, 1, 2.5),
  [Assassin]: stats(6, 1, 2),
  [NecromancerAssassin]: stats(6, 1, 1.5),
  [Monk]: stats(6, 1, 1.25),
  [DarkSlayer]: stats(6, 1, 1.25),
  [DireGhoul]: stats(5, 1.5, 2.5),
});

/** How many times the hits an elite or a champion of a kind needs, beside the plain one. */
export const MARKED_HITS = 1.5;
/** How many hits one of a slow weapon counts as, a bow or a two-handed one: it strikes about half as often. */
export const SLOW_WEAPON_HITS = 2;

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
  return { hits: grown(whole.hits), health: grown(whole.health), blows: grown(whole.blows) };
}

/**
 * Stands `entity` at what its kind has here, over its marks and its scaling. An elite's or a champion's own raise
 * counts toward it, so the larger of the two stands and never both. The raise answers the place and the player, as the
 * hero's threat does, so the foe teaches what it taught before (foeStrength.js).
 * @param {any} entity @param {number} type @param {number} grade @param {number} level
 */
export function wearFarStats(entity, type, grade, level) {
  const here = entity ? farStatsOf(type, grade, level) : null;
  if (!here) return;
  const marks = foeMarks(entity);
  const health = Math.max(1, here.health / marks.health);
  const blows = Math.max(1, here.blows / marks.blows);
  entity.fewestHits = here.hits * (isEliteFoe(entity) || isChampionFoe(entity) ? MARKED_HITS : 1);
  entity.maxHealth = Math.max(1, Math.round(entity.maxHealth * health));
  entity.health = entity.maxHealth;
  entity.healthMult = (entity.healthMult ?? 1) * health;
  entity.damageScale = (entity.damageScale ?? 1) * blows;
  // its spells leave this part of the scale out (combat/foeHeavyHarm.js spellScaleOf)
  entity.farBlows = blows;
  notePlayerScale(entity, { health, blows });
}

/**
 * What a hit of `damage` takes from a foe that no fewer than its `fewestHits` fell. A hit is a blow, a shot, a spell, a
 * round of one or what a power adds to one. A kill that is no blow (`whole`) and a fall (`blow` false) are left alone.
 * @param {any} entity the struck foe @param {number} damage
 * @param {{ kind?: string, weapon?: any, whole?: boolean, blow?: boolean }} [hit]
 * @returns {number}
 */
export function hitTaken(entity, damage, { kind = 'melee', weapon = null, whole = false, blow = true } = {}) {
  const fewest = entity?.fewestHits;
  if (!(fewest > 1) || whole || !blow) return damage;
  const slow = kind === 'arrow' || (kind === 'melee' && isTwoHandedMelee(weapon));
  const share = Math.min(1, (slow ? SLOW_WEAPON_HITS : 1) / fewest);
  return Math.min(damage, Math.max(1, Math.ceil(entity.maxHealth * share)));
}
