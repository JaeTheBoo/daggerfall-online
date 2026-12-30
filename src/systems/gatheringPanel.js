// @ts-check
// The Gathering group as a pack window shows it: each slot's tool, the tools of the pack that fit it, and the kit that
// would repair it. Both pack windows draw it and hand its presses to their own equip, take-off and use.
import { GATHERING_SLOTS, gatheringSlotOf, isGatheringTool } from '../characters/gatheringSlots.js';
import { toolLasts } from '../net/toolGifts.js';
import { REPAIR_KIT_TEMPLATE } from '../net/recipeLaw.js';
import { equippedTool } from './gatheringGear.js';

/**
 * @typedef {{ name: string, slot: number, takes: readonly number[], tool: any, choices: any[], needsRepair: boolean,
 *   kit: any }} GatheringSlotView a slot: its tool or null, the pack's tools for it with the equipped one first, whether
 *   the tool is one a repair helps, and the kit that would make it
 */

/** The pack's tools for `slot`, the equipped one first. @param {any[]} items @param {number} slot @param {any} tool */
function choicesFor(items, slot, tool) {
  const others = items.filter(
    (item) => item !== tool && isGatheringTool(item) && gatheringSlotOf(item.templateIndex) === slot,
  );
  return tool ? [tool, ...others] : others;
}

/** The Repair Kit of the pack a tool is worth: the cheapest, for any kit makes a tool whole. @param {any[]} items */
function kitForTools(items) {
  const kits = items.filter((item) => item?.templateIndex === REPAIR_KIT_TEMPLATE);
  return kits.sort((a, b) => (a.value ?? 0) - (b.value ?? 0))[0] ?? null;
}

/** The five slots of `entity`, whose pack is `items`. @param {any} entity @param {any[]} items @returns {GatheringSlotView[]} */
export function gatheringSlotViews(entity, items) {
  return GATHERING_SLOTS.map(({ name, slot, takes }) => {
    const tool = equippedTool(entity, slot);
    const needsRepair = toolLasts(tool) && tool.currentCondition < tool.maxCondition;
    return {
      name,
      slot,
      takes,
      tool,
      choices: choicesFor(items, slot, tool),
      needsRepair,
      kit: needsRepair ? kitForTools(items) : null,
    };
  });
}

/** The tool the pack's one Tools socket shows: the equipped one with the least of its uses left, or null.
 *  @param {GatheringSlotView[]} views */
export function shelfTool(views) {
  const share = (/** @type {any} */ tool) => (tool.currentCondition ?? 0) / Math.max(1, tool.maxCondition ?? 1);
  const tools = views.map(({ tool }) => tool).filter(Boolean);
  return tools.sort((a, b) => share(a) - share(b))[0] ?? null;
}

/** Whether a character carries a gathering tool, equipped or not. @param {any[]} items */
export const carriesTools = (items) => items.some(isGatheringTool);
