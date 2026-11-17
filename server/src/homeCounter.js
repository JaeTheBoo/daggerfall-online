// @ts-check
// A counter's trade priced by the server. The stock names a shop's terms with its shelves' lists (its quality that
// day and the region's price index), and the page is handed them, so its trade window prices at them. With the
// character's Mercantile and Personality as its home holds them, the stock prices a shelf's piece (the law's
// `buys`) and the pieces sold at the building's counter (`sales`, game-server/src/stockSale.js); the home pays a
// sale out of those prices alone. The relay never prices a lot itself: the trade window's walk is the page's.
import { SKILLS } from '../../src/systems/skills.js';
import { HAGGLE_MOST, STOCK_ASKS_MAX } from '../../src/net/realm/stockBook.js';
import { seatFor } from './homeSeats.js';
import { askStock } from './homeStock.js';

/** A save's attribute as a counter reads it: the middle where the save names none. */
const PERSONALITY_MID = 50;
/** The last save read for its Personality, and what it said. */
let read = { text: /** @type {string | null} */ (null), personality: PERSONALITY_MID };

const bounded = (/** @type {unknown} */ v, /** @type {number} */ none) =>
  Number.isSafeInteger(v) ? Math.max(0, Math.min(HAGGLE_MOST, /** @type {number} */ (v))) : none;

/** The character's haggle as its home holds it: `[mercantile, personality]`. @param {any} home @param {any} h */
export function haggleHeld(home, h) {
  const mercantile = bounded(home._sheetOf(h)?.skills?.[SKILLS.Mercantile], 0);
  if (read.text !== h.save) {
    let personality = PERSONALITY_MID;
    try {
      personality = bounded(JSON.parse(h.save ?? 'null')?.stats?.personality, PERSONALITY_MID);
    } catch {
      personality = PERSONALITY_MID;
    }
    read = { text: h.save, personality };
  }
  return [mercantile, read.personality];
}

/** The field a take's ask names the haggle by, under the law's `buys`. @param {any} home @param {any} h @param {Set<string>} law */
export const counterHaggle = (home, h, law) => (law.has('buys') ? { hg: haggleHeld(home, h) } : {});

/** The terms the stock answered a roll with, for the page's frame, under the law's `buys` or `sales`. @param {any} answer @param {Set<string>} law */
export const counterTermsHeard = (answer, law) =>
  (law.has('buys') || law.has('sales')) && Number.isSafeInteger(answer?.qy) && Number.isSafeInteger(answer?.pa) ? { qy: answer.qy, pa: answer.pa } : {};

/**
 * What the counter of the building the character stands in pays for each piece sold in pack frame offers `of`,
 * under the law's `sales`: the stock's prices, by the offer each stands for. `pieceOf` names an offer's sold piece
 * as the home holds it. Empty where the law does not hold or the character stands in no building; an offer the
 * stock did not price is not in it. Where the rules are held such a sale is held back (saleHeldBack).
 * @param {any} home @param {any} h @param {any[]} of @param {(o: any) => any} pieceOf @param {Set<string>} law
 * @returns {Promise<Map<any, number>>}
 */
export async function salePricesAsked(home, h, of, pieceOf, law) {
  /** @type {Map<any, number>} */
  const prices = new Map();
  const seat = law.has('sales') ? counterSeat(h) : null;
  if (!seat) return prices;
  const sold = of.filter((o) => o?.g === undefined && o?.sold === 1).map((o) => [o, pieceOf(o)]).filter(([, s]) => s);
  for (let i = 0; i < sold.length; i += STOCK_ASKS_MAX) {
    const part = sold.slice(i, i + STOCK_ASKS_MAX);
    const answer = await askStock(home.env, { id: h.id, seat, sell: part.map(([, s]) => s.worthOf), hg: haggleHeld(home, h) });
    const sp = Array.isArray(answer?.sp) && answer.sp.length === part.length ? answer.sp : null;
    for (const [n, [o]] of part.entries()) if (sp && Number.isSafeInteger(sp[n]) && sp[n] >= 0) prices.set(o, sp[n]);
  }
  return prices;
}

/**
 * The building whose counter prices a sale: the one the character's seat stands in, else the last one it stood in
 * (`shop`, kept as its seats are told). A page tells its sold pieces a read after the sale, so the seller may have
 * walked out by then: the sale is still that counter's.
 * @param {any} h
 */
export const counterSeat = (h) => seatFor(h.owned?.rooms ?? [], 'building') ?? (typeof h.owned?.shop === 'string' && seatFor([h.owned.shop], 'building'));

/** Whether the home pays a sale itself, as its pieces are taken: where the rules are held and the law holds sales. @param {string} mode @param {Set<string>} law */
export const salesPaidAtOnce = (mode, law) => mode === 'on' && law.has('sales');

/**
 * Why sold offers of pack frame offers `of` are not sold under the law's `sales`, or null: `seat` where no counter
 * stands to price them (the character stood in no building), `busy` where the stock priced one of them not. Such a
 * piece is not taken, and stays the character's: no sale is ever paid at a piece's whole worth for want of a counter,
 * and none waits.
 * @param {any} h @param {any[]} of @param {Map<any, number>} priced @param {(o: any) => any} pieceOf @param {Set<string>} law
 */
export function saleHeldBack(h, of, priced, pieceOf, law) {
  if (!law.has('sales')) return null;
  const sold = of.filter((o) => o?.g === undefined && o?.sold === 1 && pieceOf(o));
  if (!sold.length) return null;
  if (!counterSeat(h)) return 'seat';
  return sold.every((o) => priced.has(o)) ? null : 'busy';
}

/**
 * The sale claims of gain frame `m` answered where the home pays a sale as its pieces are taken (salesPaidAtOnce):
 * each is taken out of the frame and answered at once, paid nothing here, with the mark that has the page take its
 * own count of the coin off (`pv`): the gold is the home's change, told with the pieces. Empty elsewhere.
 * @param {any} m @param {string} mode @param {Set<string>} law @returns {{ i: string, c: number, pv: 1 }[]}
 */
export function saleClaimsAnswered(m, mode, law) {
  if (!salesPaidAtOnce(mode, law)) return [];
  const sales = m.cs.filter((/** @type {any} */ c) => c.k === 'sale');
  m.cs = m.cs.filter((/** @type {any} */ c) => c.k !== 'sale');
  return sales.map((/** @type {any} */ c) => ({ i: c.i, c: 0, pv: /** @type {1} */ (1) }));
}

/**
 * Sale claims of gain frame `m` held to the room their sold pieces gave, under the law's `sales` where the rules
 * are held: a page that priced a sale past the counter's price is paid the counter's. A claim with no room yet is
 * left to wait for its pieces. @param {any} m @param {any} held the held clock @param {string} mode @param {Set<string>} law
 */
export function salesTrimmed(m, held, mode, law) {
  if (mode !== 'on' || !law.has('sales')) return;
  const [room, until] = held?.cb?.sr ?? [0, 0];
  let live = until > (held?.seconds ?? 0) ? room : 0;
  m.cs = m.cs.map((/** @type {any} */ c) => {
    if (c.k !== 'sale' || !(live > 0)) return c;
    const paid = Math.min(c.c, live);
    live -= paid;
    return paid === c.c ? c : { ...c, c: paid };
  });
}
