// @ts-check
// The Gathering tab's world map: which tables it lists (the version in force, read or asked for, or the edit), a
// region's rare ores and woods and its own herbs as its tables list them, the region a map point stands in on the Bay
// and past it, and a region lit on the map; a region's climates, the common draws on them and the herbs a patch draws
// there as the game does, from saved tables or the edit (staff/app/gatherMapModel.js, regionMap.js, bayLand.js
// bayRegions and bayRegionClimates).
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';

import {
  inForceSource, inForceWords, savedResourcesIn, draftResourcesIn, regionTableRows, regionClimatesOf, commonTableRows, commonDrawsByClimate, regionHerbDraws,
} from '../../staff/app/gatherMapModel.js';
import { draftOf, draftCommon, resourceChoices, shareWords, materialNameOf } from '../../staff/app/gatherTablesModel.js';
import { herbTableAt } from '../../src/net/nodeLaw.js';
import { commonShares } from '../../src/net/commonDraws.js';
import { worldRegionAt, bayRegionGrid, provinceRegionGrid, regionLightGrid, regionLightPicture, regionLabel } from '../../staff/app/regionMap.js';
import { bayRegions, bayRegionClimates, NO_REGION } from '../../staff/app/bayLand.js';
import { pictureToWorld, bayRect, landRings } from '../../staff/app/worldFrame.js';
import { gatherChoices, provinceClimates } from '../../server-account/src/staffGatherTables.js';
import { REGIONAL_DEFAULTS, REGIONAL_TIER_CHANCE, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { CLIMATES, BAY_REGION_COUNT, regionOfTheatre, CYRODIIL_REGION } from '../../src/formats/mapsTables.js';
import { PakFile, PAK_WIDTH, PAK_HEIGHT } from '../../src/formats/pakFile.js';
import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { provinceByKey } from '../../src/world/tamriel/tamrielGeography.js';
import { THEATRE_KEYS, theatreAt } from '../../src/world/worldWide/worldGrid.js';
import { PICTURE_W, PICTURE_H } from '../../src/world/tamriel/tamrielFrame.js';
import { oreAt, woodAt, herbAt, asSaved } from '../regionalTables.mjs';

afterEach(() => setTamrielTrace(null));

const WAYREST = 23;
const MORROWIND = 65;
const MOUNTAIN = CLIMATES.Mountain;
const WOODLANDS = CLIMATES.Woodlands;
const CHOICES = resourceChoices(gatherChoices());
/** A common draw's name, from the service's choices. @param {{ material?: string, herb?: number }} draw */
const drawName = (draw) =>
  draw.herb === undefined ? materialNameOf(gatherChoices(), String(draw.material)) : (gatherChoices().herbs.find((choice) => choice.herb === draw.herb)?.name ?? '');
/** Tables where Morrowind holds two ores, a wood and a herb, and Wayrest one ore, beside the code's own common tables. */
const TABLES = Object.freeze({
  surveyor: 2,
  common: asSaved(REGIONAL_DEFAULTS.common),
  regions: [
    { region: WAYREST, resources: [oreAt('ore:mithril', REGIONAL_TIER_CHANCE[5], [MOUNTAIN])] },
    {
      region: MORROWIND,
      resources: [
        oreAt('ore:mithril', 0.0125, [MOUNTAIN]),
        herbAt(22, 2, 1 / 3, [WOODLANDS]),
        oreAt('ore:ebony', REGIONAL_TIER_CHANCE[6], [MOUNTAIN, WOODLANDS]),
        woodAt('log:teak', 0, []),
      ],
    },
  ],
});
/** A province's world pixel: its label's point on the authored shape. @param {string} key */
const pixelOfProvince = (key) => {
  const [x, y] = /** @type {any} */ (provinceByKey(key)).label;
  return pictureToWorld(x, y);
};

test("the tables the map lists in force: the code's own, the newest when it is the one in force, else the version to ask for", () => {
  const latest = { v: 3, tables: TABLES };
  assert.deepEqual(inForceSource({ inForce: null, latest, defaults: REGIONAL_DEFAULTS }), { tables: REGIONAL_DEFAULTS });
  assert.deepEqual(inForceSource({ inForce: 3, latest, defaults: REGIONAL_DEFAULTS }), { tables: TABLES });
  assert.deepEqual(inForceSource({ inForce: 2, latest, defaults: REGIONAL_DEFAULTS }), { version: 2 }, 'the newest waits: ask for the one in force');
  assert.deepEqual(inForceSource({ inForce: 2, latest: null, defaults: REGIONAL_DEFAULTS }), { version: 2 });
  assert.equal(inForceWords(null), "In force: the code's own tables");
  assert.equal(inForceWords(2), 'In force: version 2');
});

test("a region's resources from saved tables or from the edit as it stands, each edit chance and herb's weight as its field reads", () => {
  assert.equal(savedResourcesIn(TABLES, MORROWIND).length, 4);
  assert.deepEqual(savedResourcesIn(TABLES, 0), [], 'a region that holds nothing');
  const draft = draftOf(TABLES);
  const morrowind = draft.regions.find((home) => home.region === MORROWIND);
  morrowind.resources[0].chance = '3';
  morrowind.resources[1].weight = 'x';
  const read = draftResourcesIn(draft, MORROWIND);
  assert.deepEqual(read.map((resource) => (resource.kind === 'herb' ? resource.weight : resource.chance)), [0.03, null, REGIONAL_TIER_CHANCE[6], 0]);
  assert.equal(read[1].weight, null, 'no weight yet');
  assert.equal(draftResourcesIn(draft, MORROWIND)[3].chance, 0, 'a new edit holds 0');
  read[2].climates.push(CLIMATES.Swamp);
  assert.ok(!morrowind.resources[2].climates.includes(CLIMATES.Swamp), 'the edit keeps its own climate lists');
  assert.equal(draftResourcesIn(draftOf(TABLES), MORROWIND)[1].weight, 1 / 3, 'a third kept exact');
  assert.deepEqual(draftResourcesIn(draft, 0), []);
});

test("a region's tables: one a kind, highest tier first as a node draws them, each with its chance or a herb's rarity and weight, climates and main source", () => {
  const kinds = regionTableRows(savedResourcesIn(TABLES, MORROWIND), { choices: CHOICES, mainChances: REGIONAL_TIER_CHANCE });
  assert.deepEqual(kinds.map((kind) => [kind.kind, kind.name, kind.rows.length]), [['vein', 'Ore', 2], ['tree', 'Tree', 1], ['herb', 'Herb', 1]]);
  assert.deepEqual(kinds[0].rows, [
    { kind: 'vein', name: 'Ebony Ore', tier: 6, chance: '2.5% (1 in 40)', climates: 'Mountain, Woodlands', mainSource: true },
    { kind: 'vein', name: 'Mithril Ore', tier: 5, chance: '1.25% (1 in 80)', climates: 'Mountain', mainSource: false },
  ]);
  assert.deepEqual(kinds[1].rows[0], { kind: 'tree', name: CHOICES.find((choice) => choice.key === 'log:teak')?.name, tier: CHOICES.find((choice) => choice.key === 'log:teak')?.tier, chance: 'never', climates: 'no climate', mainSource: false });
  assert.deepEqual(kinds[2].rows[0], { kind: 'herb', name: 'White Rose', tier: 2, rarity: 'Uncommon', weight: 'x0.333', climates: 'Woodlands', mainSource: false });
  const herbs = regionTableRows([herbAt(22, 2, 1, []), herbAt(786, 5, null, []), herbAt(9999, 1, 1, [])], { choices: CHOICES, mainChances: REGIONAL_TIER_CHANCE })[2].rows;
  assert.deepEqual(herbs.map((row) => [row.name, row.rarity, row.weight]), [['Hist Sap', 'Fabled', 'Not a number yet'], ['White Rose', 'Uncommon', 'x1'], ['Plant 9999', 'Common', 'x1']], 'rarest first');
  const wayrest = regionTableRows(savedResourcesIn(TABLES, WAYREST), { choices: CHOICES, mainChances: REGIONAL_TIER_CHANCE });
  assert.deepEqual(wayrest.map((kind) => kind.rows.length), [1, 0, 0], 'a kind it lacks is an empty table');
  assert.equal(wayrest[0].rows[0].mainSource, true, "Mithril at its tier's full chance");
  const typed = regionTableRows([{ kind: 'vein', material: 'ore:ebony', chance: null, climates: [] }], { choices: CHOICES, mainChances: REGIONAL_TIER_CHANCE });
  assert.equal(typed[0].rows[0].chance, 'Not a percent yet');
  const unnamed = regionTableRows([{ kind: 'vein', material: 'ore:unknown', chance: 0.1, climates: [] }], { choices: CHOICES, mainChances: REGIONAL_TIER_CHANCE });
  assert.deepEqual([unnamed[0].rows[0].name, unnamed[0].rows[0].tier], ['ore:unknown', null], 'a material the choices lack is named by its key');
  const sameTier = regionTableRows([oreAt('ore:moonstone', 0.1, []), oreAt('metal:platinum', 0.1, [])], { choices: CHOICES, mainChances: REGIONAL_TIER_CHANCE });
  const tiers = sameTier[0].rows.map((row) => row.tier);
  assert.ok(tiers[0] >= tiers[1], 'highest tier first');
});

test('the region a map point stands in: the Bay\'s own grid on the Bay, the province\'s region past it, none at sea', () => {
  const width = 1000;
  const regionOf = new Uint8Array(width * 500).fill(NO_REGION);
  regionOf[200 * width + 300] = WAYREST;
  const bay = { w: width, regionOf };
  assert.equal(worldRegionAt(300, 200, bay), WAYREST);
  assert.equal(worldRegionAt(301, 200, bay), -1, 'the Bay\'s sea');
  assert.equal(worldRegionAt(300, 200, null), -1, 'the Bay with no data read');
  const theatreOf = (/** @type {string} */ key) => THEATRE_KEYS.indexOf(key);
  const [morrowindX, morrowindY] = pixelOfProvince('Morrowind');
  assert.equal(worldRegionAt(morrowindX, morrowindY, bay), regionOfTheatre(theatreOf('Morrowind')));
  assert.equal(worldRegionAt(morrowindX, morrowindY, null), MORROWIND, 'past the Bay the Bay\'s data is not needed');
  const [imperialX, imperialY] = pixelOfProvince('Imperial');
  assert.equal(worldRegionAt(imperialX, imperialY, null), CYRODIIL_REGION);
  const [seaX, seaY] = pictureToWorld(2, 2);
  assert.equal(worldRegionAt(seaX, seaY, null), -1, 'the open sea in the corner');
});

test('past the Bay a map point\'s region is the world grid\'s own reading of its province, across all Tamriel', () => {
  let compared = 0;
  for (let pictureY = 1; pictureY < PICTURE_H; pictureY += 3) {
    for (let pictureX = 1; pictureX < PICTURE_W; pictureX += 3) {
      const [x, y] = pictureToWorld(pictureX, pictureY);
      if (theatreAt(x, y) === 0) continue;
      assert.equal(worldRegionAt(x, y, null), regionOfTheatre(theatreAt(x, y)), `${x},${y}`);
      compared += 1;
    }
  }
  assert.ok(compared > 5000, `points compared: ${compared}`);
});

test('the provinces\' grid: each cell its province\'s region, none on the Bay\'s own map or at sea', () => {
  const grid = provinceRegionGrid(1);
  assert.deepEqual([grid.columns, grid.rows, grid.regions.length], [PICTURE_W, PICTURE_H, PICTURE_W * PICTURE_H]);
  const [labelX, labelY] = /** @type {any} */ (provinceByKey('Morrowind')).label;
  assert.equal(grid.regions[Math.floor(labelY) * grid.columns + Math.floor(labelX)], MORROWIND);
  const box = bayRect();
  let onTheBay = 0;
  for (let row = Math.ceil(box.y0); row < Math.floor(box.y1); row++) {
    for (let column = Math.ceil(box.x0); column < Math.floor(box.x1); column++) {
      assert.equal(grid.regions[row * grid.columns + column], NO_REGION, `${column},${row}: the Bay's own map is its data's`);
      onTheBay += 1;
    }
  }
  assert.ok(onTheBay > 100, `cells on the Bay: ${onTheBay}`);
  assert.equal(grid.regions[0], NO_REGION, 'the sea');
  const held = new Set(grid.regions);
  for (let region = BAY_REGION_COUNT; region <= CYRODIIL_REGION; region++) assert.ok(held.has(region), `province region ${region}`);
  assert.ok([...held].every((region) => region === NO_REGION || region >= BAY_REGION_COUNT), 'never a Bay region');
});

test('a region lit: its grid and box, the Bay\'s own or the provinces\'; its cells coloured, the rest clear', () => {
  const bay = { w: 4, h: 2, regionOf: Uint8Array.from([WAYREST, WAYREST, NO_REGION, 3, 3, NO_REGION, NO_REGION, WAYREST]) };
  const provinces = { columns: 2, rows: 1, regions: Uint8Array.from([MORROWIND, NO_REGION]) };
  const bayLight = /** @type {any} */ (regionLightGrid(WAYREST, bay, provinces));
  assert.deepEqual(bayLight.box, bayRect());
  assert.deepEqual([bayLight.grid.columns, bayLight.grid.rows], [4, 2]);
  assert.deepEqual(/** @type {any} */ (regionLightGrid(MORROWIND, bay, provinces)).box, { x0: 0, y0: 0, x1: PICTURE_W, y1: PICTURE_H });
  assert.equal(regionLightGrid(WAYREST, null, provinces), null, 'no Bay data');
  assert.equal(regionLightGrid(MORROWIND, bay, null), null, 'no provinces read yet');
  /** A canvas stand-in that keeps the pixels put on it. */
  const drawn = { width: 0, height: 0, data: new Uint8ClampedArray(0) };
  const doc = {
    createElement: () => ({
      set width(value) { drawn.width = value; },
      set height(value) { drawn.height = value; },
      getContext: () => ({
        createImageData: (width, height) => ({ data: new Uint8ClampedArray(width * height * 4) }),
        putImageData: (image) => { drawn.data = image.data; },
      }),
      toDataURL: () => 'data:lit',
    }),
  };
  const rgba = [1, 2, 3, 4];
  assert.equal(regionLightPicture(bayLight.grid, WAYREST, rgba, doc), 'data:lit');
  assert.deepEqual([drawn.width, drawn.height], [4, 2]);
  const lit = [...Array(8).keys()].filter((cell) => drawn.data[cell * 4 + 3] === 4);
  assert.deepEqual(lit, [0, 1, 7], 'only its cells');
  assert.deepEqual([...drawn.data.slice(0, 4)], rgba);
  assert.equal(regionLightPicture(bayLight.grid, 40, rgba, doc), null, 'a region the grid does not hold');
});

test("the Bay's region grid from POLITIC.PAK: each land pixel's region, none at sea", () => {
  const width = 1000;
  const height = 500;
  const land = new Uint8Array(width * height);
  for (let y = 100; y < 200; y++) for (let x = 100; x < 300; x++) land[y * width + x] = 1;
  const politic = new PakFile();
  // read one column on, as MapsFile reads it: region 16 west of x 200, region 17 east of it
  for (let y = 0; y < PAK_HEIGHT; y++) for (let x = 0; x < PAK_WIDTH; x++) politic.setValue(x, y, 128 + (x - 1 < 200 ? 16 : 17));
  const regions = /** @type {any} */ (bayRegions({ w: width, h: height, land }, politic.encode()));
  assert.equal(regions.regionOf.length, width * height);
  assert.equal(regions.regionOf[150 * width + 150], 16);
  assert.equal(regions.regionOf[150 * width + 250], 17);
  assert.equal(regions.regionOf[50 * width + 150], NO_REGION, 'the sea');
  const loaded = { w: width, h: height, land, regions };
  const grid = /** @type {any} */ (bayRegionGrid(loaded));
  assert.deepEqual([grid.w, grid.h, grid.regionOf], [width, height, regions.regionOf], 'the grid from the land a map loads');
  assert.equal(worldRegionAt(250, 150, grid), 17, 'a click on the Bay finds its region');
  assert.equal(worldRegionAt(150, 50, grid), -1);
  assert.equal(/** @type {any} */ (regionLightGrid(16, grid, null)).grid.columns, width, 'and the light covers its grid');
  assert.equal(bayRegionGrid({ w: width, h: height, regions: null }), null, 'no POLITIC.PAK, no grid');
});

test('the name the map writes on a region: a Bay region\'s own, a province\'s as the map names it, none for no region', () => {
  assert.equal(regionLabel(WAYREST), 'Wayrest');
  assert.equal(regionLabel(0), 'Alik\'r Desert');
  assert.equal(regionLabel(MORROWIND), 'Morrowind');
  assert.equal(regionLabel(CYRODIIL_REGION), 'Imperial Province', "Cyrodiil's region is labelled as the map's province");
  const mapNames = new Set(landRings().map((province) => province.name));
  for (let theatre = 1; theatre < THEATRE_KEYS.length; theatre++) {
    const label = regionLabel(regionOfTheatre(theatre));
    assert.ok(mapNames.has(label), `theatre ${theatre}'s label ${label} is one the map writes`);
  }
  for (const none of [-1, CYRODIIL_REGION + 1, 999]) assert.equal(regionLabel(none), '');
});

test("each Bay region's climates from CLIMATE.PAK, read one column on, over its own land alone", () => {
  const width = 1000;
  const height = 500;
  const regionOf = new Uint8Array(width * height).fill(NO_REGION);
  for (let y = 100; y < 200; y++) for (let x = 100; x < 300; x++) regionOf[y * width + x] = x < 200 ? 16 : 17;
  const climate = new PakFile();
  // the Mountain west of x 200 and the Woodlands east of it, as MapsFile reads them; the sea about the land Ocean
  for (let y = 0; y < PAK_HEIGHT; y++) for (let x = 0; x < PAK_WIDTH; x++) climate.setValue(x, y, y < 100 ? CLIMATES.Ocean : x - 1 < 200 ? MOUNTAIN : WOODLANDS);
  const climates = /** @type {number[][]} */ (bayRegionClimates({ w: width, h: height, regionOf }, climate.encode()));
  assert.equal(climates.length, BAY_REGION_COUNT);
  assert.deepEqual(climates[16], [MOUNTAIN]);
  assert.deepEqual(climates[17], [WOODLANDS], 'the column read is the one MapsFile reads');
  assert.deepEqual(climates[WAYREST], [], 'a region with no land here stands on none');
  assert.equal(bayRegionClimates({ w: width, h: height, regionOf }, null), null, 'no CLIMATE.PAK, no climates');
});

test("a region's climates: a Bay region's from the Bay's files, a province's from the service's read, else not known", () => {
  const bayClimates = Array.from({ length: BAY_REGION_COUNT }, (_, region) => (region === WAYREST ? [MOUNTAIN, WOODLANDS] : []));
  const read = asSaved(provinceClimates());
  assert.deepEqual(regionClimatesOf(WAYREST, { bayClimates, provinceClimates: read }), [MOUNTAIN, WOODLANDS]);
  assert.deepEqual(regionClimatesOf(MORROWIND, { bayClimates, provinceClimates: read }), provinceClimates()[MORROWIND], 'a province, keyed as JSON carries it');
  assert.equal(regionClimatesOf(WAYREST, { bayClimates: null, provinceClimates: read }), null, "the Bay's files not read");
  assert.equal(regionClimatesOf(MORROWIND, { bayClimates, provinceClimates: undefined }), null, 'a read that lists none');
  assert.equal(regionClimatesOf(-1, { bayClimates, provinceClimates: read }), null, 'no region');
});

test("a region's common draws of a kind: each once, its share on each of the region's climates, highest tier first", () => {
  const common = {
    vein: commonDrawsByClimate('vein', asSaved(REGIONAL_DEFAULTS.common), drawName),
    tree: commonDrawsByClimate('tree', asSaved(REGIONAL_DEFAULTS.common), drawName),
    herb: commonDrawsByClimate('herb', asSaved(REGIONAL_DEFAULTS.common), drawName),
  };
  const rows = commonTableRows(common.vein, [MOUNTAIN, WOODLANDS]);
  assert.deepEqual(rows, [
    { name: 'Gold', tier: 4, shares: 'Mountain 8.3%' },
    { name: 'Silver', tier: 3, shares: 'Mountain 25%' },
    { name: 'Lodestone', tier: 2, shares: 'Woodlands 38.5%' },
    { name: 'Copper', tier: 1, shares: 'Woodlands 20.5%' },
    { name: 'Iron', tier: 1, shares: 'Mountain 66.7%, Woodlands 20.5%' },
    { name: 'Tin', tier: 1, shares: 'Woodlands 20.5%' },
  ]);
  const herbs = commonTableRows(common.herb, [CLIMATES.Swamp]);
  assert.equal(herbs.length, 6, "a herb is one row by its plant and rarity, the Swamp's six");
  assert.deepEqual(
    commonTableRows(common.herb, [MOUNTAIN, CLIMATES.Swamp]).filter((row) => row.name === 'Root Bulb'),
    [{ name: 'Root Bulb', tier: 1, shares: 'Mountain 33.3%, Swamp 19.2%' }],
    'a Common, one draw over each climate: three Commons on the Mountain, five and a Rare in the Swamp',
  );
  assert.deepEqual(commonTableRows(common.tree, [CLIMATES.Desert]), [], 'no tree in the Desert');
  assert.deepEqual(commonTableRows(common.tree, [MOUNTAIN, CLIMATES.Rainforest]), [
    { name: 'Teak Log', tier: 4, shares: 'Rainforest 60%' },
    { name: 'Pine Log', tier: 1, shares: 'Mountain 100%, Rainforest 40%' },
  ], 'Pine stands where no tier-1 wood grows');
  assert.deepEqual(commonTableRows(undefined, [MOUNTAIN]), [], 'tables that list none');
  assert.deepEqual(commonDrawsByClimate('vein', undefined, drawName), {}, 'no tables yet');
  assert.equal(shareWords(1 / 3), '33.3%');
});

test("the herbs a patch in a region draws: its climate's with the region's own, each of those standing in for the climate's row of the same herb, as the game draws them", () => {
  const HAUNTED = CLIMATES.HauntedWoodlands;
  const resources = [herbAt(783, 4, 2, [WOODLANDS]), herbAt(22, 2, 1, [WOODLANDS, CLIMATES.Desert]), herbAt(749, 3, null, [WOODLANDS]), oreAt('ore:ebony', 0.1, [WOODLANDS])];
  const byClimate = regionHerbDraws(asSaved(REGIONAL_DEFAULTS.common), resources, drawName);
  const tables = regionalTablesOf({ surveyor: 2, common: asSaved(REGIONAL_DEFAULTS.common), regions: [{ region: MORROWIND, resources: resources.filter((resource) => resource.weight !== null) }] });
  for (const climate of [WOODLANDS, CLIMATES.Desert, HAUNTED, MOUNTAIN]) {
    const law = commonShares('herb', /** @type {any} */ (herbTableAt(climate, MORROWIND, true, /** @type {any} */ (tables))));
    assert.deepEqual(byClimate[climate].map(({ herb, tier, share }) => [herb, tier, share]), law.map(({ herb, tier, share }) => [herb, tier, share]), `climate ${climate}: the game's own shares`);
  }
  const rows = commonTableRows(byClimate, [WOODLANDS, HAUNTED]);
  assert.deepEqual(rows.filter((row) => row.name === 'Nightshade').map((row) => [row.tier, row.shares]), [[4, 'Woodlands 2%'], [3, 'Haunted Woodlands 4.8%']], 'Very rare where the region stands it in, Rare where it does not');
  assert.equal(rows.find((row) => row.name === 'White Rose')?.shares, 'Woodlands 6.5%', 'Uncommon at 20 of 306');
  assert.ok(!rows.some((row) => row.name === 'Hackle-Lo Leaf'), 'a weight that is no number yet is left out');
  assert.deepEqual(regionHerbDraws(undefined, resources, drawName), {}, 'no tables yet');
});

test("the common draws as the edit stands: a weight changed moves every share of its climate, an entry with no weight yet left out", () => {
  const draft = draftOf(TABLES);
  const mountain = draft.common.vein.find((table) => table.climate === MOUNTAIN);
  mountain.entries.find((entry) => entry.material === 'metal:gold').weight = '1';
  mountain.entries.find((entry) => entry.material === 'metal:silver').weight = 'x';
  const rows = commonTableRows(commonDrawsByClimate('vein', draftCommon(draft), drawName), [MOUNTAIN]);
  assert.deepEqual(rows, [
    { name: 'Gold', tier: 4, shares: 'Mountain 20%' },
    { name: 'Iron', tier: 1, shares: 'Mountain 80%' },
  ], 'Gold at its whole tier weight, 10 to 40; Silver waits on its weight');
  assert.equal(TABLES.common.vein[MOUNTAIN].find((entry) => entry.material === 'metal:gold').weight, 0.5, 'the tables it started from untouched');
});
