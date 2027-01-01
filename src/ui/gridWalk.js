// @ts-check
// A grid of tiles as one stop of the Tab key: the arrow keys walk it, a tile across and a row down, and Home and End go
// to its ends. A long list then never stands between the keyboard and the button under it.

/** The keys that walk a grid. */
export const WALK_KEYS = Object.freeze(['ArrowRight', 'ArrowLeft', 'ArrowDown', 'ArrowUp', 'Home', 'End']);

/** A grid's tiles that can be pressed, in order. @param {HTMLElement} grid @returns {HTMLElement[]} */
export const tilesIn = (grid) =>
  /** @type {HTMLElement[]} */ ([...grid.children].filter((node) => node.tagName === 'BUTTON'));

/** How many tiles stand side by side: 1 where the page has no layout to read. @param {HTMLElement} grid */
function columnsIn(grid) {
  try {
    return globalThis.getComputedStyle(grid).gridTemplateColumns.split(' ').filter(Boolean).length || 1;
  } catch {
    return 1;
  }
}

/** The place a key leads to from tile `at` of `count`. @param {HTMLElement} grid @param {string} key @param {number} at
 *  @param {number} count */
function placeAfter(grid, key, at, count) {
  if (key === 'Home') return 0;
  if (key === 'End') return count - 1;
  const row = columnsIn(grid);
  const step = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: row, ArrowUp: -row }[key] ?? 0;
  return Math.max(0, Math.min(count - 1, at + step));
}

/** Gives the focus to the tile that `key` leads to, which becomes the grid's stop of the Tab key.
 *  @param {HTMLElement} grid @param {HTMLElement} from the tile that heard the key @param {string} key */
export function walkTiles(grid, from, key) {
  const tiles = tilesIn(grid);
  const at = tiles.indexOf(from);
  const to = placeAfter(grid, key, at, tiles.length);
  if (at < 0 || to === at) return;
  from.setAttribute('tabindex', '-1');
  tiles[to].setAttribute('tabindex', '0');
  tiles[to].focus?.();
}
