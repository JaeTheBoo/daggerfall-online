// @ts-check
// A color as hue, saturation and value: what a dye turns and a color chooser is dragged through.

/** @param {number} r @param {number} g @param {number} b each 0..1
 *  @returns {[number, number, number]} hue 0..360, saturation and value 0..1 */
export function rgbToHsv(r, g, b) {
  const max = Math.max(r, g, b);
  const spread = max - Math.min(r, g, b);
  let hue = 0;
  if (spread > 0) {
    if (max === r) hue = 60 * (((g - b) / spread) % 6);
    else if (max === g) hue = 60 * ((b - r) / spread + 2);
    else hue = 60 * ((r - g) / spread + 4);
  }
  return [(hue + 360) % 360, max > 0 ? spread / max : 0, max];
}

/** @param {number} hue 0..360 @param {number} saturation 0..1 @param {number} value 0..1
 *  @returns {[number, number, number]} red, green and blue, each a whole 0..255 */
export function hsvToRgb(hue, saturation, value) {
  const chroma = value * saturation;
  const second = chroma * (1 - Math.abs(((hue / 60) % 2) - 1));
  const least = value - chroma;
  const sixth = Math.floor(hue / 60) % 6;
  const parts = [
    [chroma, second, 0],
    [second, chroma, 0],
    [0, chroma, second],
    [0, second, chroma],
    [second, 0, chroma],
    [chroma, 0, second],
  ][sixth];
  const byte = (/** @type {number} */ part) => Math.max(0, Math.min(255, Math.round((part + least) * 255)));
  return [byte(parts[0]), byte(parts[1]), byte(parts[2])];
}
