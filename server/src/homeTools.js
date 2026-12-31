// @ts-check
// The gathering tools a character has equipped, as its home reads them from the save it holds. A home signs what they give
// (homeSpawns.js), so a tool the item law refuses gives nothing here, whatever its page says of it.
import { isGatheringSlot } from '../../src/characters/gatheringSlots.js';
import { NO_GIFTS, toolGiftsOf, toolInSlot } from '../../src/net/toolGifts.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';

/** The equipped tools of a save, by their slots. @param {any} save @returns {Map<number, any>} */
export function toolsWorn(save) {
  const items = Array.isArray(save?.items) ? save.items : [];
  const worn = new Map();
  for (const item of items) {
    const slot = item?.equipSlot;
    if (isGatheringSlot(slot) && toolInSlot(item, slot) && !worn.has(slot)) worn.set(slot, item);
  }
  return worn;
}

/** What the tool equipped in `slot` gives, by the save home `home` holds. @param {any} home @param {number} slot */
export function homeToolGifts(home, slot) {
  const tool = home.held ? home._sheetOf(home.held).tools?.get(slot) : null;
  return tool && itemFindings(tool).length === 0 ? toolGiftsOf(tool) : NO_GIFTS;
}
