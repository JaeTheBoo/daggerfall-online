// The living world's scene rules (crates/dfo-scenerules/src/scenes/living_world.rs).
import { passingPairs, fightPlaces, foePlaces } from '../../../src/scenes/livingWorld/livingRoads.js';
import { ROAD_PASS_SCRIPTS, ROAD_PASS_WARNINGS } from '../../../src/systems/livingWorld/lines.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const W = [
  { trip: { id: 'trip:b7', enc: { t1: 50, foes: [3] } }, at: { x: 0, z: 0 } },
  { trip: { id: 'trip:a1' }, at: { x: 600, z: 600 } },
  { trip: { id: 'trip:c3', enc: { t1: 500, foes: [1, 2] } }, at: { x: 300, z: -100 } },
  { trip: { id: 'trip:d9', enc: { t1: 0, foes: [] } }, at: { x: -900, z: 0 } },
  { trip: { id: 'Trip:z' }, at: { x: 5000, z: 5000 } },
  { trip: { id: 'trip:e2' }, at: { x: 5400, z: 5300 } },
];
const enc = (w) => (w.trip.enc && w.trip.enc.foes?.length ? w.trip.enc.t1 : null);
for (const n of [2, 3, 4, 6]) for (const t of [0, 100, 1000]) {
  const ws = W.slice(0, n);
  const got = passingPairs(ws, t).map((p) => ({ a: ws.indexOf(p.a), b: ws.indexOf(p.b), warnedPool: !!p.warned,
    script: (p.warned ? ROAD_PASS_WARNINGS : ROAD_PASS_SCRIPTS).indexOf(p.script), warned: p.warned ? ws.indexOf(p.warned) : null }));
  c.add('passingPairs', [ws.map((w) => [w.trip.id, w.at.x, w.at.z, enc(w)]), t], got);
}
for (const id of ['trip:a1', 'trip:Bay-7', 'x', 'trip:Morrowind-1500-300:4']) for (const at of [[0, 0], [123.5, -77]])
  for (const members of [[], [{ cls: 1 }], [{ cls: 1 }, { cls: null }, { cls: 0 }], [{}, {}, {}, {}, { cls: 4 }]]) {
    c.add('fightPlaces', [id, at, members.map((m) => m.cls != null)], fightPlaces({ id }, { x: at[0], z: at[1] }, members).map((p) => [p.x, p.z, p.yaw]));
    const foes = members.map((_, i) => i);
    c.add('foePlaces', [id, at, foes.length], foePlaces({ id, enc: { id: 'e1', foes } }, { x: at[0], z: at[1] }).map((p) => [p.x, p.z, p.yaw, p.key]));
  }
console.log(`scenerules scenes_livingWorld: ${c.write('scenes_livingWorld.json')} cases`);
