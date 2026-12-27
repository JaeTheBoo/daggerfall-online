// @ts-check
// The skulls that say how hard a dungeon far from a city is: one for Outlying, two for Remote and three for Forsaken
// (systems/dungeon/farDungeon.js), and none near a city. One picture, by Tanya Riarey (vendor/riarey-skulls), stood in
// a row on a page and drawn on a canvas. The words beside it say the same, so it is hidden from a screen reader.

/** The picture's own size, which it is always drawn at, and the gap between two, in CSS pixels. */
export const DUNGEON_SKULL = Object.freeze({ width: 15, height: 16, gap: 2 });

/** The picture's URL. */
export const DUNGEON_SKULL_URL = new URL('../../vendor/riarey-skulls/dungeon-skull.png', import.meta.url).href;

/** The height a row of skulls takes under the words it follows, with the gap over it, in CSS pixels. */
export const DUNGEON_SKULL_ROW = DUNGEON_SKULL.height + DUNGEON_SKULL.gap;

/** How many pixels wide a row of `count` skulls stands, a gap between two. @param {number} count */
export const dungeonSkullsWidth = (count) => (count > 0 ? count * (DUNGEON_SKULL.width + DUNGEON_SKULL.gap) - DUNGEON_SKULL.gap : 0);

/**
 * A row of `count` skulls for a page, or null for none.
 * @param {number | null | undefined} count
 * @returns {HTMLElement | null}
 */
export function dungeonSkullRow(count) {
  if (!count) return null;
  const row = document.createElement('span');
  row.className = 'dungeon-skulls';
  row.setAttribute('aria-hidden', 'true');
  for (let i = 0; i < count; i++) {
    const skull = document.createElement('img');
    skull.src = DUNGEON_SKULL_URL;
    skull.alt = '';
    row.append(skull);
  }
  return row;
}

/** The picture for a canvas, made at the first ask. @type {HTMLImageElement | null} */
let picture = null;

/**
 * Draws `count` skulls in a row from `left`, under words that end at `top`, on whole pixels so they stay sharp. Answers false
 * while the picture loads, for a caller to draw again; a picture that can never load leaves the words alone.
 * @param {CanvasRenderingContext2D} context @param {number} count @param {number} left @param {number} top
 */
export function drawDungeonSkulls(context, count, left, top) {
  if (count > 0 && !picture && typeof Image === 'function') picture = Object.assign(new Image(), { src: DUNGEON_SKULL_URL });
  if (!(count > 0) || !picture) return true;
  if (!picture.complete) return false;
  if (picture.naturalWidth === 0) return true;
  const { width, height, gap } = DUNGEON_SKULL;
  const smoothed = context.imageSmoothingEnabled;
  context.imageSmoothingEnabled = false; // each texel stays square on a screen of more pixels
  for (let i = 0; i < count; i++) {
    context.drawImage(picture, Math.round(left) + i * (width + gap), Math.round(top + gap), width, height);
  }
  context.imageSmoothingEnabled = smoothed;
  return true;
}
