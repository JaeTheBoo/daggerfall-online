// @ts-check
// The painting the held map lies on, cut for the stage: its cuffs run on past the frame that cut them, and each thumb
// keyed out of its zone to lie over the ink. Pure over pixels and a canvas its caller makes, so a worker cuts it
// (ink/mapInkWorker.js) and the page does where there is none.

/** The painting's own pixels, and the stage's aspect. */
export const SPRITE = Object.freeze({ w: 1648, h: 1086 });
/**
 * Where the thumbs rest on the sheet, as fractions of the painting. In each zone the thumb is found and laid back over
 * the ink; the rest is paper and lets the ink through. `side` names the edge the thumb reaches in from, so each zone
 * starts on that hand, outside the sheet. Drawn generously: a dark speck a wide zone sweeps up is dropped as an island,
 * and a narrow one would clip the thumb.
 */
export const THUMB_ZONES = Object.freeze([
  Object.freeze({ x0: 0.19, x1: 0.3, y0: 0.4, y1: 0.725, side: 'left' }),
  Object.freeze({ x0: 0.7, x1: 0.81, y0: 0.4, y1: 0.725, side: 'right' }),
]);
/**
 * What a pixel's red minus its blue must be under to seed the thumb's blob. The sheet is parchment, warm all through,
 * and the gauntlets are steel, so colour parts them where brightness cannot: the sheet's burnt border is darker than
 * the glove's lit ridges. Under this line stand a third of the thumb and five pixels of the sheet
 * (tools/heldMapArtProbe.mjs), and those five are dropped as islands.
 */
export const HAND_CHROMA = 75;
/** The radius of the blob's close, painting pixels: a gap of at most twice this is bridged, and the thumb's outline is
 *  left where it was but against a zone's own edge. */
export const THUMB_GROW = 4;
/**
 * Where on the painting's height an arm the frame cut ends at the highest. A column whose paint ends at or under this
 * is an arm to run on; one that ends over it is the hand's own silhouette. The gap between the two is 23 rows on this
 * painting (tools/heldMapArtProbe.mjs), so a repainted arm needs it measured again.
 */
export const CUFF_BAND = 0.827;
/** An alpha a pixel the painter put there has over: the soft fringe round it is half air, and its colour run down the
 *  screen would paint a streak the arm never had. */
const PAINTED_ALPHA = 128;

/**
 * The arms run off the painting's foot: each column whose paint ends in the cuff band has its lowest painted pixel
 * carried straight down. In place, over the painting's RGBA bytes.
 * @template {ArrayLike<number> & { [i: number]: number }} Pixels
 * @param {Pixels} data @param {number} w @param {number} h @param {number} [foot] @param {number} [alphaMin]
 * @returns {Pixels}
 */
export function extendCuffs(data, w, h, foot = CUFF_BAND, alphaMin = PAINTED_ALPHA) {
  const band = foot * h;
  for (let x = 0; x < w; x++) {
    let last = h - 1;
    while (last >= 0 && data[(last * w + x) * 4 + 3] <= alphaMin) last--;
    if (last < band || last >= h - 1) continue; // not a column the frame cut
    const from = (last * w + x) * 4;
    for (let y = last + 1; y < h; y++) {
      const to = (y * w + x) * 4;
      for (let channel = 0; channel < 3; channel++) data[to + channel] = data[from + channel];
      data[to + 3] = 255;
    }
  }
  return data;
}

/**
 * The box round the pixels keyThumbPixels kept in a zone, as fractions of the whole painting, or null where it kept
 * none (its caller falls back to the zone).
 * @param {ArrayLike<number>} data the zone's RGBA @param {number} zw @param {number} zh the zone's size
 * @param {number} x0 @param {number} y0 the zone's corner @param {number} sw @param {number} sh the painting's size
 */
export function thumbBox(data, zw, zh, x0, y0, sw, sh) {
  let left = Infinity,
    top = Infinity,
    right = -Infinity,
    bottom = -Infinity;
  for (let y = 0; y < zh; y++) {
    for (let x = 0; x < zw; x++) {
      if (!data[(y * zw + x) * 4 + 3]) continue;
      left = Math.min(left, x);
      right = Math.max(right, x);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y);
    }
  }
  if (!(right >= left) || !(sw > 0) || !(sh > 0)) return null;
  return {
    x0: (x0 + left) / sw,
    x1: (x0 + right + 1) / sw,
    y0: (y0 + top) / sh,
    y1: (y0 + bottom + 1) / sh,
  };
}

/**
 * Mark every pixel reached from the seeds through ones that pass, four ways.
 * @param {Uint8Array} marked @param {number[]} seeds already marked @param {number} w @param {number} h
 * @param {(i: number) => boolean} passes
 */
function flood(marked, seeds, w, h, passes) {
  const stack = seeds;
  const reach = (/** @type {number} */ i) => {
    if (marked[i] || !passes(i)) return;
    marked[i] = 1;
    stack.push(i);
  };
  while (stack.length) {
    const i = /** @type {number} */ (stack.pop());
    const x = i % w,
      y = (i - x) / w;
    if (x > 0) reach(i - 1);
    if (x < w - 1) reach(i + 1);
    if (y > 0) reach(i - w);
    if (y < h - 1) reach(i + w);
  }
}
/**
 * Move the blob's edge by one pixel: every pixel of `from`'s kind that touches one of the other becomes it. The ring is
 * gathered whole before any of it is taken, so a pass moves the edge once and not by the zone's width. A zone's own
 * edge counts as neither: the thumb runs on into the hand there.
 * @param {Uint8Array} keep @param {0 | 1} from @param {number} w @param {number} h
 */
function moveEdge(keep, from, w, h) {
  const ring = [];
  for (let i = 0; i < w * h; i++) {
    if (keep[i] !== from) continue;
    const x = i % w,
      y = (i - x) / w;
    const isEdge =
      (x > 0 && keep[i - 1] !== from) ||
      (x < w - 1 && keep[i + 1] !== from) ||
      (y > 0 && keep[i - w] !== from) ||
      (y < h - 1 && keep[i + w] !== from);
    if (isEdge) ring.push(i);
  }
  for (const i of ring) keep[i] = from ? 0 : 1;
}

/**
 * The thumb alone in a zone, everything else clear, in place over the zone's RGBA bytes. It is flooded over the steel
 * (red minus blue under `chroma`) from the column nearest its own hand, so the sheet's cracks and stains are never
 * reached; closed by `grow`, which bridges the warm lit bands; and filled, which takes the highlights left inside.
 * @template {ArrayLike<number> & { [i: number]: number }} Pixels
 * @param {Pixels} data @param {number} w @param {number} h @param {string} [side] the zone's edge the thumb enters by
 * @param {number} [chroma] @param {number} [grow] @returns {Pixels}
 */
export function keyThumbPixels(data, w, h, side = 'left', chroma = HAND_CHROMA, grow = THUMB_GROW) {
  const count = w * h;
  if (count <= 0 || data.length < 4 * count) return data;
  // a clear pixel has no colour to read: it reads as steel, and the flood would run out through the ground round the hand
  const isSteel = (/** @type {number} */ i) =>
    data[i * 4 + 3] > PAINTED_ALPHA && data[i * 4] - data[i * 4 + 2] < chroma;
  const keep = new Uint8Array(count);
  const markAll = (/** @type {Uint8Array} */ marked, /** @type {number[]} */ pixels) => {
    const fresh = [...new Set(pixels)];
    for (const i of fresh) marked[i] = 1;
    return fresh;
  };
  const column = side === 'right' ? w - 1 : 0;
  const hand = Array.from({ length: h }, (_, y) => y * w + column).filter(isSteel);
  flood(keep, markAll(keep, hand), w, h, isSteel);
  for (let ring = 0; ring < grow; ring++) moveEdge(keep, 0, w, h);
  for (let ring = 0; ring < grow; ring++) moveEdge(keep, 1, w, h);
  // the fill: whatever the outside cannot reach is inside the thumb
  const open = new Uint8Array(count);
  const rim = [];
  for (let y = 0; y < h; y++) rim.push(y * w, y * w + w - 1);
  for (let x = 0; x < w; x++) rim.push(x, (h - 1) * w + x);
  const isOutside = (/** @type {number} */ i) => !keep[i];
  flood(open, markAll(open, rim.filter(isOutside)), w, h, isOutside);
  for (let i = 0; i < count; i++) if (open[i]) data[i * 4 + 3] = 0;
  return data;
}

/**
 * A thumb cut from the painting: its zone's pixels with everything but the thumb clear, where they lie, and the box
 * round what was kept.
 * @typedef {{ x: number, y: number, width: number, height: number, pixels: Uint8ClampedArray<ArrayBuffer>,
 *   box: ReturnType<typeof thumbBox> }} CutThumb
 */
/** @param {Uint8ClampedArray} data the painting's RGBA @param {number} w @param {number} h
 *  @param {typeof THUMB_ZONES[number]} zone @returns {CutThumb} */
function cutThumb(data, w, h, zone) {
  const x = Math.floor(zone.x0 * w),
    y = Math.floor(zone.y0 * h),
    width = Math.ceil((zone.x1 - zone.x0) * w),
    height = Math.ceil((zone.y1 - zone.y0) * h);
  const pixels = new Uint8ClampedArray(4 * width * height);
  for (let row = 0; row < height; row++) {
    const from = 4 * ((y + row) * w + x);
    pixels.set(data.subarray(from, from + 4 * width), 4 * row * width);
  }
  keyThumbPixels(pixels, width, height, zone.side);
  return { x, y, width, height, pixels, box: thumbBox(pixels, width, height, x, y, w, h) };
}

/**
 * The painting cut for the stage: the sheet with its cuffs run on, on a canvas, and each zone's thumb; or null where a
 * canvas gives no 2D context.
 * @param {any} picture what drawImage takes @param {number} w @param {number} h
 * @param {(width: number, height: number) => any} makeCanvas
 * @returns {?{ sheet: any, thumbs: CutThumb[] }}
 */
export function cutHands(picture, w, h, makeCanvas) {
  const sheet = makeCanvas(w, h);
  // read back whole, once: kept in the processor's memory
  const ctx = sheet.getContext?.('2d', { willReadFrequently: true });
  if (!ctx) return null;
  ctx.drawImage(picture, 0, 0, w, h);
  const image = ctx.getImageData(0, 0, w, h);
  const thumbs = THUMB_ZONES.map((zone) => cutThumb(image.data, w, h, zone));
  extendCuffs(image.data, w, h);
  ctx.putImageData(image, 0, 0);
  return { sheet, thumbs };
}
