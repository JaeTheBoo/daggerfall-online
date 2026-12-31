// @ts-check
// Gathering tools as loot: now and then a door of loot adds one, at least Magic, beside what it rolled. It is the door's
// last draw, and there is no draw at all while tools' affixes are closed (src/net/newAffixSwitch.js), so nothing else a
// seed gives moves. The tool is any of the six, each as likely, and its rarity follows its source as every piece's does.
import { GATHERING_TOOL } from '../../characters/gatheringSlots.js';
import { toolAffixesOpen } from '../../net/newAffixSwitch.js';
import { applyRarity, lootRarityOn, rarityChances, rarityTierAt, registerUniqueFind } from './lootRarity.js';

const TOOLS = Object.freeze(Object.values(GATHERING_TOOL));

/** The chance that a door of loot has a tool, per mille: `base` and `perTier` for each tier of the source, to `cap`,
 *  before what the kind of source and the finder's Luck make of it. */
export const TOOL_FIND_WEIGHTS = Object.freeze({ base: 5, perTier: 0.5, cap: 15 });

/**
 * One found tool: which it is, its rarity, then its affixes.
 * @param {(templateIndex: number) => any} createTool the plain tool of a template
 * @param {() => number} rolls @param {any} source the door's source, with its luck and its magic find
 * @returns {any[]} the tool alone, or nothing where none could be made
 */
export function mintToolFind(createTool, rolls, source) {
  const tool = createTool(TOOLS[Math.floor(rolls() * TOOLS.length)]);
  if (!tool) return [];
  const terms = { ...source, luck: (source.luck ?? 50) + (source.magicFind ?? 0) };
  // a roll under the source's own Magic threshold, so that a found tool is never plain and keeps the ladder's shares
  const { magic } = rarityChances(terms);
  const rarity = rarityTierAt(terms, rolls() * magic);
  return [applyRarity(tool, rarity === 'common' ? 'magic' : rarity, rolls)];
}

/** Puts the tools among what the doors of loot add. @param {(templateIndex: number) => any} createTool the plain tool of a template */
export function registerToolFind(createTool) {
  registerUniqueFind({
    id: 'gatheringTool',
    minTier: 0,
    final: true,
    weights: TOOL_FIND_WEIGHTS,
    open: () => lootRarityOn() && toolAffixesOpen(),
    mint: (/** @type {() => number} */ rolls, /** @type {any} */ source) => mintToolFind(createTool, rolls, source),
  });
}
