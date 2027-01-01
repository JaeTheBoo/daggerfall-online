// @ts-check
// The item law's leaf rows: the templates whose homes cannot load where none of the game is loaded (their homes pull
// the UI, a picture or the loot law in), each as its home registers it, read from leaves. The law reads them beside
// the live registry (itemLaw.js lawTemplate), and the piece book asks whether one's kind stacks (net/realm/
// pieceBook.js). This file registers nothing, so a reader that imports it learns no template: a client with a mod
// switched off does not start knowing its items, and a test that counts the registered rows counts what it did.
import { MAIL_PIECE_TEMPLATES, RRI_TEMPLATES } from '../roleplayRealismItems/rriItems.js';
import { FORAGING_TEMPLATES } from '../foraging/foragingLaw.js';
import { REST_ITEM_ROWS } from '../rest/restItemRows.js';
import { DEEP_WATERS_FISH_TEMPLATES } from '../deepWater/deepWatersFishRows.js';
import { WEIR_KEY_LAW_ROW } from '../eliteGates/weirKeyRow.js';
import { SOUL_CAKE_LAW_ROW, HEARTH_OFFERING_LAW_ROW } from '../festival/festivalRows.js';
import { STARGLASS_LAW_ROW } from '../starfall/starglassRow.js';
import { LOCKPICK_LAW_ROW } from '../lockpick/lockpickRow.js';
import { SCROLL_LAW_ROWS } from '../../net/scrollLaw.js';

/** The rows, by their template's index. */
export const LAW_ONLY = new Map(
  /** @type {any[]} */ ([
    ...RRI_TEMPLATES,
    ...MAIL_PIECE_TEMPLATES,
    ...FORAGING_TEMPLATES,
    ...REST_ITEM_ROWS,
    ...DEEP_WATERS_FISH_TEMPLATES,
    WEIR_KEY_LAW_ROW,
    SOUL_CAKE_LAW_ROW,
    HEARTH_OFFERING_LAW_ROW,
    STARGLASS_LAW_ROW,
    LOCKPICK_LAW_ROW,
    ...SCROLL_LAW_ROWS,
  ]).map((t) => [t.index, t]),
);

/**
 * Whether a template the law knows only from a leaf says its kind stacks. A reader that loads none of the game has no
 * such row in its registry, so it asks here: a single Lockpick is a stack of one to the home as it is to the page.
 * @param {unknown} i
 */
export const leafRowStacks = (i) => {
  const row = Number.isInteger(i) ? LAW_ONLY.get(/** @type {number} */ (i)) : null;
  return row?.stackable === true || row?.isIngredient === true;
};
