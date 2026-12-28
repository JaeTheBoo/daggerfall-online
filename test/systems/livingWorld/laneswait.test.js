// @ts-check
// The living world while the world's lanes are still being made on their worker: a port town's lanes, its berths and the
// crews ashore wait for the ways they read and for no other, nothing told too early is kept, and a carter waits for the
// band of a market town past the Bay. The worker's side is test/systems/naval/laneworker.test.js.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createLivingLanes } from '../../../src/scenes/livingWorld/livingLanes.js';
import { createTownEconHost } from '../../../src/scenes/townEconHost.js';
import { portIdOf } from '../../../src/world/worldWide/worldPorts.js';
import { marketTrip } from '../../../src/systems/livingWorld/trips.js';
import { hostText } from '../../hostText.mjs';

/** The shared moment every reading here is taken at (ms). */
const NOW_MS = 1_800_000_000_000;
/** A lane long enough for a packet (m). */
const LANE_LENGTH_M = 60_000;
/** A way over the water of LANE_LENGTH_M. */
const wayOver = () => ({
  pts: [
    { x: 0, z: 0 },
    { x: LANE_LENGTH_M, z: 0 },
  ],
  len: LANE_LENGTH_M,
});

/** A port town at a map pixel, as the living world files one. @param {number} mapId @param {number} px @param {number} py */
const portTown = (mapId, px, py) => ({ mapId, px, py, port: true });
/** The lane between two port towns. @param {any} one @param {any} other @param {object} [more] */
const laneOf = (one, other, more = {}) => {
  const [a, b] = [one, other].map((town) => ({ id: portIdOf(town), px: town.px, py: town.py }));
  return { key: `${a.id}-${b.id}`, a, b, ...more };
};

/** Two ports of the Bay, two past it, a lane on each side and one across the edge; `made` the keys of the ways made, and
 *  `walked` the lanes whose way was asked. */
function twoSeas() {
  const bayport = portTown(250300, 300, 250);
  const harbour = portTown(240300, 300, 240);
  const farport = portTown(77, -50, 250);
  const outport = portTown(78, -80, 250);
  const towns = new Map([bayport, harbour, farport, outport].map((town) => [portIdOf(town), town]));
  const bayLane = laneOf(harbour, bayport);
  const farLane = laneOf(farport, outport);
  const crossLane = laneOf(harbour, farport, { cross: true });
  const lanes = [bayLane, farLane, crossLane];
  const made = new Set([bayLane.key]);
  /** @type {string[]} */ const walked = [];
  const living = createLivingLanes({
    lanes: () => lanes,
    way: (lane) => {
      walked.push(lane.key);
      return wayOver();
    },
    townOfPort: (id) => towns.get(id) ?? null,
    sailorsOf: () => [{ slot: 1 }, { slot: 2 }],
    generation: () => 1,
    wayReady: (lane) => made.has(lane.key),
  });
  return {
    living,
    made,
    walked,
    towns: { bayport, harbour, farport, outport },
    lanes: { bayLane, farLane, crossLane },
  };
}

test("A PORT TOWN WAITS FOR ITS OWN WAYS ALONE: a Bay port whose lanes are all the Bay's is told at once; one with a lane across the edge, and one past the Bay, are undefined till each way of theirs is made, and no way is walked for them before (mutants: told without waiting; the wait of every lane)", () => {
  const { living, made, walked, towns, lanes } = twoSeas();
  assert.deepEqual(
    living.from(towns.bayport)?.map((lane) => lane.to.mapId),
    [towns.harbour.mapId],
    "the Bay's own port waits for nothing",
  );
  assert.equal(living.from(towns.harbour), undefined, 'its lane across the edge is still being made');
  assert.equal(living.from(towns.outport), undefined, 'past the Bay');
  assert.deepEqual([...new Set(walked)], [lanes.bayLane.key], 'no way past the Bay was walked here');
  made.add(lanes.farLane.key);
  assert.deepEqual(
    living.from(towns.outport)?.map((lane) => [lane.to.mapId, lane.far]),
    [[towns.farport.mapId, true]],
    'its way made: told',
  );
  assert.equal(living.from(towns.farport), undefined, 'the crossing still to make');
  made.add(lanes.crossLane.key);
  assert.deepEqual(
    new Set(living.from(towns.farport)?.map((lane) => lane.to.mapId)),
    new Set([towns.outport.mapId, towns.harbour.mapId]),
    'past the Bay, a lane past it and the one across its edge',
  );
  assert.equal(living.from(towns.harbour)?.length, 2, 'nothing told too early was kept');
});

test("BERTHS AND CREWS WAIT TOO: a port's berths are null while a way of its lanes is still being made and whole after; the crews ashore wait for the ways of the ports its lanes reach as well, since a hand is dealt a berth among all of their own port's packets (mutants: berths kept short a lane; the far ports' ways not waited for)", () => {
  const { living, made, towns, lanes } = twoSeas();
  const [bayport, harbour, farport, outport] = ['bayport', 'harbour', 'farport', 'outport'].map((name) =>
    portIdOf(towns[/** @type {keyof typeof towns} */ (name)]),
  );
  assert.equal(living.berths(harbour), null);
  assert.ok((living.berths(bayport)?.packets.length ?? 0) > 0, "the Bay's own port");
  assert.equal(living.crewsReady(bayport), false, 'its far port sails a lane still being made');
  assert.equal(living.crewsReady(outport), false);
  made.add(lanes.crossLane.key);
  assert.equal(living.crewsReady(bayport), true);
  assert.deepEqual(
    [...new Set(living.berths(harbour)?.packets.map((berth) => berth.lane.key))].sort(),
    [lanes.bayLane.key, lanes.crossLane.key].sort(),
    'whole: the packets of both its lanes',
  );
  assert.equal(living.crewsReady(harbour), false, 'its port past the Bay sails one still to make');
  made.add(lanes.farLane.key);
  assert.deepEqual([bayport, harbour, farport, outport].map(living.crewsReady), [true, true, true, true]);
});

/** A town economy over a Bay town and one past the Bay, its lanes `sea.lanes`. @param {{ lanes: any }} sea */
function economyOver(sea, online = true) {
  const towns = new Map([
    [11, { name: 'Bayport', px: 300, py: 250, region: 17, type: 0, location: 1 }],
    [12, { name: 'Farport', px: -50, py: 250, region: 64, type: 0, location: -2 }],
  ]);
  const answer = async () => ({ ok: true, data: { towns: [] } });
  return createTownEconHost({
    online: () => online,
    townOf: (id) => towns.get(id),
    seatAt: () => null,
    seats: () => [],
    raidedAt: () => false,
    nowMs: () => NOW_MS,
    portLanes: () => sea.lanes,
    door: online ? { econ: answer, witness: answer, watch: answer, me: () => 'acct-me' } : null,
    storage: null,
  });
}

test("A MARKET TOWN PAST THE BAY HAS NO BAND WHILE THE LANES IT READS ARE BEING MADE: undefined, then the band its lanes give it; a Bay town's never waits, nor any offline (mutants: the band answered without its lanes; a Bay town made to wait)", () => {
  const sea = { lanes: /** @type {any} */ (null) };
  const economy = economyOver(sea);
  assert.equal(economy.marketBandOf({ mapId: 12 }, 700), undefined, 'still being made');
  assert.equal(typeof economy.marketBandOf({ mapId: 11 }, 700), 'string', "a Bay town reads the Bay's own");
  assert.equal(economyOver(sea, false).marketBandOf({ mapId: 12 }, 700), null, 'offline: no economy to wait for');
  const end = (/** @type {number} */ px) => ({ px, py: 250 });
  sea.lanes = [
    { a: end(-50), b: end(-80) },
    { a: end(-50), b: end(300), cross: true },
  ];
  assert.equal(economy.marketBandOf({ mapId: 12 }, 700), economy.bandOf(12), 'made: its own band');
  assert.equal(typeof economy.bandOf(12), 'string');
});

test('A CARTER WAITS FOR THE BAND: a trip to a market whose band is not yet known is undefined, asked again, and never one planned without it (mutant: an unknown band read as none)', () => {
  const home = { mapId: 1, px: 2100, py: 800, blocks: 9, type: 2 };
  const market = { mapId: 2, px: 2101, py: 800, blocks: 16, type: 0 };
  const road = { pixels: [market, home].map(({ px, py }) => ({ x: px, y: py })), len: 800 };
  let band = /** @type {string|null|undefined} */ (undefined);
  const world = /** @type {any} */ ({
    townsNear: () => [home, market],
    routeOf: () => road,
    dryAt: () => true,
    marketBandOf: () => band,
  });
  const carter = /** @type {any} */ ({ id: 'carter-1', job: 'carter' });
  const cycle = { start: 700, len: 7, pace: 0.8 * 12 * 40, rng: () => 0 };
  assert.equal(marketTrip(carter, home, 0, world, cycle), undefined, 'asked again');
  band = null;
  assert.equal(marketTrip(carter, home, 0, world, cycle)?.to.mapId, market.mapId, 'known to be none: the trip');
});

test("THE HOST: every reader of the world's lanes waits on the worker - the living world, the port boards, the open sea's crossing and the serpent's site - and none asks before the map's directory stands", () => {
  const world = hostText('src/scenes/world.js');
  assert.match(world, /const lanesStand = \(\) => _lanesReady && !!mapDict && lanesAhead\.lanesReady\(\);/);
  assert.match(world, /const everyWayStands = \(\) => lanesStand\(\) && lanesAhead\.everyWayReady\(\);/);
  assert.match(world, /!livingLanes\.crewsReady\(portIdOf\(town\)\)\) return \[\];/);
  assert.match(world, /createCrossSea\(\(\) => \(everyWayStands\(\) \? worldLanes : null\),/);
  assert.match(world, /if \(!maps \|\| !everyWayStands\(\)\) return null;\n\s*try \{\n\s*return worldSerpentSite\(/);
  assert.match(world, /createLaneShips\(\{ lanes: worldLanes,[^\n]*, ahead: lanesAhead \}\);/);
  const readers = [...world.matchAll(/worldLanes\.all\(\)/g)].length;
  assert.equal(
    readers,
    2,
    'the port boards behind their wait, and laneNet, which the living world asks behind its own',
  );
});
