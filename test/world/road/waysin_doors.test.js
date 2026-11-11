// A temple's or a farm's road leads to its door (world/road/waysIn.js, world/placeDoors.js): at a place whose ground has
// no street, the roads that come to it lead on to the tile in front of its main building's door - round its houses,
// never across a flat or a model, never under the door, a road's in paving two tiles wide and a track's in dirt. The
// door is DFU's static door (GameObjectHelper.GetStaticDoors, DaggerfallStaticDoors.GetDoorPosition), read off the
// place's blocks. Pins mutation-checked (tools/mutants/waysindoors.json).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { layWaysIn, doorTiles, WAY_IN, WAY_DOOR } from '../../../src/world/road/waysIn.js';
import { placeMainDoors, MAIN_DOOR_PLACES } from '../../../src/world/placeDoors.js';
import { GATE_BLOCK } from '../../../src/world/road/gateRoads.js';
import { TILE } from '../../../src/world/road/roadPainter.js';
import { LOCATION_TYPES } from '../../../src/formats/mapsFile.js';
import { BUILDING_TYPES } from '../../../src/world/buildingNames.js';

const D = 128;
const read = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const STEPS = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];

/** A farm of grass at (50..69, 50..69), no street; its farmhouse at (54..59, 58..63) with its door on its south face,
 *  facing south; a road (or a track) from the east along rows 60 and 61 that stops at the farm's edge. */
function farm({ kind = 'road', doors = [{ x: 57, y: 58, normalX: 0, normalY: -1 }], east = true } = {}) {
  const tilemap = new Uint8Array(D * D), paths = new Uint8Array(D * D), blocked = new Uint8Array(D * D);
  for (let y = 50; y < 70; y++) for (let x = 50; x < 70; x++) tilemap[y * D + x] = TILE.grass;
  for (let y = 58; y < 64; y++) for (let x = 54; x < 60; x++) blocked[y * D + x] = GATE_BLOCK.hard;
  if (east) for (const y of kind === 'road' ? [60, 61] : [60]) for (let x = 70; x < D; x++) { tilemap[y * D + x] = kind === 'road' ? TILE.road : 0; paths[y * D + x] = 1; }
  return { tilemap, paths, blocked, rect: { xMin: 48, xMax: 71, yMin: 48, yMax: 71, doors }, corners: new Uint8Array(129 * 129).fill(TILE.grass) };
}
/** Whether the painted tiles join tile `from` to tile `to`. */
function linked(t, from, to) {
  const seen = new Set([from]), q = [from];
  while (q.length) {
    const i = q.shift(), x = i % D, y = (i - x) / D;
    if (i === to) return true;
    for (const [dx, dy] of STEPS) {
      const j = x + dx + (y + dy) * D;
      if (x + dx >= 0 && y + dy >= 0 && x + dx < D && y + dy < D && !seen.has(j) && t.paths[j]) { seen.add(j); q.push(j); }
    }
  }
  return false;
}
const FRONT = 57 * D + 57, UNDER = 58 * D + 57;

test('WAYS-IN DOORS a road that comes alone to a place with no street leads on to the tile in front of its door, round its house, in paving two tiles wide; a track in one dirt tile; never under the door (mutants: the spur unlaid, the front never the way\'s, the track short of the front, the kind, the house crossed)', () => {
  const t = farm();
  assert.equal(layWaysIn(t.tilemap, t.paths, t.blocked, t.rect, t.corners), 1, 'one way, to the door');
  assert.ok(t.paths[FRONT] && t.tilemap[FRONT] === TILE.road, 'the tile in front of the door is the road\'s');
  assert.ok(linked(t, 60 * D + 100, FRONT), 'the road runs on to it');
  for (let i = 0; i < D * D; i++) if (t.blocked[i] === GATE_BLOCK.hard) assert.equal(t.paths[i], 0, 'never through the house');
  const laid = [];
  for (let y = 50; y < 70; y++) for (let x = 50; x < 70; x++) if (t.paths[y * D + x]) laid.push(y * D + x);
  assert.ok(laid.every((i) => t.tilemap[i] === TILE.road), 'in paving');
  const wide = laid.filter((i) => [1, -1, D, -D].filter((step) => laid.includes(i + step)).length >= 2).length;
  assert.ok(wide > laid.length / 2, `two tiles wide (${laid.length} laid)`);
  const track = farm({ kind: 'track' });
  assert.equal(layWaysIn(track.tilemap, track.paths, track.blocked, track.rect, track.corners), 1);
  assert.ok(track.paths[FRONT] && track.tilemap[FRONT] === TILE.dirt, 'a track\'s to its door\'s front tile in dirt');
  assert.ok(linked(track, 60 * D + 100, FRONT));
  const dirt = [];
  for (let y = 50; y < 70; y++) for (let x = 50; x < 70; x++) if (track.paths[y * D + x]) dirt.push(track.tilemap[y * D + x]);
  assert.ok(dirt.length >= 10 && dirt.every((v) => v === TILE.dirt), 'one dirt tile wide');
  assert.ok(dirt.length < 20, `one tile wide (${dirt.length} laid)`);
  // the door's own tile open (the house's cells short of its face), and a road from the north whose way to the door
  // runs down beside it, its second lane on the door's side: the lane stops short of the tile under the door
  const open = farm({ doors: [{ x: 57.5, y: 60.6, normalX: 0, normalY: -1 }], east: false });
  open.blocked.fill(0);
  for (let y = 61; y < 64; y++) for (let x = 52; x < 58; x++) open.blocked[y * D + x] = GATE_BLOCK.hard;
  for (const x of [57, 58]) for (let y = 70; y < D; y++) { open.tilemap[y * D + x] = TILE.road; open.paths[y * D + x] = 1; }
  layWaysIn(open.tilemap, open.paths, open.blocked, open.rect, open.corners);
  assert.ok(open.paths[59 * D + 57] && open.paths[64 * D + 57], 'to the door\'s front tile, two tiles wide down its way');
  assert.equal(open.paths[60 * D + 57], 0, 'never under the door, the road\'s second lane neither (mutant: the tile under it paved)');
});

test('WAYS-IN DOORS never across a flat or a model: the way round it; a flat at the door (its steps, its lamp) passed to the open tile beyond it; a door with no open tile within WAY_DOOR.out leaves the place as it was (mutants: the flat crossed, the front on a flat, the front never past a flat\'s or a house\'s tile)', () => {
  // a fence of flats and crops across the yard between the road and the door, a gap at its north end: crossing it is
  // the shorter at a flat's cost, and the way goes round
  const t = farm();
  for (let y = 50; y < 67; y++) t.blocked[y * D + 64] = GATE_BLOCK.soft;
  layWaysIn(t.tilemap, t.paths, t.blocked, t.rect, t.corners);
  for (let i = 0; i < D * D; i++) if (t.blocked[i]) assert.equal(t.paths[i], 0, `never across a flat or a model (${i % D}, ${Math.floor(i / D)})`);
  assert.ok(t.paths[FRONT] && linked(t, 60 * D + 100, FRONT), 'round them to the door');
  // a flat on the tile in front of the door: the way to the open tile past it, never onto the flat
  const lamp = farm();
  lamp.blocked[FRONT] = GATE_BLOCK.soft;
  layWaysIn(lamp.tilemap, lamp.paths, lamp.blocked, lamp.rect, lamp.corners);
  assert.ok(lamp.paths[56 * D + 57] && !lamp.paths[FRONT], 'to the tile past the door\'s lamp');
  // flats and models all the way out: no front, the place's road as it was
  const shut = farm(), was = farm();
  for (let y = 54; y < 58; y++) shut.blocked[y * D + 57] = was.blocked[y * D + 57] = GATE_BLOCK.soft;
  for (const t of [shut, was]) for (const [x, y] of [[52, 52], [53, 52]]) t.tilemap[y * D + x] = TILE.dirt;   // and a patch of its yard's dirt, its road's end as before
  layWaysIn(shut.tilemap, shut.paths, shut.blocked, shut.rect, shut.corners);
  layWaysIn(was.tilemap, was.paths, was.blocked, { ...was.rect, doors: null }, was.corners);
  assert.deepEqual(shut.paths, was.paths, 'no front, no way to it');
  // a door deep in its house's lot (a big house's automap holds its own yard): its front past the lot, WAY_DOOR.out at
  // the most; a flat and then a house, or two flats, no front
  const plain = farm({ doors: null });
  layWaysIn(plain.tilemap, plain.paths, plain.blocked, plain.rect, plain.corners);
  const yard = farm({ doors: [{ x: 57, y: 61, normalX: 0, normalY: -1 }] });
  layWaysIn(yard.tilemap, yard.paths, yard.blocked, yard.rect, yard.corners);
  assert.ok(yard.paths[FRONT], `past its lot to the first open tile, ${61 - 57} tiles out`);
  const deep = farm({ doors: [{ x: 57, y: 63.5, normalX: 0, normalY: -1 }] });
  layWaysIn(deep.tilemap, deep.paths, deep.blocked, deep.rect, deep.corners);
  assert.deepEqual(deep.paths, plain.paths, `a front ${63.5 - 57} tiles out is past WAY_DOOR.out (${WAY_DOOR.out})`);
  const fenced = farm(), two = farm();
  fenced.blocked[FRONT] = GATE_BLOCK.soft;
  fenced.blocked[56 * D + 57] = GATE_BLOCK.hard;
  two.blocked[FRONT] = two.blocked[56 * D + 57] = GATE_BLOCK.soft;
  for (const t of [fenced, two]) layWaysIn(t.tilemap, t.paths, t.blocked, t.rect, t.corners);
  assert.deepEqual([fenced.paths, two.paths], [plain.paths, plain.paths], `a flat then a house, or more than WAY_DOOR.past (${WAY_DOOR.past}) flats: no front`);
  const eaves = farm({ doors: [{ x: 57, y: 59, normalX: 0, normalY: -1 }] });
  layWaysIn(eaves.tilemap, eaves.paths, eaves.blocked, eaves.rect, eaves.corners);
  assert.ok(eaves.paths[FRONT], 'past a house\'s tile in front of the door (its eaves) to the first open one');
});

test('WAYS-IN DOORS roads that pass through a place join through it as before, and a spur leads from them to its door; a place with a street keeps its street; a place no road comes to keeps none; a door already on a road lays nothing more (mutants: the street place led to its door, the joins dropped for the door, the yard\'s dirt dropped for the door, the door reached twice)', () => {
  const t = farm();
  for (const y of [52, 53]) for (let x = 0; x < 50; x++) { t.tilemap[y * D + x] = TILE.road; t.paths[y * D + x] = 1; }   // and a road from the west
  layWaysIn(t.tilemap, t.paths, t.blocked, t.rect, t.corners);
  assert.ok(linked(t, 60 * D + 100, 52 * D + 10), 'the two roads joined through the place');
  assert.ok(t.paths[FRONT] && linked(t, 52 * D + 10, FRONT), 'and on to its door');
  // a street of its own: the road runs to it, and the door is the street's to reach
  const street = farm();
  for (let y = 50; y < 70; y++) street.tilemap[y * D + 66] = TILE.road;
  layWaysIn(street.tilemap, street.paths, street.blocked, street.rect, street.corners);
  assert.ok(!street.paths[FRONT], 'a place with a street: no way to its door');
  assert.ok(Array.from({ length: 20 }, (_, k) => (50 + k) * D + 67).some((i) => street.paths[i]), 'its road on to its street');
  // a patch of dirt in its yard short of a street: the road runs on to it as it always has (no arm left short of the
  // place), and on to the door from the nearest road or way
  const patch = farm();
  for (const [x, y] of [[52, 52], [53, 52], [52, 53]]) patch.tilemap[y * D + x] = TILE.dirt;
  layWaysIn(patch.tilemap, patch.paths, patch.blocked, patch.rect, patch.corners);
  assert.ok([[52, 52], [53, 52], [52, 53]].some(([x, y]) => patch.paths[y * D + x]), 'the road on to its yard\'s dirt');
  assert.ok(patch.paths[FRONT] && linked(patch, 60 * D + 100, FRONT), 'and to its door');
  const none = farm({ east: false });
  assert.equal(layWaysIn(none.tilemap, none.paths, none.blocked, none.rect, none.corners), 0, 'no road comes, none laid');
  assert.ok(none.paths.every((v) => !v));
  // a piece of the road in its ground runs by a house's door already: nothing more laid, to its back door neither
  const by = farm({ doors: [{ x: 66, y: 59.5, normalX: 0, normalY: 1 }, { x: 66, y: 57, normalX: 0, normalY: -1 }] });
  for (const y of [60, 61]) for (let x = 62; x < 70; x++) { by.tilemap[y * D + x] = TILE.road; by.paths[y * D + x] = 1; }
  for (let y = 57; y < 60; y++) for (let x = 64; x < 68; x++) by.blocked[y * D + x] = GATE_BLOCK.hard;
  const before = Uint8Array.from(by.paths);
  assert.equal(layWaysIn(by.tilemap, by.paths, by.blocked, by.rect, by.corners), 0, 'its front the road\'s already');
  assert.deepEqual(by.paths, before);
  assert.equal(WAY_IN.door, 60, 'a door\'s way reaches as a way in does');
});

/** A location of one block (`records` its subrecords, each `[buildingType, yRotation, models]`), on fake files. */
function place(type, records) {
  const rmb = {
    subRecords: records.map(([, yRotation, models]) => ({ xPos: 2048, zPos: 1024, yRotation, exterior: { block3dObjectRecords: models } })),
    fldHeader: { buildingDataList: records.map(([buildingType]) => ({ buildingType })) },
  };
  const loc = { mapTableData: { locationType: type }, exterior: { exteriorData: { width: 1, height: 1, blockNames: ['FAKEAA00.RMB'] } } };
  const maps = { getRmbBlockName: () => 'FAKEAA00.RMB' }, blocks = { checkName: (n) => n, getBlockIndex: () => 0, getBlock: () => ({ rmbBlock: rmb }) };
  return { loc, maps, blocks };
}
/** A house's mesh: a door 2 m wide on its +z face, `half` m from its middle, facing +z; its footprint `side` square. */
const house = (half, side) => ({
  size: { x: side, y: 100, z: side },
  subMeshes: [
    { textureArchive: 2, textureRecord: 0, planes: [{ points: [{ x: 0, y: 0, z: 0 }, { x: 1, y: 0, z: 0 }, { x: 0, y: 1, z: 0 }] }] },
    { textureArchive: 374, textureRecord: 1, planes: [{ points: [{ x: -40, y: 0, z: half * 40 }, { x: -40, y: -120, z: half * 40 }, { x: 40, y: -120, z: half * 40 }] }] },
  ],
});
const model = (id, yRotation = 0, xPos = 0) => ({ modelIdNum: id, xPos, yPos: 0, zPos: 0, xRotation: 0, yRotation, zRotation: 0 });
/** A door where it is wanted, to a float's noise. */
const at = (door, want, why) => assert.ok(Object.keys(want).every((k) => Math.abs(door[k] - want[k]) < 1e-12), `${why}: ${JSON.stringify(door)}`);
const MESHES = new Map([[101, house(5, 400)], [102, house(3, 200)], [41600, house(1, 900)]]);
const meshOf = (id) => MESHES.get(id) ?? null;

test('WAYS-IN DOORS the main door: a temple\'s its temple\'s, a farm\'s its largest house\'s, each door at its middle and facing out as DFU\'s static door stands, turned with its model and its building (mutants: the own building unread, the largest unread, a turn unread, the normal reversed, the mill\'s door read)', () => {
  const { loc, maps, blocks } = place(LOCATION_TYPES.ReligionTemple, [[BUILDING_TYPES.House2, 0, [model(101)]], [BUILDING_TYPES.Temple, 0, [model(102)]]]);
  const [door] = placeMainDoors(loc, maps, blocks, meshOf);
  // the block's origin tile 56 (a 1 x 1 place's), its building 51.2 m east and 76.8 m north (RMBLayout: z 4096 less
  // its record's, 1024), the door 3 m out on its +z face
  at(door, { x: 56 + 51.2 / 6.4, y: 56 + (76.8 + 3) / 6.4, normalX: 0, normalY: 1 }, 'the temple\'s door, not the bigger house\'s');
  const farmPlace = place(LOCATION_TYPES.HomeFarms, [[BUILDING_TYPES.House2, 0, [model(102)]], [BUILDING_TYPES.House5, 0, [model(101)]], [BUILDING_TYPES.House2, 0, [model(41600)]]]);
  const [farmDoor] = placeMainDoors(farmPlace.loc, farmPlace.maps, farmPlace.blocks, meshOf);
  assert.equal(farmDoor.y, 56 + (76.8 + 5) / 6.4, 'the farm\'s largest house, a mill\'s door never read');
  // a quarter turn of the building (Daggerfall's 512 units): its door on the west, facing west - exactly
  const turned = place(LOCATION_TYPES.HomePoor, [[BUILDING_TYPES.House3, 512, [model(102, 0, 80)]]]);
  const [west] = placeMainDoors(turned.loc, turned.maps, turned.blocks, meshOf);
  at(west, { x: 56 + (51.2 - 3) / 6.4, y: 56 + (76.8 + 2) / 6.4, normalX: -1, normalY: 0 }, 'turned with its building, its model 2 m east of its middle turned too');
  // a model turned back a quarter, 2 m east of its building's middle, in a building turned a quarter: its own turn and
  // place first (its door 3 m east of it, facing east), then its building's (5 m north of the middle, facing north)
  const both = place(LOCATION_TYPES.HomePoor, [[BUILDING_TYPES.House3, 512, [model(102, -512, 80)]]]);
  at(placeMainDoors(both.loc, both.maps, both.blocks, meshOf)[0], { x: 56 + 51.2 / 6.4, y: 56 + (76.8 + 5) / 6.4, normalX: 0, normalY: 1 }, 'its model\'s own turn and place, then its building\'s');
  const city = place(LOCATION_TYPES.TownCity, [[BUILDING_TYPES.Temple, 0, [model(102)]]]);
  assert.equal(placeMainDoors(city.loc, city.maps, city.blocks, meshOf), null, 'a town\'s streets are its own ways');
  assert.equal(placeMainDoors({ ...loc, capital: {} }, maps, blocks, meshOf), null, 'no capital');
  assert.deepEqual([...MAIN_DOOR_PLACES.keys()].sort((a, b) => a - b), [LOCATION_TYPES.HomeFarms, LOCATION_TYPES.ReligionTemple, LOCATION_TYPES.Tavern, LOCATION_TYPES.HomeWealthy, LOCATION_TYPES.HomePoor].sort((a, b) => a - b));
  assert.doesNotMatch(read('src/world/placeDoors.js'), /Math\.(sin|cos|atan2|pow|hypot)\(/, 'a door decides tiles: exact arithmetic only');
});

test('WAYS-IN DOORS the wiring (by source): the build and the online ground hand the kernel each place\'s doors beside its houses, read off the archive the models are built from (mutants: the doors unhanded)', () => {
  assert.match(read('src/scenes/pixelBuild.js'), /if \(locationRect && !locationRect\.own\) locationRect\.doors = placeMainDoors\(groundLocation, maps, blocks, pipeline\.classicMeshOf\);/);
  assert.match(read('tools/lib/onlineGround.mjs'), /if \(rect && !rect\.own\) rect\.doors = placeMainDoors\(loc, maps, blocks, meshOf\);/);
  assert.match(read('src/scenes/dataPipeline.js'), /function classicMeshOf\(id\) \{\n\s+const i = arch\.getRecordIndex\(id\);\n\s+return i === -1 \? null : arch\.getMesh\(i\);/);
});

test('WAYS-IN DOORS with ARENA2: on the Bay\'s farms as the game builds them, a road that comes to a place with no street reaches the tile in front of its main door, never under it, round its houses; a road that comes to a Bay temple meets the yard its block paves; past the Bay, where the countryside\'s temples stand a yard of dirt, a road that comes to one meets it, never under its door', { skip: !process.env.ARENA2_PATH ? 'ARENA2_PATH not set - real-data validation skipped' : false, timeout: 900_000 }, async () => {
  const { loadOnlineGround } = await import('../../../tools/lib/onlineGround.mjs');
  const { longitudeLatitudeToMapPixel } = await import('../../../src/formats/mapsFile.js');
  const { townWayBlocks } = await import('../../../src/world/townGates.js');
  const g = await loadOnlineGround(process.env.ARENA2_PATH);
  const front = (door, blocked) => {
    const { under, front: j } = doorTiles(door, blocked);
    return j >= 0 ? { j, under } : null;
  };
  /** A place as built: whether a road comes to its ground with no street on it, whether its door is reached and whether
   *  a road runs under it; no road on a house. */
  const check = async (loc, px, py) => {
    const b = await g.ground(loc, px, py), blocked = townWayBlocks(loc, g.maps, g.blocks), doors = placeMainDoors(loc, g.maps, g.blocks, g.meshOf);
    if (!b.paths || !b.townGround || !doors) return { eligible: false };
    for (let i = 0; i < D * D; i++) assert.ok(!(blocked[i] === GATE_BLOCK.hard && b.paths[i]), `${loc.name}: a road on a house`);
    const town = (i) => !!b.townGround[i] && !b.paths[i], streetTile = (i) => town(i) && [46, 47, 55, 1].includes(b.tilemap[i] & 0x3f);
    const seen = new Uint8Array(D * D), big = new Uint8Array(D * D);
    let street = false;
    for (let s = 0; s < D * D; s++) {
      if (seen[s] || !streetTile(s)) continue;
      const q = [s];
      seen[s] = 1;
      for (let k = 0; k < q.length; k++) for (const [dx, dy] of STEPS) { const x = (q[k] % D) + dx, y = Math.floor(q[k] / D) + dy, j = x + y * D; if (x >= 0 && y >= 0 && x < D && y < D && !seen[j] && streetTile(j)) { seen[j] = 1; q.push(j); } }
      if (q.length >= WAY_IN.street) { street = true; for (const i of q) big[i] = 1; }
    }
    const roadIn = b.paths.some((v, i) => v && STEPS.some(([dx, dy]) => b.townGround[i + dx + dy * D]));
    const meets = b.paths.some((v, i) => v && STEPS.some(([dx, dy]) => big[i + dx + dy * D]));
    const fronts = doors.map((door) => front(door, blocked)).filter(Boolean);
    return { eligible: roadIn && !street, roadIn, street, meets, reached: fronts.some(({ j }) => !!b.paths[j]), under: fronts.some(({ under }) => !!b.paths[under]) };
  };
  // a farm's ground is grass, so its road leads on to its door; the game's own temple blocks pave their yard, a street,
  // so a road that comes to a temple meets that
  const named = [[LOCATION_TYPES.HomeFarms, 2, false], [LOCATION_TYPES.ReligionTemple, 2, true]];
  for (const [type, want, paved] of named) {
    let found = 0, tried = 0;
    for (let r = 0; r < g.maps.regionCount && found < want && tried < 400; r++) {
      if (!g.maps.getRegion(r)) continue;
      for (let l = 0; l < g.maps.getRegion(r).locationCount && found < want && tried < 400; l++) {
        const loc = g.maps.getLocation(r, l), t = loc?.mapTableData;
        if (t?.locationType !== type || !loc.exterior?.exteriorData) continue;
        const p = longitudeLatitudeToMapPixel(t.longitude, t.latitude);
        const at = g.locationAt(p.x, p.y);   // a fresh read each call: the same row, never the same object
        if (at?.regionIndex !== r || at?.locationIndex !== l) continue;
        const { eligible, roadIn, street, meets, reached, under } = await check(loc, p.x, p.y);
        if (paved ? !(roadIn && street) : !eligible) continue;
        tried++;
        assert.equal(under, false, `${loc.name}: never under its door`);
        if (paved ? meets : reached) found++;
      }
    }
    assert.equal(found, want, `type ${type}: ${found} of its places' doors reached in ${tried} tried`);
  }
  // past the Bay (TAMRIEL-WIDE): three temples the countryside's roll stands by Lake Rumare, their roads landed. The roll
  // gives each a yard of dirt, a street, so a road that comes to one meets it; none runs under a door
  const { growthRoadsKnown } = await import('../../../src/world/settlement/townGrowthJob.js');
  const qp = g.world.tamriel?.provinceQuestPlaces;
  for (const [px, py] of [[2078, 639], [2082, 651], [2085, 646]]) {
    for (const t0 = Date.now(); !growthRoadsKnown(px, py) && Date.now() - t0 < 300_000; ) {
      g.roadsHost.frame({ x: px, y: py });
      await new Promise((go) => setTimeout(go, 20));
    }
    const loc = qp?.standAt(px, py);
    assert.equal(loc?.mapTableData?.locationType, LOCATION_TYPES.ReligionTemple, `a temple at (${px}, ${py})`);
    const { roadIn, street, meets, reached, under } = await check(loc, px, py);
    assert.ok(roadIn, `${loc.name} (${px}, ${py}): a road comes to it`);
    assert.ok(!under, `${loc.name}: never under its door`);
    assert.ok(street ? meets : reached, `${loc.name}: ${street ? 'its road meets its street' : 'its door reached'}`);
  }
});
