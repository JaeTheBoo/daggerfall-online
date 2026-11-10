// The crossbow strip's image laws: the 1-bit cut, a crop, the opaque box of a frame and the one box a cycle shares, and
// the enchanted shimmer. A leaf: the art loader (combat/crossbow/crossbowArt.js) and its tests read these without the
// texture pipeline.

/** THE 1-BIT CUT: alpha to 0 or 255 at `cut` (128 is drawScreenQuad's 0.5). Mutates `img.data`; answers how many soft
 *  texels it cleared. */
export function hardenAlpha(img, cut = 128) {
  const { data } = img;
  let cleared = 0;
  for (let p = 3; p < data.length; p += 4) {
    if (data[p] >= cut) data[p] = 255;
    else {
      if (data[p]) cleared++;
      data[p] = 0;
    }
  }
  return cleared;
}

/** An image cropped to `box`. Pure. */
export function cropImage(img, box) {
  const out = new Uint8ClampedArray(box.w * box.h * 4);
  for (let y = 0; y < box.h; y++) {
    const src = ((y + box.y) * img.width + box.x) * 4;
    for (let k = 0; k < box.w * 4; k++) out[y * box.w * 4 + k] = img.data[src + k];
  }
  return { width: box.w, height: box.h, data: out };
}

/** The box of everything still opaque, or null for an empty frame. */
export function contentBox(img) {
  const { width: w, height: h, data } = img;
  let x0 = w,
    y0 = h,
    x1 = -1,
    y1 = -1;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (data[(y * w + x) * 4 + 3] === 0) continue;
      if (x < x0) x0 = x;
      if (x > x1) x1 = x;
      if (y < y0) y0 = y;
      if (y > y1) y1 = y;
    }
  }
  return x1 < 0 ? null : { x: x0, y: y0, w: x1 - x0 + 1, h: y1 - y0 + 1 };
}

/**
 * THE ONE BOX EVERY FRAME SHARES. Each frame trimmed to its own content and bottom-anchored would slide the crossbow
 * under the string's travel and the lowered frames; the cells are registered to each other by construction, so one
 * union box, applied to all of them, keeps that registration.
 */
export function unionBox(boxes) {
  const live = boxes.filter(Boolean);
  if (!live.length) return null;
  const x0 = Math.min(...live.map((b) => b.x));
  const y0 = Math.min(...live.map((b) => b.y));
  const x1 = Math.max(...live.map((b) => b.x + b.w));
  const y1 = Math.max(...live.map((b) => b.y + b.h));
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}

/**
 * THE ENCHANTED SHIMMER: a blue-violet pull over the frame, the bright parts pulled hardest, so the highlights read as
 * charged and the shadowed wood and steel stay what they are. Mutates and answers `rgba`.
 */
export const MAGIC_TINT = Object.freeze({ r: 0.42, g: 0.7, b: 1.85, lift: 64, pull: 0.88 });

export function shimmer(rgba) {
  const d = rgba.data;
  const { r: tr, g: tg, b: tb, lift, pull } = MAGIC_TINT;
  for (let i = 0; i < d.length; i += 4) {
    if (d[i + 3] === 0) continue;
    const lum = (d[i] * 0.299 + d[i + 1] * 0.587 + d[i + 2] * 0.114) / 255;
    const k = pull * (0.35 + 0.65 * lum); // the bright parts take it hardest
    const glow = lift * lum * lum;
    d[i] = d[i] * (1 - k) + (d[i] * tr + glow) * k;
    d[i + 1] = d[i + 1] * (1 - k) + (d[i + 1] * tg + glow) * k;
    d[i + 2] = d[i + 2] * (1 - k) + Math.min(255, d[i + 2] * tb + glow) * k;
  }
  return rgba;
}
