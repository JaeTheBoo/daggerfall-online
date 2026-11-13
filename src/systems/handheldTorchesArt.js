// The torches' pictures. The hands holding a lit torch (112359 record 0, 90 x 205) and a lantern (record 1, 110 x 138)
// and the torch on the floor (112358 record 0, 31 x 34) and doused (record 10) are the sprite forge's renders, at the
// sizes, records and four frames the game reads: the hands the forge's held layers laid flat
// (tools/sprite-forge/fplantern.py), the floor's its item models (tools/sprite-forge/items/torches.py). A lit floor
// frame's emission twin is the frame. The two candles doused are our rule over the player's own lit candle.
import { RAMP } from '../art/ownPainter.js';

/** The renders' folder under the studio (`public/art/studio/forge/torches/`). */
export const TORCH_FOLDER = 'forge/torches';

/** Each picture's render, by name (`archive_record-frame`, an emission twin `_Emission` after it, which is its frame's). */
export const TORCH_ART = Object.freeze(
  Object.fromEntries(
    [
      ...[0, 1].flatMap((record) => [0, 1, 2, 3].map((frame) => `112359_${record}-${frame}`)),
      ...[0, 1, 2, 3].flatMap((frame) => [`112358_0-${frame}`, `112358_0-${frame}_Emission`]),
      '112358_10-0',
    ].map((name) => [name, `${TORCH_FOLDER}/${name.replace(/_Emission$/, '')}.png`]),
  ),
);

/** A candle doused, by our rule, from the player's own lit candle (top-down RGBA in, a new one out): every drawn pixel
 *  above the wax's first solid row that is not wax goes clear - the flame - and a charred wick stands in its place,
 *  a wisp of smoke over it. Wax is a grey pixel (its channels within 40 of each other). Pure. */
export function dousedCandle(pic) {
  const { width, height } = pic;
  const data = pic.data.slice();
  const drawn = (x, y) => data[(y * width + x) * 4 + 3] !== 0;
  const wax = (x, y) => {
    const offset = (y * width + x) * 4;
    return drawn(x, y) && Math.max(data[offset], data[offset + 1], data[offset + 2]) - Math.min(data[offset], data[offset + 1], data[offset + 2]) < 40;
  };
  let top = height;
  for (let y = 0; y < height && top === height; y++) {
    const row = [...Array(width).keys()].filter((x) => drawn(x, y));
    if (row.length >= 3 && row.every((x) => wax(x, y))) top = y;
  }
  let sum = 0, n = 0;
  for (let y = 0; y < top; y++)
    for (let x = 0; x < width; x++)
      if (drawn(x, y) && !wax(x, y)) { data.fill(0, (y * width + x) * 4, (y * width + x) * 4 + 4); sum += x; n++; }
  const out = { width, height, data };
  const pen = { set: (x, y, colour) => { if (x >= 0 && y >= 0 && x < width && y < height) data.set([...colour, 255], (y * width + x) * 4); } };
  const wickX = n ? Math.round(sum / n) : Math.floor(width / 2);
  pen.set(wickX, top - 1, RAMP.black[1]);
  pen.set(wickX, top - 2, RAMP.black[2]);
  pen.set(wickX, top, RAMP.grey[2]);
  for (const [dx, dy, step] of [[0, -4, 3], [1, -5, 4], [1, -6, 3], [0, -8, 4]]) pen.set(wickX + dx, top + dy, RAMP.grey[step]);
  return out;
}
/** The two candles doused: our rule over the player's own lit candle, TEXTURE.210 record 3 or 4 in PAL.PAL. */
export const TORCH_OVER = Object.freeze({
  '112358_11-0': Object.freeze({ from: Object.freeze([210, 3, 0]), pal: 'PAL.PAL' }),
  '112358_12-0': Object.freeze({ from: Object.freeze([210, 4, 0]), pal: 'PAL.PAL' }),
});
