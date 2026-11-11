// @ts-check
// A pixel's town blocks readied before its build reads them. The build reads every block of its own town and, for
// their outlines, of each town on the eight pixels about it, in one task each: a city and its neighbours froze the
// page for seconds. Here the pack files those reads would rebuild are asked of the packs' worker
// (formats/worldData/packAheadClient.js), waited on off the frame, and each block is then read through the door a
// breath apart; a neighbour's outline is kept as soon as its blocks are in. With no worker the reads are the page's
// own, a breath apart. The stream's next pixels have their files asked ahead (`sweep`).
import { blockFileOwed } from '../formats/worldData/worldDataReplacement.js';
import { packAhead } from '../formats/worldData/packAheadClient.js';
import { isWallCarrier } from '../world/townShape.js';
import { inBay } from '../world/tamriel/tamrielFrame.js';

/** How long a build waits on the worker for one town's files before it reads them itself, ms. */
export const BLOCK_AHEAD_WAIT_MS = 20000;
/** How often a waiting build looks again, ms. */
export const BLOCK_AHEAD_POLL_MS = 8;
/** How many of the stream's next pixels have their files asked ahead. */
export const BLOCK_AHEAD_PIXELS = 3;

/** @type {any} */
let _current = null;
/** The world's block-ahead (the towns' host makes one a world), for the stream's sweep. @param {any} ahead */
export function setBlockAhead(ahead) {
  _current = ahead ?? null;
}
/** The stream's queue shown to the world's block-ahead, on the frame. @param {Array<{ px: number, py: number }>} queue */
export const blockAheadSweep = (queue) => _current?.sweep(queue);

/**
 * @param {{ groundLocationAt: (px: number, py: number) => any, maps: any, blocks: any, meets: (loc: any) => boolean,
 *   outlineAt: (px: number, py: number) => any, outlineKept: (px: number, py: number, loc: any) => boolean,
 *   client?: () => any, owed?: typeof blockFileOwed, bay?: (px: number, py: number) => boolean,
 *   sleep?: (ms: number) => Promise<any>, now?: () => number }} deps
 */
export function createBlockAhead({
  groundLocationAt,
  maps,
  blocks,
  meets,
  outlineAt,
  outlineKept,
  client = packAhead,
  owed = blockFileOwed,
  bay = inBay,
  sleep = (ms) => new Promise((r) => setTimeout(r, ms)),
  now = () => performance.now(),
}) {
  /** A town's blocks whose first read would rebuild a pack's file: where each stands in its grid, and the file. */
  function owedOf(/** @type {any} */ loc) {
    const ext = loc?.exterior?.exteriorData,
      out = [],
      seen = new Set();
    if (!ext?.blockNames) return out;
    for (let by = 0; by < ext.height; by++)
      for (let bx = 0; bx < ext.width; bx++) {
        const name = blocks.checkName(ext.blockNames[by * ext.width + bx]);
        if (!name || seen.has(name) || isWallCarrier(name)) continue;
        seen.add(name);
        const o = owed(name, loc.regionIndex, loc.locationIndex);
        if (o) out.push({ bx, by, name, vendor: o.vendor, file: o.file });
      }
    return out;
  }
  /** The towns on the eight pixels about a pixel whose outlines its build would read: [{ x, y, loc }]. */
  function townsAbout(/** @type {number} */ px, /** @type {number} */ py) {
    const out = [];
    for (let dy = -1; dy <= 1; dy++)
      for (let dx = -1; dx <= 1; dx++) {
        const x = px + dx,
          y = py + dy;
        if ((!dx && !dy) || !bay(x, y)) continue;
        const loc = groundLocationAt(x, y);
        if (meets(loc) && !outlineKept(x, y, loc)) out.push({ x, y, loc });
      }
    return out;
  }
  /** One town's owed blocks: asked of the worker and waited on, then each read through the door a breath apart. */
  async function warm(/** @type {any} */ loc, /** @type {() => Promise<any>} */ breathe) {
    const list = owedOf(loc);
    if (!list.length) return 0;
    const still = (/** @type {any} */ o) => owed(o.name, loc.regionIndex, loc.locationIndex) !== null;
    const c = client();
    if (c?.alive) {
      c.need(list.map((o) => [o.vendor, o.file]));
      const until = now() + BLOCK_AHEAD_WAIT_MS;
      while (c.alive && now() < until && list.some((o) => !c.has(o.vendor, o.file) && still(o)))
        await sleep(BLOCK_AHEAD_POLL_MS);
    }
    let read = 0;
    for (const o of list) {
      if (!still(o)) continue; // read since, by another build
      // the read as the town's own layout makes it: the town named first (a pin's or a variant's read), then the block
      blocks.getBlock(blocks.getBlockIndex(blocks.checkName(maps.getRmbBlockName(loc, o.bx, o.by))));
      read++;
      await breathe();
    }
    return read;
  }
  /**
   * Before a pixel's build reads its towns: each neighbour town's blocks made ready and its outline kept, then the
   * build's own places' blocks. Answers how many blocks it read.
   * @param {number} px @param {number} py @param {any[]} places the build's own (its ground's, and what stands on it)
   * @param {() => Promise<any>} breathe
   */
  async function ahead(px, py, places, breathe) {
    let read = 0;
    for (const t of townsAbout(px, py)) {
      read += await warm(t.loc, breathe);
      if (!outlineKept(t.x, t.y, groundLocationAt(t.x, t.y))) outlineAt(t.x, t.y);
    }
    const done = new Set();
    for (const loc of places) {
      if (!loc?.exterior?.exteriorData || done.has(loc)) continue;
      done.add(loc);
      read += await warm(loc, breathe);
    }
    return read;
  }
  let sweptAt = '';
  /**
   * On the frame: the files the stream's next pixels' builds would rebuild, asked of the worker in the queue's order.
   * Looked at again only when the queue's head or what the worker holds has moved.
   * @param {Array<{ px: number, py: number }>} queue
   */
  function sweep(queue) {
    const c = client();
    if (!c?.alive || !queue?.length) return;
    const n = Math.min(queue.length, BLOCK_AHEAD_PIXELS);
    let at = `${c.held}/${c.taken}`;
    for (let i = 0; i < n; i++) at += `;${queue[i].px},${queue[i].py}`;
    if (at === sweptAt) return;
    sweptAt = at;
    const files = [];
    for (let i = 0; i < n; i++) {
      const { px, py } = queue[i];
      for (const t of townsAbout(px, py)) for (const o of owedOf(t.loc)) files.push([o.vendor, o.file]);
      for (const o of owedOf(groundLocationAt(px, py))) files.push([o.vendor, o.file]);
    }
    c.want(files);
  }
  return { ahead, sweep, owedOf, townsAbout };
}
