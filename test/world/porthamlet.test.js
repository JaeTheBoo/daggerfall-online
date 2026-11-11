// A harbour hamlet (world/portHamlet.js, scenes/portHamletStand.js): a port town whose own pixel gives its shipyard no
// shore stands its places on the neighbouring pixel whose shore takes its yard nearest its blocks, a road across the
// seam to its gate - or nowhere, never on dry ground.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hamletSides, hamletWinner, seawardAnchor, hamletSeam, hamletOrigin, seamTiles, HAMLET_SIDES, PORT_HAMLET } from '../../src/world/portHamlet.js';
import { HARBOUR_REACH } from '../../src/systems/naval/shipLife.js';
import { hamletWantOf, standHamletsOn, hamletOf, hamletWant, joinHamlet, hamletPublished } from '../../src/scenes/portHamletStand.js';
import { standPortsOnShore, townLaneFrom } from '../../src/scenes/portShoreStand.js';
import { PORT_SHORE } from '../../src/world/portShore.js';
import { PORT_FOOT, siteToLocation } from '../../src/world/portSites.js';
import { harbourKeep, registerPortKeep } from '../../src/systems/naval/harbourKeep.js';
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE, TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';
import { isOutdoorWaterTile, walkGroundAt } from '../../src/world/terrain/terrainSurface.js';
import { tileWaters } from '../../src/world/settlement/settlementStand.js';

const SEA = 34,
  D = HEIGHTMAP_DIMENSION,
  STEP = TERRAIN_SIZE / (D - 1),
  H = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE,
  TILE = 6.4;
const WATER = Array.from({ length: 256 }, (_, v) => v).find((v) => isOutdoorWaterTile(v)),
  GRASS = 2;
const NAMES = ['E', 'N', 'W', 'S'];
const sideOf = (name) => HAMLET_SIDES[NAMES.indexOf(name)];
const sideName = (side) => NAMES[HAMLET_SIDES.findIndex((s) => s[0] === side[0] && s[1] === side[1])];

/** A pixel's ground, `heightAt(x, z)` its pixel metres (x east, z north): its samples, its tiles (water under the sea's
 *  level), its lines and no paths. */
function pixelOf(heightAt) {
  const samples = new Float32Array(D * D);
  for (let x = 0; x < D; x++) for (let z = 0; z < D; z++) samples[x * D + z] = heightAt(x * STEP, z * STEP) / H;
  const tilemap = new Uint8Array(128 * 128);
  for (let row = 0; row < 128; row++) for (let col = 0; col < 128; col++) tilemap[row * 128 + col] = heightAt((col + 0.5) * TILE, (row + 0.5) * TILE) < SEA ? WATER : GRASS;
  return { samples, tilemap, paths: new Uint8Array(128 * 128), roadLine: new Uint32Array(128 * 128 * 3) };
}
/** A city of 8 x 8 blocks filling its pixel, dry all over: its ground, a road out from its east gate and its north one. */
function cityPixel() {
  const city = pixelOf(() => SEA + 6);
  for (let col = 100; col < 126; col++) city.paths[64 * 128 + col] = 1;
  for (let row = 100; row < 126; row++) city.paths[row * 128 + 40] = 1;
  return city;
}
/** A neighbour's land falling to a sea `shore` metres in from its edge facing the town (side's), else dry land. */
const neighbourOf = (side, shore) =>
  pixelOf((x, z) => {
    if (shore == null) return SEA + 6;
    const inFrom = side[0] > 0 ? x : side[0] < 0 ? TERRAIN_SIZE - x : side[1] < 0 ? z : TERRAIN_SIZE - z;
    return SEA + 0.05 * (shore - inFrom);
  });
const yard = { kind: 'shipyard', key: '9001:shipyard', turn: 1, yaw: 90, x: 700, z: 400, nx: 10, nz: 14, regionIndex: 17, townName: 'Haven' };
const light = { kind: 'lighthouse', key: '9001:lighthouse', turn: 0, yaw: 0, x: 700, z: 300, nx: 9, nz: 9, regionIndex: 17, townName: 'Haven' };
const cityLoc = (mapId) => ({ name: 'Haven', mapTableData: { mapId }, exterior: { exteriorData: { width: 8, height: 8 } } });
/** The city's gates: west, east and north. */
const GATES = [{ x: 4, y: 64 }, { x: 120, y: 64 }, { x: 40, y: 122 }];

/**
 * The whole hamlet over a city at (px, py): the town's stand and want, then each neighbour built in `order` (side names)
 * on its own ground - the sea `shores[name]` metres into it, dry land where none is named. Answers the stand, the want,
 * each neighbour's ground and build, and the hamlet as it stands.
 */
function hamletAt(px, py, mapId, shores, order = ['W', 'S', 'N', 'E']) {
  const city = cityPixel(),
    loc = cityLoc(mapId),
    locOrigin = [0, 40, 0];
  const own = standPortsOnShore({ sites: [yard, light].map((s) => ({ ...s, key: `${mapId}:${s.kind}` })), dfLocation: loc, locOrigin, ...city, seaY: SEA });
  const want = hamletWantOf({ dfLocation: loc, px, py, dry: own.dry, locOrigin, ...city, gates: GATES });
  const grounds = {},
    builds = {};
  for (const name of order) {
    const side = sideOf(name);
    grounds[name] = neighbourOf(side, shores[name]);
    builds[name] = standHamletsOn({ px: px + side[0], py: py + side[1], ...grounds[name], seaY: SEA });
  }
  return { own, want, grounds, builds, city, loc, standing: hamletOf(mapId) };
}

test('NO YARD OR LIGHT ON DRY GROUND: a city filling its pixel, its shore taking no yard, stands neither place there and both are the hamlet\'s to look for; a light no shore takes stands nowhere beside a yard at the water; a light its shore takes stays by its town where only the yard is the hamlet\'s, with no quarter of its own (mutants: the dry yard stood; the dry light stood; the quarter laid twice)', () => {
  const city = cityPixel();
  const own = standPortsOnShore({ sites: [yard, light], dfLocation: cityLoc(9001), locOrigin: [0, 40, 0], ...city, seaY: SEA });
  assert.deepEqual(own.sites, [], 'no yard or light on dry ground');
  assert.deepEqual(own.dry.map((s) => s.kind), ['shipyard', 'lighthouse'], 'both the hamlet\'s');
  assert.equal(own.lanes, 0);
  const held = { width: 128, height: 128, blocked: new Uint8Array(128 * 128).fill(1), road: new Uint8Array(128 * 128) },
    town = { mapTableData: { mapId: 9002 }, exterior: { exteriorData: { width: 2, height: 2 } } };
  // a yard at the water and a light no shore takes: the light stands nowhere, the yard stays
  const coast = pixelOf((x, z) => SEA + 0.05 * (z - 150));
  const atSea = { ...yard, turn: 0, yaw: 0, x: 300, z: -300 + 150 + 8 + 4 };
  const out = standPortsOnShore({ sites: [atSea, { ...light, x: 0, z: 100 }], dfLocation: town, locOrigin: [300, 0, 300], ...coast, seaY: SEA, ground: held, rects: [[0, 0, 128, 128]] });
  assert.deepEqual(out.sites.map((s) => s.kind), ['shipyard'], 'the yard at the water stays, the light stands nowhere');
  assert.equal(out.dry, null, 'a yard at the water: no hamlet');
  // a coast too steep for a yard's floor, gentle enough for a light's: the light stands at the town's shore, the yard
  // is the hamlet's, and no quarter stands by the light - the hamlet's yard anchors the port's
  const steep = pixelOf((x, z) => SEA + 0.25 * (z - 150));
  const parted = standPortsOnShore({ sites: [{ ...yard, x: 0, z: 200 }, { ...light, x: 60, z: 200 }], dfLocation: town, locOrigin: [300, 0, 300], ...steep, seaY: SEA, ground: held });
  assert.deepEqual(parted.sites.map((s) => [s.kind, !!s.shore]), [['lighthouse', true]], 'the light by its town');
  assert.deepEqual(parted.dry.map((s) => s.kind), ['shipyard'], 'the yard the hamlet\'s');
  assert.equal(parted.harbour, null, 'no quarter of the light\'s own');
  registerPortKeep(9002, []);
});

test('THE HAMLET\'S NEIGHBOURS AND WHICH STANDS: each neighbour sharing an edge the town\'s blocks stand within the shore\'s reach of, its shore looked for as far as the harbour reaches; of their plans, the yard nearest the blocks, ties to the first, none where no shore took one, unknown while one is missing (mutants: the edge unread; the nearest unread; an unknown plan read as none)', () => {
  assert.equal(PORT_HAMLET.reach, HARBOUR_REACH, 'the harbour\'s own reach');
  assert.deepEqual(hamletSides([0, 0, TERRAIN_SIZE, TERRAIN_SIZE]), HAMLET_SIDES, 'a city filling its pixel: all four');
  const pad = (TERRAIN_SIZE - 2 * 102.4) / 2;
  assert.deepEqual(hamletSides([pad, pad, pad + 204.8, pad + 204.8]), [], 'a village in its pixel\'s middle: none');
  const x4 = (TERRAIN_SIZE - 4 * 102.4) / 2,
    z6 = (TERRAIN_SIZE - 6 * 102.4) / 2;
  assert.deepEqual(hamletSides([x4, z6, x4 + 4 * 102.4, z6 + 6 * 102.4]).map(sideName), ['N', 'S'], 'a 4 x 6 town: north and south');
  const edge = PORT_SHORE.reach;
  assert.deepEqual(hamletSides([0, 0, TERRAIN_SIZE - edge + 0.1, TERRAIN_SIZE]).map(sideName), ['E', 'N', 'W', 'S'], 'within the shore\'s reach of the edge');
  assert.deepEqual(hamletSides([0, 0, TERRAIN_SIZE - edge, TERRAIN_SIZE]).map(sideName), ['N', 'W', 'S'], 'not at it');
  assert.equal(hamletWinner([{ far: 50 }, { far: 20 }, { far: Infinity }, { far: 20 }]), 1, 'the nearest, ties to the first');
  assert.equal(hamletWinner([{ far: Infinity }, { far: Infinity }]), -1, 'none took a yard');
  assert.equal(hamletWinner([{ far: 10 }, null]), null, 'a plan to come');
});

test('WHERE THE ROAD LEAVES AND CROSSES: the gate nearest the hamlet\'s edge, else the street nearest it, carried square to the seam and kept off its corners; the frame carried across the seam (mutants: the far gate; the corner unkept; the origin uncarried)', () => {
  const town = [0, 0, TERRAIN_SIZE, TERRAIN_SIZE];
  assert.deepEqual(seawardAnchor({ side: [1, 0], town, gates: GATES }), [120 * TILE, 64 * TILE]);
  assert.deepEqual(seawardAnchor({ side: [-1, 0], town, gates: GATES }), [4 * TILE, 64 * TILE]);
  assert.deepEqual(seawardAnchor({ side: [0, -1], town, gates: GATES }), [40 * TILE, 122 * TILE]);
  assert.deepEqual(seawardAnchor({ side: [0, -1], town, streets: [10 * 128 + 3, 100 * 128 + 7] }), [7.5 * TILE, 100.5 * TILE]);
  assert.deepEqual(seawardAnchor({ side: [0, 1], town }), [409.6, 409.6], 'no gate, no street: its middle');
  assert.deepEqual(hamletSeam([1, 0], [768, 409.6]), [TERRAIN_SIZE, 409.6]);
  assert.deepEqual(hamletSeam([0, 1], [2, 5]), [12.8, 0]);
  assert.deepEqual(hamletOrigin([10, 3, 20], [1, 0]), [10 - TERRAIN_SIZE, 3, 20]);
  assert.deepEqual(hamletOrigin([10, 3, 20], [0, -1]), [10, 3, 20 - TERRAIN_SIZE]);
  assert.deepEqual(seamTiles([1, 0], [TERRAIN_SIZE, 409.6]), [64 * 128 + 127, 64 * 128]);
  assert.deepEqual(seamTiles([0, -1], [409.6, TERRAIN_SIZE]), [127 * 128 + 64, 64]);
});

test('THE HAMLET ON THE EAST NEIGHBOUR: the city\'s yard stands on the neighbour\'s shore, its slipway\'s foot in the sea, its light on the coast, a harbour quarter round them; its lanes run from the plaza to the seam, the town\'s half from the seam to its east gate\'s road; only the hamlet\'s pixel draws it, its places kept off the trees and the berths (mutants: the toward unread; the seam\'s lane unstamped; a losing neighbour drawn; the keep unfiled)', () => {
  const { own, want, grounds, builds, city, loc, standing } = hamletAt(200, 120, 9010, { E: 90 });
  assert.ok(own.dry && want, 'a want filed');
  assert.deepEqual(want.sides.map((s) => sideName(s.side)), ['E', 'N', 'W', 'S']);
  const east = want.sides[0];
  assert.deepEqual(east.at, [201, 120]);
  assert.deepEqual(east.seam, [TERRAIN_SIZE, 64 * TILE], 'the seam square out from the east gate');
  assert.ok(east.lanes.length >= 2, 'the town\'s half of the road');
  assert.equal(standing.winner, 0, 'the east neighbour\'s stands');
  const { plan } = standing,
    yardThere = plan.sites.find((s) => s.kind === 'shipyard'),
    lightThere = plan.sites.find((s) => s.kind === 'lighthouse');
  assert.ok(yardThere?.shore && lightThere?.shore, 'both stand on the hamlet\'s shore');
  for (const s of plan.sites) {
    const [x0, , x1] = s.shore.rect;
    assert.ok(x0 >= TERRAIN_SIZE && x1 <= 2 * TERRAIN_SIZE, `${s.kind} on the neighbour: ${s.shore.rect}`);
    assert.ok(s.shore.rect[2] - TERRAIN_SIZE <= PORT_HAMLET.reach, `${s.kind} within the hamlet's reach of the town's blocks`);
  }
  // its slipway's foot in the sea, read on the neighbour's own ground (the town's frame carried across the seam)
  const ground = grounds.E,
    wet = tileWaters(ground.tilemap),
    F = PORT_FOOT.shipyard;
  const slipWet = PORT_SHORE.slip.out.filter((out) => {
    const [x, z] = siteToLocation(yardThere, PORT_SHORE.slip.x, -F.hz - out);
    return wet(x - TERRAIN_SIZE, z) || walkGroundAt(ground.samples, x - TERRAIN_SIZE, z) < SEA;
  }).length;
  assert.ok(slipWet >= PORT_SHORE.slip.wet, `${slipWet} of the slip's points in the sea`);
  const [hx0, hz0, hx1, hz1] = yardThere.shore.rect;
  assert.ok(!wet((hx0 + hx1) / 2 - TERRAIN_SIZE, (hz0 + hz1) / 2), 'its footprint dry');
  assert.ok(plan.harbour?.length >= 6 && plan.harbour.every((s) => s.key.startsWith('9010:harbour:')), `a quarter of ${plan.harbour?.length}`);
  // its road: the hamlet's lanes end on the seam's tile, the town's start there and run on to its gate's road
  assert.ok(plan.ends.length >= 1 && plan.ends.every((e) => e.on === 'seam' && e.to === seamTiles([1, 0], [TERRAIN_SIZE, 64 * TILE])[1]), JSON.stringify(plan.ends.map((e) => [e.on, e.to])));
  const townLane = townLaneFrom({ ...city, locOrigin: [0, 40, 0], town: [0, 0, TERRAIN_SIZE, TERRAIN_SIZE], seam: [TERRAIN_SIZE, 64 * TILE] });
  assert.equal(townLane.on, 'road', 'the town\'s half on to the gate\'s road');
  assert.ok(townLane.tiles[0] === 64 * 128 + 127 && city.paths[townLane.to], 'from the seam\'s tile to a road tile');
  // only the hamlet's pixel draws it: the east built last, the others first, none of theirs in their lines
  assert.deepEqual(builds.E.drawn, [builds.E.read[0]], 'the east draws its hamlet');
  assert.ok(builds.E.lanes >= 1 && ground.roadLine.some((v) => v !== 0), 'its lines stamped');
  for (const name of ['N', 'W', 'S']) {
    assert.deepEqual(builds[name].drawn, [], `${name} draws nothing`);
    assert.ok(!grounds[name].roadLine.some((v) => v !== 0), `${name}'s lines untouched`);
  }
  const [cx, cz] = [(hx0 + hx1) / 2 - TERRAIN_SIZE, (hz0 + hz1) / 2];
  assert.ok(builds.E.clear(cx, cz), 'its trees kept off');
  assert.equal(builds.E.clear(cx, cz + 400), false);
  // the berths keep off it once it joins its town: the keep in the town's frame reaches across the seam, beside the
  // town's own shore's
  registerPortKeep(9010, [[10, 10, 20, 20]]);
  joinHamlet({ px: 200, py: 120, hamletTown: 9010, portSites: [] });
  const keep = harbourKeep(loc, { minX: 0, minZ: 0, maxX: TERRAIN_SIZE, maxZ: TERRAIN_SIZE });
  assert.ok(keep && keep((hx0 + hx1) / 2, (hz0 + hz1) / 2), 'no ship lies on the hamlet\'s yard');
  assert.ok(keep(15, 15), 'nor on the town\'s own shore\'s places');
  registerPortKeep(9010, [], 'town');
  registerPortKeep(9010, [], 'hamlet');
});

test('THE NEAREST SHORE STANDS: two neighbours whose shores each take the yard - the one whose yard stands nearer the town\'s blocks has the hamlet, whichever built first, and the other draws nothing of its own; its quarter\'s way to the town heads for its seam, square out from the north gate (mutants: the nearest unread; a losing neighbour drawn; the seam\'s way unread)', () => {
  const a = hamletAt(205, 125, 9016, { E: 140, N: 80 }, ['E', 'N', 'W', 'S']),
    b = hamletAt(205, 125, 9016, { E: 140, N: 80 }, ['S', 'W', 'N', 'E']).standing;
  assert.equal(a.standing.winner, 1, 'the north\'s');
  assert.equal(b.winner, 1);
  assert.ok(a.builds.E.read.length && !a.grounds.E.roadLine.some((v) => v !== 0), 'the east planned a yard of its own and drew none of it');
  assert.deepEqual(a.standing.plan.sites.map((s) => [s.kind, s.x, s.z]), b.plan.sites.map((s) => [s.kind, s.x, s.z]), 'the same hamlet');
  const seam = a.want.sides[1].seam,
    plaza = a.standing.plan.harbour.find((s) => s.kind === 'well'),
    way = a.standing.plan.townward;
  assert.deepEqual(seam, [40 * TILE, TERRAIN_SIZE], 'the north gate\'s seam');
  const [ux, uz] = [way[0] - plaza.x, way[1] - plaza.z],
    [vx, vz] = [seam[0] - plaza.x, seam[1] - plaza.z];
  assert.ok((ux * vx + uz * vz) / Math.sqrt((ux * ux + uz * uz) * (vx * vx + vz * vz)) > 0.9, `its way to the town heads for the seam: ${way} from ${[plaza.x, plaza.z]}`);
});

test('AS FAR AS THE HARBOUR REACHES: a shore farther into the neighbour than the town\'s own shore search reads, within the harbour\'s reach of its blocks, takes the yard (mutants: the hamlet read at the shore\'s reach)', () => {
  const { standing } = hamletAt(206, 126, 9017, { E: 300 });
  assert.equal(standing.winner, 0);
  assert.ok(standing.plan.far > PORT_SHORE.reach && standing.plan.far < PORT_HAMLET.reach, `${standing.plan.far} m off the blocks`);
});

test('THE PLAN JOINS ITS TOWN, AND EVERY PIXEL BUILT BEFORE WHAT IT READS IS BUILT AGAIN: the town\'s entry takes the hamlet\'s places among its port\'s and the town\'s half of the road, once; a neighbour built before the want, the hamlet\'s pixel built before the others\' plans, and a hamlet let go, each built again (mutants: the plan unjoined; the lanes stamped twice; the stale unasked; the draw unchecked; the drop undrawn)', () => {
  const { want, city, standing, builds } = hamletAt(210, 130, 9011, { E: 90 }, ['E', 'N', 'W', 'S']);
  // the east built first: its hamlet unknown then, so undrawn; once the others filed theirs, it is asked again
  assert.deepEqual(builds.E.drawn, [], 'the east drew nothing before the others\' plans');
  const town = { px: 210, py: 130, hamletTown: 9011, portSites: [], roadLine: city.roadLine };
  const built = new Map([['210,130', town]]);
  for (const name of NAMES) {
    const [dx, dy] = sideOf(name);
    built.set(`${210 + dx},${130 + dy}`, { px: 210 + dx, py: 130 + dy, hamletRead: builds[name].read, hamletDrawn: builds[name].drawn });
  }
  const stale = [];
  let writes = 0;
  hamletPublished({ entry: built.get('211,130'), built, stale: (k) => stale.push(k), write: () => writes++ });
  assert.deepEqual(stale, ['211,130'], 'the hamlet\'s pixel asked again to draw it');
  assert.deepEqual(town.portSites.map((s) => s.kind).sort(), standing.plan.sites.map((s) => s.kind).sort(), 'joined to its town');
  assert.equal(town.harbourSites, standing.plan.harbour);
  assert.ok(city.roadLine.some((v) => v !== 0) && writes === 1, 'the town\'s half stamped and written');
  assert.equal(joinHamlet(town, () => writes++), false, 'once a plan');
  // a plan made again (the hamlet's pixel built again): joined, the town's half not stamped twice
  standHamletsOn({ px: 211, py: 130, ...neighbourOf([1, 0], 90), seaY: SEA });
  assert.equal(joinHamlet(town, () => writes++), true);
  assert.equal(writes, 1, 'its half stamped once');
  // a neighbour built before the want: asked again
  stale.length = 0;
  const early = { px: 210, py: 131, hamletRead: [], hamletDrawn: [] };
  hamletPublished({ entry: early, built: new Map([['210,131', early]]), stale: (k) => stale.push(k) });
  assert.deepEqual(stale, ['210,131']);
  // the town's own shore takes its yard again: its want let go, the pixel that drew its hamlet built again
  const drew = { px: 211, py: 130, hamletRead: [`9011|0|${want.sig}`], hamletDrawn: [`9011|0|${want.sig}`] };
  assert.equal(hamletWantOf({ dfLocation: cityLoc(9011), px: 210, py: 130, dry: null, locOrigin: [0, 40, 0], ...city }), null);
  assert.equal(hamletWant(9011), null);
  stale.length = 0;
  hamletPublished({ entry: { px: 210, py: 130, hamletTown: 9011, portSites: [] }, built: new Map([['211,130', drew]]), stale: (k) => stale.push(k) });
  assert.deepEqual(stale, ['211,130']);
  registerPortKeep(9011, [], 'hamlet');
});

test('NO SHORE IN REACH, NO YARD OR LIGHT: the sea farther into every neighbour than the hamlet\'s reach of the town\'s blocks stands neither place, no quarter and no road; a town whose blocks stand back from every edge files no want (mutants: the reach unclipped; a dry place stood; a road to nowhere)', () => {
  const far = hamletAt(220, 140, 9012, { E: PORT_HAMLET.reach + 30, N: PORT_HAMLET.reach + 10 });
  assert.equal(far.standing.winner, -1, 'no neighbour\'s shore took a yard');
  for (const name of NAMES) assert.ok(!far.grounds[name].roadLine.some((v) => v !== 0), `no road on ${name}`);
  const town = { px: 220, py: 140, hamletTown: 9012, portSites: [{ kind: 'shipyard', key: 'stale' }], roadLine: far.city.roadLine };
  assert.ok(joinHamlet(town));
  assert.deepEqual(town.portSites, [], 'the town stands no yard or light');
  assert.equal(town.harbourSites, null);
  assert.ok(!far.city.roadLine.some((v) => v !== 0), 'and lays no road to nowhere');
  // a village in its pixel's middle: no neighbour within reach
  const village = { name: 'Thorpe', mapTableData: { mapId: 9013 }, exterior: { exteriorData: { width: 2, height: 2 } } };
  assert.equal(hamletWantOf({ dfLocation: village, px: 230, py: 150, dry: [yard], locOrigin: [307.2, 40, 307.2], ...cityPixel() }), null);
  assert.equal(hamletWant(9013), null);
});

test('THE HAMLET PAST THE BAY: the same laws over a pixel past the Bay\'s map, its neighbours keyed by their own pixels, never the Bay\'s row (TAMRIEL-WIDE)', () => {
  const past = hamletAt(1406, -12, 9014, { S: 90 });
  assert.deepEqual(past.want.sides[3].at, [1406, -11]);
  assert.equal(past.standing.winner, 3, 'the south neighbour\'s');
  assert.ok(past.standing.plan.sites.some((s) => s.kind === 'shipyard' && s.shore), 'the yard on the neighbour past the Bay');
  assert.ok(past.standing.plan.sites.every((s) => s.shore.rect[1] >= -TERRAIN_SIZE && s.shore.rect[3] <= 0), 'south of the town\'s pixel');
});

test('ONE HAMLET ON EVERY CLIENT: the same ground stands the same places, and no sine, cosine, arctangent, power or hypotenuse decides one (mutants: none - a law of the sources)', async () => {
  const a = hamletAt(240, 160, 9015, { E: 90 }).standing.plan,
    b = hamletAt(240, 160, 9015, { E: 90 }, ['E', 'S', 'N', 'W']).standing.plan;
  assert.deepEqual(a.sites.map((s) => [s.kind, s.x, s.z, s.turn]), b.sites.map((s) => [s.kind, s.x, s.z, s.turn]));
  const { readFileSync } = await import('node:fs');
  for (const file of ['../../src/world/portHamlet.js', '../../src/scenes/portHamletStand.js']) {
    const src = readFileSync(new URL(file, import.meta.url), 'utf8');
    assert.doesNotMatch(src, /Math\.(sin|cos|tan|atan2|pow|hypot)\(|[\w)\]]\s*\*\*\s*[\w(]/, file);
  }
});

test('THE BUILD WIRES THE HAMLET: a port town\'s build files its want from its stand\'s dry places, every pixel\'s build lays the hamlets named on it with its own camps\', grown town\'s and location\'s ground closed and keeps its trees off with its own port\'s, its entry records what it read and drew, and every publish settles them (mutants: each wire cut)', async () => {
  const { readFileSync } = await import('node:fs');
  const pb = readFileSync(new URL('../../src/scenes/pixelBuild.js', import.meta.url), 'utf8');
  assert.match(pb, /if \(portShore\) hamletWantOf\(\{ dfLocation, px, py, dry: portShore\.dry, locOrigin, tilemap, paths, samples, ground: portGround, gates: locationRect\?\.gateRoads\?\.gates \?\? null, rects: portRects \}\);/);
  assert.match(pb, /const hamlets = farView \? null : standHamletsOn\(\{ px, py, samples, tilemap, paths, roadLine, seaY: [^,]+, rects: \[\.\.\.portRects, \.\.\.\(locationRect \? \[\[locationRect\.xMin, locationRect\.yMin, locationRect\.xMax \+ 1, locationRect\.yMax \+ 1\]\] : \[\]\)\], held: portShore\?\.clear \?\? null \}\);/);
  assert.match(pb, /if \(hamlets\?\.lanes\) renderer\.writeTilemapTexture\?\.\(tilemapTex, tilemapBytes, TERRAIN_TILE_DIM\);/);
  assert.match(pb, /if \(hamlets\?\.clear\) \{ const own = portShore\?\.clear; portShore = \{ \.\.\.portShore, clear: \(x, z\) => !!own\?\.\(x, z\) \|\| hamlets\.clear\(x, z\) \}; \}/);
  assert.match(pb, /hamletTown: portShore\?\.sites \? \(dfLocation\?\.mapTableData\?\.mapId \?\? 0\) >>> 0 : null, hamletRead: hamlets\?\.read \?\? null, hamletDrawn: hamlets\?\.drawn \?\? null,/);
  assert.match(pb, /hamletPublished\(\{ entry: built\.get\(pkey\), built, stale: \(k\) => _arenaRoadsStale\.add\(k\), write: writeLines\(renderer\) \}\);/);
  // the hamlet's ground laid before the pixel's trees stand, which ask its clear
  assert.ok(pb.indexOf('const hamlets = farView') < pb.indexOf('for (const f of nature) {'), 'laid before the trees');
});
