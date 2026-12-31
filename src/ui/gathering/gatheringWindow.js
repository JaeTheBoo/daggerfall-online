// @ts-check
// The list a press on an empty gathering slot of the enhanced pack opens: the pack's tools for that slot, each with its
// uses and its affixes. A press on one equips it through the pack and shuts the list.
import { rarityAttr, affixLabel } from '../../systems/loot/lootRarity.js';
import { gatheringSlotViews } from '../../systems/gatheringPanel.js';
import { gatheringSlotName, slotTakesText, toolStateText } from '../../systems/gatheringWords.js';
import { itemLongName } from '../../systems/item/itemInfo.js';
import { t } from '../../systems/textManager.js';
import { noteFirstUse } from '../../systems/tutorials.js';
import { element } from '../domElement.js';
import { openStationWindow } from '../professions/stationWindow.js';
import { toolPicture } from './toolPicture.js';

/** The side of the square a tool's picture is fitted to (CSS pixels). */
const ROW_PICTURE = 40;

/** What the list asks of the pack: `said` is the pack's words on the last press, `page` the window it stands over.
 * @typedef {{ entity: any, items: () => any[], equip: (tool: any) => void, said: () => string | null,
 *   page: Element | null }} GatheringDeps */

/** One tool of the list. @param {any} tool @param {() => void} press @param {() => void} wake */
function toolRow(tool, press, wake) {
  const row = element('button', 'gather-row');
  row.type = 'button';
  row.onclick = press;
  const rarity = rarityAttr(tool);
  if (rarity) row.dataset.rarity = rarity;
  const words = element('span', 'gather-row-words');
  words.append(element('b', 'gather-tool', itemLongName(tool)), element('small', '', toolStateText(tool)));
  const affixes = (tool.affixes ?? []).map(affixLabel).join(' · ');
  if (affixes) words.append(element('small', '', affixes));
  row.append(toolPicture(tool, ROW_PICTURE, wake), words);
  return row;
}

/** Opens the list of one slot over the pack. @param {GatheringDeps} deps @param {number} slot */
export function openGatheringWindow(deps, slot) {
  noteFirstUse('gathering-tools');
  const body = element('div', 'gather-body');

  /** The slot as it stands now. */
  const viewNow = () =>
    /** @type {import('../../systems/gatheringPanel.js').GatheringSlotView} */ (
      gatheringSlotViews(deps.entity, deps.items()).find((view) => view.slot === slot)
    );

  /** Equips a tool. A tool the pack refuses leaves the list open with the pack's words. @param {any} tool */
  function equip(tool) {
    deps.equip(tool);
    if (viewNow().tool === tool) close();
    else draw(deps.said());
  }

  /** Draws the list. @param {string | null} [said] */
  function draw(said = null) {
    const view = viewNow();
    const rows = view.choices.map((tool) =>
      toolRow(
        tool,
        () => equip(tool),
        () => draw(said),
      ),
    );
    body.replaceChildren(
      ...(said ? [element('p', 'gather-said', said)] : []),
      element('h3', 'gather-slot-name', gatheringSlotName(view.name)),
      element('p', 'gather-note', slotTakesText(view)),
      ...(rows.length
        ? rows
        : [element('p', 'gather-note', t('gather.slot.none', 'You carry no tool for this slot.'))]),
    );
  }

  const done = element('button', 'act primary', t('prof.made.close', 'Close'));
  done.type = 'button';
  done.onclick = () => close();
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
