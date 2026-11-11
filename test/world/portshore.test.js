// A port's places at the water (world/portShore.js), their platforms (world/portPlatform.js), the stand at a pixel's
// build (scenes/portShoreStand.js), the harbour's keep of them (systems/naval/harbourKeep.js), and the port's pictures
// in their pixel's season (scenes/portHost.js scenePortSites, portTable).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PORT_SHORE, shorePortSites, standsAtSea } from '../../src/world/portShore.js';
import { PORT_PLATFORM, PORT_GATES, stairRun, platformGround, buildPortPlatform, buildHarbourPaving, placeFoot } from '../../src/world/portPlatform.js';
import { KEEPER_WORK, LIGHTHOUSE, OIL_CASKS, WATER_BUTT, LIGHTHOUSE_POINTS, STEP_BOX } from '../../src/world/lighthouseModel.js';
import { PORT_FOOT, siteToLocation } from '../../src/world/portSites.js';
import { standPortsOnShore, PORT_LANE } from '../../src/scenes/portShoreStand.js';
import { HARBOUR } from '../../src/world/harbourQuarter.js';
import { harbourKeep, registerPortKeep, KEEP_SPARE } from '../../src/systems/naval/harbourKeep.js';
import { scenePortSites, portTable, createPortHost, HARBOUR_LAMP_RANGE, harbourFolk } from '../../src/scenes/portHost.js';
import { PORT_ARCHIVE, PORT_WINTER_ARCHIVE, PORT_REC } from '../../src/world/portRecords.js';
import { SEASON } from '../../src/world/climateSwaps.js';
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE } from '../../src/world/terrain/terrainSampler.js';
import { isOutdoorWaterTile } from '../../src/world/terrain/terrainSurface.js';
import { NAV_CELL } from '../../src/world/city/cityNavigation.js';

const SEA = 34;
/** A coast running east-west: the sea south of z = -40, a beach rising 6 cm a metre north of it. */
const beach = (over = {}) => ({
  height: (x, z) => SEA + 0.06 * (z + 40),
  wet: () => false,
  sea: SEA,
  closed: () => false,
  town: [0, 0, 100, 100],
  bounds: [-180, -180, 280, 280],
  ...over,
});
const yard = { kind: 'shipyard', key: '7:shipyard', turn: 1, yaw: 90, x: 50, z: 60, nx: 10, nz: 14 };
const light = { kind: 'lighthouse', key: '7:lighthouse', turn: 0, yaw: 0, x: 20, z: 80, nx: 9, nz: 9 };
const rectOf = (s) => s.shore.rect;
const overlaps = (r, x0, x1) => r[0] < x1 && r[2] > x0;

test('THE YARD GOES DOWN TO THE WATER: a yard standing inland is moved onto the beach, its back to the sea, its slipway\'s foot in the water, its footprint dry and never in the town\'s held blocks, its platform at the highest ground under it and never more than PORT_SHORE.rise over the lowest (mutants: the slip unread, the footprint let into the sea, the rise unread)', () => {
  const land = beach();
  const [moved] = shorePortSites([yard], land);
  assert.ok(moved.shore, 'moved');
  assert.equal(moved.turn, 0, 'its front to the land (+z), its back to the sea');
  assert.equal(moved.yaw, 0);
  const F = PORT_FOOT.shipyard, r = rectOf(moved);
  assert.ok(r[1] >= -40 - PORT_SHORE.cell, `its footprint on the beach: ${r}`);
  assert.ok(!overlaps(r, 0, 100) || r[1] >= 100 || r[3] <= 0, 'outside the town\'s blocks (all held)');
  const wet = PORT_SHORE.slip.out.filter((d) => land.height(...siteToLocation(moved, PORT_SHORE.slip.x, -F.hz - d)) < SEA).length;
  assert.ok(wet >= PORT_SHORE.slip.wet, `${wet} of the slip's points in the sea`);
  assert.ok(moved.shore.level - moved.shore.low <= PORT_SHORE.rise + 1e-9);
  assert.ok(moved.shore.level >= land.height(moved.x, moved.z), 'the floor at the highest ground');
  // a candidate at the town's ground: the move keeps its fields
  assert.equal(moved.key, yard.key);
  assert.deepEqual(shorePortSites([yard], land), [moved], 'the same spot every time');
});

test('THE YARD KEEPS OFF WHAT IS HELD: a road across the beach, the town\'s held ground - a yard inside the town\'s blocks only where they are free (mutants: closed unread, held unread)', () => {
  const road = beach({ closed: (x) => x > 44 && x < 56 });
  const [a] = shorePortSites([yard], road);
  assert.ok(a.shore && !overlaps(rectOf(a), 44, 56), `clear of the road: ${rectOf(a)}`);
  // the whole beach inside the town's blocks, held west of x = 100: the yard stands east of it
  const held = beach({ town: [-200, -200, 400, 400], held: (x) => x < 100 });
  const [b] = shorePortSites([yard], held);
  assert.ok(b.shore && rectOf(b)[0] >= 100 - PORT_SHORE.cell, `on the free ground: ${rectOf(b)}`);
  // held everywhere: nowhere to go - on dry ground, marked so (no yard stands there)
  const [c] = shorePortSites([yard], beach({ town: [-200, -200, 400, 400], held: () => true }));
  assert.equal(c.shore, undefined);
  assert.equal(c.dry, true);
  assert.deepEqual([c.x, c.z, c.turn], [yard.x, yard.z, yard.turn]);
});

test('A PLACE ALREADY AT THE WATER STAYS, AND A PINNED TOWN\'S NEVER MOVE (mutants: standsAtSea unread, pinned unread)', () => {
  const land = beach();
  const atSea = { ...yard, turn: 0, yaw: 0, x: 50, z: -26 }; // its back 6 m from the water
  assert.equal(standsAtSea(atSea, (x, z) => land.height(x, z) < SEA), true);
  assert.equal(shorePortSites([atSea], land)[0].shore, undefined);
  assert.equal(standsAtSea(yard, (x, z) => land.height(x, z) < SEA), false);
  const pinned = shorePortSites([yard, light], land, true);
  assert.deepEqual(pinned.map((s) => [s.x, s.z, s.shore]), [[50, 60, undefined], [20, 80, undefined]]);
});

test('THE LIGHT ON THE COAST: the lighthouse on the shore, apart from the yard by PORT_SHORE.apart, the sea on PORT_SHORE.openLeast of its bearings and behind it (mutants: apart unread, its back unread)', () => {
  const land = beach();
  const [y, l] = shorePortSites([yard, light], land);
  assert.ok(y.shore && l.shore);
  const a = rectOf(y), b = rectOf(l);
  const gap = Math.hypot(Math.max(b[0] - a[2], 0, a[0] - b[2]), Math.max(b[1] - a[3], 0, a[1] - b[3]));
  assert.ok(gap >= PORT_SHORE.apart, `apart: ${gap}`);
  const F = PORT_FOOT.lighthouse, [bx, bz] = siteToLocation(l, 0, -F.hz - 12);
  assert.ok(land.height(bx, bz) < SEA || bz < -40, 'its back to the sea');
  assert.ok(b[1] >= -40 - PORT_SHORE.cell && b[1] - PORT_SHORE.clear >= -40 - PORT_SHORE.cell, 'its ring off the water');
});

test('THE PORT_PLATFORM NEVER STANDS TALL: a steep coast by the town is passed over for a gentler shelf farther off - no floor more than PORT_SHORE.rise over the lowest ground under it (mutants: the rise unread)', () => {
  const land = beach({ height: (x, z) => SEA + (x > 190 && x < 270 ? 0.05 : 0.4) * (z + 40) });
  const [moved] = shorePortSites([yard], land);
  assert.ok(moved.shore, 'moved');
  assert.ok(moved.shore.level - moved.shore.low <= PORT_SHORE.rise, `its rise ${moved.shore.level - moved.shore.low}`);
  assert.ok(rectOf(moved)[0] >= 190 - PORT_SHORE.cell && rectOf(moved)[2] <= 270 + PORT_SHORE.cell, `on the shelf: ${rectOf(moved)}`);
});

test('THE LIGHT TURNS ITS BACK TO THE SEA AND KEEPS OFF THE YARD: a coast with the sea to the north turns it about; a yard already at the light\'s best spot keeps it PORT_SHORE.apart off (mutants: its back unread, apart unread)', () => {
  const north = beach({ height: (x, z) => SEA + 0.06 * (140 - z), town: [0, 0, 100, 100] });
  const [l] = shorePortSites([{ ...light, x: 50, z: 20 }], north);
  assert.ok(l.shore, 'moved');
  const F = PORT_FOOT.lighthouse, [bx, bz] = siteToLocation(l, 0, -F.hz - 12);
  assert.ok(north.height(bx, bz) < SEA, `its back to the sea (turn ${l.turn})`);
  // the yard stands at the water already, right where the light would stand: the light keeps off it
  const land = beach();
  const atSea = { ...yard, turn: 0, yaw: 0, x: 12, z: -27 };
  const [y, k] = shorePortSites([atSea, light], land);
  assert.equal(y.shore, undefined, 'the yard at the water stays');
  const F2 = PORT_FOOT.shipyard, a = [y.x - F2.hx, y.z - F2.hz, y.x + F2.hx, y.z + F2.hz], b = rectOf(k);
  const gap = Math.hypot(Math.max(b[0] - a[2], 0, a[0] - b[2]), Math.max(b[1] - a[3], 0, a[1] - b[3]));
  assert.ok(gap >= PORT_SHORE.apart, `apart: ${gap}`);
});

test('THE PORT_PLATFORM: flush with level ground it is its floor alone; over falling ground its walls run down to the ground and a foot under it, a coping where they stand high; the yard\'s ways run down from its back under the sea (mutants: the foot unread, the ways short of the water)', () => {
  const site = { kind: 'lighthouse', x: 0, z: 0, yaw: 0 };
  const flat = platformGround(site, () => 10, 10, 5);
  assert.ok(flat.edges.every((e) => e.every((v) => v === 0)));
  const bare = buildPortPlatform('lighthouse', flat);
  assert.equal(bare.indices.length / 3, 2, 'its floor alone');
  // the ground falls two metres south of the middle
  const fall = platformGround(site, (x, z) => (z < 0 ? 8 : 10), 10, 5);
  const walled = buildPortPlatform('lighthouse', fall);
  let lowest = Infinity;
  for (let i = 1; i < walled.positions.length; i += 3) lowest = Math.min(lowest, walled.positions[i]);
  assert.ok(Math.abs(lowest - (-2 - PORT_PLATFORM.foot)) < 1e-6, `its wall's foot under the ground: ${lowest}`);
  const recs = new Set(walled.subMeshes.map((s) => s.textureRecord));
  assert.ok(recs.has(PORT_REC.seaStone) && recs.has(PORT_REC.stone), 'its sea wall and its coping');
  // the yard over a beach: its ways down from its back into the sea
  const yardSite = { kind: 'shipyard', x: 0, z: 0, yaw: 0 };
  const g = platformGround(yardSite, (x, z) => 10 + 0.1 * (z + PORT_FOOT.shipyard.hz), 10.2, 9);
  const ways = buildPortPlatform('shipyard', g);
  let low = Infinity;
  for (let i = 1; i < ways.positions.length; i += 3) low = Math.min(low, ways.positions[i]);
  assert.ok(low <= g.sea - PORT_PLATFORM.slipFoot - PORT_PLATFORM.rail.h + 1e-6, `the ways' foot under the sea: ${low}`);
});

/** A pixel's ground for the stand: a coast south of pixel z = 150, the land rising 5 cm a metre north of it. */
function pixelLand() {
  const D = HEIGHTMAP_DIMENSION, side = 819.2 / (D - 1), H = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;
  const samples = new Float32Array(D * D);
  for (let x = 0; x < D; x++) for (let z = 0; z < D; z++) samples[x * D + z] = (SEA + 0.05 * (z * side - 150)) / H;
  const raw = Array.from({ length: 256 }, (_, v) => v),
    water = raw.find((v) => isOutdoorWaterTile(v)),
    grass = raw.find((v) => !isOutdoorWaterTile(v));
  const tilemap = new Uint8Array(128 * 128);
  for (let row = 0; row < 128; row++) for (let col = 0; col < 128; col++) tilemap[row * 128 + col] = (row + 0.5) * 6.4 < 150 ? water : grass;
  return { samples, tilemap, roadLine: new Uint32Array(128 * 128) };
}

test('THE STAND AT A PIXEL\'S BUILD: the yard moved to the coast, its platform\'s lift and ground, its footprint kept from the trees and the harbour\'s berths, a lane from its gate stamped into the ground\'s lines (mutants: the keep unfiled, the ways unkept, the lane unstamped)', () => {
  const { samples, tilemap, roadLine } = pixelLand();
  const dfLocation = { mapTableData: { mapId: 4242 }, exterior: { exteriorData: { width: 2, height: 2 } } };
  const out = standPortsOnShore({ sites: [{ ...yard, x: 100, z: 150 }], dfLocation, locOrigin: [300, 0, 300], samples, tilemap, paths: null, roadLine, seaY: SEA });
  const [s] = out.sites;
  assert.ok(s.shore, 'moved to the coast');
  assert.ok(Number.isFinite(s.shore.lift) && s.shore.lift >= 0, 'its floor over the ground at its middle');
  assert.equal(s.shore.ground.edges.length, 4);
  const [x0, z0, x1, z1] = s.shore.rect;
  assert.ok(out.clear(300 + (x0 + x1) / 2, 300 + (z0 + z1) / 2), 'its trees kept off its middle');
  assert.ok(out.clear(300 + x0 - PORT_LANE.margin + 0.1, 300 + z0), 'and its margin');
  // past the margin, and past the quarter laid beside it, the trees stand
  assert.equal(out.clear(300 + x0 - PORT_LANE.margin - 30, 300 + z0), false);
  // its berths: the harbour's keep holds its platform (the footprint's corner at the location's origin)
  const keep = harbourKeep(dfLocation, { minX: 0, minZ: 0, maxX: 200, maxZ: 200 });
  assert.ok(keep && keep((x0 + x1) / 2, (z0 + z1) / 2), 'no ship lies on its platform');
  assert.equal(keep(x0 - 5, z0 - 5), false);
  // nor on its ways, out from its back over the water as far as a slipway runs
  const foot = placeFoot('shipyard'), onWays = (reach) => siteToLocation(s, (PORT_GATES.shipyard.ways[0] + PORT_GATES.shipyard.ways[1]) / 2, -foot.hz - reach);
  assert.ok(keep(...onWays(PORT_PLATFORM.slipMost - 1)), 'no quay lands on its ways');
  assert.equal(keep(...onWays(PORT_PLATFORM.slipMost + KEEP_SPARE + 2)), false, 'past them, the water is the harbour\'s');
  // its lane to the town: stamped into the lines where the town's blocks lie inland
  assert.ok(out.lanes >= 1, `${out.lanes} stretches`);
  assert.ok(roadLine.some((v) => v !== 0), 'the lines stamped');
  registerPortKeep(4242, []);
  assert.equal(harbourKeep(dfLocation, { minX: 0, minZ: 0, maxX: 200, maxZ: 200 }), null, 'unfiled, an unwalled town keeps none');
});

test('THE SHORE READ THE SAME ON EVERY ENGINE: no sine or cosine decides where a port place stands - the light\'s bearings are square roots, a sum and a quarter turn (mutants: the bearings by Math.sin and Math.cos)', async () => {
  const { readFileSync } = await import('node:fs');
  assert.doesNotMatch(readFileSync(new URL('../../src/world/portShore.js', import.meta.url), 'utf8'), /Math\.(sin|cos|tan|atan2|hypot)\(/);
});

test('THE LANE TO THE TOWN ENDS ON A STREET: each port lane runs on into the town\'s blocks to a street of its paving, round what its buildings hold through the one gap they leave, never stopping at the blocks\' edge on their grass; with no street in reach, as far as the blocks (mutants: the street unasked; a lone dirt tile a street; the buildings crossed; the blocks\' edge never tried)', () => {
  const { samples, tilemap, roadLine } = pixelLand();
  const land = tilemap[100 * 128];
  for (let i = 0; i < tilemap.length; i++) if (tilemap[i] === land) tilemap[i] = 2;   // the land Daggerfall's grass, record 2
  // the town's blocks are tiles 47 to 78 each way; a street of paving across them on row 55, and its buildings holding
  // rows 47 to 53 but for a gap at tiles 70 and 71
  const street = Array.from({ length: 32 }, (_, k) => 55 * 128 + 47 + k);
  for (const i of street) tilemap[i] = 46;
  tilemap[47 * 128 + 70] = 1;   // a lone tile of dirt in the gap, at the blocks' edge: no street
  const W = 128, ground = { width: W, height: W, blocked: new Uint8Array(W * W), road: new Uint8Array(W * W) };
  const cellOf = (metres) => Math.floor(metres / NAV_CELL), tileX = (col) => col * 6.4 - 300;
  for (let row = 0; row < cellOf(54 * 6.4 - 300); row++) for (let col = 0; col < W; col++) if (col < cellOf(tileX(70)) || col >= cellOf(tileX(72))) ground.blocked[row * W + col] = 1;
  const dfLocation = { mapTableData: { mapId: 4343 }, exterior: { exteriorData: { width: 2, height: 2 } } };
  const out = standPortsOnShore({ sites: [{ ...yard, x: 100, z: 150 }], ground, dfLocation, locOrigin: [300, 0, 300], samples, tilemap, paths: null, roadLine, seaY: SEA });
  assert.ok(out.ends.length >= 1, 'a lane laid');
  const built = (i) => { const col = cellOf((i % 128) * 6.4 + 3.2 - 300), row = cellOf(Math.floor(i / 128) * 6.4 + 3.2 - 300); return col >= 0 && row >= 0 && col < W && row < W && !!ground.blocked[row * W + col]; };
  for (const end of out.ends) {
    assert.equal(end.on, 'street', 'on to the street');
    assert.ok(street.includes(end.to), `its last tile the street's (${end.to % 128}, ${Math.floor(end.to / 128)})`);
    assert.ok(!end.tiles.some(built), 'never through what the buildings hold');
  }
  registerPortKeep(4343, []);
  // no street at all: as far as the town's blocks, as before
  const bare = pixelLand();
  for (let i = 0; i < bare.tilemap.length; i++) if (bare.tilemap[i] === land) bare.tilemap[i] = 2;
  const plain = standPortsOnShore({ sites: [{ ...yard, x: 100, z: 150 }], dfLocation: { ...dfLocation, mapTableData: { mapId: 4344 } }, locOrigin: [300, 0, 300], samples: bare.samples, tilemap: bare.tilemap, paths: null, roadLine: bare.roadLine, seaY: SEA });
  assert.ok(plain.ends.length >= 1 && plain.ends.every((end) => end.on === 'town'), 'to the blocks\' edge');
  registerPortKeep(4344, []);
});

test('THE HARBOUR QUARTER AT THE BUILD: a yard standing apart from its town takes its quarter - each building on its platform, its lamps, well, boats and paving as the host\'s places, each keyed once off the town; its buildings kept from the trees and the berths; none where the yard stands by its town (mutants: the quarter unlaid, the apart unread, the plaza\'s trees, the lane from the rim)', () => {
  const { samples, tilemap, roadLine } = pixelLand();
  const dfLocation = { mapTableData: { mapId: 4243 }, exterior: { exteriorData: { width: 2, height: 2 } } };
  const out = standPortsOnShore({ sites: [{ ...yard, x: 100, z: 150, regionIndex: 17, townName: 'Longham' }], dfLocation, locOrigin: [300, 0, 300], samples, tilemap, paths: null, roadLine, seaY: SEA });
  assert.ok(out.harbour?.length, 'a quarter');
  const keys = out.harbour.map((site) => site.key);
  assert.equal(new Set(keys).size, keys.length, 'each keyed once');
  assert.ok(keys.every((key) => key.startsWith('4243:harbour:')));
  const buildings = out.harbour.filter((site) => site.shore);
  assert.ok(buildings.length >= 8, `${buildings.length} buildings`);
  for (const b of buildings) {
    assert.equal(b.shore.ground.edges.length, 4, `${b.kind} on its platform`);
    assert.equal(b.townName, 'Longham');
    const [x0, z0, x1, z1] = b.shore.rect;
    assert.ok(out.clear(300 + (x0 + x1) / 2, 300 + (z0 + z1) / 2), `${b.kind}: its trees kept off`);
  }
  const kinds = new Set(out.harbour.map((site) => site.kind.replace(/\d+$/, '')));
  for (const kind of ['market', 'tavern', 'warehouse', 'chandlery', 'netshed', 'cottage', 'lamp', 'well', 'paving']) assert.ok(kinds.has(kind), `a ${kind}`);
  const paving = out.harbour.find((site) => site.kind === 'paving');
  assert.ok(paving.paving.indices.length > 0, 'its cobbles laid');
  // its plaza: the well at its heart, the trees kept off it to its margin, and the lane to the town leaving its rim
  const well = out.harbour.find((site) => site.kind === 'well'), r = HARBOUR.plaza.r;
  assert.deepEqual([well.x, well.z], [paving.x, paving.z], 'the well at the plaza\'s heart');
  assert.ok(out.clear(300 + paving.x, 300 + paving.z) && out.clear(300 + paving.x + r + PORT_LANE.margin - 0.1, 300 + paving.z), 'the plaza\'s trees kept off');
  assert.ok(out.townward && Math.abs(Math.hypot(out.townward[0] - paving.x, out.townward[1] - paving.z) - (r + PORT_LANE.margin + 1)) < 1e-9, 'its lane to the town begins past its rim');
  assert.ok(out.townward[1] > paving.z, 'toward the town, inland');
  assert.deepEqual(out.starts, [out.townward], 'the yard\'s one lane leaves from there');
  const keep = harbourKeep(dfLocation, { minX: 0, minZ: 0, maxX: 200, maxZ: 200 });
  assert.ok(keep(paving.x, paving.z), 'no ship lies on the plaza');
  const [bx0, bz0, bx1, bz1] = buildings[0].shore.rect;
  assert.ok(keep((bx0 + bx1) / 2, (bz0 + bz1) / 2), 'no ship lies on a house');
  registerPortKeep(4243, []);
  // the coast by the town: the yard at its edge, no quarter
  const near = pixelLand();
  for (let x = 0; x < HEIGHTMAP_DIMENSION; x++)
    for (let z = 0; z < HEIGHTMAP_DIMENSION; z++) near.samples[x * HEIGHTMAP_DIMENSION + z] = (SEA + 0.05 * ((z * 819.2) / (HEIGHTMAP_DIMENSION - 1) - 285)) / (MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE);
  const water = near.tilemap.find((_, i) => Math.floor(i / 128) === 0);
  for (let row = 0; row < 128; row++) for (let col = 0; col < 128; col++) if ((row + 0.5) * 6.4 < 285) near.tilemap[row * 128 + col] = water;
  const by = standPortsOnShore({ sites: [{ ...yard, x: 100, z: 150 }], dfLocation: { ...dfLocation, mapTableData: { mapId: 4244 } }, locOrigin: [300, 0, 300], ...near, paths: null, seaY: SEA });
  assert.ok(by.sites[0].shore, 'moved to the coast by the town');
  assert.equal(by.harbour, null, 'by its town: no quarter');
  registerPortKeep(4244, []);
});

test('THE PORT IN ITS PIXEL\'S SEASON: each place carries its pixel\'s season and its town\'s climate, carried by the pixel\'s live translation; the table swaps its roofs and its yards\' ground to the winter twin in winter, never in a desert, none in summer (mutants: the season unread, the desert unread)', () => {
  const site = { kind: 'lighthouse', key: '9:lighthouse', x: 5, z: 7 };
  const built = new Map([['1,2', { px: 1, py: 2, portSites: [site], locOrigin: [10, 0, 20], season: SEASON.Winter, townClimate: 300 }]]);
  const state = { pixelTranslation: (px, py, o) => ((o[0] = 100 * px), (o[1] = 0), (o[2] = 100 * py), o), compensation: [0, 7, 0] };
  const out = [];
  scenePortSites(built, state, out);
  assert.deepEqual(out.map((s) => [s.x, s.z, s.comp, s.season, s.climate]), [[115, 227, 7, SEASON.Winter, 300]]);
  const again = scenePortSites(built, state, out)[0];
  assert.equal(again, out[0], 'its scene record kept');
  assert.equal(again, site.scene);
  assert.deepEqual(scenePortSites(null, state, out), [], 'off the street, none');
  const winter = portTable(300, SEASON.Winter);
  assert.deepEqual([...winter.entries()].sort(), [PORT_REC.shingle, PORT_REC.slate, PORT_REC.thatch, PORT_REC.cobble, PORT_REC.sawdust, PORT_REC.greens].map((r) => [`${PORT_ARCHIVE}_${r}`, `${PORT_WINTER_ARCHIVE}_${r}`]).sort());
  assert.equal(portTable(300, SEASON.Winter), winter, 'one table a climate and season');
  assert.equal(portTable(0, SEASON.Winter), null, 'a desert: no snow');
  assert.equal(portTable(300, SEASON.Summer), null);
  assert.equal(portTable(null, SEASON.Winter), null, 'a place no pixel names');
  assert.ok(NAV_CELL > 0);
});

test('THE PORT DRAWN IN ITS SEASON: the host draws each place\'s model through its season\'s table - the winter twin\'s pictures in winter, its own in summer (mutants: the table undrawn)', () => {
  const draws = [];
  const renderer = {
    textures: new Map(), uploadTexture: () => {}, uploadEmissionTexture: () => {}, createMesh: (m) => ({ m }), destroyMesh: () => {},
    drawMesh: (mesh, matrix, table) => draws.push(table), createBillboardBatch: () => ({}), destroyBillboardBatch: () => {},
  };
  const site = { key: '9:lighthouse', kind: 'lighthouse', x: 0, z: 0, yaw: 0, comp: 0, race: 'Breton', name: 'L', keeper: { name: 'K', sex: 'male', variant: 0 }, season: SEASON.Winter, climate: 300 };
  const host = createPortHost({ renderer, collider: () => ({ addMesh: () => {}, removeBucket: () => {} }), now: () => 0, sites: () => [site], groundAt: () => 0 });
  host.frame();
  host.frame();
  host.draw(renderer);
  assert.equal(draws[0], portTable(300, SEASON.Winter), 'its model in winter\'s pictures');
  draws.length = 0;
  site.season = SEASON.Summer;
  host.draw(renderer);
  assert.equal(draws[0], null, 'its own in summer');
});

test('THE QUARTER IN THE HOST: its places walked after the port\'s; each building, lamp and the plaza\'s cobbles drawn in its season; its folk named for their harbour; its lamps and the tavern\'s lantern lit in the lanterns\' hours (mutants: the quarter unwalked, the paving undrawn, the harbour unlit)', () => {
  const quarterSite = { key: '9:harbour:tavern:1', kind: 'tavern', x: 4, z: 6 };
  const built = new Map([['1,2', { px: 1, py: 2, portSites: [{ kind: 'shipyard', key: '9:shipyard', x: 1, z: 1 }], harbourSites: [quarterSite], locOrigin: [0, 0, 0], season: SEASON.Winter, townClimate: 300 }]]);
  const state = { pixelTranslation: (px, py, o) => ((o[0] = 0), (o[1] = 0), (o[2] = 0), o), compensation: [0, 0, 0] };
  assert.deepEqual(scenePortSites(built, state, []).map((s) => s.key), ['9:shipyard', '9:harbour:tavern:1'], 'the port\'s places, then its quarter\'s');
  const draws = [];
  const renderer = {
    textures: new Map(), uploadTexture: () => {}, uploadEmissionTexture: () => {}, createMesh: (m) => ({ m }), destroyMesh: () => {},
    drawMesh: (mesh, matrix, table) => draws.push([mesh.m, table]), createBillboardBatch: () => ({}), destroyBillboardBatch: () => {},
  };
  const own = { comp: 0, yaw: 0, turn: 0, season: SEASON.Winter, climate: 300, townName: 'Longham', regionIndex: 17 };
  const plazaPaving = buildHarbourPaving({ plaza: { at: [0, 0], r: 3 }, focus: [0, 0], paths: [[0, 3, 0, 8]] }, () => 0, 0);
  const sites = [
    { ...own, key: '9:harbour:tavern:0', kind: 'tavern', x: 20, z: 0 },
    { ...own, key: '9:harbour:market:1', kind: 'market', x: -20, z: 0 },
    { ...own, key: '9:harbour:lamp:0', kind: 'lamp', x: 0, z: 10 },
    { ...own, key: '9:harbour:paving', kind: 'paving', x: 0, z: 0, paving: plazaPaving },
  ];
  let lit = false;
  const host = createPortHost({ renderer, collider: () => ({ addMesh: () => {}, removeBucket: () => {} }), now: () => 0, sites: () => sites, groundAt: () => 0, lit: () => lit });
  host.frame();
  host.frame();
  host.draw(renderer);
  const winter = portTable(300, SEASON.Winter);
  assert.ok(draws.some(([model, table]) => model === plazaPaving && table === winter), 'the plaza\'s cobbles in winter\'s pictures');
  assert.ok(draws.some(([model, table]) => model.subMeshes?.some((sm) => sm.textureRecord === PORT_REC.signTavern) && table === winter), 'the tavern in winter\'s');
  assert.equal(draws.length, 4, 'each place drawn once');
  assert.deepEqual(host.hoverName('port:9:harbour:market:1|fishmonger.0'), { title: harbourFolk('fishmonger')[0], subs: [harbourFolk('fishmonger')[1], 'Longham Harbour'], actions: [] });
  assert.deepEqual(host.lights(), [], 'by day, dark');
  lit = true;
  const lights = host.lights();
  assert.deepEqual(lights.map((l) => l.range), [HARBOUR_LAMP_RANGE, HARBOUR_LAMP_RANGE], 'the tavern\'s lantern and the lamp');
  assert.ok(lights.every((l) => l.y > 1.5), 'each at its glass');
});

/** The model's boxes of a picture: each sub-mesh's corners' extent, from its vertices. */
const extentOf = (model, rec, keep = () => true) => {
  let lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const sm of model.subMeshes) {
    if (sm.textureRecord !== rec) continue;
    for (let t = sm.startIndex; t < sm.startIndex + sm.primitiveCount * 3; t++) {
      const i = model.indices[t], p = [model.positions[i * 3], model.positions[i * 3 + 1], model.positions[i * 3 + 2]];
      if (!keep(p)) continue;
      lo = lo.map((v, k) => Math.min(v, p[k])); hi = hi.map((v, k) => Math.max(v, p[k]));
    }
  }
  return [lo, hi];
};

test('THE STAIR AND THE SEA FACE: a floor standing over the ground before its gate takes a stair of PORT_PLATFORM.step.rise steps down to it, none under the least; a sea face a metre high takes an iron ladder down to the ground and rings along it, clear of the ladder and the ways (mutants: the stair unbuilt, the ladder unbuilt, the rings in the ways)', () => {
  assert.equal(stairRun(0), 0);
  assert.equal(stairRun(-0.1), 0, 'under the least: none');
  assert.equal(stairRun(-1), 5 * PORT_PLATFORM.step.run);
  const site = { kind: 'lighthouse', x: 0, z: 0, yaw: 0 };
  // the ground a metre under the floor before the gate, two under it at the sea face
  const ground = platformGround(site, (x, z) => (z > 6 ? 9 : z < -6 ? 8 : 10), 10, 5);
  assert.equal(ground.gate, -1);
  assert.equal(ground.back, -2);
  const m = buildPortPlatform('lighthouse', ground), hz = PORT_FOOT.lighthouse.hz, gate = PORT_GATES.lighthouse;
  const [slo, shi] = extentOf(m, PORT_REC.stone, (p) => p[2] > hz + 0.2); // past the coping
  assert.ok(Math.abs(shi[2] - (hz + stairRun(-1))) < 1e-6, `its stair runs out ${shi[2] - hz}`);
  assert.ok(Math.abs(slo[0] - (gate.x - gate.width / 2)) < 1e-6 && Math.abs(shi[0] - (gate.x + gate.width / 2)) < 1e-6, 'the gate wide');
  assert.ok(Math.abs(shi[1] + 1 / 5) < 1e-6, 'its top step one rise under the floor');
  const [ilo, ihi] = extentOf(m, PORT_REC.iron);
  assert.ok(ilo[1] <= -2 && ihi[1] >= PORT_PLATFORM.ladder.over - 1e-6, 'the ladder from the ground to over the floor');
  assert.ok(ihi[2] < -hz && ilo[2] > -hz - 0.2, 'on the sea face');
  // level ground everywhere: no stair, no ladder, no ring
  const flat = buildPortPlatform('lighthouse', platformGround(site, () => 10, 10, 5));
  assert.deepEqual(extentOf(flat, PORT_REC.iron)[0], [Infinity, Infinity, Infinity]);
  // the yard's rings keep off its ways
  const yard = buildPortPlatform('shipyard', platformGround({ kind: 'shipyard', x: 0, z: 0, yaw: 0 }, (x, z) => (z < -7 ? 7 : 10), 10, 5));
  const ways = PORT_GATES.shipyard.ways;
  const ringsIn = extentOf(yard, PORT_REC.iron, (p) => p[2] < -PORT_FOOT.shipyard.hz - 0.05 && p[1] > PORT_PLATFORM.ring.y - 0.3 && p[0] > ways[0] && p[0] < ways[1]);
  assert.deepEqual(ringsIn[0], [Infinity, Infinity, Infinity], 'no ring in the ways');
});

test('THE KEEPER\'S WORK STANDS CLEAR: the davit off the parapet\'s sampled bearings and outside the walk; the basket, the fuel, the mast, the line and the block off the tower\'s foot, the casks, the butt, the keeper, the cottage and the gate\'s way (mutants: the davit on a merlon\'s bearing, the fuel in the cottage)', () => {
  const T = LIGHTHOUSE.tower, Gal = LIGHTHOUSE.gallery, C = LIGHTHOUSE.cottage;
  const [dx, dz] = KEEPER_WORK.davit, bearing = Math.atan2(dz - T.z, dx - T.x), step = (Math.PI * 2) / 16;
  const off = Math.abs(((bearing % step) + step) % step);
  assert.ok(off > step * 0.25 && off < step * 0.75, `the davit between bearings (${off})`);
  assert.ok(Math.hypot(dx - T.x, dz - T.z) - 0.1 > Gal.parapetR - 0.08, 'outside the walk');
  const foot = T.plinthR + 0.4;
  const spots = { basket: [...KEEPER_WORK.basket, 0.3], mast: [...KEEPER_WORK.mast, 0.12], block: [...KEEPER_WORK.block, 0.3] };
  const [fx0, fz0, fx1, fz1] = KEEPER_WORK.fuel;
  spots.fuel = [(fx0 + fx1) / 2, (fz0 + fz1) / 2, Math.hypot(fx1 - fx0, fz1 - fz0) / 2];
  const keeper = LIGHTHOUSE_POINTS.keeper;
  for (const [what, [x, z, r]] of Object.entries(spots)) {
    assert.ok(Math.hypot(x - T.x, z - T.z) - r > foot, `${what} off the tower's foot`);
    for (const [cx, cz] of OIL_CASKS) assert.ok(Math.hypot(x - cx, z - cz) > r + 0.32, `${what} off a cask`);
    assert.ok(Math.hypot(x - WATER_BUTT[0], z - WATER_BUTT[1]) > r + WATER_BUTT[2], `${what} off the butt`);
    assert.ok(Math.abs(x - keeper[0]) > r + 0.3 || Math.abs(z - keeper[2]) > r + 0.3, `${what} off the keeper`);
    assert.ok(x + r < C.x0 - 0.3 || x - r > C.x1 + 0.3 || z + r < C.z0 - 0.3 || z - r > C.z1 + 0.3, `${what} off the cottage and its eaves`);
    assert.ok(Math.abs(x) - r > LIGHTHOUSE.wall.gate || z + r < STEP_BOX[2], `${what} off the gate's way`);
  }
  const [lx0, lz0, lx1, lz1] = KEEPER_WORK.line;
  assert.ok(Math.abs(lx0) > LIGHTHOUSE.wall.gate + 0.5 && Math.abs(lx1) > LIGHTHOUSE.wall.gate + 0.5 && lz1 > lz0, 'the line off the gate\'s way');
});
