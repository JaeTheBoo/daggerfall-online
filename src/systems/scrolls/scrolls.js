// @ts-check
// The Profession Scroll and the Mastery Scroll as items: their rows registered with their names and pictures, and the
// lines their card shows. net/scrollLaw.js holds what the account service shares with the page; world/scrollArt.js
// loads their pictures. Importing this file registers both, so every door that draws an item's picture draws them.
import { registerCustomTemplates, setItemFields } from '../item/itemTemplates.js';
import { addItem } from '../inventory.js';
import { t } from '../textManager.js';
import { addVendorTextures, decodePng } from '../textureReplacement.js';
import { SCROLL_ARCHIVE, SCROLL_ART, registerScrollArt } from '../../world/scrollArt.js';
import { SCROLLS, SCROLL_KINDS, scrollLawRowOf, scrollOfItem, scrollRecord } from '../../net/scrollLaw.js';

/** Each scroll's row: the law's, with its name and its picture. */
export const SCROLL_ROWS = Object.freeze(
  SCROLL_KINDS.map((kind) =>
    Object.freeze({
      ...scrollLawRowOf(kind),
      name: SCROLLS[kind].name,
      worldTextureArchive: SCROLL_ARCHIVE,
      worldTextureRecord: SCROLL_ART[kind],
    }),
  ),
);
registerCustomTemplates(SCROLL_ROWS);
registerScrollArt(addVendorTextures, decodePng);

/**
 * Whether an item is a Profession Scroll or a Mastery Scroll.
 * @param {any} item
 */
export const isScroll = (item) => scrollOfItem(item) != null;

/**
 * The lines a scroll's card shows under its name: what it does and what it costs the one who reads it.
 * @param {any} item
 * @returns {string[]} none for any other item
 */
export function scrollCardLines(item) {
  const kind = scrollOfItem(item)?.kind;
  if (kind === 'profession')
    return [
      t('scrolls.card.profession.what', 'Takes one craft above rank 50 back to rank 50.'),
      t('scrolls.card.profession.then', 'You can then take a different craft past rank 50.'),
    ];
  if (kind === 'mastery')
    return [
      t('scrolls.card.mastery.what', 'Undoes one mastered skill. The skill goes back to 100.'),
      t('scrolls.card.mastery.then', 'The levels that skill earned past 100 are taken back.'),
    ];
  return [];
}

/**
 * One scroll of a kind taken from a list: one off its stack, or the last one off the list.
 * @param {unknown} items - the pack's items
 * @param {'profession' | 'mastery'} kind
 * @returns {boolean} whether one was there to take
 */
export function takeScroll(items, kind) {
  if (!Array.isArray(items)) return false;
  const held = items.find((item) => scrollOfItem(item)?.kind === kind);
  if (!held) return false;
  if ((held.stackCount ?? 1) > 1) held.stackCount -= 1;
  else items.splice(items.indexOf(held), 1);
  return true;
}

/**
 * One scroll of a kind put in a list, on the stack of its kind where one stands.
 * @param {any[]} items - the pack's items
 * @param {'profession' | 'mastery'} kind
 */
export function giveScroll(items, kind) {
  addItem(items, setItemFields(scrollRecord(kind)));
}
