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
  if (!bytes || bytes.length < 8 || SIGNATURE.some((b, i) => bytes[i] !== b)) return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  for (let at = 8; at + 8 <= bytes.length;) {
    const length = view.getUint32(at);
    const type = String.fromCharCode(bytes[at + 4], bytes[at + 5], bytes[at + 6], bytes[at + 7]);
    if (type === 'IDAT' || type === 'IEND') return null;
    if (type === 'oFFs' && length === 9 && at + 17 <= bytes.length) {
      return bytes[at + 16] === 0 ? { x: view.getInt32(at + 8), y: view.getInt32(at + 12) } : null;
    }
    at += 12 + length;
  }
  return null;
}
