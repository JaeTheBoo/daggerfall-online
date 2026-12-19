// Where a server's pixel stands on the staff's map: the frame's own conversion under the servers' fit, in the Bay
// and past it, and the land the map draws.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SERVERS_FIT, PICTURE, worldToPicture, pictureToWorld, bayRect, placeWords, landRings, borderRuns, mapNames } from '../../staff/app/worldFrame.js';
import { bayToPicture, tamrielFit, inBay, setTamrielFit, PIXELS_PER_PICTURE_UNIT } from '../../src/world/tamriel/tamrielFrame.js';
import { provinceByKey } from '../../src/world/tamriel/tamrielGeography.js';
import { worldPixelOk } from '../../src/net/wire.js';
import { landOfWoods, sketchLand, GAME_DB, GAME_STORE, LAND_FILE, SEA_BYTE_MOST } from '../../staff/app/bayLand.js';
import { BASE_HEIGHT_SCALE, SCALED_OCEAN_ELEVATION } from '../../src/world/terrain/terrainSampler.js';
import { readFileSync } from 'node:fs';

const near = (a, b, eps = 1e-9) => Math.abs(a - b) <= eps;

test('the page reads pixels under the fit the servers lay the lore land at: the frame\'s conversion, at a pixel\'s centre', () => {
  assert.deepEqual(tamrielFit(), { ox: SERVERS_FIT.px * SERVERS_FIT.ppu, oy: SERVERS_FIT.py * SERVERS_FIT.ppu, ppu: SERVERS_FIT.ppu });
  setTamrielFit(null);
  assert.ok(['ox', 'oy', 'ppu'].every((name) => near(tamrielFit()[name], { ox: SERVERS_FIT.px * SERVERS_FIT.ppu, oy: SERVERS_FIT.py * SERVERS_FIT.ppu, ppu: SERVERS_FIT.ppu }[name])), "the game's own fit");
  for (const [x, y] of [[0, 0], [207, 213], [999, 499], [-862, -400], [3000, 1200], [5000, -900]]) {
    const [px, py] = worldToPicture(x, y);
    const [fx, fy] = bayToPicture(x + 0.5, y + 0.5);
    assert.ok(near(px, fx) && near(py, fy), `${x},${y} goes through the frame`);
    assert.deepEqual(pictureToWorld(px, py), [x, y], `${x},${y} comes back`);
  }
  const [cx, cy] = worldToPicture(0, 0);
  assert.ok(near(cx, SERVERS_FIT.px + 0.5 / SERVERS_FIT.ppu) && near(cy, SERVERS_FIT.py + 0.5 / SERVERS_FIT.ppu));
});

test('the Bay stands inside the picture, and a pixel past it lands on the picture too', () => {
  const r = bayRect();
  assert.ok(near(r.x0, 65.125, 1e-6) && near(r.y0, 79.375, 1e-6));
  assert.ok(near(r.x1 - r.x0, 1000 / PIXELS_PER_PICTURE_UNIT) && near(r.y1 - r.y0, 500 / PIXELS_PER_PICTURE_UNIT));
  assert.ok(r.x0 > 0 && r.y0 > 0 && r.x1 < PICTURE.w && r.y1 < PICTURE.h);
  // a pixel of the wire's world past the Bay, the Imperial City's: off the Bay's own grid, on the picture
  const [x, y] = pictureToWorld(161, 139.3);
  assert.ok(worldPixelOk(x, y) && !inBay(x, y));
  const [px, py] = worldToPicture(x, y);
  assert.ok(px > r.x1 && px < PICTURE.w && py > 0 && py < PICTURE.h);
});

test('a place in words: the Bay, a province past it, a sea, or none', () => {
  assert.equal(placeWords(207, 213), 'Iliac Bay');
  assert.equal(placeWords(...pictureToWorld(161, 139.3)), provinceByKey('Imperial').name);
  assert.equal(placeWords(...pictureToWorld(169.5, 81)), 'Skyrim');   // Whiterun
  assert.match(placeWords(...pictureToWorld(10, 190)), /Ocean|Sea|Bay/);
  assert.equal(placeWords(null, null), 'No place');
});

test('the land the map draws: nine provinces of closed rings, their borders, and names that stay out of the Bay', () => {
  const land = landRings();
  assert.equal(land.length, 9);
  for (const p of land) {
    assert.ok(p.name && p.rings.length >= 1);
    for (const ring of p.rings) {
      assert.ok(ring.length >= 3);
      for (const [x, y] of ring) assert.ok(x >= 0 && x <= PICTURE.w && y >= 0 && y <= PICTURE.h, `${p.key} stays on the picture`);
    }
  }
  assert.ok(borderRuns().length >= 10 && borderRuns().every((run) => run.length >= 2));
  const names = mapNames();
  const r = bayRect();
  assert.ok(names.cities.length >= 20 && names.cities.some((c) => c.capital));
  for (const c of names.cities) assert.ok(c.at[0] < r.x0 || c.at[0] > r.x1 || c.at[1] < r.y0 || c.at[1] > r.y1, `${c.name} is not drawn over the Bay's own map`);
  assert.ok(names.seas.length >= 4);
});

test('the Bay\'s land: the sketch has land and sea, bytes that are no land file give none, and the names are the game\'s own', () => {
  const sketch = sketchLand();
  const land = sketch.land.reduce((a, v) => a + v, 0);
  assert.equal(sketch.real, false);
  assert.ok(land > sketch.land.length * 0.2 && land < sketch.land.length * 0.9);
  assert.equal(landOfWoods(null), null);
  assert.equal(landOfWoods(new Uint8Array(4096)), null);
  const source = readFileSync(new URL('../../src/scenes/dataSource.js', import.meta.url), 'utf8');
  assert.ok(source.includes(`const DB_NAME = '${GAME_DB}';`), 'the database the game keeps a player\'s files in');
  assert.ok(source.includes(`const STORE = '${GAME_STORE}';`), 'and its store');
  assert.match(LAND_FILE, /^[A-Z.]+$/, 'the store keys a file by its upper-case name');
  // sea is a height at or under the terrain's ocean line, in the file's own bytes
  assert.ok(SEA_BYTE_MOST * BASE_HEIGHT_SCALE <= SCALED_OCEAN_ELEVATION && (SEA_BYTE_MOST + 1) * BASE_HEIGHT_SCALE > SCALED_OCEAN_ELEVATION);
});

test('the Bay\'s land from the real file, where this machine has one', { skip: !process.env.ARENA2_PATH }, () => {
  const bay = landOfWoods(new Uint8Array(readFileSync(`${process.env.ARENA2_PATH}/WOODS.WLD`)));
  assert.ok(bay && bay.real && bay.w === 1000 && bay.h === 500);
  assert.equal(bay.land[213 * 1000 + 207], 1, 'the city of Daggerfall stands on land');
  assert.equal(bay.land[0], 0, 'the far north-west is sea');
});
