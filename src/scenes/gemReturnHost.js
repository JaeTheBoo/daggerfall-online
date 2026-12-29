// @ts-check
// Online, no socket takes an ordinary gem, and one set before goes back to its owner. This watches the pack: a piece
// that still holds ordinary gems is emptied into the pack whole, one piece after another, its sockets left open, and
// the player is told once for all of them. A piece in the wagon or a store is emptied when it comes to the pack.
import { characterIdOf } from '../systems/characterId.js';
import { gemReturnAsk } from '../systems/item/craftAsk.js';
import { itemLongName } from '../systems/item/itemInfo.js';
import { socketGems } from '../systems/loot/lootRarity.js';
import { socketsTakeGems } from '../systems/reforge.js';
import { t } from '../systems/textManager.js';

/** How often the pack is looked over. */
export const GEM_RETURN_MS = 4_000;
/** How many looks a piece is left alone for after the realm did not give its gems back. */
const REFUSED_LOOKS = 15;

/** The line for the pieces emptied: one by its name, several by their count. @param {string[]} names */
const returnedText = (names) =>
  names.length === 1
    ? t('gems.returned.one', 'The gems set in your {piece} are back in your pack. Its sockets stay open.', {
        piece: names[0],
      })
    : t('gems.returned.many', 'The gems set in {n} of your pieces are back in your pack. Their sockets stay open.', {
        n: names.length,
      });

/**
 * The watch that gives set ordinary gems back.
 * @param {{ player: any, say: (text: string) => void, changed?: () => void, ask?: typeof gemReturnAsk }} host the
 *  player's entity, the HUD's line, the save's word that the pack changed, and the return itself
 */
export function createGemReturn({ player, say, changed = () => {}, ask = gemReturnAsk }) {
  /** @type {WeakMap<object, number>} the look from which a refused piece is asked for again */
  const askAgainAt = new WeakMap();
  let looks = 0;
  let isBusy = false;

  /** One look over the pack: each piece with ordinary gems set is emptied in turn, and the player told. */
  async function look() {
    if (isBusy || socketsTakeGems() || !Array.isArray(player?.items)) return;
    looks++;
    const due = player.items.filter(
      (/** @type {any} */ item) => socketGems(item).length > 0 && (askAgainAt.get(item) ?? 0) <= looks,
    );
    if (!due.length) return;
    isBusy = true;
    const owner = characterIdOf(player);
    /** @type {string[]} */
    const emptied = [];
    try {
      for (const item of due) {
        if (owner !== characterIdOf(player)) return;
        const done = await ask(player, item);
        if (done.ok) emptied.push(itemLongName(item));
        else askAgainAt.set(item, looks + REFUSED_LOOKS);
      }
    } finally {
      isBusy = false;
      if (emptied.length) {
        changed();
        say(returnedText(emptied));
      }
    }
  }

  return {
    look,
    /** Watch the pack for as long as the page lives. */
    start() {
      const timer = setInterval(() => void look(), GEM_RETURN_MS);
      /** @type {any} */ (timer).unref?.(); // a test's process ends with its tests
    },
  };
}
