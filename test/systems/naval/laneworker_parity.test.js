// The lanes past the Bay made on their worker are the page's own, on the player's ARENA2 composed as the world host's
// boot composes it: the worker's readers read what the page's read, and the books and ways the page keeps from the
// worker's answers are the ones a book on the page makes for itself - past the Bay, across its edge and on the long
// lanes round the land - with no lane sought on the page's thread. Needs ARENA2_PATH. The last test moves the picture
// and puts it back: the books before it are made for the picture as the helper installs it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HAS_LANES_WORLD, pastBayLanesWorld } from './pastBayLanesWorld.mjs';
import { inProcessWorker, settle } from '../../inProcessWorker.mjs';
import { createWorldLanesAhead } from '../../../src/scenes/naval/worldLanesClient.js';
import { createLivingLanes } from '../../../src/scenes/livingWorld/livingLanes.js';
import { lanesOfWorld, readersOfWorld, worldLanesHandlers } from '../../../src/scenes/naval/worldLanesWorker.js';
import { createKernelSea } from '../../../src/world/water/kernelSea.js';
import { ETHER_BOX } from '../../../src/world/ethericSea.js';
import { NATIVE_PIXEL, pixelOfNative } from '../../../src/systems/seaRaiders.js';
import { setTamrielTrace, tamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { dropGroundCache } from '../../../src/world/tamriel/tamrielGround.js';

const SKIP = HAS_LANES_WORLD ? false : 'ARENA2_PATH not set (tools/fetch-data.sh)';
/** Turns the page waits for an answer before the test calls it lost. */
const SETTLE_TURNS = 200;

/** A kernel over the world's ground that counts its soundings: any count means a lane was sought with it. */
function countingKernel(woods) {
  const kernel = createKernelSea(() => woods);
  const counted = (/** @type {number} */ x, /** @type {number} */ z) => {
    counted.soundings++;
    return kernel(x, z);
  };
  counted.soundings = 0;
  return counted;
}

/** The world's posted state as a worker receives it: a structured clone of what the ahead sends. */
function postedWorld(world, book) {
  const { woodsBytes, climatePak, tamriel, ether } = world.source();
  return structuredClone({
    woodsBytes,
    climate: climatePak.buffer,
    climateOwn: climatePak.undilated ?? null,
    tamriel,
    ether,
    bayPorts: book.bayPorts(),
  });
}

/** Map pixels where the player stands: a port's roadstead by name, a lane across the Bay's edge's port, a long lane's
 *  middle. */
function placesOf(world, reference) {
  const roadOf = (/** @type {string} */ name) => {
    const lane = reference.beyond().find((l) => l.a.name === name || l.b.name === name);
    assert.ok(lane, `${name}: a port past the Bay a lane holds`);
    const port = lane.a.name === name ? lane.a : lane.b;
    return { x: Math.round(port.road.x), y: Math.round(port.road.y) };
  };
  const longLane = reference
    .beyond()
    .find((lane) => lane.long && (lane.a.name === 'Imperial City' || lane.b.name === 'Imperial City'));
  assert.ok(longLane, 'a long lane from the Imperial City');
  const longWay = reference.way(longLane);
  const middle = longWay.pts[longWay.pts.length >> 1];
  const crossLane = reference.cross()[0];
  assert.ok(crossLane, "a lane across the Bay's edge");
  return [
    { name: 'Vivec', here: roadOf('Vivec') },
    { name: 'Senchal', here: roadOf('Senchal') },
    {
      name: "a lane across the Bay's edge",
      here: { x: Math.round(crossLane.a.road.x), y: Math.round(crossLane.a.road.y) },
    },
    { name: "the Imperial City's long lane", here: pixelOfNative(middle.x, middle.z) },
  ];
}

/** Ask until a reader goes on, the in-process worker answering between asks. @param {() => boolean} isReady */
async function untilGoesOn(isReady) {
  for (let turn = 0; turn < SETTLE_TURNS; turn++) {
    if (isReady()) return turn;
    await settle();
  }
  assert.fail(`no answer in ${SETTLE_TURNS} turns`);
}
/** Ask until the ahead calls the ship feed's list ready. */
const untilReady = (/** @type {any} */ ahead, /** @type {{ x: number, y: number }} */ here) =>
  untilGoesOn(() => ahead.ready(here));

/** The living world's lanes over a lane book, each port its own town. @param {any} book @param {(lane: any) => boolean} [wayReady] */
function livingOver(book, wayReady) {
  const towns = new Map(
    book.all().flatMap((lane) => [lane.a, lane.b].map((port) => [port.id, { ...port, port: true }])),
  );
  const living = createLivingLanes({
    lanes: book.all,
    way: book.way,
    townOfPort: (id) => towns.get(id) ?? null,
    sailorsOf: () => [],
    generation: () => 1,
    ...(wayReady ? { wayReady } : {}),
  });
  return { living, towns: [...towns.values()] };
}

test(
  "LANES WORKER PARITY with ARENA2: the worker's ground, climate, travel water and lane water read as the page's, on the Bay, past it and in the Eltheric Ocean (mutants: the Bay's own climate not handed over; the Eltheric Ocean not composed)",
  { skip: SKIP },
  async () => {
    const world = await pastBayLanesWorld();
    const page = world.makeBook(null);
    const posted = postedWorld(world, page);
    const worker = readersOfWorld(posted);
    let differ = 0,
      asked = 0;
    const pageClimate = (/** @type {number} */ x, /** @type {number} */ y) => world.maps.getClimateIndex(x, y);
    const compare = (/** @type {number} */ x, /** @type {number} */ y) => {
      asked++;
      if (worker.woods.getHeightMapValue(x, y) !== world.woods.getHeightMapValue(x, y)) differ++;
      if (worker.maps.getClimateIndex(x, y) !== pageClimate(x, y)) differ++;
      if (worker.water(x, y) !== world.water(x, y)) differ++;
    };
    for (let y = -1000; y < 2400; y += 13) for (let x = -800; x < 4600; x += 17) compare(x, y);
    for (let y = 0; y < 500; y += 3) for (let x = 0; x < 1000; x += 3) compare(x, y);
    for (let y = ETHER_BOX.y0; y < ETHER_BOX.y1; y += 97)
      for (let x = ETHER_BOX.x0; x < ETHER_BOX.x1; x += 89) compare(x, y);
    assert.equal(differ, 0, `${differ} of ${asked * 3} readings differ`);
    const bayPortsPosted = posted.bayPorts;
    assert.ok(bayPortsPosted?.length > 0, "the Bay's ports posted");
    assert.deepEqual(structuredClone(page.bayPorts()), bayPortsPosted);
    // the lane water the lanes are sought over, on and past the Bay
    const workerLanes = lanesOfWorld(posted, { list: () => world.ports.list(), version: () => world.ports.version() });
    let openDiffer = 0;
    for (let y = -1000; y < 2400; y += 7)
      for (let x = -800; x < 4600; x += 11) if (workerLanes.open(x, y) !== page.open(x, y)) openDiffer++;
    for (let y = 0; y < 500; y++)
      for (let x = 0; x < 1000; x += 2) if (workerLanes.open(x, y) !== page.open(x, y)) openDiffer++;
    assert.equal(openDiffer, 0, `${openDiffer} lane water pixels differ`);
  },
);

test(
  "LANES WORKER PARITY with ARENA2: the books and ways the page keeps from the worker are the ones the page makes - at Vivec, at Senchal, across the Bay's edge and on the long lane round the land - and the page sounds no lane itself (mutants: the Bay's own climate not handed over; the worker's answers dropped)",
  { skip: SKIP },
  async () => {
    const world = await pastBayLanesWorld();
    const reference = world.makeBook(createKernelSea(() => world.woods));
    const kernel = countingKernel(world.woods);
    const page = world.makeBook(kernel);
    const ahead = createWorldLanesAhead({
      lanes: page,
      ports: world.ports,
      world: world.source,
      playerAt: () => ({ x: 0, y: 0 }),
      makeWorker: () => inProcessWorker(worldLanesHandlers()),
      search: '',
      timer: null,
    });
    const name = (/** @type {any} */ lane) => `${lane.a.name} - ${lane.b.name}`;
    for (const { name: place, here } of placesOf(world, reference)) {
      await untilReady(ahead, here);
      const made = reference.makePastBay(here);
      assert.deepEqual(page.beyond(), made.beyond, `${place}: the lanes past the Bay`);
      assert.deepEqual(page.cross(), made.cross, `${place}: the lanes across its edge`);
      const inReach = [...made.beyond, ...made.cross].filter((lane) => reference.near(lane, here));
      assert.ok(inReach.length > 0, `${place}: lanes in reach`);
      for (const lane of inReach) assert.deepEqual(page.way(lane), reference.way(lane), `${place}: ${name(lane)}`);
      for (const lane of made.beyond.filter((l) => l.long))
        assert.deepEqual(page.way(lane), reference.way(lane), `${place}: long ${name(lane)}`);
      assert.equal(page.pastBayUnmade(here), false, `${place}: nothing left to make`);
      assert.equal(ahead.ready(here), true, `${place}: ready again at once`);
    }
    assert.equal(kernel.soundings, 0, 'the page sounded no lane itself');
    assert.equal(ahead.client.counts.answeredHere, 0);
    assert.ok(
      ahead.client.counts.answeredOnWorker >= 2,
      `${ahead.client.counts.answeredOnWorker} answers from the worker`,
    );
    assert.equal(ahead.client.counts.deaths, 0);
  },
);

test(
  "LANES WORKER PARITY with ARENA2: the readers of every lane are told what the page would make - all the lanes, then each one's way, with no lane sought on the page - and a port town past the Bay waits for its ways, then reads the lanes, berths and packets a book made on the page gives it",
  { skip: SKIP },
  async () => {
    const world = await pastBayLanesWorld();
    const reference = world.makeBook(createKernelSea(() => world.woods));
    const kernel = countingKernel(world.woods);
    const page = world.makeBook(kernel);
    const ahead = createWorldLanesAhead({
      lanes: page,
      ports: world.ports,
      world: world.source,
      playerAt: () => ({ x: 207, y: 213 }),
      makeWorker: () => inProcessWorker(worldLanesHandlers()),
      search: '',
      timer: null,
    });
    await untilGoesOn(ahead.lanesReady);
    assert.deepEqual(page.all(), reference.all(), 'the lanes of the whole world');
    const told = livingOver(page, ahead.wayReady);
    const waiting = told.towns.filter((town) => told.living.from(town) === undefined);
    assert.ok(waiting.length > 0, "ports past the Bay wait for their lanes' ways");
    await untilGoesOn(ahead.everyWayReady);
    assert.equal(ahead.client.counts.answeredOnWorker, 2, 'the lanes, then every way: two answers');
    const pastBay = [...page.beyond(), ...page.cross()];
    const soundedForTheBay = kernel.soundings;
    for (const lane of pastBay) assert.deepEqual(page.way(lane), reference.way(lane), lane.key);
    assert.equal(kernel.soundings, soundedForTheBay, 'no way past the Bay was sought on the page');
    const fresh = livingOver(reference);
    for (const town of told.towns) {
      const name = `${town.name} ${town.id}`;
      assert.deepEqual(told.living.from(town), fresh.living.from(town), `${name}: its lanes`);
      assert.deepEqual(told.living.berths(town.id), fresh.living.berths(town.id), `${name}: its berths`);
      assert.equal(told.living.crewsReady(town.id), true, `${name}: its crews`);
    }
  },
);

test(
  'LANES WORKER PARITY with ARENA2: ?lanesthread=verify makes every answer on both threads and finds them alike',
  { skip: SKIP },
  async () => {
    const world = await pastBayLanesWorld();
    const page = world.makeBook(createKernelSea(() => world.woods));
    const reference = world.makeBook(createKernelSea(() => world.woods));
    const ahead = createWorldLanesAhead({
      lanes: page,
      ports: world.ports,
      world: world.source,
      playerAt: () => ({ x: 0, y: 0 }),
      makeWorker: () => inProcessWorker(worldLanesHandlers()),
      search: '?lanesthread=verify',
      timer: null,
    });
    for (const { here } of placesOf(world, reference)) await untilReady(ahead, here);
    assert.equal(ahead.client.counts.mismatches, 0);
    assert.ok(ahead.client.counts.answeredOnWorker >= 2);
  },
);

test(
  'LANES WORKER PARITY with ARENA2: a kernel sounded before the picture moves sounds the new picture after, as a kernel made after it does - so a worker that met the picture later answers as the page (mutant: the kernels kept while the picture moves)',
  { skip: SKIP },
  async () => {
    const world = await pastBayLanesWorld();
    const kernel = createKernelSea(() => world.woods);
    const inland = [
      [2000, 800],
      [1800, 900],
      [2500, 700],
      [2300, 1000],
    ].map(([x, y]) => [(x + 0.5) * NATIVE_PIXEL, (499 - y + 0.5) * NATIVE_PIXEL]);
    for (const [x, z] of inland) assert.equal(kernel(x, z), false, 'land past the Bay on the picture');
    const picture = tamrielTrace();
    try {
      setTamrielTrace({
        ...picture,
        land: new Uint8Array(picture.land.length),
        labels: new Uint8Array(picture.labels.length),
        dist: undefined,
      });
      dropGroundCache();
      const fresh = createKernelSea(() => world.woods);
      for (const [x, z] of inland) {
        assert.equal(fresh(x, z), true, 'a picture of sea alone: sea');
        assert.equal(kernel(x, z), true, "the kernel sounded before: the new picture's sea");
      }
    } finally {
      setTamrielTrace(picture);
      dropGroundCache();
    }
  },
);
