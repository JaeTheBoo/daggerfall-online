// Every piece a place's stock rolls is one the item law holds honest (game-server/src/stockRolls.js,
// src/systems/item/itemLaw.js): a shop's shelves of every type, cupboards, a guild's four shelves and a search of each
// kind, at a few levels and on many days. A piece the law refused would be taken back out of the pack it was bought
// into, so a finding here names its list and day.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { lootReady } from '../../game-server/src/lootRolls.js';
import { rollStock } from '../../game-server/src/stockRolls.js';
import { stockKey } from '../../src/net/realm/stockBook.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { isShop } from '../../src/systems/shopStock.js';
import { SEARCH_KINDS } from '../../src/systems/searchables.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const DAYS = 6;
const LEVELS = [1, 12, 40];

test('stock law: the pieces a place\'s stock rolls are all ones the item law holds honest', { skip }, async () => {
  const quiet = [console.log, console.warn];
  console.log = console.warn = () => {};
  try {
    assert.ok(await lootReady({ arena2: ARENA2 }), "the game's magic tables");
  } finally {
    [console.log, console.warn] = quiet;
  }
  const shops = Object.values(BUILDING_TYPES).filter(isShop);
  /** @type {string[]} */
  const refused = [];
  let pieces = 0;
  const judged = (/** @type {string} */ where, /** @type {any} */ r) => {
    for (const it of r.items) {
      pieces++;
      const f = itemFindings(it);
      if (f.length) refused.push(`${where}: ${it.name ?? it.templateIndex} ${f.join(',')}`);
    }
  };
  for (let day = 0; day < DAYS; day++) {
    const seat = `interior:m${4200 + day}.${day + 1}`;
    for (const lv of LEVELS) {
      const g = day % 2 ? 'female' : 'male';
      const roll = (/** @type {string} */ at, /** @type {any} */ s) => rollStock({ key: stockKey(at, day, s, 'x'), seat: at, day, s, lv, g });
      for (const bt of shops) for (let i = 0; i < 3; i++) judged(`${seat} day ${day} lv ${lv} shelf ${bt}.${i}`, roll(seat, { k: 'shelf', i, bt }));
      for (let i = 0; i < 4; i++) judged(`${seat} day ${day} lv ${lv} cupboard ${i}`, roll(seat, { k: 'house', i, bt: BUILDING_TYPES.House1 }));
      for (let i = 0; i < 4; i++) judged(`${seat} day ${day} lv ${lv} guild ${i}`, roll(seat, { k: 'guild', i, bt: BUILDING_TYPES.GuildHall }));
      for (const sk of Object.keys(SEARCH_KINDS)) judged(`search ${sk} day ${day} lv ${lv}`, roll('dungeon:m4242', { k: 'search', i: day, sk }));
    }
  }
  assert.ok(pieces > 1000, `${pieces} pieces`);
  assert.deepEqual(refused, []);
});
