// @ts-check
// The pack's presses for the gems a socket takes, imprint gems and special gems alike: the list under a piece's open
// socket, and a gem's own "Set in...". Each asks first, since the gem never comes out again. The pack
// (enhancedInventory.js) hands in its items and its question.
import { imprintGemsFor, imprintHomesFor, setImprintGem } from '../../systems/loot/lootImprint.js';
import {
  imprintSetAskLines,
  imprintSetRefused,
  imprintSetText,
  powerNameOf,
  powerSentence,
} from '../../systems/loot/imprintGemWords.js';
import { hasOpenClothSocket } from '../../systems/loot/lootRarity.js';
import { isImprintGem } from '../../systems/loot/imprintGem.js';
import { setSpecialGem, specialGemHomes, specialGemsFor } from '../../systems/specialGems/specialGemSet.js';
import {
  gemPowerName,
  gemPowerSentence,
  gemSetAskLines,
  gemSetRefused,
  gemSetText,
} from '../../systems/specialGems/specialGemWords.js';
import { specialGemOf } from '../../net/specialGemLaw.js';
import { isBoundByNature } from '../../systems/item/itemBound.js';
import { craftDoorPresses, craftSettled } from '../../systems/item/craftDoor.js';
import { noteAct } from '../../systems/questlines/qlActs.js';
import { t } from '../../systems/textManager.js';
import { noteFirstUse } from '../../systems/tutorials.js';
import { element } from '../domElement.js';
import { IMPRINT_GRADE, specialGemGrade } from '../socketWells.js';

/** One kind of gem a socket takes: the press that sets it, which gems and pieces go together, and its words.
 *  @typedef {{ press: string, gemsFor: (item: any, items: any[]) => any[], homesFor: (gem: any, items: any[]) => any[],
 *   set: (item: any, gem: any, player: any) => any, grade: (gem: any) => string, name: (gem: any) => string,
 *   sentence: (gem: any) => string, asks: (name: string, item: any, gem: any) => string[],
 *   done: (name: string, gem: any) => () => string, refused: (answer: any) => string }} GemKind
 */

/** @type {GemKind} */
const IMPRINT = Object.freeze({
  press: 'imprintSet',
  gemsFor: imprintGemsFor,
  homesFor: imprintHomesFor,
  set: setImprintGem,
  grade: () => IMPRINT_GRADE,
  name: (gem) => powerNameOf(gem.imprint),
  sentence: (gem) => powerSentence(gem.imprint),
  asks: (name, item, gem) => imprintSetAskLines(name, gem, { binds: isBoundByNature(gem) && !isBoundByNature(item) }),
  done:
    (name, { imprint }) =>
    () =>
      imprintSetText(name, imprint),
  refused: imprintSetRefused,
});

/** The law's gem of a special gem of the pack. @param {any} item @returns {import('../../net/specialGemLaw.js').SpecialGem} */
const lawGem = (item) => /** @type {any} */ (specialGemOf(item));
/** @type {GemKind} */
const SPECIAL = Object.freeze({
  press: 'gemSet',
  gemsFor: specialGemsFor,
  homesFor: specialGemHomes,
  set: setSpecialGem,
  grade: (gem) => specialGemGrade(lawGem(gem)),
  name: (gem) => gemPowerName(lawGem(gem)),
  sentence: (gem) => gemPowerSentence(lawGem(gem)),
  asks: (name, _item, gem) => gemSetAskLines(name, lawGem(gem)),
  done: (name, gem) => {
    const held = lawGem(gem);
    return () => gemSetText(name, held);
  },
  refused: gemSetRefused,
});

/** The kind a gem of the pack is, or null for anything else. @param {any} gem @returns {GemKind | null} */
const kindOf = (gem) => (isImprintGem(gem) ? IMPRINT : specialGemOf(gem) ? SPECIAL : null);

/** What the pack hands in: its items and its player, a piece's name, its question, and `tell` for a press's last word,
 *  said once the pack is drawn again.
 *  @typedef {{ items: () => any[], player: () => any, nameOf: (item: any) => string,
 *   ask: (question: { kind: string, label: string, lines: string[], yes: string, onYes: () => void }) => void,
 *   tell: (words: string) => void }} GemPack */

/** Whether an item is a gem that a socket takes. @param {any} item */
export const isSettableGem = (item) => kindOf(item) !== null;

/** Sets the gem and says how it went. @param {GemPack} pack @param {GemKind} kind @param {any} item @param {any} gem */
function setGem({ player, nameOf, tell }, kind, item, gem) {
  const doneText = kind.done(nameOf(item), gem);
  const presses = craftDoorPresses({
    payer: player,
    [kind.press]: (/** @type {any} */ piece, /** @type {any} */ held) => kind.set(piece, held, player()),
  });
  craftSettled(/** @type {any} */ (presses)[kind.press](item, gem), (done) => {
    if (done?.ok) noteAct('gem-socketed');
    tell(done?.ok ? doneText() : kind.refused(done ?? {}));
  });
}

/** Asks before a gem is set for good. @param {GemPack} pack @param {GemKind} kind @param {any} item @param {any} gem */
function askSet(pack, kind, item, gem) {
  const yes = t('imprint.set.yes', 'Set it');
  pack.ask({
    kind: 'inv-imprint',
    label: yes,
    lines: kind.asks(pack.nameOf(item), item, gem),
    yes,
    onYes: () => setGem(pack, kind, item, gem),
  });
}

/** What an open socket says with no gem for it. @param {any} item @param {boolean} takesImprint */
function noneWords(item, takesImprint) {
  if (hasOpenClothSocket(item))
    return t(
      'imprint.choose.none',
      'You have no imprint gem that this piece can take. The Reforge at a Mages Guild makes one from a Legendary.',
    );
  return takesImprint
    ? t(
        'gem.choose.none',
        'You have no gem that this piece can take. A Jeweler opens Unknown Gems, and the Reforge makes imprint gems.',
      )
    : t('gem.choose.noneSpecial', 'You have no special gem that this piece can take. A Jeweler opens Unknown Gems.');
}

/** The list under a piece's open socket: a press for each gem of the pack that can be set in it, or the word that there
 *  is none. @param {GemPack} pack @param {any} item @param {{ takesImprint: boolean }} takes whether it takes an imprint gem now */
export function gemChooser(pack, item, { takesImprint }) {
  noteFirstUse('gem-sockets');
  const items = pack.items();
  const offers = [IMPRINT, SPECIAL].flatMap((kind) => kind.gemsFor(item, items).map((gem) => ({ kind, gem })));
  if (!offers.length) return element('p', 'sock-none', noneWords(item, takesImprint));
  const list = element('ul', 'sock-choose');
  for (const { kind, gem } of offers) {
    const press = element('button', 'sock-pick');
    press.type = 'button';
    press.dataset.gemGrade = kind.grade(gem);
    press.append(element('span', 'sock-gem', kind.name(gem)), element('span', '', kind.sentence(gem)));
    press.onclick = (event) => {
      event.stopPropagation();
      askSet(pack, kind, item, gem);
    };
    const row = element('li');
    row.append(press);
    list.append(row);
  }
  return list;
}

/** A gem's presses: "Set in...", and while it is open one for each piece that can take it. None where no piece can.
 *  @param {GemPack} pack @param {any} gem @param {boolean} isOpen @param {() => void} onToggle */
export function gemActs(pack, gem, isOpen, onToggle) {
  const kind = kindOf(gem);
  const homes = kind?.homesFor(gem, pack.items()) ?? [];
  if (!kind || !homes.length) return [];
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
      press.onclick = () => askSet(pack, kind, home, gem);
      return press;
    }),
  ];
}
