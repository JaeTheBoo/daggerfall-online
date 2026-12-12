// @ts-check
// The judge's land (game-server/src/landJudge.js): before the game's files are read it answers that it cannot read
// the land. Once they are, it reads the continent on a lattice, by region and climate. Its Motherlode sites stand on
// the mountains and deserts its own ground reading names, in three regions.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { readLand, LAND_STEP } from '../../game-server/src/landJudge.js';
import { GROUND_UNREAD, groundRequest } from '../../src/net/realm/groundLaw.js';
import { REGION_LAND_KIND, LODE_SITES_KIND, landRequest, lodeSitesRequest } from '../../src/net/realm/landLaw.js';
import { MOTHERLODE_CLIMATES, MOTHERLODES_A_DAY } from '../../src/net/motherlodeLaw.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ANTICLERE = 21;
/** A region of the test's own land, past the Bay. */
const EAST_REGION = 40;
/** A day the clock may ask. */
const DAY = 20_400;

/** The judge's answer to `request`, as the judge's door reads a body. @param {unknown} request */
const judged = (request) => judgeBody(new TextEncoder().encode(JSON.stringify(request)));
/** The land is read at every eighth pixel each way: the census of the land was measured at that step. */
const EVERY_EIGHTH = 8;
/** Whether `value` stands on the land's lattice. @param {number} value */
const onLattice = (value) => ((value % EVERY_EIGHTH) + EVERY_EIGHTH) % EVERY_EIGHTH === 0;

test('before the files are read the judge answers that it cannot read the land, and a malformed request is refused', () => {
  assert.deepEqual(judged(landRequest(ANTICLERE)), { status: 200, body: { ok: false, why: GROUND_UNREAD }, k: REGION_LAND_KIND, id: '-' });
  assert.deepEqual(judged(lodeSitesRequest(DAY)), { status: 200, body: { ok: false, why: GROUND_UNREAD }, k: LODE_SITES_KIND, id: '-' });
  assert.equal(judged({ k: REGION_LAND_KIND, region: -1 }).status, 400);
  assert.equal(judged({ k: LODE_SITES_KIND, day: 'today' }).status, 400);
  assert.equal(judged({ k: REGION_LAND_KIND, region: ANTICLERE, save: {} }).body.why, 'shape', 'a request that carries a save is no land request');
  assert.equal(judged({ k: LODE_SITES_KIND, day: DAY, save: {} }).body.why, 'shape');
});

test('the land is read on the lattice: each region\'s climates of land in rising order, the sea and pixels off the regions left out; its mountains and deserts by y, then x (mutants: the lattice; the sea; off the regions; the order; the lode climates unread)', () => {
  const { Ocean, Mountain, Woodlands, HauntedWoodlands } = CLIMATES;
  const reader = {
    climateAt: (/** @type {number} */ x, /** @type {number} */ y) => (y < 0 ? Ocean : x < 0 ? Mountain : y < 400 ? HauntedWoodlands : Woodlands),
    regionAt: (/** @type {number} */ x) => (x > 1000 ? null : x < 0 ? EAST_REGION : ANTICLERE),
  };
  const { climates, lodeGround } = readLand(reader);
  assert.deepEqual([...climates.keys()].sort((a, b) => a - b), [ANTICLERE, EAST_REGION], 'no region of null');
  assert.deepEqual(climates.get(ANTICLERE), [Woodlands, HauntedWoodlands], 'met haunted first, answered in rising order, with no sea');
  assert.deepEqual(climates.get(EAST_REGION), [Mountain]);
  assert.deepEqual([...lodeGround.keys()], [EAST_REGION], 'woods hold no Motherlode');
  const pixels = /** @type {Array<{ x: number, y: number, climate: number }>} */ (lodeGround.get(EAST_REGION));
  assert.ok(pixels.length > 1000);
  assert.ok(pixels.every(({ x, y, climate }) => onLattice(x) && onLattice(y) && x < 0 && y >= 0 && climate === Mountain));
  assert.ok(pixels.every((pixel, i) => i === 0 || pixels[i - 1].y < pixel.y || (pixels[i - 1].y === pixel.y && pixels[i - 1].x < pixel.x)), 'by y, then x');
});

test("once the files are read a region's land holds its pixels' climates, in the Bay and past it, and the day's sites stand on mountains or deserts the judge reads there, in three regions (mutants: the files unread; a site off its ground)", { skip }, async () => {
  await judgeSetup({ arena2: ARENA2 });
  const landOf = (/** @type {number} */ region) => judged(landRequest(region)).body;
  let bayFound = 0, pastFound = 0;
  for (let x = -2400; x < 3200; x += 37 * LAND_STEP) {
    for (let y = -1800; y < 2600; y += 23 * LAND_STEP) {
      const ground = judged(groundRequest(x, y)).body;
      if (!ground.ok || ground.region === null || ground.climate === CLIMATES.Ocean) continue;
      if (inBay(x, y)) bayFound++;
      else pastFound++;
      assert.ok(landOf(ground.region).climates.includes(ground.climate), `${x},${y}: region ${ground.region} holds climate ${ground.climate}`);
    }
  }
  assert.ok(bayFound > 5 && pastFound > 20, 'land sampled in the Bay and past it');
  assert.deepEqual(landOf(ANTICLERE), { ok: true, climates: [...new Set(landOf(ANTICLERE).climates)].sort((a, b) => a - b) });
  const { ok, sites } = judged(lodeSitesRequest(DAY)).body;
  assert.equal(ok, true);
  assert.equal(sites.length, MOTHERLODES_A_DAY);
  assert.deepEqual(sites.map((/** @type {{ k: number }} */ site) => site.k), [0, 1, 2]);
  assert.equal(new Set(sites.map((/** @type {{ region: number }} */ site) => site.region)).size, MOTHERLODES_A_DAY, 'three regions');
  for (const { x, y, climate, region } of sites) {
    assert.ok(MOTHERLODE_CLIMATES.includes(climate));
    const ground = judged(groundRequest(x, y)).body;
    assert.deepEqual([ground.climate, ground.region], [climate, region], `${x},${y} is the ground the judge reads`);
  }
  assert.deepEqual(judged(lodeSitesRequest(DAY)).body.sites, sites, 'the same day, the same sites');
  assert.notDeepEqual(judged(lodeSitesRequest(DAY + 1)).body.sites, sites, 'the next day its own');
});
