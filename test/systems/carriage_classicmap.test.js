// A carriage driver's map on the classic window (src/ui/travel/travelMapWindow.js): the five-texel page with the roads
// drawn, cities large and villages small; a pick of a town opens the driver's popup at once, new each time and never
// the remembered toggles, and a pick of any other place his words over the map; the player's own map stays DFU's.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { TravelMapWindow, OFFSET_LOOKUP, REGION_W, REGION_H, _setTravelMapArtForTests } from '../../src/ui/travel/travelMapWindow.js';
import { DOT_SCALE } from '../../src/ui/travel/travelPathsOverlay.js';
import { buildMapDict } from '../../src/systems/map/mapDirectory.js';
import { REGION_NAMES, LOCATION_TYPES, CLIMATES, getMapPixelID } from '../../src/formats/mapsFile.js';
import { MAP_WIDTH, MAP_HEIGHT } from '../../src/formats/woodsFile.js';
import { resetTravelMapState, setTravelMapPopUpState, travelMapPopUpState } from '../../src/systems/travel/travelMapState.js';
import { restoreDiscovery } from '../../src/systems/discovery.js';
import { carriageFare, CARRIAGE_TEXT } from '../../src/systems/travel/carriages.js';

const DAGGERFALL = 17;
const ORIGIN = OFFSET_LOOKUP['FMAP0I17.IMG'];
const mapIdOf = (x, y) => (DAGGERFALL << 20) | getMapPixelID(x, y);
const row = (x, y, locationType) => ({ mapId: mapIdOf(x, y), longitude: x * 128, latitude: (499 - y) * 128, locationType, discovered: true, dungeonType: 255 });
const PLACES = [['Daggerfall', row(50, 120, LOCATION_TYPES.TownCity)], ['Copperfield', row(54, 122, LOCATION_TYPES.TownVillage)], ['The Old Keep', row(58, 124, LOCATION_TYPES.DungeonKeep)]];
function world(extra = {}) {
  resetTravelMapState();
  const mapNames = PLACES.map((entry) => entry[0]), mapTable = PLACES.map((entry) => entry[1]);
  const region = { name: REGION_NAMES[DAGGERFALL], locationCount: PLACES.length, mapNames, mapTable, mapNameLookup: new Map(mapNames.map((name, index) => [name, index])), mapIdLookup: new Map(mapTable.map((record, index) => [record.mapId, index])) };
  const maps = {
    regionCount: 62, getRegion: (regionIndex) => (regionIndex === DAGGERFALL ? region : null), getRegionByName: (name) => (name === region.name ? region : null),
    getRegionName: (regionIndex) => REGION_NAMES[regionIndex] ?? '', getPoliticIndex: () => 128 + DAGGERFALL, getClimateIndex: () => CLIMATES.Woodlands,
  };
  // a road running east-west through the village's pixel (E | W, the compass bits), a track nowhere
  const roads = new Uint8Array(MAP_WIDTH * MAP_HEIGHT);
  roads[122 * MAP_WIDTH + 54] = 32 | 2;
  return {
    maps, mapDict: buildMapDict(maps), getPlayerPixel: () => ({ x: 50, y: 120 }), getClimateIndex: () => CLIMATES.Woodlands,
    gold: () => 1000, goldPieces: () => 1000, diseaseCount: () => 0, onTravel: () => {},
    roads: () => ({ roads, tracks: new Uint8Array(MAP_WIDTH * MAP_HEIGHT) }),
    ...extra,
  };
}
const mountArt = () => _setTravelMapArtForTests({
  overworld: { tex: 't', w: 320, h: 200 }, findAt: { tex: 't', w: 45, h: 22 },
  filterOn: { tex: 't', w: 179, h: 22 }, filterOff: { tex: 't', w: 179, h: 22 },
  downArrow: { tex: 't', w: 22, h: 20 }, upArrow: { tex: 't', w: 22, h: 20 }, rightArrow: { tex: 't', w: 22, h: 20 }, leftArrow: { tex: 't', w: 22, h: 20 },
  border: { tex: 't', w: 320, h: 160 }, pickerBitmap: { width: 320, height: 200, data: new Uint8Array(320 * 200) },
  fmapPalette: null, textRsc: null, locationPixelColors: new Array(14).fill(0).map((_, i) => 0xff000001 + i),
  identifyFlashColor: 0xff0f27a3, regionMaps: new Map(), deps: {},
});
/** The 5x5 cell of map pixel (mapX, mapY) on the five-texel page, row by row from its bottom. */
const cell = (mapWindow, mapX, mapY) => {
  const x = mapX - ORIGIN[0], y = mapY - ORIGIN[1], pageWidth = REGION_W * DOT_SCALE;
  const offset = ((REGION_H - y - 1) * DOT_SCALE * pageWidth) + (x * DOT_SCALE);
  return [0, 1, 2, 3, 4].map((rowIndex) => [0, 1, 2, 3, 4].map((columnIndex) => mapWindow._dotsBuf[offset + rowIndex * pageWidth + columnIndex]));
};
const summary = (placeIndex) => ({ id: PLACES[placeIndex][1].mapId & 0xfffff, mapID: PLACES[placeIndex][1].mapId, regionIndex: DAGGERFALL, mapIndex: placeIndex, locationType: PLACES[placeIndex][1].locationType, discovered: true });

test('carriage classic map: a driver\'s map is the five-texel page - the city large, the village small, the road drawn; the player\'s own map stays DFU\'s window', () => {
  restoreDiscovery(null); mountArt();
  try {
    const driver = new TravelMapWindow(world({ carriage: true }));
    assert.deepEqual([driver._carriage, driver._dotsScale], [true, DOT_SCALE]);
    driver._openRegionPanel(DAGGERFALL);
    const city = cell(driver, 50, 120), village = cell(driver, 54, 122);
    assert.ok(city.flat().every((v) => v !== 0), 'a city fills its 5x5');
    assert.equal(village[0][0], 0, 'a village is the middle 3x3');
    assert.notEqual(village[2][2], 0);
    assert.notEqual(village[2][0], 0, 'the road reaches the cell\'s west edge');
    assert.notEqual(village[2][4], 0, 'and its east edge');
    const own = new TravelMapWindow(world());
    assert.deepEqual([own._carriage, own._dotsScale === DOT_SCALE], [false, false], 'the player\'s own map, Travel Options off: DFU\'s page');
  } finally { _setTravelMapArtForTests(null); restoreDiscovery(null); }
});

test('carriage classic map: a town opens the driver\'s popup with the carriage\'s toggles, never the remembered ones, and nothing of it remembered; a keep is refused in his words', () => {
  restoreDiscovery(null); mountArt();
  try {
    const driver = new TravelMapWindow(world({ carriage: true }));
    setTravelMapPopUpState({ speedCautious: false, travelShip: true, sleepModeInn: false });
    for (const placeIndex of [1, 0]) {
      driver.popUp = null;
      driver.locationSummary = summary(placeIndex);
      driver._createPopUpWindow();
      assert.equal(driver.top ?? null, null, `${PLACES[placeIndex][0]}: no refusal over the map`);
      assert.equal(driver.popUp?.carriage, true);
      assert.deepEqual([driver.popUp.speedCautious, driver.popUp.travelShip, driver.popUp.sleepModeInn], [true, false, true]);
    }
    driver.popUp = null;
    driver.locationSummary = summary(2);
    driver._createPopUpWindow();
    assert.deepEqual([driver.top, driver.popUp], ['carriageRefusal', null], 'a keep: the driver\'s words, and no popup');
    driver.input('KeyX');
    assert.equal(driver.top, null, 'a key closes his words, as the not-found box closes');
    assert.match(CARRIAGE_TEXT.townsOnly, /towns/);
    const [x, y] = [PLACES[1][1].longitude / 128, 499 - PLACES[1][1].latitude / 128];
    driver.locationSummary = summary(1);
    driver.popUp = null;
    driver._createPopUpWindow();
    assert.equal(driver.popUp.trip.totalCost, carriageFare({ x: 50, y: 120 }, { x, y }), 'the fare by distance');
    driver.popUp.speedCautious = false;
    driver._rememberPopUpState();
    assert.equal(travelMapPopUpState().speedCautious, false, 'the store keeps what it had');
    assert.equal(travelMapPopUpState().travelShip, true, 'and the driver\'s by-road never reaches it');
  } finally { _setTravelMapArtForTests(null); restoreDiscovery(null); resetTravelMapState(); }
});
