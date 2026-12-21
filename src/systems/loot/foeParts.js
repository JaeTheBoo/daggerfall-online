// @ts-check
// Every foe carries its own part: a rat its meat, a ghost its ectoplasm, a Daedroth its skin and heart. Online, a
// body's random plants and creature parts mint nothing (loot.js generateRandomLoot `ownParts`). It rolls each of its
// kind's own parts instead, at the part's rarity, and may carry a herb of the ground it fell on. A dungeon pile's
// plants are that ground's herbs too. DFU draws any part of a fixed pool (LootTables.GenerateRandomLoot): a departure.
// The tables and the rolls are pure, and answer bare items: carryFoeFinds mints them as loot.js mints its own.
import { MOBILE_TYPES as M } from '../../characters/mobile/mobileTypes.js';
import { DWARVEN_DRAGON_ID } from '../../characters/dwarvenDragonId.js';
import { isClassEnemyId } from '../../characters/enemy/enemyBasics.js';
import { EXPANSION_KINDS as X } from '../foeLoreNames.js';
import { mixIngredientOf } from '../../net/mixLaw.js';
import { drawHerb } from '../../net/commonDraws.js';
import { plantGroupFor, PLANT_GROUPS } from '../../net/professionLaw.js';
import { PROVINCE_REGION_NAMES, REGION_NAMES, theatreOfRegion } from '../../formats/mapsTables.js';
import { herbTableAt } from '../../net/nodeLaw.js';
import { REGIONAL_DEFAULTS } from '../../net/regionalNodes.js';
import { GROUP_TEMPLATE_INDICES } from '../item/itemTemplatesData.js';
import { setItemFields, mintCondition } from '../item/itemTemplates.js';
import { mintCasterPotions } from './casterPotions.js';

/**
 * Where a room's containers lie: a climate and a region. @typedef {{ climate: number | null, region: number | null }} LootWhere
 * The ground a body or a pile lies on, as the loot reads it: the herbs its herb table draws (nodeLaw.js herbTableAt),
 * none where nothing grows or the ground is unread, and its region, null off every region.
 * @typedef {{ herbs: ReadonlyArray<{ herb: number, tier: number, weight: number }> | null, region: number | null }} LootGround
 */

/** A part's chance on a body, in 100, by its rarity: its tier, 1 Common to 5 Fabled. */
export const PART_CHANCE_BY_TIER = Object.freeze([40, 25, 15, 10, 5]);
/** A boss carries its parts twice as often, at most this. */
export const BOSS_PART_MOST = 50;
/** The bosses. */
export const FOE_BOSSES = Object.freeze(new Set([M.OrcWarlord, M.VampireAncient, M.DaedraLord, M.AncientLich, X.VengefulKingLysandus, DWARVEN_DRAGON_ID]));

/** The parts, by item template. */
const P = Object.freeze({
  ratMeat: 728,
  crabMeat: 721,
  smallTooth: 58,
  mediumTooth: 57,
  bigTooth: 56,
  ivory: 76,
  iron: 71,
  lodestone: 68,
  ichor: 64,
  orcBlood: 61,
  daedraHeart: 53,
  gryphonFeather: 52,
  giantBlood: 50,
  mummyWrappings: 49,
  scorpionStinger: 47,
  lichDust: 45,
  gorgonSnake: 44,
  snakeVenom: 43,
  trollBlood: 42,
  spiderVenom: 41,
  ghoulTongue: 40,
  ectoplasm: 39,
  wraithEssence: 38,
  nymphHair: 36,
  fairyDragonScales: 35,
  wereboarTusk: 34,
  werewolfBlood: 33,
  bonemeal: 720,
  daedraSkin: 722,
  dreughWax: 723,
  fireSalts: 724,
  frostSalts: 725,
  voidSalts: 726,
  gravedust: 727,
  scampSkin: 729,
  scrapMetal: 730,
  vampireDust: 731,
  gravetar: 734,
});

/** @param {number[]} templates */
const parts = (...templates) => Object.freeze(templates);
/** Each foe's own parts, by its kind. A kind not here carries none: people, and the Spriggan. */
export const FOE_PARTS = Object.freeze(
  new Map([
    [M.Rat, parts(P.ratMeat)],
    [M.Imp, parts(P.daedraHeart)],
    [M.GiantBat, parts(P.smallTooth)],
    [M.GrizzlyBear, parts(P.bigTooth)],
    [M.SabertoothTiger, parts(P.bigTooth)],
    [M.Spider, parts(P.spiderVenom)],
    [M.Orc, parts(P.orcBlood)],
    [M.Centaur, parts(P.nymphHair)],
    [M.Werewolf, parts(P.werewolfBlood)],
    [M.Nymph, parts(P.nymphHair)],
    [M.Slaughterfish, parts(P.smallTooth)],
    [M.OrcSergeant, parts(P.orcBlood)],
    [M.Harpy, parts(P.gryphonFeather)],
    [M.Wereboar, parts(P.wereboarTusk)],
    [M.SkeletalWarrior, parts(P.bonemeal, P.gravetar)],
    [M.Giant, parts(P.giantBlood)],
    [M.Zombie, parts(P.gravedust, P.ghoulTongue)],
    [M.Ghost, parts(P.ectoplasm)],
    [M.Mummy, parts(P.mummyWrappings, P.gravedust)],
    [M.GiantScorpion, parts(P.scorpionStinger)],
    [M.OrcShaman, parts(P.orcBlood)],
    [M.Gargoyle, parts(P.lodestone)],
    [M.Wraith, parts(P.wraithEssence)],
    [M.OrcWarlord, parts(P.orcBlood)],
    [M.FrostDaedra, parts(P.frostSalts, P.daedraHeart)],
    [M.FireDaedra, parts(P.fireSalts, P.daedraHeart)],
    [M.Daedroth, parts(P.daedraSkin, P.daedraHeart)],
    [M.Vampire, parts(P.vampireDust)],
    [M.DaedraSeducer, parts(P.voidSalts, P.daedraHeart)],
    [M.VampireAncient, parts(P.vampireDust)],
    [M.DaedraLord, parts(P.daedraHeart, P.voidSalts)],
    [M.Lich, parts(P.lichDust, P.ectoplasm)],
    [M.AncientLich, parts(P.lichDust, P.ectoplasm)],
    [M.Dragonling, parts(P.fairyDragonScales)],
    [M.Dragonling_Alternate, parts(P.fairyDragonScales)],
    [M.FireAtronach, parts(P.fireSalts)],
    [M.IronAtronach, parts(P.iron)],
    [M.FleshAtronach, parts(P.ichor)],
    [M.IceAtronach, parts(P.frostSalts)],
    [M.Dreugh, parts(P.dreughWax)],
    [M.Lamia, parts(P.snakeVenom)],
    [X.Homunculus, parts(P.daedraHeart)],
    [X.Bat, parts(P.smallTooth)],
    [X.Medusa, parts(P.gorgonSnake)],
    [X.Wolf, parts(P.mediumTooth)],
    [X.SnowWolf, parts(P.mediumTooth)],
    [X.HellHound, parts(P.fireSalts)],
    [X.Grotesque, parts(P.lodestone)],
    [X.SkeletalSoldier, parts(P.bonemeal, P.gravetar)],
    [X.Dog, parts(P.mediumTooth)],
    [X.Nymph, parts(P.nymphHair)],
    [X.Minotaur, parts(P.ivory)],
    [X.IronGolem, parts(P.iron)],
    [X.BloodSpider, parts(P.spiderVenom)],
    [X.Troll, parts(P.trollBlood)],
    [X.GloomWraith, parts(P.wraithEssence)],
    [X.FadedGhost, parts(P.ectoplasm)],
    [X.VengefulKingLysandus, parts(P.ectoplasm, P.wraithEssence)],
    [X.FireDaemon, parts(P.fireSalts, P.daedraHeart)],
    [X.Ghoul, parts(P.ghoulTongue)],
    [X.Boar, parts(P.mediumTooth)],
    [X.LandDreugh, parts(P.dreughWax)],
    [X.MountainLion, parts(P.bigTooth)],
    [X.Mudcrab, parts(P.crabMeat)],
    [X.Ogre, parts(P.bigTooth)],
    [X.WillOWisp, parts(P.ectoplasm)],
    [X.IceGolem, parts(P.frostSalts)],
    [X.DremoraChurl, parts(P.daedraHeart)],
    [X.StoneGolem, parts(P.lodestone)],
    [X.DireGhoul, parts(P.ghoulTongue)],
    [X.Scamp, parts(P.scampSkin)],
    [X.CenturionSphere, parts(P.scrapMetal)],
    [X.SteamCenturion, parts(P.scrapMetal)],
    [X.NecromancerAcolyte, parts(P.bonemeal)],
    [X.NecromancerGlaivier, parts(P.bonemeal)],
    [X.NecromancerAssassin, parts(P.bonemeal)],
    [DWARVEN_DRAGON_ID, parts(P.scrapMetal)],
  ]),
);

/** Skyrim's theatre: Gravetar is found on its ground alone. */
const SKYRIM = PROVINCE_REGION_NAMES.indexOf('Skyrim') + 1;
/** The parts a body gives on one province's ground alone, by its theatre. */
const PART_LANDS = /** @type {Map<number, number>} */ (new Map([[P.gravetar, SKYRIM]]));

/** A herb's chance on a body, in 100: a spirit of the wild's, the folk of the wild's, and other people's. */
export const HERB_CHANCE = Object.freeze({ spirit: 25, wild: 10, people: 2 });
const SPIRITS = /** @type {Set<number>} */ (new Set([M.Spriggan, M.Nymph, X.Nymph, X.WillOWisp]));
const WILD_FOLK = /** @type {Set<number>} */ (new Set([M.Healer, M.Ranger, X.Druid, X.RogueDruid, X.WitchDefender, M.OrcShaman, M.Centaur, X.LizardMan, X.LizardWarrior]));
/** The people who are no class: Orcs and Goblins. */
const FOLK = /** @type {Set<number>} */ (new Set([M.Orc, M.OrcSergeant, M.OrcWarlord, X.Goblin]));

/** The chance in 100 that a body of `mobileType` carries a herb. Beasts, the dead, Daedra and constructs: none. @param {number} mobileType */
export function foeHerbChance(mobileType) {
  if (SPIRITS.has(mobileType)) return HERB_CHANCE.spirit;
  if (WILD_FOLK.has(mobileType)) return HERB_CHANCE.wild;
  return FOLK.has(mobileType) || isClassEnemyId(mobileType) ? HERB_CHANCE.people : 0;
}

/** The chance in 100 a body of `mobileType` carries `template`: its rarity's, a boss's twice that to BOSS_PART_MOST.
 *  @param {number} template @param {number} mobileType */
export function partChance(template, mobileType) {
  const chance = PART_CHANCE_BY_TIER[(mixIngredientOf(template)?.tier ?? 0) - 1] ?? 0;
  return FOE_BOSSES.has(mobileType) ? Math.min(BOSS_PART_MOST, chance * 2) : chance;
}

/** Whether `template` may be found on the ground of `region`: a part bound to a province, on its ground alone.
 *  @param {number} template @param {number | null} region */
export const partFoundIn = (template, region) => !PART_LANDS.has(template) || (region !== null && theatreOfRegion(region) === PART_LANDS.get(template));

/**
 * The group a find is minted in: the first Daggerfall's tables keep its template in, else the profession rows' own
 * (profTemplates.js PROF_ITEM_GROUP), as the item law reads a template (itemLaw.js templateGroups). Read here, not
 * from the law, because the law registers itself on the wire as it loads.
 * @param {number} templateIndex
 */
export const findGroupOf = (templateIndex) =>
  Object.keys(GROUP_TEMPLATE_INDICES).find((group) => GROUP_TEMPLATE_INDICES[group].includes(templateIndex)) ?? 'UselessItems2';

/**
 * A herb as a find, bare: a Daggerfall plant in the group it is picked in on `region`'s ground, as a patch gives it,
 * and any other herb in its template's group (findGroupOf).
 * @param {number} template @param {number | null} region @returns {{ group: string, templateIndex: number }}
 */
export function herbFind(template, region) {
  const plant = plantGroupFor(template, region ?? 0);
  return { group: plant ? PLANT_GROUPS[plant] : findGroupOf(template), templateIndex: template };
}

/**
 * The loot's ground where `where` says, by the gathering `tables`: the herbs a patch there may grow, as a patch reads
 * them (on ground of no region the everywhere herbs up to Uncommon), and its region. Null where nothing says where.
 * @param {LootWhere | null} where @param {any} [tables] @returns {LootGround | null}
 */
export function lootGroundAt(where, tables = REGIONAL_DEFAULTS) {
  if (!where || !Number.isInteger(where.climate)) return null;
  const region = Number.isInteger(where.region) && /** @type {number} */ (where.region) >= 0 && /** @type {number} */ (where.region) < REGION_NAMES.length ? where.region : null;
  return { herbs: herbTableAt(/** @type {number} */ (where.climate), region, region !== null, tables), region };
}

/** The ground of the container rolling now (withLootGround), or null. @type {LootGround | null} */
let groundNow = null;

/** Runs `roll` with `ground` as the ground of the container it rolls, and answers what it answers.
 *  @template T @param {LootGround | null} ground @param {() => T} roll @returns {T} */
export function withLootGround(ground, roll) {
  const was = groundNow;
  groundNow = ground;
  try {
    return roll();
  } finally {
    groundNow = was;
  }
}

/** The ground of the container rolling now, or null outside a room's roll. */
export const lootGroundNow = () => groundNow;

/**
 * One herb of `ground`'s table, drawn by its rarity and weight on one die, bare; null where nothing grows there. Out
 * of season too: a carried herb was picked before.
 * @param {LootGround | null} ground @param {() => number} rolls
 */
export function groundHerb(ground, rolls) {
  const u = rolls();
  const drawn = ground?.herbs ? drawHerb(ground.herbs, u) : null;
  return drawn ? herbFind(drawn.herb, ground?.region ?? null) : null;
}

/**
 * The finds a body of `mobileType` carries of its own, bare: each of its kind's parts on its own die, then a herb of
 * its ground at its kind's chance, on a die of its own and one for the draw. Every die rolls, whatever it finds.
 * @param {number} mobileType @param {LootGround | null} ground @param {() => number} rolls
 * @returns {Array<{ group: string, templateIndex: number }>}
 */
export function rollFoeFinds(mobileType, ground, rolls) {
  const finds = [];
  const region = ground?.region ?? null;
  for (const template of FOE_PARTS.get(mobileType) ?? []) {
    const found = rolls() * 100 < partChance(template, mobileType);
    if (found && partFoundIn(template, region)) finds.push({ group: findGroupOf(template), templateIndex: template });
  }
  const chance = foeHerbChance(mobileType);
  if (chance > 0) {
    const carried = rolls() * 100 < chance;
    const herb = groundHerb(ground, rolls);
    if (carried && herb) finds.push(herb);
  }
  return finds;
}

/**
 * A body's own finds, after its loot key's rolls and its cap (hostCombat.js spawnEnemyLoot): its parts, its herb and a
 * caster's potions (casterPotions.js). The cap grows by what they add, so it never takes a find, and a player's bonus
 * has the room it had. Answers the items added.
 * @param {{ items: any[], lootCap?: number, level?: number, eliteFoe?: unknown, champion?: unknown }} entity
 * @param {number} mobileType @param {LootGround | null} ground @param {() => number} rolls
 */
export function carryFoeFinds(entity, mobileType, ground, rolls) {
  const items = rollFoeFinds(mobileType, ground, rolls).map((find) => mintCondition(setItemFields(find)));
  items.push(...mintCasterPotions(mobileType, entity, rolls));
  entity.items.push(...items);
  if (Number.isInteger(entity.lootCap)) entity.lootCap = /** @type {number} */ (entity.lootCap) + items.length;
  return items;
}
