// A list of a place's stock is its name's alone (game-server/src/stockRolls.js): every kind, at every building type,
// rolled again under its name is the same list, the pieces the page's mods add among it. A server that rolls a list a
// second time in its day (one let go for room, or one its disk did not keep) then still holds what a page shows.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { STOCK_KINDS, STOCK_ROLL_KIND, stockKey } from '../../src/net/realm/stockBook.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { SEARCH_KINDS } from '../../src/systems/searchables.js';
import { LOCATION_TYPES } from '../../src/formats/mapsFile.js';

const DAY = 2668;
const LEVEL = 5;
/** Enough places that a mod's piece, which most lists do not hold, is drawn on many of them. */
const PLACES = 12;
const { GuildHall, Temple, Tavern, Town23 } = BUILDING_TYPES;
const buildingTypes = Array.from({ length: Town23 + 1 }, (_, type) => type);

/** Every list asked at place `place`, each as the seat it is asked at and its source. @param {number} place */
function listsAt(place) {
  const interior = `interior:m999999.${place}`;
  const town = `town:m${place}`;
  const road = `world:${place},7`;
  return [
    ...buildingTypes.flatMap((bt) => [
      [interior, { k: 'shelf', i: 0, bt }],
      [interior, { k: 'shelf', i: 1, bt }],
      [interior, { k: 'house', i: 0, bt }],
      [interior, { k: 'house', i: 1, bt }],
    ]),
    ...[GuildHall, Temple].flatMap((bt) => [0, 1, 2, 3].map((i) => [interior, { k: 'guild', i, bt }])),
    [interior, { k: 'treasure', i: 0, bt: Tavern, lt: LOCATION_TYPES.Tavern }],
    [town, { k: 'yard', i: 0, bt: 0 }],
    [town, { k: 'yard', i: 1, bt: 0 }],
    ...Object.keys(SEARCH_KINDS).map((sk) => [`dungeon:m${place}`, { k: 'search', i: 0, sk }]),
    [road, { k: 'camp', i: 0 }],
    [road, { k: 'rite', i: 0, n: place }],
  ];
}

test('stock rolls: every kind of list, rolled again under its name, is the same list', () => {
  const kindsWithPieces = new Set();
  const changed = [];
  for (let place = 1; place <= PLACES; place++) {
    for (const [seat, source] of listsAt(place)) {
      const ask = { k: STOCK_ROLL_KIND, key: stockKey(seat, DAY, source, 'one'), seat, day: DAY, s: source, lv: LEVEL, g: 'male' };
      const first = stockRolledBody(structuredClone(ask));
      assert.equal(first.status, 200, `${ask.key} rolls (guard)`);
      if (first.body.items.length) kindsWithPieces.add(source.k);
      const again = stockRolledBody(structuredClone(ask));
      if (JSON.stringify(again.body) !== JSON.stringify(first.body)) changed.push(`${ask.key} type ${source.bt ?? '-'}`);
    }
  }
  assert.deepEqual([...kindsWithPieces].sort(), Object.keys(STOCK_KINDS).sort(), 'every kind rolled a piece (guard)');
  assert.deepEqual(changed, [], 'lists that came out different the second time');
});
