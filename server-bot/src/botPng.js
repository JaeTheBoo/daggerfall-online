// @ts-check
// A PNG read into four bytes a pixel, in the Worker with no canvas: the avatar a welcome card draws. Eight bits a
// sample, not interlaced, in any of PNG's five colour types (with a palette's transparency). Anything else is refused,
// and the card draws the member's initial instead.

/** The most pixels a picture may hold before it is refused, so a hostile file cannot fill the Worker's memory. */
export const PNG_PIXELS_MAX = 1024 * 1024;

/**
 * The zlib stream inflated, but never past `max` bytes: a small file may inflate to gigabytes, and is stopped at the
 * size its header promised. Null past it.
 * @param {Uint8Array} bytes @param {number} max @returns {Promise<Uint8Array | null>}
 */
async function inflate(bytes, max) {
  const { Blob, DecompressionStream } = /** @type {any} */ (globalThis);
  const reader = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('deflate')).getReader();
  const parts = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > max) {
      await reader.cancel().catch(() => {});
      return null;
    }
    parts.push(value);
  }
  const out = new Uint8Array(size);
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
}

/** The samples a pixel holds, by colour type. */
const CHANNELS = Object.freeze({ 0: 1, 2: 3, 3: 1, 4: 2, 6: 4 });

/**
 * A PNG's pixels, or null for one this does not read.
 * @param {Uint8Array} bytes @returns {Promise<{ w: number, h: number, d: Uint8ClampedArray } | null>}
 */
export async function decodePng(bytes) {
  const sign = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
  if (bytes.length < 33 || sign.some((b, i) => bytes[i] !== b)) return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let at = 8;
  let width = 0;
  let height = 0;
  let type = -1;
  /** @type {Uint8Array | null} */
  let palette = null;
  /** @type {Uint8Array | null} */
  let alphas = null;
  const data = [];
  while (at + 8 <= bytes.length) {
    const size = view.getUint32(at);
    const kind = String.fromCharCode(...bytes.subarray(at + 4, at + 8));
    const body = bytes.subarray(at + 8, at + 8 + size);
    if (body.length !== size) return null;
    if (kind === 'IHDR') {
      width = view.getUint32(at + 8);
      height = view.getUint32(at + 12);
      const depth = body[8];
      type = body[9];
      if (depth !== 8 || body[12] !== 0 || !(type in CHANNELS)) return null;
      if (!width || !height || width * height > PNG_PIXELS_MAX) return null;
    } else if (kind === 'PLTE') palette = body;
    else if (kind === 'tRNS') alphas = body;
    else if (kind === 'IDAT') data.push(body);
    else if (kind === 'IEND') break;
    at += 12 + size;
  }
  if (type < 0 || !data.length || (type === 3 && !palette)) return null;
  const joined = new Uint8Array(data.reduce((n, part) => n + part.length, 0));
  let put = 0;
  for (const part of data) {
    joined.set(part, put);
    put += part.length;
  }
  const per = CHANNELS[/** @type {0 | 2 | 3 | 4 | 6} */ (type)];
  const stride = width * per;
  const raw = await inflate(joined, height * (stride + 1)).catch(() => null);
  if (!raw || raw.length < height * (stride + 1)) return null;
  const rows = new Uint8Array(height * stride);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    for (let i = 0; i < stride; i++) {
      const left = i >= per ? rows[y * stride + i - per] : 0;
      const up = y > 0 ? rows[(y - 1) * stride + i] : 0;
      const corner = i >= per && y > 0 ? rows[(y - 1) * stride + i - per] : 0;
      const byte = raw[y * (stride + 1) + 1 + i];
      let guess = 0;
      if (filter === 1) guess = left;
      else if (filter === 2) guess = up;
      else if (filter === 3) guess = (left + up) >> 1;
      else if (filter === 4) {
        const estimate = left + up - corner;
        const toLeft = Math.abs(estimate - left);
        const toUp = Math.abs(estimate - up);
        const toCorner = Math.abs(estimate - corner);
        guess = toLeft <= toUp && toLeft <= toCorner ? left : toUp <= toCorner ? up : corner;
      } else if (filter !== 0) return null;
      rows[y * stride + i] = (byte + guess) & 255;
    }
  }
  const pixels = new Uint8ClampedArray(width * height * 4);
  for (let px = 0; px < width * height; px++) {
    const src = px * per;
    const out = px * 4;
    if (type === 6) pixels.set(rows.subarray(src, src + 4), out);
    else if (type === 2) pixels.set([rows[src], rows[src + 1], rows[src + 2], 255], out);
    else if (type === 0) pixels.set([rows[src], rows[src], rows[src], 255], out);
    else if (type === 4) pixels.set([rows[src], rows[src], rows[src], rows[src + 1]], out);
    else {
      const index = rows[src];
      const colour = /** @type {Uint8Array} */ (palette);
      pixels.set(
        [colour[index * 3] ?? 0, colour[index * 3 + 1] ?? 0, colour[index * 3 + 2] ?? 0, alphas?.[index] ?? 255],
        out,
      );
    }
  }
  return { w: width, h: height, d: pixels };
}
