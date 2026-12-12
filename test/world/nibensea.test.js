// NIBEN-SEA: the Imperial City's Waterfront cut through to its lake's arm at the Bay's scale, its harbour a port of the
// sea named for the city, its packets' reach its own and their way off the canal. Pinned on synthetic traces.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { setTamrielTrace, waterfrontCanal, canalAt, provinceKeyAt, provinceKeyBeyondBay, IMPERIAL_ID } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit, bayToPicture } from '../../src/world/tamriel/tamrielFrame.js';
import { WATERFRONT_CANAL, CITIES } from '../../src/world/tamriel/tamrielGeography.js';
import { IMPERIAL_SPAN } from '../../src/world/imperialCity.js';
import { CAPITALS, capitalHarbourSlice, capitalCanalOpen, capitalCentre, capitalCentrePixel } from '../../src/world/tamrielCapitals.js';
import { tamrielHeightByte, tamrielClimateAt, dropGroundCache } from '../../src/world/tamriel/tamrielGround.js';
import { laneNetwork } from '../../src/systems/naval/seaLanes.js';
import { beyondLaneWay, beyondPathPx, BEYOND_LANE_MAX_PX, BEYOND_LANE_PATH_PX } from '../../src/scenes/naval/worldLanes.js';
import { beyondPorts, CANAL_PORT_REACH_PX } from '../../src/world/worldWide/worldPorts.js';
import { createWorldPlaces } from '../../src/world/worldWide/worldPlaces.js';
import { CLIMATES, LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { NATIVE_PIXEL } from '../../src/systems/seaRaiders.js';

// a synthetic fit: the Imperial City (161, 139.3) on the pixel (2069, 658), the picture's row 141 from Bay row 682
const FIT = { ox: 1059.8125, oy: 2049.875, ppu: 19.375 };
afterEach(() => { setTamrielTrace(null); setTamrielFit(null); dropGroundCache(); });

/** A 320 x 200 trace, every pixel the Imperial Province's land but where `sea(x, y)` says water. */
function picture(sea) {
  const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) if (!sea(x, y)) { land[y * w + x] = 1; province[y * w + x] = IMPERIAL_ID; }
  return { w, h, land, province };
}

/** The synthetic fit over a picture whose water is every row from `row` down. */
function lakeBelow(row) {
  setTamrielTrace(picture((x, y) => y >= row));
  setTamrielFit(FIT);
}

test('NIBEN-SEA THE WATERFRONT CANAL: from the row past the Imperial City\'s span to the last before the trace\'s water, its middle column and one either side; null where the water meets the city\'s edge, where none is within reach, where its span is not all its province\'s land, and with no trace (mutants: the span unread; the reach unbounded; the edge\'s own water a canal)', () => {
  assert.equal(WATERFRONT_CANAL.span, IMPERIAL_SPAN, 'the city\'s own span');
  assert.equal(WATERFRONT_CANAL.city, CITIES.find((c) => c.name === 'Imperial City'), 'the Imperial City\'s');
  lakeBelow(141);   // the city at (2069, 658), its span to row 670, the picture's row 141 from Bay row 682
  const c = waterfrontCanal();
  assert.deepEqual([c?.x0, c?.x1, c?.y0, c?.y1], [2068, 2070, 671, 681]);
  for (let y = 669; y <= 683; y++) for (let x = 2066; x <= 2072; x++) {
    const inside = x >= 2068 && x <= 2070 && y >= 671 && y <= 681;
    assert.equal(canalAt(x, y), inside, `(${x}, ${y})`);
    if (y < 682) assert.equal(provinceKeyBeyondBay(x, y), inside ? null : 'Imperial', `(${x}, ${y}) the province's but on the canal`);
  }
  assert.equal(provinceKeyAt(...bayToPicture(2069.5, 676.5)), null, 'the picture point on it the sea');
  assert.equal(provinceKeyAt(...bayToPicture(2071.5, 676.5)), 'Imperial', 'the bank beside it the land\'s');
  // the ground and the climate: the sea's
  assert.equal(tamrielHeightByte(2069, 676), 0);
  assert.equal(tamrielClimateAt(2069, 676), CLIMATES.Ocean);
  assert.ok(tamrielHeightByte(2071, 676) > 0);
  lakeBelow(140);   // the picture's row 140 under the city's span: its span is not all land
  assert.equal(waterfrontCanal(), null, 'no city to cut it to');
  // sixty-three Bay pixels a picture pixel: the city's span ends on the picture's row 140's top edge - the water there at
  // its edge, nothing to cut
  setTamrielTrace(picture((x, y) => y >= 140));
  setTamrielFit({ ox: 0, oy: 0, ppu: 63 });
  assert.equal(waterfrontCanal(), null, 'the water at its edge: nothing to cut');
  // twenty-two: the span's next row in the picture's row 140, the water from row 141 - the canal the rows between
  setTamrielTrace(picture((x, y) => y >= 141));
  setTamrielFit({ ox: 0, oy: 0, ppu: 22 });
  const d = waterfrontCanal();
  assert.deepEqual([d?.x0, d?.x1, d?.y0, d?.y1], [3552, 3554, 3088, 3101], 'the canal the fourteen rows under the span');
  setTamrielTrace(picture((x, y) => y >= 141 || (x === 161 && y === 139)));   // the city's own pixel water, the row under it land
  assert.equal(waterfrontCanal(), null, 'its span water: no city, no canal under it');
  lakeBelow(142);   // the water past the reach (picture row 142 from Bay row 701)
  assert.equal(waterfrontCanal(), null, `none within ${WATERFRONT_CANAL.reach}`);
  setTamrielTrace(null);
  assert.equal(waterfrontCanal(), null, 'no trace, no canal');
});

test('NIBEN-SEA THE CITY\'S HARBOUR: the Imperial City\'s port on the middle line below the city (RUMARE-WATER: the Waterfront\'s own slice) - open where its canal meets it; every other capital\'s its centre, as before (mutants: the harbour the centre; the canal unasked)', () => {
  const ic = CAPITALS.findIndex((c) => c.key === 'imperial-city');
  const n = IMPERIAL_SPAN, r = (n - 1) / 2;
  // PIN MOVED (RUMARE-WATER, test/world/rumarewater.test.js): the Waterfront's own slice, row 22 - its quay and its piers'
  // ends - where it was the bottom row's middle, on the far shore
  assert.equal(capitalHarbourSlice(CAPITALS[ic]), 22 * n + r, 'the Waterfront\'s slice on the middle line');
  for (const cap of CAPITALS.filter((c) => c.key !== 'imperial-city')) assert.equal(capitalHarbourSlice(cap), capitalCentre(cap), cap.name);
  lakeBelow(141);
  assert.deepEqual(capitalCentrePixel(ic), { px: 2069, py: 658 });
  assert.equal(capitalCanalOpen(ic), true);
  for (const k of CAPITALS.keys()) if (k !== ic) assert.equal(capitalCanalOpen(k), false, CAPITALS[k].name);
  lakeBelow(142);
  assert.equal(capitalCanalOpen(ic), false, 'no canal, no harbour of the sea');
});

test('NIBEN-SEA THE PORT: a capital\'s harbour named for its capital and running its packets CANAL_PORT_REACH_PX; a town\'s port its own name and the lanes\' reach (mutants: the name the slice\'s; the reach unset)', () => {
  lakeBelow(141);
  const places = createWorldPlaces();
  places.register('t', [
    { mapId: 1, name: 'Lake Rumare', px: 2069, py: 670, type: LOCATION_TYPES.TownCity, port: true },
    { mapId: 2, name: 'Some Town', px: 2100, py: 681, type: LOCATION_TYPES.TownCity, port: true },
  ]);
  const ports = beyondPorts(places, (x, y) => canalAt(x, y) || y >= 682);
  assert.deepEqual(ports.map((p) => [p.name, p.reach ?? null]), [['Imperial City', CANAL_PORT_REACH_PX], ['Some Town', null]]);
  assert.ok(CANAL_PORT_REACH_PX > BEYOND_LANE_MAX_PX);
});

test('NIBEN-SEA THE LANES: a port\'s own reach links it past the lanes\' (each pair once); a way runs twice the farther reach of its two ends (mutants: the reach unread; the way\'s cap the lanes\')', () => {
  const open = () => true;
  const ports = [{ id: 1, px: 0, py: 0, reach: 1200 }, { id: 2, px: 900, py: 0 }, { id: 3, px: 1000, py: 0 }];
  assert.deepEqual(laneNetwork(ports, open, 400).map((l) => l.key), ['1-2', '1-3', '2-3']);
  assert.deepEqual(laneNetwork(ports.map(({ reach, ...p }) => p), open, 400).map((l) => l.key), ['2-3'], 'none past the lanes\' reach');
  assert.equal(beyondPathPx({ a: {}, b: {} }), BEYOND_LANE_PATH_PX);
  assert.equal(beyondPathPx({ a: { reach: 1200 }, b: {} }), 2400);
});

test('NIBEN-SEA A WAY OFF THE CANAL: a roadstead on the canal (land on the picture) puts out from the picture\'s sea beside it, the leg to it held by the world\'s water; none where that leg is land (mutants: the roadstead held to the picture; the leg unasked)', () => {
  lakeBelow(141);
  const sea = (x, y) => canalAt(x, y) || y >= 682;
  const native = (x, y) => sea(Math.floor(x / NATIVE_PIXEL), 499 - Math.floor(y / NATIVE_PIXEL));
  const lane = { a: { road: { x: 2069, y: 672 } }, b: { road: { x: 2069, y: 770 } } };
  const way = beyondLaneWay(lane, native);
  assert.ok(way, 'a way');
  const first = way.pts[0];
  assert.deepEqual([Math.round(first.x / NATIVE_PIXEL * 2) / 2, Math.round((500 - first.z / NATIVE_PIXEL) * 2) / 2], [2069.5, 672.5], 'from the roadstead itself');
  assert.equal(beyondLaneWay(lane, (x, y) => native(x, y) && !canalAt(Math.floor(x / NATIVE_PIXEL), 499 - Math.floor(y / NATIVE_PIXEL))), null, 'the canal dry: no way');
  assert.equal(beyondLaneWay({ a: { road: { x: 2080, y: 672 } }, b: lane.b }, native), null, 'a roadstead off both');
});
