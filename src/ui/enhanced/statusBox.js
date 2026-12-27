// @ts-check
// The status widget's Buffs box: one tile for every buff the player has, its first few pictures inside it and how many
// there are at its foot. Pointing at it with the mouse freed opens the whole list over it, each buff a tile of its own
// that says what it does and can be ended there; a finger opens and shuts it with a tap. What goes in the box and where
// its list opens are ui/hud/statusLists.js's.
import { t } from '../../systems/textManager.js';

/** @typedef {import('../hud/hudStatus.js').StatusTile} StatusTile */
/** @typedef {{ aside: boolean, columns: number, height: number }} PanelPlace */
/** @typedef {{ buffs: StatusTile[], place: PanelPlace, picture: number, dpr: number }} BoxView - `picture` a tile's
 *  picture box and `dpr` the ratio pictures are fitted at */

/** How many of the buffs' pictures the box shows: a square of two by two, each half a tile's picture. */
export const BOX_PICTURES = 4;
/** How long the list stays after the mouse leaves it: a hand going from the box into the list cuts the corner between
 *  them, and may slip over the list's edge. */
export const SHUT_DELAY_MS = 300;
/** What the box needs of the HUD: one tile of the widget, a tile's picture put in an image, and whether the mouse is
 *  freed to point at the HUD.
 *  @typedef {{
 *    tileCell: (tile: StatusTile, dpr: number, picture: number) => HTMLElement,
 *    tilePicture: (image: HTMLImageElement, tile: StatusTile, dpr: number, picture: number) => void,
 *    canPoint: () => boolean,
 *  }} BoxDeps */
/** The box's name, in the player's language. */
export const buffsBoxName = () => t('hud.status.buffs', 'Buffs');

const isTouch = (/** @type {PointerEvent} */ event) => event.pointerType === 'touch' || event.pointerType === 'pen';

/**
 * Builds the box. The caller puts `cell` in the widget and calls `draw` when what it shows changes.
 * @param {BoxDeps} deps
 */
export function createBuffsBox({ tileCell, tilePicture, canPoint }) {
  const element = (/** @type {string} */ tag, /** @type {string} */ className) => {
    const node = document.createElement(tag);
    node.className = className;
    return node;
  };
  const cell = element('div', 'hst-cell buff hst-box');
  const tile = element('span', 'hst-tile');
  const pictures = element('span', 'hst-mosaic');
  const foot = element('span', 'hst-foot');
  const name = element('span', 'hst-name');
  const opened = element('div', 'hst-open');
  const panel = element('div', 'hst-panel');
  tile.append(pictures, foot);
  opened.append(panel);
  cell.append(tile, name, opened);

  /** @type {BoxView|null} */
  let view = null;
  let isOpen = false;
  /** @type {HTMLElement[]} */
  let panelCells = [];

  const drawPanel = () => {
    panelCells = isOpen && view ? view.buffs.map((buff) => tileCell(buff, view.dpr, view.picture)) : [];
    panel.replaceChildren(...panelCells);
  };
  /** @type {ReturnType<typeof setTimeout>|undefined} */
  let shutting;
  const setOpen = (/** @type {boolean} */ open) => {
    clearTimeout(shutting);
    if (isOpen === open) return;
    isOpen = open;
    cell.classList.toggle('hst-opened', open);
    drawPanel();
  };

  /** @param {BoxView} next */
  const draw = (next) => {
    view = next;
    const { buffs, place, picture, dpr } = next;
    name.textContent = buffsBoxName();
    foot.textContent = String(buffs.length);
    cell.setAttribute('aria-label', `${buffsBoxName()}: ${buffs.length}`);
    pictures.replaceChildren(
      ...buffs.slice(0, BOX_PICTURES).map((buff) => {
        const image = /** @type {HTMLImageElement} */ (element('img', 'hst-mini'));
        image.alt = '';
        image.draggable = false;
        tilePicture(image, buff, dpr, picture / 2);
        return image;
      }),
    );
    opened.classList.toggle('hst-aside', place.aside);
    panel.style.gridTemplateColumns = `repeat(${place.columns}, max-content)`;
    panel.style.maxHeight = `${place.height}px`;
    drawPanel();
  };

  cell.addEventListener('mouseenter', () => {
    if (canPoint()) setOpen(true);
  });
  cell.addEventListener('mouseleave', () => {
    clearTimeout(shutting);
    shutting = setTimeout(() => setOpen(false), SHUT_DELAY_MS);
  });
  // a finger has no hover: a tap on the box opens and shuts it, and a tap anywhere else shuts it
  tile.addEventListener('pointerdown', (event) => {
    if (!isTouch(event)) return;
    event.preventDefault();
    event.stopPropagation();
    setOpen(!isOpen);
  });
  const shutOutside = (/** @type {PointerEvent} */ event) => {
    if (isOpen && isTouch(event) && !cell.contains(/** @type {Node} */ (event.target))) setOpen(false);
  };
  globalThis.addEventListener?.('pointerdown', shutOutside, true);

  return {
    /** The box's node, the same one for as long as the HUD stands: a redraw under the pointer leaves it open. */
    cell,
    draw,
    /** Shuts the list. */
    shut: () => setOpen(false),
    /** The open list's cells, none while it is shut. */
    panelCells: () => panelCells,
    /** Lets go of the page's listener and the wait to shut. */
    off: () => {
      clearTimeout(shutting);
      globalThis.removeEventListener?.('pointerdown', shutOutside, true);
    },
  };
}
