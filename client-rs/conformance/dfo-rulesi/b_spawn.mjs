// A spawned dungeon's location record (src/world/spawnedDungeons.js synthesizeDungeonLocation) against the Rust
// (crates/dfo-rulesi spawned_location). Pixels on the Bay and past it.
import { synthesizeDungeonLocation } from '../../../src/world/spawnedDungeons.js';
import { rulesiCases } from './cases.mjs';

const { add, write } = rulesiCases();
const templates = [
  { name: 'Ruins of X', regionIndex: 17, regionName: 'Daggerfall', politic: 3, climate: { k: 1 }, locationIndex: 40, hasDungeon: true,
    mapTableData: { mapId: 9, longitude: 1, latitude: 2, dungeonType: 4 }, exterior: { exteriorData: { locationId: 9, w: 1 }, blocks: [1] },
    dungeon: { recordElement: { header: { locationId: 9, x: 2 }, y: 1 }, blocks: [] } },
  { name: 'Bare', hasDungeon: true },
  { name: 'Odd', regionIndex: null, politic: 0, mapTableData: null, exterior: { exteriorData: null } },
];
const wheres = [{}, { regionIndex: 61, regionName: 'Cyrodiil', politic: null, climate: { k: 9 } }, { regionIndex: 0 }];
for (const [ti, t] of templates.entries())
  for (const w of wheres)
    for (const [salt, px, py, elite, mapId] of [[1, 100, 200, false, null], [1, 999, 499, true, null], [7, -4000, 2500, false, null], [1, -4000, 2500, false, null], [1, 1500, 600, true, null],
      [0, 3, 4, false, null], [1, 5000, -20, true, 123456], [4095, 12.5, 3, false, null]])
      {
        let r = null;
        try { r = synthesizeDungeonLocation(t, { salt, px, py, where: w, elite, mapId }); } catch { r = null; }
        add('synthesize', [t, salt, px, py, w, elite, mapId], r);
      }
console.log(`b_spawn: ${write('b_spawn.json')} cases`);
