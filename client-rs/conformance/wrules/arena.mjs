// The arena's rules against the JS: world/arena/arenaUndercroft.js and world/arena/arenaFloor.js (location and rail).
// Writes conformance/fixtures/wrules/arena.json.
import { wrulesCases } from './cases.mjs';
import {
  undercroftPopulation,
  deepFoesOf,
  undercroftFoes,
  inPitRing,
  undercroftHallNear,
  chainTag,
} from '../../../src/world/arena/arenaUndercroft.js';
import { arenaFloorLocation, isArenaFloor, standsRail } from '../../../src/world/arena/arenaFloor.js';

const { add, write } = wrulesCases();

let seed = 0xa7e4a;
const rnd = (lo, hi) => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return lo + (((t ^ (t >>> 14)) >>> 0) / 4294967296) * (hi - lo);
};
const pick = (list) => list[Math.floor(rnd(0, list.length))];

const marker = (record, x, z, y = -1, archive = 199) => ({ archive, record, x, y, z });
const layouts = [
  [],
  [{ layout: { markers: [] }, originX: 0, originZ: 0 }],
  [{ layout: { markers: [marker(15, 3, 4)] }, originX: 0, originZ: 0 }],
  [{ layout: { markers: [marker(10, 0, 0), marker(16, 5, 0), marker(15, 0, 9)] }, originX: 10, originZ: -20 }],
  [{ layout: { markers: [marker(10, 1, 1), marker(15, 1, 1), marker(15, 1, 1, -1, undefined), marker(15, 2, 2, -1, 100)] }, originX: 0, originZ: 0 }],
];
for (let L = 0; L < 6; L++) {
  const blocks = [];
  const nb = 1 + (L % 4);
  for (let b = 0; b < nb; b++) {
    const markers = [];
    const n = 4 + Math.floor(rnd(0, 18));
    for (let k = 0; k < n; k++) markers.push(marker(pick([15, 15, 16, 10, 11]), rnd(0, 51.2), rnd(0, 51.2), rnd(-8, 2), pick([199, 199, 199, 120])));
    blocks.push({ layout: { markers }, originX: (b % 2) * 51.2, originZ: Math.floor(b / 2) * 51.2 });
  }
  layouts.push(blocks);
}
// one deep keep: thirty markers strung out along a corridor
{
  const markers = [marker(10, 0, 0)];
  for (let k = 0; k < 30; k++) markers.push(marker(15, k * 6.5, rnd(-2, 2)));
  layouts.push([{ layout: { markers }, originX: 0, originZ: 0 }]);
}
add('layouts', [], layouts);
for (const [li, blocks] of layouts.entries()) {
  const hall = undercroftPopulation(blocks);
  const enemies = [
    ...hall.deep.map((m, i) => ({ x: m.x, y: m.y, z: m.z, id: i })),
    { x: 0, y: 0, z: 0, id: 'x' },
    { x: NaN, y: 0, z: 0, id: 'nan' },
  ];
  add('undercroftPopulation', [li], hall);
  add('undercroftFoes', [li, enemies], undercroftFoes(hall, enemies));
  const feet = [null, [0, 0, 0], ...Array.from({ length: 10 }, () => [rnd(-10, 120), rnd(-10, 5), rnd(-10, 120)])];
  if (hall.pit) feet.push([hall.pit[0] + 7.9, hall.pit[1] + 6, hall.pit[2]], [hall.pit[0] + 8.1, hall.pit[1], hall.pit[2]]);
  for (const f of feet) add('nearAndPit', [li, f], [inPitRing(hall, f), undercroftHallNear(hall, f)]);
}
add('nearAndPit', [-1, null], [inPitRing(null, [0, 0, 0]), undercroftHallNear(null, [0, 0, 0])]);
add('deepFoesOf', [[{ x: 1, y: 2, z: 3 }, { x: -0, y: 0, z: NaN }], [{ x: 0, y: 0, z: NaN }]], deepFoesOf([{ x: 1, y: 2, z: 3 }, { x: -0, y: 0, z: NaN }], [{ x: 0, y: 0, z: NaN }]));
for (const n of [0, 3, 2.5, -1]) {
  const { id, side, out, hold, chained } = chainTag(n);
  add('chainTag', [n], { id, side, out, hold, chained });
}

// THE FLOOR'S LOCATION AND THE RAIL
for (const [kind, city, bout] of [
  ['ladder', null, null],
  ['watch', { regionIndex: 0, regionName: 'Alik\'r Desert', climate: { worldClimate: 224, climateType: 0 } }, 'b77'],
  ['rival', { regionIndex: 23 }, ''],
  ['watch', { climate: null }, 'arena:b5'],
]) {
  const loc = arenaFloorLocation({ kind, city, bout });
  add('arenaFloorLocation', [kind, city, bout], loc);
  add('isArenaFloor', [loc], isArenaFloor(loc));
}
for (const loc of [{}, { arenaFloor: 'x' }, { arenaFloor: 3, dungeon: { recordElement: { header: { locationId: 0x7ffff100 } } } }])
  add('isArenaFloor', [loc], isArenaFloor(loc));
for (let k = 0; k < 30; k++) {
  const centre = k % 10 === 0 ? null : [rnd(-50, 50), rnd(-5, 5), rnd(-50, 50)];
  const feetY = centre ? centre[1] + [1, 2, 2.01, 5, NaN][k % 5] : 3;
  const free = k % 7 === 3;
  const rail = standsRail(centre, feetY, free);
  const pos = centre ? [centre[0] + rnd(-25, 25), 0, centre[2] + rnd(-25, 25)] : [0, 0, 0];
  const answer = rail ? { radius: rail.radius, clamp: rail.clamp(pos, k % 3 ? 0.4 : 0), at: rail.clamp(centre, 0) } : null;
  add('standsRail', [centre, feetY, free, pos, k % 3 ? 0.4 : 0], answer);
}

console.log('arena.json', write('arena.json'));
