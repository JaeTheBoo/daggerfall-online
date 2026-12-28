// The held map's lines, tiles and hands made on its workers: a job's answer is the page's own, a land that moves on the
// way is asked for again, and a page with no worker makes the same things itself.
import '../../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { createJobClient } from '../../../src/systems/threads/jobClient.js';
import { setMapInkClient, mapInkClient, onMapInkLanded } from '../../../src/ui/ink/mapInkClient.js';
import { bayChains, unpackBayChains } from '../../../src/ui/ink/bayChains.js';
import { bayGrids } from '../../../src/ui/ink/bayGrids.js';
import { bayChainsFor, warmBayChains, WARM_SLICE_MS } from '../../../src/ui/ink/bayChainsKeep.js';
import { createTilePool, workersFor, TILES_A_WORKER, MOST_WORKERS } from '../../../src/ui/ink/tilePool.js';
import { createTilePainter } from '../../../src/ui/ink/tilePaintJob.js';
import { tileRequest } from '../../../src/ui/pastBayTiles.js';
import { tamrielInkFor, tracedChains, setTracedScheduler } from '../../../src/ui/tamrielInk.js';
import { TILE_PX } from '../../../src/ui/tamrielTiles.js';
import { setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { setWatersInk } from '../../../src/world/tamriel/watersInk.js';
import { setArenaRoads, mergeArenaRoads, beyondKey } from '../../../src/world/arenaRoads.js';
import { DIR } from '../../../src/world/road/roadNetwork.js';
import { CLIMATES, LOCATION_TYPES } from '../../../src/formats/mapsFile.js';
import { mapInkThread } from '../../mapInkThread.mjs';
import { recordingCanvas } from '../../drawCalls.mjs';

const pools = [];
afterEach(() => {
  setMapInkClient(null);
  setTracedScheduler(null);
  setTamrielTrace(null);
  setTamrielFit(null);
  setArenaRoads(null);
  setWatersInk(null);
  for (const pool of pools.splice(0)) pool.rest();
});

/** The page's client over a thread, or over a worker the test drives by hand. */
const useWorker = (makeWorker = mapInkThread, runHere = () => null) =>
  setMapInkClient(createJobClient({ name: 'mapink', makeWorker, runHere, log: { warn() {} } }));
/** Resolves at the next piece of ink to land. */
const nextLanding = () =>
  new Promise((resolve) => {
    const stop = onMapInkLanded(() => {
      stop();
      resolve();
    });
  });

/** A bay of 48 by 32 pixels: two regions of land round a gulf, a ridge, a road and a track. */
function bay() {
  const width = 48,
    height = 32,
    heightBytes = new Uint8Array(width * height).fill(40),
    roads = new Uint8Array(width * height),
    tracks = new Uint8Array(width * height);
  for (let x = 4; x < 20; x++) heightBytes[6 * width + x] = heightBytes[7 * width + x] = 120;
  for (let x = 3; x < 30; x++) {
    roads[20 * width + x] = (x > 3 ? DIR.W : 0) | (x < 29 ? DIR.E : 0);
    tracks[26 * width + x] = (x > 3 ? DIR.W : 0) | (x < 29 ? DIR.E : 0);
  }
  return {
    width,
    height,
    heightBytes,
    climateAt: (x, y) => (Math.hypot(x - 36, y - 10) < 7 ? CLIMATES.Ocean : CLIMATES.Woodlands),
    regionAt: (x) => (x < 24 ? 3 : 5),
    regionCount: 62,
    roads: { roads, tracks, source: 'basic-roads' },
  };
}

test("the Bay's lines off the worker are the page's own, packed to cross and read back whole", async () => {
  useWorker();
  const grids = bayGrids(bay());
  const here = bayChains(grids);
  assert.ok(here.coast.length && here.borders.length && here.roads.length && here.tracks.length, 'the fixture holds every line');
  assert.ok(here.highBands.near.some(({ peak }) => peak), 'and a peak');
  assert.deepEqual(unpackBayChains(await mapInkClient().run('bayChains', grids)), here);
});

test("a map opened while the worker makes the Bay's lines stands without them, and is told as they land; a network that lands later keeps the last lines up meanwhile", async () => {
  useWorker();
  const source = bay();
  const first = bayChainsFor(source);
  assert.deepEqual([first.isPending, first.chains.coast.length], [true, 0]);
  assert.equal(bayChainsFor(source), first, 'asked for once');
  await nextLanding();
  assert.equal(first.isPending, false);
  assert.deepEqual(first.chains, bayChains(bayGrids(source)));
  const later = bayChainsFor({ ...source, roads: null });
  assert.deepEqual([later.isPending, later.chains.roads.length], [true, first.chains.roads.length]);
  await nextLanding();
  assert.equal(later.chains.roads.length, 0);
});

test("with no worker the Bay's lines are made at the ask, whole, and nothing is warmed", async () => {
  const source = bay();
  await warmBayChains(source, { turn: () => assert.fail('no idle time is taken') });
  const made = bayChainsFor(source);
  assert.equal(made.isPending, false);
  assert.deepEqual(made.chains, bayChains(bayGrids(source)));
  assert.equal(bayChainsFor(source), made, 'kept');
});

test('the warm-up reads the Bay a slice an idle moment, and a map opened part way takes the rest at once', async () => {
  useWorker();
  let clock = 0,
    turns = 0;
  const now = () => (clock += WARM_SLICE_MS / 4);
  const source = bay();
  const landed = nextLanding();
  await warmBayChains(source, { now, turn: async () => void turns++ });
  assert.ok(turns > 2 && turns < source.height, `${turns} idle moments`);
  await landed;
  assert.deepEqual(bayChainsFor(source).chains, bayChains(bayGrids(source)));

  const opened = bay();
  let asked = null;
  const landedAgain = nextLanding();
  await warmBayChains(opened, { now, turn: async () => void (asked ??= turns++ > 0 ? bayChainsFor(opened) : null) });
  assert.equal(asked.isPending, true);
  await landedAgain;
  assert.deepEqual(asked.chains, bayChains(bayGrids(opened)), 'one set, made of every row');
});

/** A 40 x 30 picture: the sea round a block of three provinces. */
function picture() {
  const w = 40,
    h = 30,
    land = new Uint8Array(w * h),
    province = new Uint8Array(w * h);
  for (let y = 6; y < 25; y++) {
    for (let x = 6; x < 35; x++) {
      land[y * w + x] = 1;
      province[y * w + x] = x < 20 ? 3 : y >= 18 ? 7 : 9;
    }
  }
  return { w, h, land, province };
}
/** The picture past the Bay's east, 32 map pixels a picture pixel. */
const FIT = { ox: -2000, oy: 0, ppu: 32 };

test("the continent's lines are asked for as its trace lands, off the fit set after it: no ink stands until they come, and they are the page's own", async () => {
  useWorker();
  const trace = picture();
  setTamrielTrace(trace);
  setTamrielFit(FIT);
  const landed = nextLanding();
  await Promise.resolve();
  assert.equal(tamrielInkFor(null), null, 'the worker is out for them');
  await landed;
  const ink = tamrielInkFor(null);
  assert.ok(ink.traced && ink.coast.length > 0);
  const offWorker = tracedChains(trace);
  const here = tracedChains({ ...trace });
  assert.notEqual(offWorker, here, 'the kept set is the one that landed');
  assert.deepEqual(offWorker, here);
});

test("a fit that moves while the worker traces is asked for again, and the lines of the land that stands are the ones kept", async () => {
  let worker;
  useWorker(() => (worker = mapInkThread()));
  const trace = picture();
  setTamrielTrace(trace);
  setTamrielFit(FIT);
  await Promise.resolve();
  setTamrielFit({ ...FIT, ox: -2600 });
  await nextLanding();
  assert.equal(worker.posted.filter(({ kind }) => kind === 'tracedLines').length, 2, 'asked for again');
  assert.deepEqual(tracedChains(trace), tracedChains({ ...trace }));
  assert.ok(tamrielInkFor(null));
});

/** A road east-west along y, from x0 to x1. */
function roadLayer(x0, x1, y) {
  const roads = new Map();
  for (let x = x0; x <= x1; x++) roads.set(beyondKey(x, y), (x > x0 ? DIR.W : 0) | (x < x1 ? DIR.E : 0));
  return { roads, tracks: new Map(), join: new Map() };
}
const VIEW = { ox: 1500, oy: 700, scale: 4 };
const PAINT = { band: 'mid', continent: false, filters: {}, inks: null, placesIn: () => [{ x: 1520, y: 712, type: LOCATION_TYPES.TownCity }] };

test("a tile past the Bay off the worker is the page's own paint: its roads sent once, sent again as they move, let go with their layer, and its waters and its marks", async () => {
  const workers = [];
  const pool = createTilePool({ count: 1, makeWorker: () => (workers.push(mapInkThread()), workers.at(-1)) });
  pools.push(pool);
  const paintHere = createTilePainter((side) => recordingCanvas(side, side));   // the same painter, on this thread
  const tile = async (view = VIEW, paint = PAINT) => {
    const request = tileRequest(view, 1, paint);
    const { calls } = await pool.paint(() => request);
    assert.deepEqual(calls, structuredClone(paintHere(request).calls.splice(0)));
    return calls;
  };
  const roadsSent = () => workers[0].posted.filter(({ kind }) => kind === 'tile').at(-1).roads;

  const layer = roadLayer(1490, 1560, 720);
  setArenaRoads(layer);
  const lines = (calls) => calls.filter(([name]) => name === 'lineTo').length;
  const first = await tile();
  assert.ok(lines(first) > 0, 'the road is drawn');
  assert.ok(first.some(([name]) => name === 'arc'), 'and the city');
  assert.ok(roadsSent() > 0);
  await tile();
  assert.equal(roadsSent(), 0, 'nothing sent twice');

  const add = roadLayer(1510, 1520, 730);
  setArenaRoads(mergeArenaRoads(layer, add), add);
  assert.ok(lines(await tile()) > lines(first), 'the road that landed');
  assert.equal(roadsSent(), 1, 'the one tile it moved');

  const watersSent = () => workers[0].posted.filter(({ kind }) => kind === 'waters').length;
  const watersBefore = watersSent();
  setWatersInk({ rivers: [], lakes: [Float32Array.from([1505, 705, 1530, 705, 1530, 725])] });
  assert.ok(lines(await tile()) > 0);
  await tile();
  assert.equal(watersSent(), watersBefore + 1, 'sent once as they moved');

  for (const [view, band, continent] of [[{ ox: 1400, oy: 600, scale: 1 }, 'far', false], [{ ox: 1000, oy: 200, scale: 0.25 }, 'far', true]])
    await tile(view, { ...PAINT, band, continent });

  setArenaRoads(roadLayer(1500, 1505, 701));
  await tile();
  assert.deepEqual(workers[0].posted.at(-2), { type: 'state', kind: 'dropRoads', roads: 0 }, 'the last layer let go first');
});

test("a pool gives each worker its fill and no more, reads a tile's places only for one it takes, and answers nothing for a tile its worker cannot paint", async () => {
  const waiting = [];
  const silent = () => ({ postMessage: ({ id }) => id && waiting.push(id), terminate() {} });
  const faces = [];
  const pool = createTilePool({ count: 2, makeWorker: () => (faces.push(silent()), faces.at(-1)) });
  pools.push(pool);
  let read = 0;
  const requestOf = () => (read++, tileRequest(VIEW, 1, PAINT));
  const asked = Array.from({ length: 2 * TILES_A_WORKER }, () => pool.paint(requestOf));
  assert.ok(asked.every(Boolean));
  assert.equal(pool.paint(requestOf), null, 'each has its fill');
  assert.equal(read, 2 * TILES_A_WORKER);
  for (const face of faces) for (const id of new Set(waiting)) face.onmessage({ data: { type: 'failed', id, reason: 'no canvas' } });
  assert.deepEqual(await Promise.all(asked), asked.map(() => null));
  assert.ok(pool.paint(requestOf), 'and takes more');
  assert.equal(createTilePool({ count: 1 }).isOpen, false, 'no Worker here: the page paints');
  assert.deepEqual([1, 4, 6, 8, 16].map(workersFor), [1, 1, 2, MOST_WORKERS, MOST_WORKERS]);
  assert.equal(TILE_PX, 256);
});
