// @ts-check
// The pack's presses for imprint gems: the list under a Rare's open socket, and a gem's own "Set in...". Each asks
// first, since the gem never comes out again. The pack (enhancedInventory.js) hands in its items and its question.
import { imprintGemsFor, imprintHomesFor, setImprintGem } from '../../systems/loot/lootImprint.js';
import {
  imprintSetAskLines,
  imprintSetRefused,
  imprintSetText,
  powerNameOf,
  powerSentence,
} from '../../systems/loot/imprintGemWords.js';
import { isBoundByNature } from '../../systems/item/itemBound.js';
import { craftDoorPresses, craftSettled } from '../../systems/item/craftDoor.js';
import { t } from '../../systems/textManager.js';
import { element } from '../domElement.js';
import { IMPRINT_GRADE } from '../socketWells.js';

/** What the pack hands in: its items and its player, a piece's name, its question, and `tell` for a press's last word,
 *  said once the pack is drawn again.
 *  @typedef {{ items: () => any[], player: () => any, nameOf: (item: any) => string,
 *   ask: (question: { kind: string, label: string, lines: string[], yes: string, onYes: () => void }) => void,
 *   tell: (words: string) => void }} ImprintPack */

/** Sets the gem and says how it went. @param {ImprintPack} pack @param {any} item @param {any} gem */
function setGem({ player, nameOf, tell }, item, gem) {
  const name = nameOf(item);
  const { imprintSet } = craftDoorPresses({
    payer: player,
    imprintSet: (/** @type {any} */ piece, /** @type {any} */ held) => setImprintGem(piece, held, player()),
  });
  const { imprint } = gem;
  craftSettled(imprintSet(item, gem), (done) =>
    tell(done?.ok ? imprintSetText(name, imprint) : imprintSetRefused(done ?? {})),
  );
}

/** Asks before a gem is set for good. @param {ImprintPack} pack @param {any} item @param {any} gem */
export function askImprintSet(pack, item, gem) {
  const yes = t('imprint.set.yes', 'Set it');
  pack.ask({
    kind: 'inv-imprint',
    label: yes,
    lines: imprintSetAskLines(pack.nameOf(item), gem, { binds: isBoundByNature(gem) && !isBoundByNature(item) }),
    yes,
    onYes: () => setGem(pack, item, gem),
  });
}

/** The list under a Rare's open socket: a press for each gem of the pack that can be set in it, or the word that there
 *  is none. @param {ImprintPack} pack @param {any} item */
export function imprintChooser(pack, item) {
  const gems = imprintGemsFor(item, pack.items());
  if (!gems.length)
    return element(
      'p',
      'sock-none',
      t(
        'imprint.choose.none',
        'You have no imprint gem that this piece can take. The Reforge at a Mages Guild makes one from a Legendary.',
      ),
    );
  const list = element('ul', 'sock-choose');
  for (const gem of gems) {
    const press = element('button', 'sock-pick');
    press.type = 'button';
    press.dataset.gemGrade = IMPRINT_GRADE;
    press.append(
      element('span', 'sock-gem', powerNameOf(gem.imprint)),
      element('span', '', powerSentence(gem.imprint)),
    );
    press.onclick = (event) => {
      event.stopPropagation();
      askImprintSet(pack, item, gem);
    };
    const row = element('li');
    row.append(press);
    list.append(row);
  }
  return list;
}

/** A gem's presses: "Set in...", and while it is open one for each piece that can take it. None where no piece can.
 *  @param {ImprintPack} pack @param {any} gem @param {boolean} isOpen @param {() => void} onToggle */
export function imprintGemActs(pack, gem, isOpen, onToggle) {
  const homes = imprintHomesFor(gem, pack.items());
  if (!homes.length) return [];
  const open = element('button', `act${isOpen ? ' on' : ''}`, t('imprint.set.in', 'Set in...'));
  open.onclick = onToggle;
  if (!isOpen) return [open];
  return [
    open,
    ...homes.map((home) => {
      const press = element(
        'button',
        'act gem-home',
        t('imprint.set.inPiece', 'Set in {name}', { name: pack.nameOf(home) }),
      );
      press.onclick = () => askImprintSet(pack, home, gem);
      return press;
    }),
  ];
}
