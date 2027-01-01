// @ts-check
// The five gathering slots of the enhanced pack: a row of sockets under the accessories, a socket for each kind of tool.
// A tool in its slot is a worn piece as a ring is. A slot with no tool shows a dim picture of what it takes, and a press
// on it lists the pack's tools for it (gatheringWindow.js).
import { gatheringSlotName, slotPictureItem, slotTakesText } from '../../systems/gatheringWords.js';
import { itemLongName } from '../../systems/item/itemInfo.js';
import { t } from '../../systems/textManager.js';
import { element } from '../domElement.js';
import { toolPicture } from './toolPicture.js';

/** @typedef {import('../../systems/gatheringPanel.js').GatheringSlotView} GatheringSlotView */

/** The side of the square an empty slot's picture is fitted to (CSS pixels). */
const EMPTY_PICTURE = 40;

/** What the row asks of the pack: `socketOf` a worn tool's socket, `choose` opens a slot's list, `wake` draws the pack
 *  again when a picture lands.
 * @typedef {{ socketOf: (tool: any, name: string) => HTMLElement, choose: (slot: number) => void, wake: () => void }} ShelfPack */

/** A slot with no tool in it. @param {GatheringSlotView} view @param {ShelfPack} pack */
function emptySocket(view, { choose, wake }) {
  const socket = element('button', 'wornsock wornempty');
  socket.type = 'button';
  socket.title = slotTakesText(view);
  socket.setAttribute(
    'aria-label',
    t('gather.slot.choose', '{slot} slot: choose a tool', { slot: gatheringSlotName(view.name) }),
  );
  socket.append(toolPicture(slotPictureItem(view), EMPTY_PICTURE, wake));
  socket.onclick = (event) => {
    event?.stopPropagation?.();
    choose(view.slot);
  };
  return socket;
}

/** The row, a labelled socket for each slot of `views`. @param {readonly GatheringSlotView[]} views @param {ShelfPack} pack */
export function gatheringShelf(views, pack) {
  const shelf = element('div', 'wornshelf toolshelf');
  for (const view of views) {
    const name = gatheringSlotName(view.name);
    const place = element('div', 'shelfpair shelfone');
    place.append(view.tool ? pack.socketOf(view.tool, name) : emptySocket(view, pack));
    const group = element('div', 'shelfgrp');
    group.append(place, element('span', 'shelflabel', name));
    shelf.append(group);
  }
  return shelf;
}

/** The Repair press on an equipped tool's card, or null for a tool no repair helps. Shut without a kit, it says what
 *  makes the tool whole. @param {GatheringSlotView | undefined} view @param {(kit: any, tool: any) => void} repair */
export function toolRepairButton(view, repair) {
  if (!view?.needsRepair) return null;
  const { tool, kit } = view;
  const button = element('button', 'act', t('gather.tool.repair', 'Repair'));
  button.type = 'button';
  button.disabled = !kit;
  button.title = kit
    ? t('gather.tool.repairWith', 'Uses your {kit}', { kit: itemLongName(kit) })
    : t('gather.tool.noKit', 'A Repair Kit makes it whole, or a smith does.');
  button.onclick = () => repair(kit, tool);
  return button;
}
