// @ts-check
// The gathering tools a character has equipped, for its own page: which one works a kind of node, what it gives the act,
// and the word its home signs for the harvest (net/realm/toolWord.js). The home reads the character's save, so a change
// of tools is saved at once, and the next harvest's word is on the new one.
import { GATHERING_SLOTS } from '../characters/gatheringSlots.js';
import { giftShare, toolGiftsOf, slotOfNode, toolInSlot } from '../net/toolGifts.js';
import { addEquipChangeListener, equipTableOf } from './equip.js';
import { toolWordFor } from './spawnHome.js';

/** The tool a character has equipped in a gathering slot, or null. @param {any} entity @param {number} slot */
export const equippedTool = (entity, slot) => (entity ? toolInSlot(equipTableOf(entity)[slot], slot) : null);

/** The tool equipped for a node of `kind`, or null. @param {any} entity @param {string} kind */
export function toolForNode(entity, kind) {
  const slot = slotOfNode(kind);
  return slot === null ? null : equippedTool(entity, slot);
}

/** What the tool equipped for a node of `kind` gives. @param {any} entity @param {string} kind */
export const giftsForNode = (entity, kind) => toolGiftsOf(toolForNode(entity, kind));

/** What the tool equipped for a node of `kind` gives of Rare spawns, as a share. The page stands by it what no roll of the
 *  home's holds: the schools a net fishes, and the animals the wild sends a knife. @param {any} entity @param {string} kind */
export const rareSpawnShare = (entity, kind) => giftShare(giftsForNode(entity, kind), 'toolSpawns');

/** The home's word on the tool equipped for a node of `kind`, or null where it has none to give.
 *  @param {any} entity @param {string} kind @param {number} now the shared clock's milliseconds @returns {Promise<string | null>} */
export async function toolWordAt(entity, kind, now) {
  const slot = slotOfNode(kind);
  return slot === null ? null : toolWordFor(slot, equippedTool(entity, slot), now);
}

/** The equipped tools as one key, which any change of them changes. @param {any} entity */
const toolsKey = (entity) =>
  JSON.stringify(
    GATHERING_SLOTS.map(({ slot }) => {
      const tool = equippedTool(entity, slot);
      return tool && [tool.uid ?? null, tool.templateIndex, tool.affixes ?? null];
    }),
  );

/** Calls `changed` whenever `entity` equips another gathering tool or takes one off.
 *  @param {any} entity @param {() => void} changed */
export function onToolsChanged(entity, changed) {
  let known = toolsKey(entity);
  addEquipChangeListener((/** @type {any} */ who) => {
    if (who !== entity) return;
    const key = toolsKey(entity);
    if (key === known) return;
    known = key;
    changed();
  });
}
