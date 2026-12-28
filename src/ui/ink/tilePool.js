// @ts-check
// The held map's tiles of the land past the Bay painted on workers (mapInkWorker.js), a few at once, so a zoom out over
// the continent fills while the page only draws what has come. Each worker holds its own copy of the roads and the
// waters, and is sent a road tile when a tile it is to paint first reaches it, or when the roads on it have moved.
import { createJobClient } from '../../systems/threads/jobClient.js';
import { arenaRoadsLayer, arenaRoadTiles, packRoadTiles, roadTileKey, ROAD_TILE } from '../../world/arenaRoads.js';
import { watersInk, watersInkVersion } from '../../world/tamriel/watersInk.js';
import { TILE_PX } from '../tamrielTiles.js';
import { ROAD_READ_RIM } from './pastBayPaint.js';
import { makeMapInkWorker } from './mapInkClient.js';

/** @typedef {import('./tilePaintJob.js').TileRequest} TileRequest */

/** How many tiles a worker is given at once: the one it paints and the next, so it never waits on the page's frame. */
export const TILES_A_WORKER = 2;
/** The most workers a pool has: a view's twenty-odd tiles are filled in some ten frames by three. */
export const MOST_WORKERS = 3;
/** How long a pool no map uses keeps its workers, ms: a map opened again soon finds them warm. */
export const POOL_REST_MS = 60000;

/**
 * How many workers a machine's cores are worth: half of them less the page's own, one at the least.
 * @param {number} [cores]
 */
export const workersFor = (cores = globalThis.navigator?.hardwareConcurrency ?? 1) =>
  Math.min(MOST_WORKERS, Math.max(1, Math.floor(cores / 2) - 1));

/**
 * The road tiles a tile's paint reads, rim and all, that hold any road.
 * @param {TileRequest} request
 * @returns {number[]}
 */
function roadTilesUnder({ view, dpr }) {
  const span = TILE_PX / (dpr * view.scale),
    stamps = arenaRoadTiles();
  const tileOf = (/** @type {number} */ at) => Math.floor(at / ROAD_TILE);
  const keys = [];
  for (let ty = tileOf(view.oy) - ROAD_READ_RIM; ty <= tileOf(view.oy + span) + ROAD_READ_RIM; ty++) {
    for (let tx = tileOf(view.ox) - ROAD_READ_RIM; tx <= tileOf(view.ox + span) + ROAD_READ_RIM; tx++) {
      const key = roadTileKey(tx, ty);
      if (stamps.has(key)) keys.push(key);
    }
  }
  return keys;
}

/**
 * One worker, with what it has been sent.
 * @param {() => any} makeWorker @param {string | undefined} search
 */
function createHand(makeWorker, search) {
  /** The road tiles it holds, by the install that had last moved each as it was sent. @type {Map<number, number>} */
  let sentRoads = new Map();
  let sentLayer = /** @type {any} */ (null);
  let sentWaters = 0;
  let painting = 0;
  const client = createJobClient({
    name: 'maptiles',
    makeWorker: () => {
      sentRoads = new Map();
      return makeWorker();
    },
    // no picture: the page paints the tile itself
    runHere: () => null,
    messageOf: (_kind, request) => {
      const stamps = arenaRoadTiles();
      const owed = roadTilesUnder(request).filter((key) => sentRoads.get(key) !== stamps.get(key));
      for (const key of owed) sentRoads.set(key, stamps.get(key) ?? 0);
      const roads = owed.length ? packRoadTiles(owed) : null;
      return { message: { ...request, roads }, transfer: roads ? [roads.bytes.buffer] : [] };
    },
    search,
  });
  /** The lands' layers as they stand, told before a tile that would be painted off the last ones. */
  const tellMoved = () => {
    const layer = arenaRoadsLayer();
    if (sentLayer !== layer) {
      sentLayer = layer;
      if (sentRoads.size) client.setState('dropRoads', null);
      sentRoads = new Map();
    }
    if (sentWaters !== watersInkVersion()) {
      sentWaters = watersInkVersion();
      client.setState('waters', watersInk());
    }
  };
  return {
    get isOpen() {
      return client.onWorker;
    },
    get painting() {
      return painting;
    },
    /** @param {TileRequest} request @returns {Promise<any>} */
    async paint(request) {
      painting++;
      try {
        tellMoved();
        return await client.run('tile', request);
      } finally {
        painting--;
      }
    },
    dispose: () => client.dispose(),
  };
}

/**
 * A pool of tile painters, its workers made at the first tile.
 * @param {{ makeWorker?: () => any, count?: number, search?: string }} [options] the tests' worker, count and query
 */
export function createTilePool({ makeWorker = makeMapInkWorker, count = workersFor(), search } = {}) {
  /** @type {ReturnType<typeof createHand>[]} */
  let hands = [];
  const handsNow = () => {
    if (!hands.length) hands = Array.from({ length: count }, () => createHand(makeWorker, search));
    return hands;
  };
  return {
    /** Whether a worker takes tiles at all; with none the page paints them. */
    get isOpen() {
      return handsNow().some((hand) => hand.isOpen);
    },
    /**
     * A tile's picture, made by the worker with the least to do: null where each has its fill, and a promise of null
     * where the worker could not paint it.
     * @param {() => TileRequest} requestOf read only when a worker takes it
     * @returns {?Promise<?ImageBitmap>}
     */
    paint(requestOf) {
      const free = handsNow().filter((hand) => hand.isOpen && hand.painting < TILES_A_WORKER);
      if (!free.length) return null;
      const hand = free.reduce((least, other) => (other.painting < least.painting ? other : least));
      return hand.paint(requestOf());
    },
    /** The workers let go; the next tile makes them again. */
    rest() {
      for (const hand of hands) hand.dispose();
      hands = [];
    },
  };
}

/** @type {?ReturnType<typeof createTilePool>} */
let _pool = null;
/** @type {any} */
let _resting = null;
/** The page's pool, for a map that opens: kept warm while one is open and POOL_REST_MS past it. */
export function tilePool() {
  clearTimeout(_resting);
  return (_pool ??= createTilePool());
}
/** The map that used the pool has closed. */
export function restTilePool() {
  if (!_pool) return;
  clearTimeout(_resting);
  _resting = setTimeout(() => _pool?.rest(), POOL_REST_MS);
  _resting.unref?.();
}
