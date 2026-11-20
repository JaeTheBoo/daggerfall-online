// travel/travelDungeons.js and travel/travelFarPlaces.js against crates/dfo-rulesc/src/systems/travel/{dungeons,
// far_places}.rs: fixtures/rulesc/a_travel_dungeons.json. The host's answers are pure functions of the pixel both sides
// compute.
import * as D from '../../../src/systems/travel/travelDungeons.js';
import * as F from '../../../src/systems/travel/travelFarPlaces.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const r = mulberry32(21);
const locAt = (x, y) => ((x + y) % 5 === 0 ? null : { name: `D${x}`, spawned: (x * y) % 7 === 0 });
const isFound = (x, y) => (x * 3 + y) % 4 === 0;
const spawnKnown = (s) => s.x % 3 !== 0, spawnFound = (s) => s.y % 2 === 0, spawnGone = (s) => (s.x + s.y) % 11 === 0;
const summaryOf = (x, y) => ((x + 2 * y) % 3 === 0 ? null : { mapId: x * 7 + y });
const rolls = (x, y) => (x * 5 + y * 3) % 7 === 0, filed = (x) => x % 2 === 0, indexed = (x, y) => (x + y) % 9 === 0;
const stand = (x) => (x % 4 === 0 ? null : { name: 'S' + x });

add('consts', [], [[...D.TV_DUNGEON_TYPES], D.TV_DUNGEON_MAX, D.TV_DUNGEON_FIND_M, D.NATIVE_PER_M, F.TV_FAR_RANGE, F.TV_FAR_MAX, F.PIXEL_KM, [...F.TV_FAR_TYPES]]);
add('dungeonFoundText', ['Castle Wayrest'], D.dungeonFoundText('Castle Wayrest'));
for (const km of [0, 0.04, 0.05, 1.25, 9.94, 9.96, 10, 12.5, 13.5, -1, NaN, Infinity]) add('farDistanceText', [km], F.farDistanceText(km));

const rows = Array.from({ length: 300 }, (_, i) => {
  const x = Math.floor(r() * 1000), y = Math.floor(r() * 500);
  return { id: y * 1000 + x, mapID: i * 3, locationType: Math.floor(r() * 15), name: 'R' + i };
});
const dict = new Map(rows.map((row) => [row.id, row]));
const dRows = D.dungeonRows(dict);
add('dungeonRows', [rows], dRows);
const index = new Map([
  ['10,20', { name: 'A', spawned: true, mapTableData: { mapId: 5, locationType: 0 } }],
  ['1400,700', { name: 'B', mapTableData: { mapId: 6, locationType: 2 } }],
  ['-3,4', { spawned: 1, mapTableData: { locationType: 1 } }],
  ['5,5', { name: '', mapTableData: { locationType: 1 } }],
  ['7,8', { name: 'C', mapTableData: { locationType: 3 } }],
  ['9', { name: 'E', spawned: true, mapTableData: { locationType: 1 } }],
  ['11,12', null],
]);
add('spawnedPixels', [[...index]], D.spawnedPixels(index));
add('settlementPixels', [[...index]], F.settlementPixels(index));

for (const at of [{ x: 500, y: 250 }, { x: 100, y: 50 }, { x: 900, y: 450 }]) {
  const spawns = Array.from({ length: 40 }, () => {
    const x = at.x + Math.floor(r() * 50) - 25, y = at.y + Math.floor(r() * 50) - 25;
    return { x, y, loc: { name: r() < 0.9 ? 'Sp' : '', mapTableData: { mapId: x * 1000 + y } } };
  });
  for (const grid of [-1, 2, 6]) for (const [range, max] of [[24, 12], [100, 12], [400, 5], [400, 30]]) {
    const near = D.nearDungeons({ at, dungeons: dRows, locAt, isFound, spawns, spawnKnown, spawnFound, spawnGone, grid, range, max });
    add('nearDungeons', [at, spawns, grid, range, max], near);
    const feet = { x: at.x * 32768 + 9000, z: (499 - at.y) * 32768 + 4000 };
    const mid = (g) => (g.x % 6 === 0 ? null : { x: g.x * 32768 + 16384, z: (499 - g.y) * 32768 + 16384 });
    const f = D.dungeonToFind({ feet, list: near.map((g, i) => (i % 2 ? { ...g, x: at.x } : g)), mid });
    add('dungeonToFind', [feet, near.map((g, i) => (i % 2 ? { ...g, x: at.x } : g))], f);
  }
  add('nearDungeonsDefaults', [at], D.nearDungeons({ at, dungeons: dRows, locAt, isFound }));
  const settle = Array.from({ length: 80 }, () => ({ x: at.x + Math.floor(r() * 60) - 30, y: at.y + Math.floor(r() * 60) - 30 }));
  for (const near of [0, 3, 8]) for (const [range, max] of [[24, 10], [10, 3], [40, 50]])
    add('farPlaces', [at, near, settle, range, max], F.farPlaces({ at, near, settlements: settle, summaryOf, range, max }));
}
for (const at of [{ x: 10, y: 10 }, { x: 1400, y: 700 }, { x: 8190, y: -8190 }]) for (const range of [3, 7.5])
  add('filedSpawns', [at, range], D.filedSpawns({ at, rolls, filed, indexed, stand, range }));
const centre = (l) => [l.x * 10 + 1, l.y * 10 + 2];
for (const legs of [[], [{ x: 1, y: 2 }], [{ x: 1, y: 2 }, { x: 3, y: 4 }], [{ x: 1, y: 2, at: { x: 77, z: 88 } }, { x: 3, y: 4 }], [{ x: 5, y: 6 }, { x: 1, y: 2 }, { x: 3, y: 4 }]])
  add('lastLegStart', [legs, { x: -1, z: -2 }], D.lastLegStart(legs, { x: -1, z: -2 }, centre));
const rect = { minX: 1000, maxX: 2000, minZ: 5000, maxZ: 7000 };
for (let i = 0; i < 30; i++) {
  const feet = { x: r() * 4000 - 500, z: r() * 6000 + 2500 };
  add('dungeonApproach', [rect, feet, 800, null], D.dungeonApproach(rect, feet));
  add('dungeonApproach', [rect, feet, 50, { minX: 1200, maxX: 1800, minZ: 4000, maxZ: 6000 }], D.dungeonApproach(rect, feet, 50, { minX: 1200, maxX: 1800, minZ: 4000, maxZ: 6000 }));
}
for (const [x, y, inset] of [[3, 4, 256], [1400, 700, 0], [-2, -3, 1000]]) add('pixelBox', [x, y, inset], D.pixelBox(x, y, inset));
console.log(`a_travel_dungeons: ${write('a_travel_dungeons.json')} cases`);
