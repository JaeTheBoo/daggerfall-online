// @ts-check
// Which of the server's lists a piece the page holds came off (stockLists.js hands them). The pack watch names it on
// an arrival, and a coin taken off such a list is claimed by it, so the home asks the stock to give the coin up
// (server/src/homeStockCoin.js). Its own module, with no imports, so the purse's door can read it.

/** The list each of the server's pieces was handed in, by its source's name (`house:3`). @type {WeakMap<object, string>} */
const origins = new WeakMap();

/** `it` came off the server's list `name`. @param {object} it @param {string} name */
export function stockOriginSet(it, name) {
  origins.set(it, name);
}
/** The list a piece of the server's came off (`shelf:1`), or null. @param {unknown} it */
export const stockOriginOf = (it) => (it && typeof it === 'object' ? (origins.get(it) ?? null) : null);

/** The claim kind of coin taken off one of the server's lists: the home pays what the stock gives up. */
export const STOCK_COIN_KIND = 'stock';
/** The source a coin off `from` is claimed by: the list it came off, or null where the server rolled none. @param {unknown} from */
export const stockCoinOf = (from) => {
  const at = stockOriginOf(from);
  return at ? { kind: STOCK_COIN_KIND, key: at } : null;
};
