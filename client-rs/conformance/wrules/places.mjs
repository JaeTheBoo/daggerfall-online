// The small world rules: arrivals (locationEntrance.js), made places' ids (placeIds.js, etherPlaces.js), the ground
// aligns, the kernel sea's line, standing horses, a dungeon's end and label, the deep water's clock, sealed doors.
import * as E from '../../../src/world/locationEntrance.js';
import { isMadePlaceId } from '../../../src/world/placeIds.js';
import * as P from '../../../src/world/etherPlaces.js';
import { alignBillboardToGround, alignControllerToGround } from '../../../src/world/groundAlign.js';
import { kernelLine, KERNEL_SEA_STEP } from '../../../src/world/water/kernelSea.js';
import * as H from '../../../src/world/standingHorses.js';
import { dungeonEndOf, reachableEndOf } from '../../../src/world/dungeon/dungeonEnd.js';
import { dungeonSizeClass, madeDungeon, dungeonTierLabel } from '../../../src/world/dungeon/dungeonLabel.js';
import * as D from '../../../src/world/deepWater/deepWaterRuntime.js';
import { doorSidesFloored, sealDoorsToNowhere, SEALED_DOOR_TEXT } from '../../../src/world/interior/doorsToNowhere.js';
import { wrulesCases, mulberry32, recorder } from './cases.mjs';

const c = wrulesCases();
const rng = mulberry32(11);

// Arrivals.
const blocks = [
  { originX: 0, originZ: 0, flats: [{ archive: 199, record: 10, x: 5, y: 1, z: 6 }, { archive: 199, record: 8, x: 1, y: 0, z: 1 }] },
  { originX: 102.4, originZ: 0, flats: [{ archive: 199, record: 10, x: 50, y: 0, z: 90 }, { archive: 210, record: 10, x: 0, y: 0, z: 0 }] },
  { originX: 0, originZ: 102.4, flats: [] },
];
c.add('locationStartMarkers', [blocks], E.locationStartMarkers(blocks));
const starts = [null, [0, 0], [1000, 1000], [-50000, 20], [3e6, -2e6], [12.7, 12.2]];
for (let i = 0; i < 300; i++) {
  const s = starts[i % starts.length];
  const w = i % 7 === 0 ? s : [Math.floor(rng() * 2e5) - 1e5, Math.floor(rng() * 2e5) - 1e5];
  const r = recorder(i);
  const travelStart = s && { x: s[0], z: s[1] }, worldPos = w && { x: w[0] + 0.3, z: w[1] - 0.6 };
  const side = E.pickLocationSide({ travelStart, worldPos, roll: r.roll });
  c.add('pickLocationSide', [s, w && [w[0] + 0.3, w[1] - 0.6], r.rolls], side);
}
for (let i = 0; i < 120; i++) {
  const r = recorder(1000 + i);
  const type = [0, 14, 2, 5, undefined][i % 5];
  const ext = i % 11 === 10 ? null : { width: 1 + (i % 4), height: 1 + ((i >> 2) % 3) };
  const origin = i % 3 ? [i * 6.4, 2, -i * 6.4] : undefined;
  const markers = i % 4 ? E.locationStartMarkers(blocks) : [];
  const travelStart = i % 2 ? { x: rng() * 1e5, z: rng() * 1e5 } : null;
  const worldPos = { x: rng() * 1e5, z: rng() * 1e5 };
  const loc = ext && { exterior: { exteriorData: ext }, mapTableData: type === undefined ? {} : { locationType: type } };
  const got = E.locationArrivalLanding(loc, { origin, startMarkers: markers, travelStart, worldPos, roll: r.roll });
  c.add('locationArrivalLanding', [ext && [ext.width, ext.height], type ?? 0, origin ?? [0, 0, 0], markers,
    travelStart && [travelStart.x, travelStart.z], [worldPos.x, worldPos.z], r.rolls], got);
}
for (const t of [0, 14, 1, -1]) c.add('entranceOptionsForLocationType', [t], E.entranceOptionsForLocationType(t));
c.add('entranceConsts', [], [E.RMB_TILE_SIDE, E.EXTRA_DISTANCE]);

// Made places' ids, the Bay's and past it.
const ids = [0, 499999, 500000, 1048575, 1048576, 1048576 + 499999, 1048576 + 500000, -1, 4294967295, 4294967296, NaN, '500001',
  P.etherPlaceId({ cx: 0, cy: 0 }), P.etherPlaceId({ cx: 805, cy: 3 }), P.etherPlaceId({ cx: 12, cy: 40 }), (0xe7 << 20) | 499999,
  (0xe8 << 20) | 500000, 0x380 << 20 | 0x80000 | 12345];
for (const id of ids) c.add('placeIds', [id], [isMadePlaceId(id), P.isEtherPlaceId(id)]);
for (const [cx, cy] of [[0, 0], [805, 3], [12, 40], [1, 200], [805, 600]])
  c.add('etherPlace', [cx, cy], [P.etherPlaceId({ cx, cy }), P.etherLocationIndex({ cx, cy })]);

// The ground aligns.
for (const [y, hit, size, dist] of [[10, 1, 2, undefined], [10, null, 2, undefined], [10, 2, 2, undefined], [10, 2.5, 2, undefined],
  [10, 3, 1.8, 3], [-4, 0.3, 1.1, 2], [5, NaN, 1, 2], [5, -1, 1, 2]]) {
  c.add('alignBillboardToGround', [y, hit, size, dist ?? 2], alignBillboardToGround(y, hit, size, dist));
  c.add('alignControllerToGround', [y, hit, size, dist ?? 3], alignControllerToGround(y, hit, size, dist));
}

// The kernel sea's line over a made-up sea: land where the bands say so.
const sea = (x, z) => !(Math.floor(x / 3000) % 5 === 2 && Math.floor(z / 7000) % 3 !== 1);
for (let i = 0; i < 200; i++) {
  const a = { x: rng() * 64000 - 20000, z: rng() * 64000 - 20000 }, b = { x: a.x + (rng() - 0.5) * 40000, z: a.z + (rng() - 0.5) * 40000 };
  const skipA = i % 3 === 0, skipB = i % 5 === 0;
  c.add('kernelLine', [[a.x, a.z], [b.x, b.z], skipA, skipB], kernelLine(a, b, sea, skipA, skipB));
}
c.add('kernelLine', [[0, 0], [0, 0], false, false], kernelLine({ x: 0, z: 0 }, { x: 0, z: 0 }, sea));
c.add('kernelLineNoSea', [], kernelLine({ x: 0, z: 0 }, { x: 9000, z: 0 }, null));
c.add('kernelSeaStep', [], KERNEL_SEA_STEP);

// Standing horses.
for (const k of ['', '12,34:0', '-500,900:3', 'Daggerfall/7', 'é✓𝄞', 'horse'])
  c.add('standingHorse', [k], [H.standingHorseYaw(k), H.standingHorseSeed(k)]);
for (const [a, r] of [[201, 0], [201, 1], [201, 2], [200, 0], [201, 5]]) c.add('isStandingHorseFlat', [a, r], H.isStandingHorseFlat(a, r));

// A dungeon's end.
for (let i = 0; i < 100; i++) {
  const n = i % 9;
  const marks = Array.from({ length: n }, (_, j) => ({ x: j === 4 && i % 2 ? NaN : Math.round(rng() * 40) - 20, z: Math.round(rng() * 40) - 20 }));
  if (i % 13 === 0 && n > 2) marks[2] = { ...marks[1] };
  const from = i % 7 === 0 ? null : { x: Math.round(rng() * 10), z: i % 17 === 0 ? NaN : Math.round(rng() * 10) };
  const mask = marks.map(() => rng() < 0.5);
  const at = (m) => marks.indexOf(m);
  const end = dungeonEndOf(from, marks);
  const reach = reachableEndOf(from, marks, (m) => mask[at(m)]);
  c.add('dungeonEnd', [from && [from.x, from.z], marks.map((m) => [m.x, m.z]), mask], [end ? at(end) : null, reach ? at(reach) : null]);
}

// A dungeon's label: its size class by blocks, and the places the port made.
for (const n of [0, 1, 5, 6, 8, 9, 30]) c.add('dungeonSizeClass', [n], dungeonSizeClass({ dungeon: { blocks: Array(n).fill(0) } }));
const hdr = (id) => ({ recordElement: { header: { locationId: id } } });
const made = [
  { gate: 3, dungeon: hdr(0x7ffff000) }, { gate: 3.5, dungeon: hdr(0x7ffff000) }, { arenaFloor: 'x', dungeon: hdr(0x7ffff100) },
  { arenaFloor: 1, dungeon: hdr(0x7ffff100) }, { arenaUndercroft: true, dungeon: hdr(55398) }, { sdRealm: 0, dungeon: hdr(0x7ffff200) },
  { egBreach: 'a', egCircle: 2, dungeon: hdr(0x7ffff300) }, { egBreach: 'a', dungeon: hdr(0x7ffff300) },
  { ketch: { key: 'k' }, dungeon: hdr(0x7ffff400) }, { ketch: { key: 'k' }, dungeon: hdr(1) }, {},
];
for (const l of made) {
  const loc = { hasDungeon: true, ...l };
  c.add('madeDungeon', [loc], madeDungeon(loc));
  c.add('dungeonTierLabel', [loc, null], dungeonTierLabel(loc));
}
for (const l of [{ hasDungeon: false }, { hasDungeon: true }, { hasDungeon: true, elite: true }, { hasDungeon: true, superTier: true, elite: true },
  { hasDungeon: true, elite: 1 }, { hasDungeon: 1, dungeon: { blocks: [] } }])
  c.add('dungeonTierLabel', [l, null], dungeonTierLabel(l));

// The deep water's clock: a script of calls and what each answered.
const scripts = [
  [['loadGraceActive', 0], ['loadStarted'], ['canRunLightRuntimeWork', 1, true], ['loadGraceActive', 5], ['loadFinished', 10],
    ['loadGraceActive', 11], ['pump', 11, true], ['loadGraceActive', 11.5], ['pending'], ['terrainUpdateBegan'], ['pump', 12, true],
    ['terrainUpdateEnded'], ['pump', 12, false], ['pump', 12, true], ['pending'], ['pump', 13, true]],
  [['teleported', 100], ['locationLoadBegan', 100.5], ['loadGraceActive', 101.6], ['locationLoadBegan', 101], ['locationLoadEnded'],
    ['loadGraceActive', 102], ['canMutateTerrainData', 102, true], ['loadGraceActive', 112.6], ['canMutateTerrainData', 112.6, true],
    ['locationLoadEnded'], ['locationLoadEnded'], ['locationLoadBegan', 200], ['teleported', 200], ['loadGraceActive', 201.5],
    ['pump', 201.5, true], ['pending'], ['canRunHeavyRuntimeWork', 0, true]],
];
for (const script of scripts) {
  D.resetDeepWaterRuntime();
  let resets = 0, refreshes = 0;
  const off = D.onTransientReset(() => resets++);
  D.setPostTransitionRefresh(() => refreshes++);
  const out = script.map(([op, ...a]) => {
    const before = [resets, refreshes];
    let v;
    if (op === 'pending') v = D.postTransitionRefreshPending();
    else if (op === 'pump') v = D.pumpDeepWaterRuntime(...a);
    else v = D[op](...a);
    return [v ?? null, resets - before[0], refreshes - before[1]];
  });
  off();
  c.add('deepWater', [script], out);
}

// Sealed doors: a leaf's box, its matrix, and a floor that stops where the rooms say.
const leaf = (key, w, t, yaw, tx, tz) => {
  const s = Math.sin(yaw), co = Math.cos(yaw);
  return { key, kind: 'door', cpu: { positions: [0, 0, 0, w, 2, t, w / 2, 1, t / 2] }, base: [co, 0, -s, 0, 0, 1, 0, 0, s, 0, co, 0, tx, 0, tz, 1] };
};
const floors = (o) => (o[2] > 0 && o[2] < 30 && o[0] > -20 && o[0] < 20 ? o[1] + 0.25 : o[0] > 5 && o[0] < 8 ? 4 : Infinity);
const collider = { raycast: (o, d, max, f) => { const h = floors(o); return h <= max ? h : Infinity; } };
const doors = [leaf('a', 1, 0.1, 0, 0, 0), leaf('b', 1, 0.1, 0, 0, 10), leaf('c', 0.1, 1, Math.PI / 2, 6, 0.5), leaf('d', 1, 0.1, 0.3, 0, 29.6),
  leaf('e', 1, 0.1, 0, 30, 30)];
for (const d of doors) c.add('doorSidesFloored', [d.key, d.cpu.positions, d.base], doorSidesFloored(collider, d));
const objects = new Map(doors.map((d) => [d.key, d]));
objects.set('s', { ...leaf('s', 1, 0.1, 0, 0, 0), special: true });
c.add('sealDoorsToNowhere', [doors.map((d) => [d.key, d.cpu.positions, d.base])], sealDoorsToNowhere({ objects, collider }));
c.add('sealedDoorText', [], SEALED_DOOR_TEXT);

console.log(`wrules/places: ${c.write('places.json')} cases`);
