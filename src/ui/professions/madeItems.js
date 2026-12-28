// @ts-check
// What a station's press made, as the finished-pieces window tells it (ui/professions/madeShow.js): which things share
// a card, the window's title and the lines under the cards. It touches no page, so it is tested on its own.
import { mintPieces } from '../../systems/smithItems.js';
import { mixItems } from '../../systems/alchemyItems.js';
import { mintMaterialItem } from '../../systems/professions/profItems.js';
import { stacksWith } from '../../systems/inventory.js';
import { RAM_KIT } from '../../net/professionLaw.js';
import { t } from '../../systems/textManager.js';

/** What one craft, work or mix made: its `items` as the pack holds them, a siege work it `stored` (which goes to the
 *  Stores and is no item), and the `xp` paid to the `profession`, by name.
 *  @typedef {{ items: any[], stored: { key: string, count: number } | null, xp: number, profession: string }} Made */

/** A station's provider's answer. @typedef {{ ok: boolean, text?: string, made?: Made } | null | undefined} MadeAnswer */

/** What a craft made. @param {any} recipe @param {any} data the service's answer @param {string} profession
 *  @returns {Made} */
export const madeByCraft = (recipe, data, profession) => ({
  items: mintPieces(data),
  stored: recipe?.kind === 'siege' ? { key: RAM_KIT.key, count: Number(data?.count) || 1 } : null,
  xp: Number(data?.xp) || 0,
  profession,
});

/** What a work refined: `count` of the material `key`. @param {string} key @param {number} count @param {number} xp
 *  @param {string} profession @returns {Made} */
export function madeByWork(key, count, xp, profession) {
  const item = count > 0 ? mintMaterialItem(key) : null;
  return { items: item ? [{ ...item, stackCount: count }] : [], stored: null, xp: Number(xp) || 0, profession };
}

/** What a mix made. @param {any} data the service's answer @param {string} profession @returns {Made} */
export const madeByMix = (data, profession) => ({
  items: mixItems(data),
  stored: null,
  xp: Number(data?.xp) || 0,
  profession,
});

/** Whether two things made are one good: they stack in the pack, or are two of a dish, which has no quality to tell
 *  them apart. @param {any} one @param {any} other */
const isSameGood = (one, other) =>
  stacksWith(one, other) || (!one.quality && !other.quality && !!one.recipe && one.recipe === other.recipe);

/** One card: a thing and how many of it were made. @typedef {{ item: any, count: number }} MadeCard */

/**
 * The cards of the things made, in the order they were made. Goods that stack share one card, with their number. A
 * piece with a quality of its own has its own card.
 * @param {any[]} items @returns {MadeCard[]}
 */
export function madeCards(items) {
  /** @type {MadeCard[]} */
  const cards = [];
  for (const item of items) {
    const count = item.stackCount ?? 1;
    const same = cards.findIndex((card) => isSameGood(card.item, item));
    if (same < 0) cards.push({ item, count });
    else cards[same] = { item, count: cards[same].count + count };
  }
  return cards.map(({ item, count }) => ({ item: { ...item, stackCount: count }, count }));
}

/** The answers' things made, one after another. @param {MadeAnswer[]} answers @returns {any[]} */
export const itemsMade = (answers) => answers.flatMap((answer) => answer?.made?.items ?? []);

/** The siege works the answers put in the Stores, or null. @param {MadeAnswer[]} answers */
export function storedMade(answers) {
  const stored = answers.flatMap((answer) => answer?.made?.stored ?? []);
  return stored.length ? { key: stored[0].key, count: stored.reduce((sum, one) => sum + one.count, 0) } : null;
}

/** The window's title: pieces are what a crafter makes one at a time, each with a quality. @param {MadeCard[]} cards
 *  @param {number} stored how many siege works went to the Stores */
export function madeTitle(cards, stored = 0) {
  const n = cards.reduce((sum, card) => sum + card.count, stored);
  return !stored && cards.every((card) => card.item.quality)
    ? t('prof.made.pieces', '{n, plural, one {Your new piece} other {Your # new pieces}}', { n })
    : t('prof.made.items', '{n, plural, one {Your new item} other {Your # new items}}', { n });
}

/**
 * The lines under the cards. A press that asked for one craft says the station's own word. One that asked for more says
 * what all of them paid, and where it stopped short, how many were made and why.
 * @param {{ answers: MadeAnswer[], asked: number, word: string | null }} press
 * @returns {string[]}
 */
export function madeNotes({ answers, asked, word }) {
  if (asked < 2) return word ? [word] : [];
  const made = answers.filter((answer) => answer?.ok);
  const last = answers.at(-1)?.text ?? '';
  const xp = made.reduce((sum, answer) => sum + (answer?.made?.xp ?? 0), 0);
  const paid = xp
    ? t('prof.made.xp', '+{xp, number} {profession} experience in all.', { xp, profession: made[0]?.made?.profession ?? '' })
    : '';
  if (made.length === asked) return [paid || last].filter(Boolean);
  return [t('prof.page.times.made', 'Made {done} of {of}.', { done: made.length, of: asked }), last, paid].filter(Boolean);
}
