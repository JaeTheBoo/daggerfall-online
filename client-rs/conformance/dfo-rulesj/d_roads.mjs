// The roads' live rules against the Rust (crates/dfo-rulesj living_roads, road_fights, road_stands, road_teams):
// src/scenes/livingWorld/livingRoads.js talked, caught, slain, toned, regardCard, refuses; src/scenes/roadFights.js,
// src/scenes/roadStands.js and src/world/road/roadTeams.js, each run on stub hosts that record what the rule asks of
// them (the relations' notes, the spawns' places, the say lines, the verdicts, the wagons drawn and boxed).
import { createLivingRoads } from '../../../src/scenes/livingWorld/livingRoads.js';
import * as RF from '../../../src/scenes/roadFights.js';
import * as RS from '../../../src/scenes/roadStands.js';
import * as RT from '../../../src/world/road/roadTeams.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(71);
const settle = () => new Promise((r) => setImmediate(r));
const N = 32768 / 819.2;

// ── livingRoads: the relations notes ──
{
  for (const [clock, standing] of [[5000, 'enemy'], [240, 'friend'], [239, 'hostile'], [1e6 + 7, 'neutral']]) {
    const log = [];
    const rel = { note: (...a) => log.push(['note', ...a]), regard: (id, d) => d * 3 - 50, standing: () => standing };
    const lr = createLivingRoads({ clock: () => clock, relations: () => rel, sprites: { clear() {} }, slay: (res, t, seen) => log.push(['slay', res.id, t, seen]) });
    const out = [
      lr.talked({ living: { id: 'a' } }), lr.talked({ living: {} }), lr.caught({ living: { id: 'b' } }), lr.caught(null),
      lr.toned({ living: { id: 'c' } }, -2), lr.toned({ living: { id: 'c' } }, 0.5), lr.toned({ living: { id: 'c' } }, 0),
      lr.slain({ living: { res: { id: 'd' } } }), lr.slain({ living: { id: 'x' } }),
      lr.regardCard({ living: { id: 'a' } }), lr.regardCard({}),
      lr.refuses({ living: { id: 'a' }, nameNPC: 'Anna Ves' }), lr.refuses({ living: { id: 'a' }, nameNPC: '' }),
    ];
    add('livingRoads', [clock, standing], { out, log });
  }
  const none = createLivingRoads({ clock: () => 5000, relations: () => null, sprites: { clear() {} } });
  add('livingRoadsNoRel', [], [none.talked({ living: { id: 'a' } }), none.regardCard({ living: { id: 'a' } }), none.refuses({ living: { id: 'a' }, nameNPC: 'A' })]);
}

// ── roadFights: where the fight stands, its verdict and when it lets go ──
add('fightConsts', [], { LIVE_M: RF.LIVE_M, LIVE_KEEP_M: RF.LIVE_KEEP_M, FOE_STAND_M: RF.FOE_STAND_M, LIVE_GRACE_MIN: RF.LIVE_GRACE_MIN, ENDED_MAX: RF.ENDED_MAX });
for (let k = 0; k < 10; k++) {
  const encId = `enc${k}:${Math.floor(rng() * 1e6)}`;
  const nFoes = 1 + (k % 5);
  const at = { x: 1e6 * (rng() - 0.3), z: -2e5 + rng() * 4e5, fight: true };
  const here = { x: at.x + (rng() - 0.5) * 3000, z: at.z + (rng() - 0.5) * 3000 };
  const standings = ['neutral', 'enemy', 'friend', 'hostile', 'neutral', 'neutral'];
  const party = Array.from({ length: 1 + (k % 4) }, (_, i) => ({ id: `m${k}_${i}`, cls: i === 1 && k % 3 === 0 ? null : 100 + i, level: i ? i * 3 : undefined, sex: i % 2 ? 'female' : undefined, name: `Name ${i}`, slot: i }));
  const fallen = k % 4 === 3 ? [{ res: { id: party[0].id }, t: 10 }] : [];
  const trip = { id: `trip${k}`, party, fallen, enc: { id: encId, foes: Array.from({ length: nFoes }, (_, i) => 1 + i * 3), level: 7 + k, x: at.x, z: at.z, t1: 500 } };
  const team = k % 2 ? { wagons: [{ x: at.x + 30, z: at.z - 20, yaw: 0.7 }], horses: [{ x: at.x - 70, z: at.z + 10, yaw: 2.1 }] } : null;
  const spawns = [], notes = [], turns = [], died = [];
  const recs = [];
  const killPlan = k % 3; // 0: every foe killed; 1: every ally killed; 2: one of each, no verdict
  const deps = {
    clock: () => 100,
    sceneOf: (x, z) => [x / N - 100, 2, z / N + 50],
    spawn: (type, feet, o) => { spawns.push([type, feet, o]); const rec = { dead: false, corpse: false, inPool: true, entity: {} }; recs.push([o.allied, rec]); return rec; },
    inPool: (rec) => rec.inPool, remove: (rec) => { rec.inPool = false; },
    relations: () => ({ standing: (id) => standings[Number(id.split('_')[1])], note: (...a) => notes.push(a), turn: (kind, key) => { turns.push([kind, key]); return true; } }),
    ready: () => true, owner: () => k !== 7, dies: (m) => m.id.endsWith('2'), turnKeyOf: (m) => `key:${m.id}`, onTurn: () => {},
    died: k % 5 === 4 ? (res, t) => died.push([res.id, t]) : undefined,
  };
  const rf = RF.createRoadFights(deps);
  const dist = Math.hypot(at.x - here.x, at.z - here.z) / N;
  rf.frame([{ trip, at, team }], here, 100);
  await settle();
  const stood = rf.size;
  const peer = [rf.peerStands(at, here), rf.peerStands(at, null), rf.peerStands({ x: at.x + 200 * N, z: at.z }, here)];
  for (const [allied, rec] of recs) {
    const kill = killPlan === 0 ? !allied : killPlan === 1 ? allied : rec === recs[0][1] || rec === recs[recs.length - 1][1];
    if (kill) { rec.dead = true; rec.corpse = true; }
  }
  rf.frame([{ trip, at, team }], here, 120);
  const state = rf.fights()[0]?.state ?? null;
  rf.frame([], here, k % 2 ? 700 : 499);
  add('fight', [encId, nFoes, at, here, party, fallen, team, killPlan, k % 5 === 4, k !== 7],
    { dist, stood, spawns, peer, state, notes, turns, died, after: rf.size });
}

// ── roadStands: who stands, what they say, how they fall ──
add('standConsts', [], { DRAW_M: RS.DRAW_M, HELP_M: RS.HELP_M, KEEP_M: RS.KEEP_M, CALM_S: RS.CALM_S, FIGHT_NEAR_M: RS.FIGHT_NEAR_M });
for (let k = 0; k < 12; k++) {
  const here = { x: 1e5 * k - 3e5, z: 2e4 };
  const standings = ['hostile', 'friend', 'neutral', 'enemy'];
  const cands = Array.from({ length: 6 }, (_, i) => ({
    res: { id: `r${k}_${i}`, cls: i === 5 ? null : 10 + i, name: `Bo${i} Lane`, level: i || undefined, sex: i % 2 ? 'female' : undefined },
    trip: { id: `t${k}`, party: [{ id: `r${k}_${i}` }, { id: `p${k}_${i}` }] },
    x: here.x + (rng() - 0.5) * 110 * N, z: here.z + (rng() - 0.5) * 110 * N, yaw: i % 3 ? rng() * 6 : undefined,
    standing: standings[(i + k) % 4], wanted: (i + k) % 5 === 0 ? `Halt, ${i}!` : null, dead: (i * k) % 7 === 3,
  }));
  const log = [], recs = [];
  let fighting = k % 2 === 0;
  const deps = {
    sceneOf: (x, z) => [x / N, 0, z / N],
    spawn: (cls, feet, o) => { log.push(['spawn', cls, feet, o]); if (k === 9) return null; const rec = { dead: false, inPool: true, entity: {} }; recs.push(rec); return rec; },
    inPool: (rec) => rec.inPool, remove: (rec) => { rec.inPool = false; log.push(['remove']); },
    relations: () => ({ standing: (id) => cands.find((c) => c.res.id === id).standing, note: (...a) => log.push(['note', ...a]) }),
    ready: () => true, fighting: () => fighting, deadAt: (res) => cands.find((c) => c.res.id === res.id).dead,
    wanted: (res) => cands.find((c) => c.res.id === res.id).wanted, say: (s) => log.push(['say', s]),
    slay: (res, t, seen) => log.push(['slay', res.id, t, seen]), killed: (res, t) => log.push(['killed', res.id, t]), died: (res, t) => log.push(['died', res.id, t]),
  };
  const rs = RS.createRoadStands(deps);
  rs.frame(cands, here, 3000, { dt: 1 });
  await settle();
  const stood = rs.stands().map((s) => [s.res.id, s.kind, s.failed]);
  recs.forEach((rec, i) => {
    if (i % 3 === 0) { rec.dead = true; rec.corpse = true; rec.killedBy = (i + k) % 2 ? 'player' : 'foe'; }
    if (i % 3 === 1 && k % 4 === 1) { rec.dead = true; }
  });
  fighting = false;
  for (let s = 0; s < 3; s++) rs.frame(cands, here, 3001 + s, { dt: 3, ground: k !== 11 });
  add('stands', [cands, here, k % 2 === 0, k === 9, k !== 11, k], { stood, log, left: rs.stands().map((s) => [s.res.id, s.calm]) });
}

// ── roadTeams: the wagons drawn, the horses capped, the boxes stood ──
add('teamConsts', [], { kind: RT.ROAD_WAGON_KIND, drawn: RT.WAGONS_DRAWN, bucket: RT.wagonBucket('k1') });
for (let k = 0; k < 6; k++) {
  const wagons = Array.from({ length: 3 + k * 2 }, (_, i) => {
    const feet = [rng() * 100, rng() * 4, rng() * 100];
    const flat = i % 4 === 2;
    return { key: `t${i}:w${i % 3}`, distM: Math.floor(rng() * 8) * 10, feet, front: flat ? [...feet] : [feet[0] + rng() * 3 - 1.5, feet[1] + rng() - 0.5, feet[2] + rng() * 3 - 1.5],
      yaw: rng() * 6, tier: i % 3, s: rng() * 40, moving: i % 3 === 1, hitched: i % 5 === 4 ? false : undefined };
  });
  const horses = wagons.map((w) => ({ key: w.key.replace(/:w(\d+)$/, ':h$1'), feet: [0, 0, 0], yaw: 0, moving: false, speed: 0 }));
  horses.push({ key: 'lone', feet: [0, 0, 0], yaw: 0, moving: false, speed: 0 });
  const drawnW = [], meshes = [];
  const parts = k === 5 ? null : { wheelRadius: 0.45, bounds: { min: [-1, 0, -2], max: [1, 2, 2] } };
  const pres = { partsOf: () => parts, drawWagon: (r, tex, position, rotation, tier, o, grow, kind, hitched) => { drawnW.push([position, rotation, tier, o.angle, grow, kind, hitched]); return true; }, hitchOfKind: () => (k === 2 ? 3.5 : k === 3 ? -1 : undefined) };
  const col = { addMesh: (b, p, i, m) => meshes.push([b, Array.from(m)]), removeBucket: () => {} };
  const rt = RT.createRoadTeams({ renderer: null, presentation: () => pres, collider: () => col });
  const ground = k !== 4, grow = k === 1 ? 1.5 : 1;
  rt.sync(horses, wagons, { dt: 0.1, ground, grow });
  rt.draw({});
  add('teams', [wagons, horses, parts, ground, grow, k], { drawn: drawnW, meshes, shown: rt.shown(), hitchN: rt.hitchN() });
}

console.log(`dfo-rulesj d_roads: ${write('d_roads.json')} cases`);
