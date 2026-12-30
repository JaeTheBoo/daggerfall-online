// @ts-check
// The words of the five gathering slots and of the tools in them, for both pack windows.
import { toolLasts, toolWorks } from '../net/toolGifts.js';
import { itemLongName } from './item/itemInfo.js';
import { templateByIndex } from './item/itemTemplates.js';
import { tierLabel } from './loot/lootRarity.js';
import { getLocalizedItemName, t } from './textManager.js';

/** Each slot's name and what its tools work, by the slot's name in the equip table.
 *  @type {Readonly<Record<string, { name: () => string, work: () => string }>>} */
const SLOT_WORDS = Object.freeze({
  GatheringAxe: {
    name: () => t('gather.slot.axe', 'Axe'),
    work: () => t('gather.slot.axe.work', 'trees, with Amber Trees'),
  },
  GatheringPick: {
    name: () => t('gather.slot.pick', 'Pick'),
    work: () => t('gather.slot.pick.work', 'ore, stone and gem veins'),
  },
  GatheringHerbs: {
    name: () => t('gather.slot.herbs', 'Herbs'),
    work: () => t('gather.slot.herbs.work', 'herbs and other plants'),
  },
  GatheringNet: { name: () => t('gather.slot.net', 'Net'), work: () => t('gather.slot.net.work', 'fish') },
  GatheringKnife: {
    name: () => t('gather.slot.knife', 'Knife'),
    work: () => t('gather.slot.knife.work', 'hides and body parts'),
  },
});

/** A slot's name. @param {string} name */
export const gatheringSlotName = (name) => SLOT_WORDS[name].name();
/** What a slot's tools work: "herbs and other plants". @param {string} name */
const slotWork = (name) => SLOT_WORDS[name].work();

const toolName = (/** @type {number} */ template) => getLocalizedItemName(template, templateByIndex(template)?.name);
/** What an empty slot takes and what for. @param {{ name: string, takes: readonly number[] }} slot */
export function slotTakesText({ name, takes }) {
  const [tool, other] = takes.map(toolName);
  const work = slotWork(name);
  return takes.length > 1
    ? t('gather.slot.takesEither', 'Takes a {tool} or a {other}. For: {work}.', { tool, other, work })
    : t('gather.slot.takes', 'Takes a {tool}. For: {work}.', { tool, work });
}

/** What a tool with affixes says as its last use is spent: it stays, and gives nothing until its repair. @param {any} tool */
export const toolWornOutText = (tool) =>
  t('gather.tool.wornOut', 'Your {tool} is worn out. It gives nothing until it is repaired.', {
    tool: itemLongName(tool),
  });

/** A tool's uses: "41 of 50 uses left", or that it is worn out. @param {any} tool */
export function toolUsesText(tool) {
  if (!toolWorks(tool)) return t('gather.tool.spent', 'Worn out. It gives nothing until it is repaired.');
  return t('gather.tool.uses', '{left} of {most} uses left', { left: tool.currentCondition, most: tool.maxCondition });
}

/** A tool's rarity and its uses: "Magic. 41 of 50 uses left". @param {any} tool */
export const toolStateText = (tool) =>
  toolLasts(tool)
    ? t('gather.tool.state', '{rarity}. {uses}', { rarity: tierLabel(tool), uses: toolUsesText(tool) })
    : toolUsesText(tool);

/** What the pack's Tools socket says: "Gathering tools: 3 of 5 slots filled". @param {readonly { tool: any }[]} views */
export const gatheringCountText = (views) =>
  t('gather.shelf.count', 'Gathering tools: {filled} of {slots} slots filled', {
    filled: views.filter(({ tool }) => tool).length,
    slots: views.length,
  });

/** The tool whose picture stands for an empty slot. @param {{ takes: readonly number[] }} slot */
export const slotPictureItem = ({ takes }) => ({
  group: 'UselessItems2',
  templateIndex: takes[0],
});
