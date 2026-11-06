// A port's places at the water (world/portShore.js), their platforms (world/portPlatform.js), the stand at a pixel's
// build (scenes/portShoreStand.js), the harbour's keep of them (systems/naval/harbourKeep.js), and the port's pictures
// in their pixel's season (scenes/portHost.js scenePortSites, portTable).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PORT_SHORE, shorePortSites, standsAtSea } from '../../src/world/portShore.js';
import { PLATFORM, platformGround, buildPortPlatform } from '../../src/world/portPlatform.js';
import { PORT_FOOT, siteToLocation } from '../../src/world/portSites.js';
import { standPortsOnShore, PORT_LANE } from '../../src/scenes/portShoreStand.js';
import { harbourKeep, registerPortKeep } from '../../src/systems/naval/harbourKeep.js';
import { scenePortSites, portTable, createPortHost } from '../../src/scenes/portHost.js';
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
  // held everywhere: nowhere to go - it stays where it was
  const [c] = shorePortSites([yard], beach({ town: [-200, -200, 400, 400], held: () => true }));
  assert.equal(c.shore, undefined);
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

test('THE PLATFORM NEVER STANDS TALL: a steep coast by the town is passed over for a gentler shelf farther off - no floor more than PORT_SHORE.rise over the lowest ground under it (mutants: the rise unread)', () => {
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

test('THE PLATFORM: flush with level ground it is its floor alone; over falling ground its walls run down to the ground and a foot under it, a coping where they stand high; the yard\'s ways run down from its back under the sea (mutants: the foot unread, the ways short of the water)', () => {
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
  assert.ok(Math.abs(lowest - (-2 - PLATFORM.foot)) < 1e-6, `its wall's foot under the ground: ${lowest}`);
  const recs = new Set(walled.subMeshes.map((s) => s.textureRecord));
  assert.ok(recs.has(PORT_REC.seaStone) && recs.has(PORT_REC.stone), 'its sea wall and its coping');
  // the yard over a beach: its ways down from its back into the sea
  const yardSite = { kind: 'shipyard', x: 0, z: 0, yaw: 0 };
  const g = platformGround(yardSite, (x, z) => 10 + 0.1 * (z + PORT_FOOT.shipyard.hz), 10.2, 9);
  const ways = buildPortPlatform('shipyard', g);
  let low = Infinity;
  for (let i = 1; i < ways.positions.length; i += 3) low = Math.min(low, ways.positions[i]);
  assert.ok(low <= g.sea - PLATFORM.slipFoot - PLATFORM.rail.h + 1e-6, `the ways' foot under the sea: ${low}`);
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

test('THE STAND AT A PIXEL\'S BUILD: the yard moved to the coast, its platform\'s lift and ground, its footprint kept from the trees and the harbour\'s berths, a lane from its gate stamped into the ground\'s lines (mutants: the keep unfiled, the lane unstamped)', () => {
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
  assert.equal(out.clear(300 + x0 - PORT_LANE.margin - 1, 300 + z0), false);
  // its berths: the harbour's keep holds its platform (the footprint's corner at the location's origin)
  const keep = harbourKeep(dfLocation, { minX: 0, minZ: 0, maxX: 200, maxZ: 200 });
  assert.ok(keep && keep((x0 + x1) / 2, (z0 + z1) / 2), 'no ship lies on its platform');
  assert.equal(keep(x0 - 5, z0 - 5), false);
  // its lane to the town: stamped into the lines where the town's blocks lie inland
  assert.ok(out.lanes >= 1, `${out.lanes} stretches`);
  assert.ok(roadLine.some((v) => v !== 0), 'the lines stamped');
  registerPortKeep(4242, []);
  assert.equal(harbourKeep(dfLocation, { minX: 0, minZ: 0, maxX: 200, maxZ: 200 }), null, 'unfiled, an unwalled town keeps none');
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
  assert.deepEqual([...winter.entries()].sort(), [PORT_REC.shingle, PORT_REC.slate, PORT_REC.cobble, PORT_REC.sawdust, PORT_REC.greens].map((r) => [`${PORT_ARCHIVE}_${r}`, `${PORT_WINTER_ARCHIVE}_${r}`]).sort());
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
