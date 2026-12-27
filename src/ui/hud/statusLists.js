// @ts-check
// The status widget's two lists. Buffs are collapsed into one box, and only those about to end stand beside it; every
// debuff and need stands in a list of its own. Pure: tiles (ui/hud/hudStatus.js statusTiles) in, lists and places out.
// ui/enhanced/statusBox.js draws the box, ui/enhanced/enhancedHud.js the lists.
import { statOverflow, STAT_NAME_GAP, STAT_NAME_MAX, STAT_TIGHT_ROWS } from './hudStatus.js';

/** @typedef {import('./hudStatus.js').StatusTile} StatusTile */
/** @typedef {import('./hudStatus.js').StatMetrics} StatMetrics */

/** A buff with this many seconds left or fewer stands beside the box: twelve magic rounds, time enough to cast it again. */
export const ENDING_SOON_SECONDS = 60;
/** The open box's frame and padding, top and bottom together, in the block's pixels (the sheet's `.hst-panel`). */
export const PANEL_FRAME = 26;
/** The open box's band, in the block's pixels. `rows` is the widget's own; `reach` is the screen from the box's left edge
 *  to the right, and from the widget's foot up (beside the diamond: from its top down).
 *  @typedef {{ count: number, rows: number, side: boolean, reach: { width: number, height: number },
 *    metrics: StatMetrics }} PanelBand */

const HARM_KINDS = new Set(['debuff', 'warn', 'danger']);
/** Green or blue tiles that say how the player fights now, not what helps for a time: these never go in the box. */
const isAlwaysShown = (/** @type {StatusTile} */ tile) => tile.key === 'mentor' || tile.set === 'technique';
const endsSoon = (/** @type {StatusTile} */ tile) => tile.left != null && tile.left <= ENDING_SOON_SECONDS;

/**
 * Sorts the widget's tiles into its lists. Without the box they are one list, every tile in the order it came.
 * @param {StatusTile[]} tiles
 * @param {{ isBoxed?: boolean }} [choice] whether the buffs share the box (ui/enhanced/buffsBoxSetting.js)
 * @returns {{ buffs: StatusTile[], beside: StatusTile[], harms: StatusTile[] }} `buffs` every buff, all of them in the
 *   box; `beside` what stands next to the box: the tiles always shown, then the buffs about to end, soonest first;
 *   `harms` the debuffs, the needs and the warnings
 */
export function splitStatus(tiles, { isBoxed = true } = {}) {
  if (!isBoxed) return { buffs: [], beside: [...tiles], harms: [] };
  const harms = tiles.filter((tile) => HARM_KINDS.has(tile.kind));
  const helps = tiles.filter((tile) => !HARM_KINDS.has(tile.kind));
  const buffs = helps.filter((tile) => !isAlwaysShown(tile));
  const ending = buffs.filter(endsSoon).sort((first, second) => Number(first.left) - Number(second.left));
  return { buffs, beside: [...helps.filter(isAlwaysShown), ...ending], harms };
}

/**
 * What of the two lists fits `rows` x `columns`. The debuffs are kept first: a buff that does not fit is still in the
 * box, and a debuff that does not fit is counted in "+N".
 * @param {{ hasBox: boolean, beside: StatusTile[], harms: StatusTile[] }} lists
 * @param {{ rows: number, columns: number }} band
 * @returns {{ beside: StatusTile[], harms: StatusTile[] }}
 */
export function fitLists({ hasBox, beside, harms }, { rows, columns }) {
  const boxes = hasBox ? 1 : 0;
  const buffColumnsWanted = Math.ceil((beside.length + boxes) / rows);
  const harmColumnsWanted = Math.ceil(harms.length / rows);
  const buffColumns = Math.min(buffColumnsWanted, Math.max(1, columns - harmColumnsWanted));
  const harmColumns = Math.max(1, columns - buffColumns);
  return {
    beside: hasBox
      ? beside.slice(0, buffColumns * rows - boxes)
      : statOverflow(beside, { rows, columns: Math.max(1, buffColumns) }),
    harms: statOverflow(harms, { rows, columns: harmColumns }),
  };
}

/**
 * Where the open box lists its buffs: over the box, or to its right (`aside`) where the widget has too few rows for that
 * or stands beside the diamond. It keeps to the widget's own rows while its columns fit the screen; a longer list grows
 * to the screen's edge, over what stands there, and past that it scrolls (`height` is the most it may take).
 * @param {PanelBand} band
 * @returns {{ aside: boolean, columns: number, height: number }}
 */
export function panelPlace({ count, rows, side, reach, metrics }) {
  const row = metrics.tile + metrics.gap;
  const aside = side || rows < STAT_TIGHT_ROWS;
  const boxRows = aside ? 0 : 1;
  const rowsInside = (/** @type {number} */ height) =>
    Math.max(1, Math.floor((height - boxRows * row - PANEL_FRAME) / row));
  const ownRows = rowsInside(rows * row);
  const named = metrics.tile + STAT_NAME_GAP + STAT_NAME_MAX + metrics.colGap;
  const roomAcross = reach.width - (aside ? row : 0) - PANEL_FRAME;
  const columnsFit = Math.max(1, Math.floor((roomAcross + metrics.colGap) / named));
  const columns = Math.min(columnsFit, Math.ceil(count / ownRows));
  const rowsShown = Math.min(Math.ceil(count / columns), Math.max(ownRows, rowsInside(reach.height + metrics.gap)));
  return { aside, columns, height: rowsShown * row - metrics.gap + PANEL_FRAME };
}
