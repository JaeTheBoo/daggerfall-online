// The sprite forge's renders as a door's test reads them: from the tree, decoded in node, and held to what every forge
// render is - a PNG whose texels are drawn or clear, a clear texel black - and to the door that wears it.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import assert from 'node:assert/strict';
import { readPng } from '../../tools/pngIO.mjs';

const ROOT = new URL('../../', import.meta.url).pathname;

/** A render's file in the tree, by its path under the studio (`forge/lockpick/38321_0-0.png`). */
export const studioFile = (path) => join(ROOT, 'public/art/studio', path);

/** A render as the tree holds it: its bytes and its RGBA. */
export function forgeRender(path) {
  const bytes = readFileSync(studioFile(path));
  return { bytes, ...readPng(bytes) };
}

/** The door's fetch, served from the tree. */
export const fromTree = async (path) => new Uint8Array(readFileSync(studioFile(path)));

/** The texture door's decoder, in node. */
export async function decodeInNode(bytes) {
  const { width, height, data } = readPng(bytes);
  return { width, height, data: new Uint8Array(data) };
}

/** Hold a render to what every forge render is: drawn or clear, a clear texel black, `least` texels drawn. */
export function assertForgeRender({ width, height, data }, what, least = 20) {
  let drawn = 0;
  for (let o = 0; o < width * height * 4; o += 4) {
    assert.ok(data[o + 3] === 0 || data[o + 3] === 255, `${what}: a texel is drawn or clear, never half`);
    if (data[o + 3]) drawn++;
    else assert.deepEqual([data[o], data[o + 1], data[o + 2]], [0, 0, 0], `${what}: a clear texel is black`);
  }
  assert.ok(drawn >= least, `${what}: shows something (${drawn} texels)`);
  return drawn;
}

/** Hold a door's registered entry to the forge's stand-in: its record, a stand-in, snapped as decoded, never grained,
 *  fetching its own render. */
export async function assertForgeStandIn(entry, { archive, record, frame = 0, path }, asked) {
  assert.deepEqual([entry.archive, entry.record, entry.frame ?? 0], [archive, record, frame], `${path}: its record`);
  assert.equal(entry.standIn, true, `${path}: a stand-in of its archive`);
  assert.equal(entry.look, true, `${path}: snapped to the player's palette as decoded`);
  assert.ok(!entry.grain, `${path}: never grained`);
  assert.equal(typeof entry.build, 'undefined', `${path}: nothing painted`);
  const bytes = await entry.load();
  assert.deepEqual([...bytes.subarray(0, 64)], [...forgeRender(path).bytes.subarray(0, 64)], `${path}: its own render`);
  if (asked) assert.ok(asked.includes(path), `${path}: fetched by its path`);
}

/** The browser's decode (createImageBitmap and OffscreenCanvas) answered in node, for a test that drives a door with
 *  no decode of its own, as the game does. Answers the restore. */
export function browserDecode() {
  const had = { createImageBitmap: globalThis.createImageBitmap, OffscreenCanvas: globalThis.OffscreenCanvas };
  globalThis.createImageBitmap = async (blob) => readPng(new Uint8Array(await blob.arrayBuffer()));
  globalThis.OffscreenCanvas = class { constructor() { this.img = null; } getContext() { return { drawImage: (img) => { this.img = img; }, getImageData: () => this.img }; } };
  return () => Object.assign(globalThis, had);
}
