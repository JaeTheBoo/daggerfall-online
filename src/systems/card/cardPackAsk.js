// @ts-check
// The card packs asked of the realm where a home holds the purse and refuses what it cannot prove (cardPackActs.js): a
// pack bought and a pack opened are the judge's, laid on what the character carries (item/craftAsk.js askCraft), so no
// page mints a pack or draws its cards. Elsewhere, offline and under a home's claims `log`, the pack's own functions
// run on the page, as before.
import { askCraft } from '../item/craftAsk.js';
import { actThroughHome, actAskingText } from '../realmActs.js';
import { deathHomeHeld } from '../deathPenalty.js';
import { homeClaimsOn } from '../homeClaims.js';
import { popupMessage } from '../notify.js';
import { CRAFT_LISTS } from '../../net/realm/craftBook.js';
import { buyCardPack, cardPackPrice, packOpenedText, setCardPackOpener } from './cardSources.js';

/** Whether the packs are the realm's now: acts go through a home, it holds the purse, and its claims are `on`. */
export const packsServed = () => actThroughHome() && deathHomeHeld() && homeClaimsOn();

/**
 * A pack bought at a counter of `quality` for `skills`: what cardSources.js buyCardPack answers, or, where the realm
 * decides, a promise of it, a refusal with the realm's words (`text`). @param {any} entity
 * @param {{ quality: number, skills?: any }} at
 * @returns {{ ok: boolean, price: number, text?: string } | Promise<{ ok: boolean, price: number, text?: string }>}
 */
export function buyPackAsked(entity, { quality, skills = {} }) {
  if (!packsServed()) return buyCardPack(entity, { quality, skills });
  const price = cardPackPrice(quality, skills);
  const q = Math.max(0, Math.min(20, Math.round(Number(quality) || 0)));
  return askCraft(entity, 'cardPackBuy', { q }).then((out) =>
    out.ok ? { ok: true, price } : { ok: false, price, text: out.text },
  );
}

/** `fn` on a buy's answer, at once where the page bought it itself. @param {any} r @param {(r: any) => void} fn */
export const whenPackBought = (r, fn) => (r && typeof r.then === 'function' ? r.then(fn) : fn(r));

/** The cards an opening laid, by their catalog ids. @param {import('../../net/realm/craftBook.js').CraftPieces | null} pc */
const cardsOf = (pc) => [
  ...(pc?.n ?? []).flatMap((it) => (typeof it?.card === 'string' ? [it.card] : [])),
  ...(pc?.s ?? []).flatMap(([, n, , it]) => (n > 0 && typeof it?.card === 'string' ? Array(n).fill(it.card) : [])),
];

/**
 * A pack's Use where the realm opens it: the list it lies in named, the cards said once the realm answers. Null where
 * the page opens it itself. @param {any} _item @param {any[]} collection @param {any} opts
 */
function openAsked(_item, collection, opts) {
  const entity = opts?.entity;
  if (!packsServed() || !entity) return null;
  const w = Object.keys(CRAFT_LISTS).find(
    (k) => entity[CRAFT_LISTS[/** @type {keyof typeof CRAFT_LISTS} */ (k)]] === collection,
  );
  if (!w) return null;
  askCraft(entity, 'cardPackOpen', { w })
    .then((out) => popupMessage(out.ok ? packOpenedText(cardsOf(out.pc)) : out.text))
    .catch((e) => console.warn('[cards] the pack could not be opened', e));
  return { kind: 'cardpack', ids: [], text: actAskingText() };
}
setCardPackOpener(openAsked);
