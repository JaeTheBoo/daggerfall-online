// @ts-check
// The classic pack's way to the five gathering slots: a small word in the paper doll's corner, and two lists in
// DFU's own list picker. The doll and the accessory buttons reach no gathering slot, so without this door an equipped
// tool could never come off again.
import { gatheringSlotViews, carriesTools } from '../../systems/gatheringPanel.js';
import { gatheringSlotName } from '../../systems/gatheringWords.js';
import { conditionPercentage, templateByIndex } from '../../systems/item/itemTemplates.js';
import { itemLongName } from '../../systems/item/itemInfo.js';
import { tierLabel } from '../../systems/loot/lootRarity.js';
import { getLocalizedItemName, t } from '../../systems/textManager.js';
import { listPickerArtLoaded, ListPickerWindow } from '../listPicker.js';
import { shadowText } from './nativePanel.js';

/** The door's box on the 320x200 panel: the paper doll's upper left corner, where the figure and its numbers are not. */
const DOOR = Object.freeze({ x: 49, y: 13, width: 48, height: 12 });
/** The space between the door's edge and its word. */
const DOOR_PAD = 3;

/**
 * What the pickers ask of the pack window.
 * @typedef {object} ClassicPack
 * @property {any} entity @property {() => any[]} items the character's pack
 * @property {(picker: any) => void} push puts a list over the pack
 * @property {(tool: any) => void} equip @property {(slot: number) => void} takeOff
 * @property {(kit: any, tool: any) => void} repair @property {(tool: any) => void} look opens the tool's description
 */

/** Whether the door stands: the character carries a tool, and the list picker's art is there to open.
 *  @param {any[]} items */
const doorStands = (items) => listPickerArtLoaded() && carriesTools(items);

/** Whether a press at this point of the panel is on a door that stands.
 *  @param {any[]} items @param {number} x @param {number} y */
export const onGatheringDoor = (items, x, y) =>
  x >= DOOR.x && x < DOOR.x + DOOR.width && y >= DOOR.y && y < DOOR.y + DOOR.height && doorStands(items);

/** Draws the door's word. @param {any} renderer @param {any} font @param {any} metrics @param {any[]} items */
export function drawGatheringDoor(renderer, font, metrics, items) {
  if (!doorStands(items)) return;
  shadowText(renderer, font, t('gather.shelf', 'Tools'), metrics, DOOR.x + DOOR_PAD, DOOR.y + DOOR_PAD);
}

/** A tool in one short row, for a picker row holds about 27 letters: "Magic Pick-Axe 82%". @param {any} tool */
function toolRowText(tool) {
  const name = getLocalizedItemName(tool.templateIndex, templateByIndex(tool.templateIndex)?.name);
  return [tierLabel(tool), name, `${conditionPercentage(tool)}%`].filter(Boolean).join(' ');
}

/** Opens the list of the five slots; a slot picked opens its own list. @param {ClassicPack} pack */
export function openGatheringPicker(pack) {
  const views = gatheringSlotViews(pack.entity, pack.items());
  const rows = views.map(({ name, tool }) =>
    t('gather.slot.row', '{slot}: {tool}', {
      slot: gatheringSlotName(name),
      tool: tool ? toolRowText(tool) : t('gather.slot.empty', 'Empty'),
    }),
  );
  pack.push(
    new ListPickerWindow({
      items: rows,
      backdrop: 'none',
      onPick: (/** @type {number} */ index) => openSlotPicker(pack, views[index]),
    }),
  );
}

/** Opens one slot's list: what its tool can have done to it, then the pack's other tools for it, each equipped by its press.
 *  @param {ClassicPack} pack @param {import('../../systems/gatheringPanel.js').GatheringSlotView} view */
function openSlotPicker(pack, { slot, tool, choices, kit }) {
  /** @type {{ text: string, press: () => void }[]} */
  const rows = [];
  if (tool) {
    rows.push(
      { text: t('gather.tool.look', 'Look at it'), press: () => pack.look(tool) },
      { text: t('gather.tool.takeOff', 'Take it off'), press: () => pack.takeOff(slot) },
    );
  }
  if (kit) {
    const text = t('gather.tool.repairByKit', 'Repair: {kit}', { kit: itemLongName(kit) });
    rows.push({ text, press: () => pack.repair(kit, tool) });
  }
  for (const choice of choices) {
    if (choice !== tool) rows.push({ text: toolRowText(choice), press: () => pack.equip(choice) });
  }
  if (!rows.length) {
    const text = t('gather.slot.none', 'You carry no tool for this slot.');
    rows.push({ text, press: () => openGatheringPicker(pack) });
  }
  pack.push(
    new ListPickerWindow({
      items: rows.map(({ text }) => text),
      backdrop: 'none',
      onPick: (/** @type {number} */ index) => rows[index].press(),
    }),
  );
}
