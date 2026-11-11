// @ts-check
// A PNG's own place: its `oFFs` chunk (PNG 1.2 extensions), the image's offset from a frame's top left, in pixels. The
// sprite forge writes it on a doll picture larger than Daggerfall's record box (tools/sprite-forge/stage.py), so the
// doll draws the whole piece at its own place, as a mod's paper-doll rect is drawn.

const SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];

/**
 * The offset a PNG's `oFFs` chunk gives in pixels, or null: no chunk before the image data, a unit other than pixels,
 * or bytes that are no PNG.
 * @param {Uint8Array | null | undefined} bytes
 * @returns {{ x: number, y: number } | null}
 */
export function pngOffset(bytes) {
  const chunk = chunkBefore(bytes, 'oFFs', 9);
  return chunk && chunk.bytes[chunk.at + 8] === 0 ? { x: chunk.view.getInt32(chunk.at), y: chunk.view.getInt32(chunk.at + 4) } : null;
}

/**
 * Where Daggerfall's box lies in a picture grown past it, from the PNG's `boXs` chunk (a private one the sprite forge
 * writes, tools/sprite-forge/stage.py): x and y in the picture, width and height. The game lays the box out as it lays
 * a classic frame and draws the picture round it. Null: no chunk before the image data, or bytes that are no PNG.
 * @param {Uint8Array | null | undefined} bytes
 * @returns {{ x: number, y: number, width: number, height: number } | null}
 */
export function pngBox(bytes) {
  const chunk = chunkBefore(bytes, 'boXs', 16);
  if (!chunk) return null;
  const { view, at } = chunk;
  const box = { x: view.getInt32(at), y: view.getInt32(at + 4), width: view.getInt32(at + 8), height: view.getInt32(at + 12) };
  return box.width > 0 && box.height > 0 ? box : null;
}

/** A chunk of `type` and `length` before the image data: the view, the bytes and where its data starts, or null. */
function chunkBefore(/** @type {Uint8Array | null | undefined} */ bytes, /** @type {string} */ type, /** @type {number} */ length) {
  if (!bytes || bytes.length < 8 || SIGNATURE.some((b, i) => bytes[i] !== b)) return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  for (let at = 8; at + 8 <= bytes.length;) {
    const size = view.getUint32(at);
    const name = String.fromCharCode(bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]);
    if (name === 'IDAT' || name === 'IEND') return null;
    if (name === type && size === length && at + 8 + length <= bytes.length) return { view, bytes, at: at + 8 };
    at += 12 + size;
  }
  return null;
}
