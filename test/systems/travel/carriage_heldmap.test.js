// A carriage driver's map on the enhanced sheet (src/ui/heldMap.js), the skin every online player wears: the carriage's
// toggles and fare by distance, the transport and sleep toggles answered by the driver's words, the speed changing the
// days and never the fare, nothing remembered, towns and taverns alone taken, and a commit the host knows as a driver's.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { HeldMapWindow } from '../../../src/ui/heldMap.js';
import { CLIMATES, LOCATION_TYPES } from '../../../src/formats/mapsFile.js';
import { travelMapPopUpState, resetTravelMapState } from '../../../src/systems/travel/travelMapState.js';
import { CARRIAGE_TEXT, carriageFare } from '../../../src/systems/travel/carriages.js';
import { calculateTravelTime } from '../../../src/systems/travel/travel.js';
import { withDocument } from '../../fakeDocument.mjs';

const summaryOf = (x, y, locationType) => ({ id: y * 1000 + x, mapID: y * 1000 + x, regionIndex: 17, mapIndex: 3, locationType, discovered: true });
const makeWindow = (extra = {}) => new HeldMapWindow({
  getPlayerPixel: () => ({ x: 5, y: 5 }), getClimateIndex: () => CLIMATES.Mountain,
  woods: { heightMapBuffer: new Uint8Array(100).fill(10) }, mapSize: { width: 10, height: 10 },
  gold: () => 10000, goldPieces: () => 10000, hasHorse: false, hasCart: false, hasShip: false,
  diseaseCount: () => 0, poisonCount: () => 0, maps: { getPoliticIndex: () => 128 + 17 },
  ...extra,
});

test('carriage held map: the carriage\'s toggles and fare, the driver\'s words for the transport and sleep toggles, nothing remembered - and the commit is a driver\'s ride', () => {
  resetTravelMapState();
  withDocument(() => {
    let committed = null;
    const heldMap = makeWindow({ carriage: true, onTravel: (pick, tripOptions, computed) => { committed = { pick, tripOptions, computed }; } });
    heldMap._selected = { summary: summaryOf(9, 5, LOCATION_TYPES.TownVillage), name: 'Far', x: 9.5, y: 5.5 };
    heldMap._openPanel('travel');
    const state = heldMap._panelState;
    assert.equal(state.carriage, true);
    assert.deepEqual({ ...state.opts }, { speedCautious: true, travelShip: false, sleepModeInn: true });
    const time = calculateTravelTime({ x: 5, y: 5 }, { x: 9, y: 5 }, { speedCautious: true, sleepModeInn: true, travelShip: false, hasHorse: true, hasCart: false }, () => CLIMATES.Mountain);
    assert.deepEqual([state.trip.minutes, state.trip.totalCost, state.trip.piecesCost, state.trip.walked], [time.minutes, carriageFare({ x: 5, y: 5 }, { x: 9, y: 5 }), 0, false]);
    // the lit "By land" clicked again is still the driver's: he says why
    heldMap._carriagePress('transportClick');
    assert.equal(state.notice, CARRIAGE_TEXT.roadOnly);
    heldMap._toggleOpt('sleepModeInn');   // N: the inn button's toggle
    assert.deepEqual([state.opts.sleepModeInn, state.notice], [true, CARRIAGE_TEXT.innsPaid]);
    const fare = state.trip.totalCost;
    heldMap._toggleOpt('speedCautious');
    assert.equal(state.opts.speedCautious, false, 'the speed is the player\'s');
    assert.ok(state.trip.minutes < time.minutes, 'reckless is quicker');
    assert.equal(state.trip.totalCost, fare, 'and the fare is the distance\'s alone');
    heldMap._closePanel();
    assert.deepEqual(travelMapPopUpState(), { speedCautious: true, travelShip: true, sleepModeInn: true }, 'the store never learns a driver\'s toggles');
    heldMap._openPanel('travel');
    heldMap._begin();
    assert.equal(committed, null);
    heldMap._fireCommit();
    assert.deepEqual([committed?.tripOptions.carriage, committed?.tripOptions.playerControlled], [true, false]);
    assert.equal(committed?.computed.totalCost, fare);
    heldMap.dispose();
  });
});

test('carriage held map: towns and taverns alone are taken - a temple, a keep, a farm, a manor refused in the driver\'s words with no panel, on the Bay\'s map and past it; every place is shown, no mark, no bare-pixel ride', () => {
  resetTravelMapState();
  withDocument(() => {
    const heldMap = makeWindow({ carriage: true, travelOptions: () => ({ settings: { targetCoordsAllowed: true } }) });
    for (const locationType of [LOCATION_TYPES.TownCity, LOCATION_TYPES.TownHamlet, LOCATION_TYPES.TownVillage, LOCATION_TYPES.Tavern]) {
      heldMap._select({ summary: summaryOf(8, 7, locationType), name: 'Somewhere', x: 8.5, y: 7.5 });
      heldMap._openPanel('travel');
      assert.deepEqual([heldMap._panel, heldMap._carriageRefusal, heldMap._panelState.notice], ['travel', null, null], `location type ${locationType} taken`);
    }
    for (const locationType of [LOCATION_TYPES.ReligionTemple, LOCATION_TYPES.DungeonKeep, LOCATION_TYPES.HomeFarms, LOCATION_TYPES.HomeWealthy]) {
      heldMap._select({ summary: summaryOf(8, 7, locationType), name: 'Somewhere', x: 8.5, y: 7.5 });
      heldMap._openPanel('travel');
      assert.deepEqual([heldMap._panel, heldMap._carriageRefusal], [null, CARRIAGE_TEXT.townsOnly], `location type ${locationType} refused`);
    }
    // past the Bay a place is typed by the world's own summary (heldMap.js _pastBayTownAt), and the same rule holds
    for (const [locationType, taken] of [[LOCATION_TYPES.TownVillage, true], [LOCATION_TYPES.DungeonRuin, false]]) {
      heldMap._select({ coords: true, x: 8.5, y: 7.5, name: 'Past the Bay', pastBay: true, place: true, town: { locationType, capital: false, named: false } });
      heldMap._openPanel('travel');
      assert.equal(heldMap._carriageRefusal, taken ? null : CARRIAGE_TEXT.townsOnly, `past the Bay, location type ${locationType}`);
    }
    heldMap._select({ summary: summaryOf(8, 7, LOCATION_TYPES.TownCity), name: 'Somewhere', x: 8.5, y: 7.5 });
    assert.equal(heldMap._carriageRefusal, null, 'a new pick takes the driver\'s words away');
    heldMap.portsFilter = true;
    assert.equal(heldMap._discovered(summaryOf(9, 5, LOCATION_TYPES.TownCity)), true, 'Travel Options\' ports filter hides nothing on a driver\'s map');
    assert.equal(heldMap._coordsAllowedHere(), false);
    heldMap.dispose();
    const own = makeWindow({ travelOptions: () => ({ settings: { targetCoordsAllowed: true } }), coordsAllowed: () => true });
    assert.equal(own._coordsAllowedHere(), true, 'the player\'s own map keeps its bare-pixel arm');
    own.dispose();
  });
});
