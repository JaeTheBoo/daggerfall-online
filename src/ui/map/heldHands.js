// @ts-check
// The held map's painting cut once a page and kept: the first cut on the map worker, or on the page where none takes it,
// and every open after it handed the parts at once.
import { SPRITE, cutHands } from './heldSprite.js';
import { mapInkClient } from '../ink/mapInkClient.js';

/** @typedef {{ sheet: any, thumbs: import('./heldSprite.js').CutThumb[] }} HeldParts `sheet` is what drawImage takes */

/** The last painting cut, by its address: a player's own picture is another address. @type {{ href: string, parts: ?HeldParts }} */
let _kept = { href: '', parts: null };
/** The worker's cut under way. @type {?{ href: string, answer: Promise<?HeldParts> }} */
let _cutting = null;

/** @param {number} width @param {number} height */
function pageCanvas(width, height) {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  return canvas;
}
/** @param {string} href @param {?HeldParts} parts */
function keep(href, parts) {
  if (parts) _kept = { href, parts };
  return parts;
}
/**
 * The painting at an address cut on the worker, one job an address: null where no worker takes it.
 * @param {string} href @returns {Promise<?HeldParts>}
 */
function cutAway(href) {
  if (_cutting?.href !== href) {
    const answer = mapInkClient()
      .run('hands', { href })
      .then((parts) => keep(href, parts));
    _cutting = { href, answer };
  }
  return _cutting.answer;
}

/**
 * Cut a painting before a map asks for it. Nothing where no worker takes it.
 * @param {string} href
 */
export function warmHeldParts(href) {
  if (_kept.href !== href && mapInkClient().onWorker) cutAway(href).catch(() => {});
}
/**
 * The loaded painting's parts, handed to `use`: at once where they are kept or no worker takes the cut, else as the
 * worker answers. Null where the page can cut nothing.
 * @param {any} picture the loaded image @param {(parts: ?HeldParts) => void} use
 */
export function takeHeldParts(picture, use) {
  const href = picture.src ?? '';
  if (_kept.parts && _kept.href === href) return use(_kept.parts);
  const cutHere = () => {
    const width = picture.naturalWidth || SPRITE.w,
      height = picture.naturalHeight || SPRITE.h;
    return keep(href, cutHands(picture, width, height, pageCanvas));
  };
  if (!href || !mapInkClient().onWorker) return use(cutHere());
  return cutAway(href)
    .catch(() => null)
    .then((parts) => use(parts ?? cutHere()));
}

/**
 * The parts laid on the stage: the sheet whole, and each thumb where it lies, on a canvas over the ink.
 * @param {HeldParts} parts @param {any} sheet @param {any} hands the stage's two canvases
 * @returns {?import('./heldSprite.js').CutThumb['box'][]} the thumbs' boxes, or null where a canvas gives no 2D context
 */
export function layHeldParts({ sheet: painting, thumbs }, sheet, hands) {
  const sheetCtx = sheet.getContext?.('2d'),
    handsCtx = hands.getContext?.('2d');
  if (!sheetCtx || !handsCtx) return null;
  for (const canvas of [sheet, hands]) {
    canvas.width = painting.width;
    canvas.height = painting.height;
  }
  sheetCtx.drawImage(painting, 0, 0);
  for (const { x, y, width, height, pixels } of thumbs)
    handsCtx.putImageData(new ImageData(pixels, width, height), x, y);
  return thumbs.map(({ box }) => box);
}
