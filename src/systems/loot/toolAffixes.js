// @ts-check
// The affixes of the gathering tools: their values, which tool holds each, how each reads, how often it rolls, and the
// named Legendary tools. A tool gives them from its own equipment slot alone (src/characters/gatheringSlots.js). What they
// do is in the node laws, the account service's harvest and the gathering acts. The loot ladder (lootRarity.js) lays these
// beside its older kinds, so this file never imports it.
import { GATHERING_TOOL, isGatheringTool } from '../../characters/gatheringSlots.js';
import { UNKNOWN_GEM_TYPES } from '../../net/gemVeins.js';
import { t } from '../textManager.js';
import { affixBands } from './affixShape.js';

/** @typedef {import('./affixShape.js').AffixLine} AffixLine */

/** The item group of every gathering tool. */
export const TOOL_GEAR = Object.freeze(['UselessItems2']);

const isPickAxe = (/** @type {any} */ item) => item?.templateIndex === GATHERING_TOOL.PickAxe;
const isNotPickAxe = (/** @type {any} */ item) => !isPickAxe(item);
/** @param {...number} templates @returns {(item: any) => boolean} */
const oneOf =
  (...templates) =>
  (item) =>
    templates.includes(item?.templateIndex);

/** The values each kind rolls at each rarity: per cent, but metres for Keen Eye. */
export const TOOL_RANGES = Object.freeze({
  toolYield: affixBands([3, 6], [6, 12], [12, 20]),
  toolFinds: affixBands([5, 10], [10, 20], [20, 35]),
  toolGatherer: affixBands([8, 12], [12, 20], [20, 30]),
  toolSpawns: affixBands([5, 10], [10, 20], [20, 35]),
  steadyHand: affixBands([10, 15], [15, 25], [25, 40]),
  quickWork: affixBands([5, 10], [10, 20], [20, 30]),
  longWear: affixBands([25, 25], [50, 50], [100, 100]),
  keenEye: affixBands([50, 50], [100, 100], [150, 150]),
  oreYield: affixBands([3, 6], [6, 12], [12, 20]),
  deepVeins: affixBands([10, 15], [15, 25], [25, 40]),
  gemYield: affixBands([8, 15], [15, 25], [25, 40]),
  gemQuality: affixBands([5, 10], [10, 20], [20, 35]),
  unknownGemFind: affixBands([10, 15], [15, 30], [30, 50]),
  gemTypeFind: affixBands([10, 20], [20, 40], [40, 60]),
  regrowth: affixBands([3, 5], [5, 8], [8, 12]),
  shoal: affixBands([20, 30], [30, 50], [50, 80]),
  butchersCut: affixBands([10, 20], [20, 40], [40, 60]),
});

/** What a gem's Good affix gives for the kinds whose Rare range is one number, which has no lower half to take.
 *  @type {Readonly<Record<string, readonly [number, number]>>} */
export const TOOL_GOOD_RANGES = Object.freeze({ longWear: [35, 35], keenEye: [75, 75] });

/** Gold for each point of a kind, so that a Rare one is worth about what a piece of gear's special affix is. */
export const TOOL_WORTH = Object.freeze({
  toolYield: 45,
  toolFinds: 27,
  toolGatherer: 25,
  toolSpawns: 27,
  steadyHand: 20,
  quickWork: 27,
  longWear: 8,
  keenEye: 4,
  oreYield: 45,
  deepVeins: 20,
  gemYield: 20,
  gemQuality: 27,
  unknownGemFind: 18,
  gemTypeFind: 13,
  regrowth: 60,
  shoal: 10,
  butchersCut: 13,
});

/** The affixes that make the work easier roll this much as often as the others. */
const EASE_SHARE = 0.5;
/** @type {readonly string[]} */
const EASE_KINDS = Object.freeze(['steadyHand', 'quickWork', 'longWear', 'keenEye']);
/** How likely a kind is on a found tool beside the others. @param {string} id @returns {number} */
export const toolShare = (id) => (EASE_KINDS.includes(id) ? EASE_SHARE : 1);

/** What a list of affixes calls each kind, such as the Market's search. */
export const TOOL_NAMES = Object.freeze({
  toolYield: () => t('loot.name.toolYield', 'Yield'),
  toolFinds: () => t('loot.name.toolFinds', 'Rare Finds'),
  toolGatherer: () => t('loot.name.toolGatherer', 'Gatherer (tool)'),
  toolSpawns: () => t('loot.name.toolSpawns', 'Rare spawns'),
  steadyHand: () => t('loot.name.steadyHand', 'Steady Hand'),
  quickWork: () => t('loot.name.quickWork', 'Quick Work'),
  longWear: () => t('loot.name.longWear', 'Long Wear'),
  keenEye: () => t('loot.name.keenEye', 'Keen Eye'),
  oreYield: () => t('loot.name.oreYield', 'Ore Yield'),
  deepVeins: () => t('loot.name.deepVeins', 'Deep Veins'),
  gemYield: () => t('loot.name.gemYield', 'Gem Yield'),
  gemQuality: () => t('loot.name.gemQuality', 'Gem Quality'),
  unknownGemFind: () => t('loot.name.unknownGemFind', 'Unknown Gem Find'),
  gemTypeFind: (/** @type {string} */ type) => TYPE_FIND_NAMES[type](),
  regrowth: () => t('loot.name.regrowth', 'Regrowth'),
  shoal: () => t('loot.name.shoal', 'Shoal'),
  butchersCut: () => t('loot.name.butchersCut', 'Butcher’s Cut'),
});
/** @type {Readonly<Record<string, () => string>>} */
const TYPE_FIND_NAMES = Object.freeze({
  weapon: () => t('loot.name.gemTypeFind.weapon', 'Weapon Gem Find'),
  technique: () => t('loot.name.gemTypeFind.technique', 'Technique Gem Find'),
  armour: () => t('loot.name.gemTypeFind.armour', 'Armour Gem Find'),
  accessory: () => t('loot.name.gemTypeFind.accessory', 'Accessory Gem Find'),
});
/** @type {Readonly<Record<string, (share: any) => string>>} */
const TYPE_FIND_WORDS = Object.freeze({
  weapon: (share) => t('loot.line.gemTypeFind.weapon', '{share}% more weapon gems among your Unknown Gems', { share }),
  technique: (share) =>
    t('loot.line.gemTypeFind.technique', '{share}% more technique gems among your Unknown Gems', { share }),
  armour: (share) => t('loot.line.gemTypeFind.armour', '{share}% more armour gems among your Unknown Gems', { share }),
  accessory: (share) =>
    t('loot.line.gemTypeFind.accessory', '{share}% more accessory gems among your Unknown Gems', { share }),
});

/**
 * A tool's affix as the ladder holds one (lootRarity.js AFFIX_KINDS). It never names the tool. `single` marks a kind of
 * which a tool has one line, whatever its param.
 * @param {(item: any) => boolean} fits the tools that hold it @param {(line: AffixLine) => string} label
 * @param {Record<string, any>} [extra]
 */
const toolKind = (fits, label, extra = {}) =>
  Object.freeze({
    slot: null,
    groups: TOOL_GEAR,
    params: null,
    word: () => '',
    label,
    fits: (/** @type {any} */ item) => isGatheringTool(item) && fits(item),
    ...extra,
  });
const everyTool = () => true;

/** Every kind of this file, as the ladder's table holds them. */
export const TOOL_KINDS = Object.freeze({
  toolYield: toolKind(isNotPickAxe, (a) => t('loot.line.toolYield', '+{share}% from every node', { share: a.value })),
  toolFinds: toolKind(isNotPickAxe, (a) =>
    t('loot.line.toolFinds', 'Rare finds are {share}% more likely', { share: a.value }),
  ),
  toolGatherer: toolKind(everyTool, (a) =>
    t('loot.line.gatherer', '{chance}% chance of one more material when you gather', { chance: a.value }),
  ),
  toolSpawns: toolKind(everyTool, (a) =>
    t('loot.line.toolSpawns', 'Rare nodes stand {share}% more often', { share: a.value }),
  ),
  steadyHand: toolKind(everyTool, (a) =>
    t('loot.line.steadyHand', '{share}% wider timing for a clean harvest', { share: a.value }),
  ),
  quickWork: toolKind(everyTool, (a) => t('loot.line.quickWork', '{share}% faster at every node', { share: a.value })),
  longWear: toolKind(everyTool, (a) => t('loot.line.longWear', '+{share}% uses before a repair', { share: a.value })),
  keenEye: toolKind(
    (item) => item?.templateIndex !== GATHERING_TOOL.SkinningKnife, // a knife has no nodes for the compass to mark
    (a) => t('loot.line.keenEye', 'The compass marks its nodes {metres} m farther away', { metres: a.value }),
  ),
  oreYield: toolKind(isPickAxe, (a) => t('loot.line.oreYield', '+{share}% ore and stone', { share: a.value })),
  deepVeins: toolKind(isPickAxe, (a) =>
    t('loot.line.deepVeins', '+{share}% ore from veins in dungeons', { share: a.value }),
  ),
  gemYield: toolKind(isPickAxe, (a) =>
    t('loot.line.gemYield', '+{share}% ordinary gems from gem veins', { share: a.value }),
  ),
  gemQuality: toolKind(isPickAxe, (a) =>
    t('loot.line.gemQuality', 'Flawless and Perfect gems are {share}% more likely', { share: a.value }),
  ),
  unknownGemFind: toolKind(isPickAxe, (a) =>
    t('loot.line.unknownGemFind', 'Unknown Gems are {share}% more likely in gem veins', { share: a.value }),
  ),
  gemTypeFind: toolKind(isPickAxe, (a) => TYPE_FIND_WORDS[a.param](a.value), {
    params: UNKNOWN_GEM_TYPES,
    single: true,
  }),
  regrowth: toolKind(oneOf(GATHERING_TOOL.WoodAxe, GATHERING_TOOL.Sickle, GATHERING_TOOL.Basket), (a) =>
    t('loot.line.regrowth', '{chance}% chance to harvest the same tree or plant again', { chance: a.value }),
  ),
  shoal: toolKind(oneOf(GATHERING_TOOL.FishingNet), (a) =>
    t('loot.line.shoal', '{chance}% chance of one more fish from a school', { chance: a.value }),
  ),
  butchersCut: toolKind(oneOf(GATHERING_TOOL.SkinningKnife), (a) =>
    t('loot.line.butchersCut', '{chance}% chance of one more Raw Meat', { chance: a.value }),
  ),
});

/** Whether an affix kind is a gathering tool's. @param {unknown} id @returns {boolean} */
export const isToolKind = (id) => typeof id === 'string' && Object.hasOwn(TOOL_KINDS, id);

// ── The named Legendary tools ────────────────────────────────────────

/** A record that says its lore and its hint in the player's language each time they are read.
 *  @param {{ id: string, name: string, template: number, affixes: AffixLine[], lore: () => string }} record */
const toolRecord = ({ id, name, template, affixes, lore }) =>
  Object.freeze({
    id,
    name,
    group: TOOL_GEAR[0],
    templates: Object.freeze([template]),
    affixes: Object.freeze(affixes.map((affix) => Object.freeze(affix))),
    enchantment: null,
    exclusive: true,
    get hint() {
      return t('loot.tool.legend.hint', 'Said to turn up among any spoils, for whoever works the land');
    },
    get lore() {
      return lore();
    },
  });
/** One Legendary for each tool: three affixes of its own, and two more from what the tool can roll. None has a power or an
 *  enchantment, for a tool is no part of a fight. */
export const TOOL_LEGENDARIES = Object.freeze([
  toolRecord({
    id: 'yffres-leave',
    name: "Y'ffre's Leave",
    template: GATHERING_TOOL.WoodAxe,
    affixes: [
      { id: 'regrowth', value: 10 },
      { id: 'toolFinds', value: 28 },
      { id: 'longWear', value: 100 },
    ],
    lore: () => t('loot.tool.legend.yffresLeave', 'The Bosmer cut no tree without leave. This axe has it.'),
  }),
  toolRecord({
    id: 'vein-singer',
    name: 'Vein-Singer',
    template: GATHERING_TOOL.PickAxe,
    affixes: [
      { id: 'gemQuality', value: 28 },
      { id: 'unknownGemFind', value: 40 },
      { id: 'gemYield', value: 33 },
    ],
    lore: () =>
      t('loot.tool.legend.veinSinger', 'It rings before the gem shows. The miners of Wrothgar followed the note.'),
  }),
  toolRecord({
    id: 'harvests-end',
    name: "Harvest's End",
    template: GATHERING_TOOL.Sickle,
    affixes: [
      { id: 'regrowth', value: 10 },
      { id: 'toolSpawns', value: 28 },
      { id: 'toolYield', value: 16 },
    ],
    lore: () =>
      t('loot.tool.legend.harvestsEnd', 'Hung above a barn door in Daggerfall for every winter the field came back.'),
  }),
  toolRecord({
    id: 'kynareths-bounty',
    name: "Kynareth's Bounty",
    template: GATHERING_TOOL.Basket,
    affixes: [
      { id: 'toolFinds', value: 28 },
      { id: 'toolSpawns', value: 28 },
      { id: 'regrowth', value: 10 },
    ],
    lore: () =>
      t('loot.tool.legend.kynarethsBounty', 'A sister of Kynareth wove it from willow that was still growing.'),
  }),
  toolRecord({
    id: 'abecean-haul',
    name: 'The Abecean Haul',
    template: GATHERING_TOOL.FishingNet,
    affixes: [
      { id: 'shoal', value: 65 },
      { id: 'toolSpawns', value: 28 },
      { id: 'toolYield', value: 16 },
    ],
    lore: () =>
      t('loot.tool.legend.abeceanHaul', 'It fed a becalmed fleet for forty days, and no one ever found the tear.'),
  }),
  toolRecord({
    id: 'hircines-share',
    name: "Hircine's Share",
    template: GATHERING_TOOL.SkinningKnife,
    affixes: [
      { id: 'butchersCut', value: 50 },
      { id: 'toolFinds', value: 28 },
      { id: 'toolYield', value: 16 },
    ],
    lore: () =>
      t(
        'loot.tool.legend.hircinesShare',
        'The Huntsman takes the first cut. What is left is still more than most hunters bring home.',
      ),
  }),
]);
