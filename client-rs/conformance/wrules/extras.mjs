// world/staticBuildings.js, world/capitalCastles.js's seats, world/pastBayPlaces.js.
import * as SB from '../../../src/world/staticBuildings.js';
import { castleSeatOf, castleSeated } from '../../../src/world/capitalCastles.js';
import * as PB from '../../../src/world/pastBayPlaces.js';
import { wrulesCases, mulberry32 } from './cases.mjs';

const c = wrulesCases();
const rng = mulberry32(23);

// Buildings: boxes off mesh sizes under turned matrices, and points tested against the list.
const boxes = [];
for (let i = 0; i < 12; i++) {
  const size = { x: Math.round(rng() * 4000), y: Math.round(rng() * 3000), z: Math.round(rng() * 4000) };
  const yaw = [0, Math.PI / 2, Math.PI, 0.7][i % 4], s = Math.sin(yaw), co = Math.cos(yaw);
  const m = [co, 0, -s, 0, 0, 1, 0, 0, s, 0, co, 0, rng() * 200 - 100, rng() * 4, rng() * 200 - 100, 1];
  const box = SB.staticBuildingBox(size);
  const aabb = SB.staticBuildingWorldAabb(box, m);
  c.add('staticBuilding', [[size.x, size.y, size.z], m], { box, aabb });
  boxes.push({ aabb });
}
c.add('staticBuildingBox', [null], SB.staticBuildingBox(null));
for (let i = 0; i < 200; i++) {
  const p = [rng() * 240 - 120, rng() * 60 - 5, rng() * 240 - 120];
  const hit = SB.staticBuildingsHasHit(boxes, p);
  c.add('staticBuildingsHasHit', [boxes.map((b) => [b.aabb.min, b.aabb.max]), p], hit ? boxes.indexOf(hit) : null);
}

// Castle seats.
for (const id of [364, 380, 390, 365, 596, 368, 409, 518, 526, 0, 1, 852, 999]) {
  const seat = castleSeatOf(id);
  for (const flags of [0, 32, 33, 64]) {
    const o = { type: 3, position: 1, resources: { flatResource: { textureArchive: 183, textureRecord: 1, factionOrMobileId: id, flags } } };
    const f = castleSeated(o).resources.flatResource;
    c.add('castleSeated', [id, flags], seat ? [seat.faction, f.factionOrMobileId, f.magnitude, f.soundIndex, [f.textureArchive, f.textureRecord]] : null);
  }
}

// Places past the Bay: adds, resets, stamps, rectangles.
const places = () => Array.from({ length: 40 }, () => ({ x: Math.floor(rng() * 3000) - 1500, y: Math.floor(rng() * 2000) - 800, type: Math.floor(rng() * 8) }));
const ops = [['add', places()], ['add', places()], ['in', -1500, -800, 1500, 1200], ['in', -64, -64, 64, 64], ['in', 5, 5, 5, 9],
  ['in', 1000, 500, 1400, 900], ['stamp', 0, 0], ['stamp', -10, -5], ['version'], ['reset'], ['in', -1500, -800, 1500, 1200],
  ['add', [{ x: -1, y: -1, type: 1 }, { x: 63, y: 63, type: 2 }, { x: 64, y: 0, type: 3 }, { x: 8191, y: -8191, type: 4 }]],
  ['in', -1, -1, 65, 64], ['in', 8000, -8191, 8192, -8000], ['stamp', -1, -1], ['stamp', 0, 0], ['version']];
PB.resetPastBayPlaces();
const v0 = PB.pastBayPlacesVersion();
const out = ops.map(([op, ...a]) => {
  if (op === 'add') return PB.addPastBayPlaces(a[0]) ?? null;
  if (op === 'reset') return PB.resetPastBayPlaces() ?? null;
  if (op === 'in') return PB.pastBayPlacesIn(...a);
  if (op === 'stamp') { const s = PB.pastBayPlacesStamp(...a); return s ? s - v0 : 0; }
  return PB.pastBayPlacesVersion() - v0;
});
c.add('pastBayPlaces', [ops], out);

console.log(`wrules/extras: ${c.write('extras.json')} cases`);
