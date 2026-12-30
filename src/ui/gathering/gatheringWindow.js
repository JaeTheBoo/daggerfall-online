// @ts-check
// The Gathering window of the enhanced pack: the five tool slots, each with its tool, its uses, its affixes and its
// repair, and a slot's own list of the pack's tools. The pack does what a press asks and this window draws it again.
import { rarityAttr, affixLabel } from '../../systems/loot/lootRarity.js';
import { gatheringSlotViews } from '../../systems/gatheringPanel.js';
import { gatheringSlotName, slotPictureItem, slotTakesText, toolStateText } from '../../systems/gatheringWords.js';
import { itemLongName } from '../../systems/item/itemInfo.js';
import { t } from '../../systems/textManager.js';
import { element } from '../domElement.js';
import { itemPicture } from '../menu/menuPicture.js';
import { openStationWindow } from '../professions/stationWindow.js';
import { fittedImg } from '../textureCanvas.js';

/** The side of the square a slot's picture is fitted to, and a list row's (CSS pixels). */
const SLOT_PICTURE = 72;
const ROW_PICTURE = 40;

/** The words of a slot's repair where the pack has no kit. */
const noKitText = () => t('gather.tool.noKit', 'A Repair Kit makes it whole, or a smith does.');

/**
 * What the window asks of the pack.
 * @typedef {object} GatheringDeps
 * @property {any} entity @property {() => any[]} items the character's pack
 * @property {(tool: any) => void} equip @property {(slot: number) => void} takeOff
 * @property {(kit: any, tool: any) => void} repair
 * @property {() => string | null} said what the pack said of the last press, or null
 * @property {Element | null} page the window it stands over
 */

/** A button of the window. @param {string} className @param {string} text @param {() => void} press */
function pressButton(className, text, press) {
  const button = element('button', className, text);
  button.type = 'button';
  button.onclick = press;
  return button;
}

/** An item's picture, or an empty box until it lands. @param {any} item @param {number} box @param {() => void} wake */
function toolPicture(item, box, wake) {
  const holder = element('span', 'gather-picture');
  const picture = itemPicture(item, { box, onReady: wake });
  if (picture) holder.append(fittedImg(picture));
  return holder;
}

/** The meter under a tool's uses. @param {any} tool */
function usesMeter(tool) {
  const meter = element('span', 'gather-meter');
  const fill = element('i');
  fill.style.width = `${Math.round((100 * tool.currentCondition) / Math.max(1, tool.maxCondition))}%`;
  meter.append(fill);
  return meter;
}

/** Marks a node with a tool's rarity, whose colour its words take. @param {HTMLElement} node @param {any} tool */
function markRarity(node, tool) {
  const rarity = rarityAttr(tool);
  if (rarity) node.dataset.rarity = rarity;
}

/** One slot's card. @param {import('../../systems/gatheringPanel.js').GatheringSlotView} view
 *  @param {{ choose: () => void, repair: () => void, wake: () => void }} presses */
function slotCard(view, { choose, repair, wake }) {
  const { name, tool } = view;
  const card = element('section', `gather-slot${tool ? '' : ' empty'}`);
  const well = pressButton('gather-well', '', choose);
  well.append(toolPicture(tool ?? slotPictureItem(view), SLOT_PICTURE, wake));
  card.append(element('h3', 'gather-slot-name', gatheringSlotName(name)), well);
  if (!tool) {
    well.setAttribute(
      'aria-label',
      t('gather.slot.choose', '{slot} slot: choose a tool', { slot: gatheringSlotName(name) }),
    );
    card.append(element('b', 'gather-tool', t('gather.slot.empty', 'Empty')));
    card.append(element('p', 'gather-note', slotTakesText(view)));
    return card;
  }
  markRarity(card, tool);
  well.setAttribute('aria-label', t('gather.slot.change', '{tool}: change it', { tool: itemLongName(tool) }));
  card.append(element('b', 'gather-tool', itemLongName(tool)), element('p', 'gather-note', toolStateText(tool)));
  card.append(usesMeter(tool));
  const lines = element('ul', 'gather-lines');
  lines.append(...(tool.affixes ?? []).map((/** @type {any} */ affix) => element('li', '', affixLabel(affix))));
  if (lines.childElementCount) card.append(lines);
  if (view.needsRepair) {
    const button = pressButton('act', t('gather.tool.repair', 'Repair'), repair);
    button.disabled = !view.kit;
    button.title = view.kit
      ? t('gather.tool.repairWith', 'Uses your {kit}', { kit: itemLongName(view.kit) })
      : noKitText();
    card.append(button);
    if (!view.kit) card.append(element('p', 'gather-note', noKitText()));
  }
  return card;
}

/** One tool of a slot's list. @param {any} tool @param {boolean} isEquipped @param {() => void} press @param {() => void} wake */
function toolRow(tool, isEquipped, press, wake) {
  const row = pressButton('gather-row', '', press);
  row.setAttribute('aria-pressed', String(isEquipped));
  markRarity(row, tool);
  const words = element('span', 'gather-row-words');
  words.append(element('b', 'gather-tool', itemLongName(tool)), element('small', '', toolStateText(tool)));
  const affixes = (tool.affixes ?? []).map(affixLabel).join(' · ');
  if (affixes) words.append(element('small', '', affixes));
  row.append(toolPicture(tool, ROW_PICTURE, wake), words);
  if (isEquipped) row.append(element('span', 'gather-row-mark', t('gather.tool.equipped', 'equipped')));
  return row;
}

/** Opens the window over the pack. @param {GatheringDeps} deps */
export function openGatheringWindow(deps) {
  const body = element('div', 'gather-body');
  /** The slot whose list is shown, or null for the five cards. @type {number | null} */
  let listed = null;
  const views = () => gatheringSlotViews(deps.entity, deps.items());

  /** Draws the window again, the focus back on the button that had it. */
  function draw() {
    const buttons = [...body.querySelectorAll('button')];
    const at = buttons.indexOf(/** @type {HTMLButtonElement} */ (document.activeElement));
    const view = views().find(({ slot }) => slot === listed);
    body.replaceChildren(...(view ? listOf(view) : cards()));
    const said = deps.said();
    if (said) body.prepend(element('p', 'gather-said', said));
    if (at >= 0) (body.querySelectorAll('button')[at] ?? body.querySelector('button'))?.focus({ preventScroll: true });
  }
  /** Does a press through the pack, then draws. @param {() => void} press */
  const after = (press) => () => {
    press();
    draw();
  };
  /** Shows a slot's list, or the five cards. @param {number | null} slot */
  function show(slot) {
    listed = slot;
    draw();
    body.querySelector('button')?.focus({ preventScroll: true });
  }

  function cards() {
    const grid = element('div', 'gather-slots');
    grid.append(
      ...views().map((view) =>
        slotCard(view, {
          choose: () => show(view.slot),
          repair: after(() => deps.repair(view.kit, view.tool)),
          wake: draw,
        }),
      ),
    );
    return [grid];
  }

  /** @param {import('../../systems/gatheringPanel.js').GatheringSlotView} view */
  function listOf(view) {
    const { name, slot, tool, choices } = view;
    const heading = element('h3', 'gather-slot-name', gatheringSlotName(name));
    const takes = element('p', 'gather-note', slotTakesText(view));
    const rows = choices.map((choice) => {
      const equip = () => {
        if (choice !== tool) deps.equip(choice);
        listed = null;
      };
      return toolRow(choice, choice === tool, after(equip), draw);
    });
    const none = element('p', 'gather-note', t('gather.slot.none', 'You carry no tool for this slot.'));
    const acts = element('div', 'gather-acts');
    if (tool)
      acts.append(
        pressButton(
          'act',
          t('gather.tool.takeOff', 'Take it off'),
          after(() => deps.takeOff(slot)),
        ),
      );
    acts.append(pressButton('act', t('gather.slot.back', 'Back to the slots'), () => show(null)));
    return [heading, takes, ...(rows.length ? rows : [none]), acts];
  }

  const done = pressButton('act primary', t('prof.made.close', 'Close'), () => close());
  draw();
  const { close } = openStationWindow({
    title: t('gather.panel.title', 'Equipment: Gathering'),
    body,
    shape: 'gathering',
    notes: [
      t(
        'gather.panel.note',
        'A tool gives its affixes only from its slot. One in the pack still gathers, but without them. The equipped tool is used first.',
      ),
    ],
    buttons: [done],
    stops: () => [...body.querySelectorAll('button'), done],
    page: deps.page,
  });
}
