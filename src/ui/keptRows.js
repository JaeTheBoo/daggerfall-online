// @ts-check
// A long list brought up to date a row at a time. A list built again on every press costs what it holds: this one costs
// what changed, and a row that still says the same keeps its element, with its focus and its place on the screen.

/** A row as it was last drawn: what it said, and its element. @typedef {{ says: string, row: HTMLElement }} KeptRow */

/** Each list's rows by their keys, for as long as the list stands. @type {WeakMap<HTMLElement, Map<unknown, KeptRow>>} */
const rowsOfList = new WeakMap();

/**
 * Brings a list's rows up to date, in the items' order: one whose item is gone leaves, one that says another thing is
 * drawn again, and the others stay as they are. A row's handlers stay too, so they read what they need when pressed.
 * @template Item @param {HTMLElement} list holds these rows and nothing else @param {readonly Item[]} items
 * @param {{ keyOf: (item: Item) => unknown, saysOf: (item: Item) => string, draw: (item: Item) => HTMLElement }} how
 *   each item has a key of its own, and `saysOf` answers everything that `draw` shows, as one text
 * @returns {Map<unknown, HTMLElement>} the rows by their keys
 */
export function updateRows(list, items, { keyOf, saysOf, draw }) {
  const before = rowsOfList.get(list) ?? new Map();
  /** @type {Map<unknown, KeptRow>} */
  const now = new Map();
  for (const item of items) {
    const key = keyOf(item);
    const says = saysOf(item);
    const kept = before.get(key);
    now.set(key, kept?.says === says ? kept : { says, row: draw(item) });
  }
  for (const [key, { row }] of before) if (now.get(key)?.row !== row) row.remove();
  let place = 0;
  for (const { row } of now.values()) {
    if (list.children[place] !== row) list.insertBefore(row, list.children[place] ?? null);
    place += 1;
  }
  rowsOfList.set(list, now);
  return new Map([...now].map(([key, { row }]) => [key, row]));
}
