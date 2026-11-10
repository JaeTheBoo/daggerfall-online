// A harbour hamlet (world/portHamlet.js, scenes/portHamletStand.js): a port town whose own pixel gives its shipyard no
// shore stands its places on the neighbouring pixel that holds its coast, a road across the seam to its gate, or nowhere.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hamletSide, seawardAnchor, hamletSeam, hamletOrigin, seamTiles, PORT_HAMLET, HAMLET_SIDES } from '../../src/world/portHamlet.js';
import { hamletWantOf, standHamletsOn, hamletPlan, hamletWant, joinHamlet, hamletPublished } from '../../src/scenes/portHamletStand.js';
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

/** A pixel's ground, `heightAt(x, z)` its pixel metres (x east, z north): its samples, its tiles (water under the sea's
 *  level), its lines and no paths. */
function pixelOf(heightAt) {
  const samples = new Float32Array(D * D);
  for (let x = 0; x < D; x++) for (let z = 0; z < D; z++) samples[x * D + z] = heightAt(x * STEP, z * STEP) / H;
  const tilemap = new Uint8Array(128 * 128);
  for (let row = 0; row < 128; row++) for (let col = 0; col < 128; col++) tilemap[row * 128 + col] = heightAt((col + 0.5) * TILE, (row + 0.5) * TILE) < SEA ? WATER : GRASS;
  return { samples, tilemap, paths: new Uint8Array(128 * 128), roadLine: new Uint32Array(128 * 128 * 3) };
}
/** A city of 8 x 8 blocks filling its pixel, dry all over: its ground, a road out from its east gate. */
function cityPixel() {
  const city = pixelOf(() => SEA + 6);
  for (let col = 100; col < 126; col++) city.paths[64 * 128 + col] = 1; // the east gate's road, short of the edge
  return city;
}
/** The east neighbour: land falling to a sea `shore` metres in from its west edge. */
const eastOf = (shore) => pixelOf((x) => SEA + 0.05 * (shore - x));
/** Daggerfall's own samples for hamletSide: the sea (0) east of `shore` metres into the east neighbour, land elsewhere. */
const ownGround = (px, py, shore) => (x, y) => {
  const samples = new Float32Array(D * D).fill(0.03);
  if (x === px + 1 && y === py) for (let i = 0; i < D; i++) for (let j = 0; j < D; j++) if (i * STEP > shore) samples[i * D + j] = 0;
  return samples;
};
const yard = { kind: 'shipyard', key: '9001:shipyard', turn: 1, yaw: 90, x: 700, z: 400, nx: 10, nz: 14, regionIndex: 17, townName: 'Haven' };
const light = { kind: 'lighthouse', key: '9001:lighthouse', turn: 0, yaw: 0, x: 700, z: 300, nx: 9, nz: 9, regionIndex: 17, townName: 'Haven' };
const cityLoc = (mapId) => ({ name: 'Haven', mapTableData: { mapId }, exterior: { exteriorData: { width: 8, height: 8 } } });
const GATES = [{ x: 4, y: 64 }, { x: 120, y: 64 }];

/** The whole hamlet over a city at (px, py), the sea `shore` metres into its east neighbour: the town's stand, its want,
 *  the hamlet's build and its plan. */
function hamletAt(px, py, mapId, shore) {
  const city = cityPixel(),
    loc = cityLoc(mapId),
    locOrigin = [0, 40, 0];
  const own = standPortsOnShore({ sites: [yard, light].map((s) => ({ ...s, key: `${mapId}:${s.kind}` })), dfLocation: loc, locOrigin, ...city, seaY: SEA });
  const want = own.dry ? hamletWantOf({ dfLocation: loc, px, py, dry: own.dry, locOrigin, ...city, gates: GATES, samplesOf: ownGround(px, py, shore) }) : null;
  const east = eastOf(shore);
  const stood = want ? standHamletsOn({ px: px + 1, py, ...east, seaY: SEA }) : null;
  return { own, want, stood, plan: hamletPlan(mapId), city, east, loc };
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

test('THE HAMLET\'S PIXEL: of the four neighbours sharing an edge, the one whose own ground holds the sea nearest the town\'s blocks; none holding the sea, none (mutants: the nearest unread; a corner pixel asked)', () => {
  const town = [0, 0, TERRAIN_SIZE, TERRAIN_SIZE];
  const sea = (wet) => (x, y) => {
    const s = new Float32Array(D * D).fill(0.03);
    const at = wet[`${x},${y}`];
    if (at != null) for (let i = 0; i < D; i++) for (let j = 0; j < D; j++) if (at(i * STEP, j * STEP)) s[i * D + j] = 0;
    return s;
  };
  // the sea 300 m into the east neighbour, 100 m into the north one: the north
  const north = hamletSide({ px: 50, py: 60, town, samplesOf: sea({ '51,60': (x) => x > 300, '50,59': (x, z) => z > 100 }) });
  assert.deepEqual(north.side, [0, -1]);
  assert.ok(Math.abs(north.far - 100) <= STEP, `${north.far}`);
  // the sea only in a corner pixel: no edge holds it
  assert.equal(hamletSide({ px: 50, py: 60, town, samplesOf: sea({ '51,59': () => true }) }), null);
  assert.equal(HAMLET_SIDES.length, 4);
});

test('WHERE THE ROAD LEAVES AND CROSSES: the gate nearest the hamlet\'s edge, else the street nearest it, carried square to the seam and kept off its corners; the frame carried across the seam (mutants: the far gate; the corner unkept)', () => {
  const town = [0, 0, TERRAIN_SIZE, TERRAIN_SIZE];
  assert.deepEqual(seawardAnchor({ side: [1, 0], town, gates: GATES }), [120 * TILE, 64 * TILE]);
  assert.deepEqual(seawardAnchor({ side: [-1, 0], town, gates: GATES }), [4 * TILE, 64 * TILE]);
  assert.deepEqual(seawardAnchor({ side: [0, -1], town, streets: [10 * 128 + 3, 100 * 128 + 7] }), [7.5 * TILE, 100.5 * TILE]);
  assert.deepEqual(hamletSeam([1, 0], [768, 409.6]), [TERRAIN_SIZE, 409.6]);
  assert.deepEqual(hamletSeam([0, 1], [2, 5]), [PORT_HAMLET.corner, 0]);
  assert.deepEqual(hamletOrigin([10, 3, 20], [1, 0]), [10 - TERRAIN_SIZE, 3, 20]);
  assert.deepEqual(hamletOrigin([10, 3, 20], [0, -1]), [10, 3, 20 - TERRAIN_SIZE]);
  assert.deepEqual(seamTiles([1, 0], [TERRAIN_SIZE, 409.6]), [64 * 128 + 127, 64 * 128]);
  assert.deepEqual(seamTiles([0, -1], [409.6, TERRAIN_SIZE]), [127 * 128 + 64, 64]);
});

test('THE HAMLET ON THE EAST NEIGHBOUR: the city\'s yard stands on the neighbour\'s shore, its slipway\'s foot in the sea, its light on the coast, a harbour quarter round them; a lane from the plaza to the seam and the town\'s half from the seam to its east gate\'s road; its places kept off the trees and the berths (mutants: the toward unread; the seam\'s lane unstamped; the hamlet\'s origin uncarried; the keep unfiled)', () => {
  const { own, want, stood, plan, city, east, loc } = hamletAt(200, 120, 9010, 90);
  assert.ok(own.dry && want, 'a want filed');
  assert.deepEqual(want.side, [1, 0], 'the east neighbour');
  assert.deepEqual(want.at, [201, 120]);
  assert.deepEqual(want.seam, [TERRAIN_SIZE, 64 * TILE], 'the seam square out from the east gate');
  assert.ok(want.lanes.length >= 2, 'the town\'s half of the road');
  const yardThere = plan.sites.find((s) => s.kind === 'shipyard'), lightThere = plan.sites.find((s) => s.kind === 'lighthouse');
  assert.ok(yardThere?.shore && lightThere?.shore, 'both stand on the hamlet\'s shore');
  for (const s of plan.sites) {
    const [x0, , x1] = s.shore.rect;
    assert.ok(x0 >= TERRAIN_SIZE && x1 <= 2 * TERRAIN_SIZE, `${s.kind} on the neighbour: ${s.shore.rect}`);
    assert.ok(x0 - TERRAIN_SIZE <= PORT_HAMLET.reach, `${s.kind} within the reach of the town's blocks`);
  }
  // its slipway's foot in the sea, read on the neighbour's own ground (the town's frame carried across the seam)
  const wet = tileWaters(east.tilemap),
    F = PORT_FOOT.shipyard;
  const slipWet = PORT_SHORE.slip.out.filter((out) => {
    const [x, z] = siteToLocation(yardThere, PORT_SHORE.slip.x, -F.hz - out);
    return wet(x - TERRAIN_SIZE, z) || walkGroundAt(east.samples, x - TERRAIN_SIZE, z) < SEA;
  }).length;
  assert.ok(slipWet >= PORT_SHORE.slip.wet, `${slipWet} of the slip's points in the sea`);
  const [hx0, hz0, hx1, hz1] = yardThere.shore.rect;
  assert.ok(!wet((hx0 + hx1) / 2 - TERRAIN_SIZE, (hz0 + hz1) / 2), 'its footprint dry');
  // its quarter, keyed off the town
  assert.ok(plan.harbour?.length >= 6, `a quarter of ${plan.harbour?.length}`);
  assert.ok(plan.harbour.every((s) => s.key.startsWith('9010:harbour:')));
  // its road: the hamlet's lanes end on the seam's tile, the town's start there and run on to its gate's road
  assert.ok(plan.ends.length >= 1 && plan.ends.every((e) => e.on === 'seam' && e.to === seamTiles(want.side, [TERRAIN_SIZE, 64 * TILE])[1]), JSON.stringify(plan.ends.map((e) => [e.on, e.to])));
  assert.ok(stood.lanes >= 1 && east.roadLine.some((v) => v !== 0), 'the hamlet\'s lines stamped');
  const townLane = townLaneFrom({ ...city, locOrigin: [0, 40, 0], town: [0, 0, TERRAIN_SIZE, TERRAIN_SIZE], seam: [TERRAIN_SIZE, 64 * TILE] });
  assert.equal(townLane.on, 'road', 'the town\'s half on to the gate\'s road');
  assert.ok(townLane.tiles[0] === 64 * 128 + 127 && city.paths[townLane.to], 'from the seam\'s tile to a road tile');
  // the trees kept off its places, pixel-local to the neighbour
  const [cx, cz] = [(hx0 + hx1) / 2 - TERRAIN_SIZE, (hz0 + hz1) / 2];
  assert.ok(stood.clear(cx, cz), 'its trees kept off');
  assert.equal(stood.clear(cx, cz + 400), false);
  // the berths keep off it: the keep in the town's frame reaches across the seam
  const keep = harbourKeep(loc, { minX: 0, minZ: 0, maxX: TERRAIN_SIZE, maxZ: TERRAIN_SIZE });
  assert.ok(keep && keep((hx0 + hx1) / 2, (hz0 + hz1) / 2), 'no ship lies on the hamlet\'s yard');
  registerPortKeep(9010, []);
});

test('THE PLAN JOINS ITS TOWN: the town\'s entry takes the hamlet\'s places among its port\'s and the town\'s half of the road in its lines, once; a hamlet\'s pixel built before the want, and a town whose hamlet\'s pixel has not read its want, ask that pixel again (mutants: the plan unjoined; the lanes stamped twice; the stale unasked)', () => {
  const { want, plan, city } = hamletAt(210, 130, 9011, 90);
  const town = { px: 210, py: 130, hamletTown: 9011, portSites: [], roadLine: city.roadLine, tilemapTex: {}, tilemapBytes: new Uint8Array(1) };
  let writes = 0;
  assert.ok(joinHamlet(town, () => writes++));
  assert.deepEqual(town.portSites.map((s) => s.kind).sort(), plan.sites.map((s) => s.kind).sort());
  assert.equal(town.harbourSites, plan.harbour);
  assert.ok(city.roadLine.some((v) => v !== 0) && writes === 1, 'the town\'s half stamped and written');
  assert.equal(joinHamlet(town, () => writes++), false, 'once a plan');
  assert.equal(writes, 1);
  // the hamlet's pixel built without the want: asked again; built with it: its plan joins the town
  const stale = [];
  const before = { px: 211, py: 130, hamletSigs: [] };
  hamletPublished({ entry: before, built: new Map([['210,130', town], ['211,130', before]]), stale: (k) => stale.push(k) });
  assert.deepEqual(stale, ['211,130']);
  const fresh = { px: 210, py: 130, hamletTown: 9011, portSites: [], roadLine: new Uint32Array(128 * 128 * 3) };
  const after = { px: 211, py: 130, hamletSigs: [want.sig] };
  stale.length = 0;
  hamletPublished({ entry: after, built: new Map([['210,130', fresh], ['211,130', after]]), stale: (k) => stale.push(k) });
  assert.deepEqual(stale, []);
  assert.ok(fresh.portSites.some((s) => s.kind === 'shipyard'), 'joined from the hamlet\'s publish');
  // the town built again while its hamlet's pixel stands without its want
  stale.length = 0;
  hamletPublished({ entry: { px: 210, py: 130, hamletTown: 9011, portSites: [] }, built: new Map([['211,130', before]]), stale: (k) => stale.push(k) });
  assert.deepEqual(stale, ['211,130']);
  registerPortKeep(9011, []);
});

test('NO COAST IN REACH, NO YARD OR LIGHT: the sea farther into the neighbour than the shore\'s reach of the town\'s blocks stands neither place, nor any quarter or road; no neighbour holding the sea files no want (mutants: the reach unclipped; a dry place stood)', () => {
  const far = hamletAt(220, 140, 9012, 500);
  assert.ok(far.want, 'a want: the east neighbour holds the sea');
  assert.deepEqual(far.plan.sites, [], 'no shore within reach: nothing stands');
  assert.equal(far.plan.harbour, null);
  assert.ok(!far.east.roadLine.some((v) => v !== 0), 'no road on the neighbour');
  const town = { px: 220, py: 140, hamletTown: 9012, portSites: [], roadLine: far.city.roadLine };
  joinHamlet(town);
  assert.deepEqual(town.portSites, [], 'the town stands no yard or light');
  assert.ok(!far.city.roadLine.some((v) => v !== 0), 'and lays no road to nowhere');
  // no neighbour holds the sea at all
  const city = cityPixel();
  const own = standPortsOnShore({ sites: [yard, light], dfLocation: cityLoc(9013), locOrigin: [0, 40, 0], ...city, seaY: SEA });
  assert.equal(hamletWantOf({ dfLocation: cityLoc(9013), px: 230, py: 150, dry: own.dry, locOrigin: [0, 40, 0], ...city, samplesOf: () => new Float32Array(D * D).fill(0.03) }), null);
  assert.equal(hamletWant(9013), null);
});

test('THE HAMLET PAST THE BAY: the same laws over a pixel past the Bay\'s map, its neighbour keyed by its own pixel, never the Bay\'s row (TAMRIEL-WIDE)', () => {
  const past = hamletAt(1406, -12, 9014, 90);
  assert.deepEqual(past.want.at, [1407, -12]);
  assert.ok(past.plan.sites.some((s) => s.kind === 'shipyard' && s.shore), 'the yard on the neighbour past the Bay');
  registerPortKeep(9014, []);
});

test('ONE HAMLET ON EVERY CLIENT: the same ground stands the same places, and no sine, cosine, arctangent, power or hypotenuse decides one (mutants: none - a law of the sources)', async () => {
  const a = hamletAt(240, 160, 9015, 90).plan,
    b = hamletAt(240, 160, 9015, 90).plan;
  assert.deepEqual(a.sites.map((s) => [s.kind, s.x, s.z, s.turn]), b.sites.map((s) => [s.kind, s.x, s.z, s.turn]));
  registerPortKeep(9015, []);
  const { readFileSync } = await import('node:fs');
  for (const file of ['../../src/world/portHamlet.js', '../../src/scenes/portHamletStand.js']) {
    const src = readFileSync(new URL(file, import.meta.url), 'utf8');
    assert.doesNotMatch(src, /Math\.(sin|cos|tan|atan2|pow|hypot)\(|[\w)\]]\s*\*\*\s*[\w(]/, file);
  }
});
