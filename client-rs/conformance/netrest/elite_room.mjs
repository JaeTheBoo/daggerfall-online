// THE ROOMS' LAW held to the JS: client-rs/crates/dfo-netrest/tests/elite_room.rs reads fixtures/netrest/elite_room_*.json
// (split by archetype, each file under 1 MB). Run: node client-rs/conformance/netrest/elite_room.mjs
import { netCases } from './cases.mjs';
import * as R from '../../../src/net/eliteGates/egRoomLaw.js';

let s0 = 0x600d;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const plain = (v) => JSON.parse(JSON.stringify(v ?? null));
const kits = ['caverns', 'stacks', 'colonnade', 'ossuary', 'mist', 'gloam', 'eclipse', 'forge', 'clanpit', 'deep', 'nowhere'];

const parts = [['stair', 'tower', 'gallery'], ['cloister', 'broken', 'undercroft'], ['crossing', 'corridor', 'switchback', 'scarp']];
parts.forEach((kinds, pi) => {
  const { add, write } = netCases();
  if (pi === 0) {
    add('consts', [], plain({ v: R.EG_ROOM_V, rooms: R.EG_ROOMS, ways: R.EG_ROOM_WAYS, kinds: R.EG_ROOM_KINDS, names: R.EG_ROOM_NAMES,
      climb: [R.EG_CLIMB_HANG_CM, R.EG_CLIMB_GRIP_MS, R.EG_CLIMB_MMPS, R.EG_CLIMB_LEDGE_CM, R.EG_CLIMB_GRIP_QUARTERS, R.EG_CLIMB_PITCH_MIN_CM, R.EG_CLIMB_PITCH_CM, R.EG_CLIMB_PITCHES, R.EG_CLIMB_WAY_MAX_CM, R.EG_CLIMB_SIDE_PITCH_CM, R.EG_STAIR_FIFTHS, R.EG_ROOM_HEAD_CM, R.EG_ROOM_RAIL_CM, R.EG_ROOM_THRESHOLD_CM],
      side: R.EG_CLIMB_SIDE_CM, round: R.EG_ROUND, door: R.EG_ROOM_DOOR, window: R.EG_ROOM_WINDOW }));
    for (const n of [-5, 0, 1, 2, 3, 4, 15, 16, 17, 99, 100, 101, 1e6, 2.5, NaN]) add('isqrt', [n], R.egIsqrt(n));
    for (const r of [-301, -1, 0, 1, 300, 301, 1234]) add('stairrun', [r], R.egStairRun(r));
    for (const t of [-5, -1, 0, 1, 2, 3, 4, 7]) {
      add('turn', [t, 3, -7], R.egTurn(t, 3, -7));
      add('turn', [t, 0, 0], R.egTurn(t, 0, 0));
      for (const y of [0, 90, 180, 270, 360, -90, 45]) add('turnyaw', [t, y], R.egTurnYaw(t, y));
    }
    for (const y of [0, 44, 45, 90, 135, 180, 270, 359, -90, -45, 720]) {
      add('heading', [y], R.egHeadingOf(y));
      for (const h of [0, 1, 2, 3]) add('turnfor', [y, h], R.egTurnFor(y, h));
    }
    add('rect', [5, -3, -2, 7], R.egRect(5, -3, -2, 7));
    for (const k of [...R.EG_ROOM_KINDS, 'nope']) add('pairs', [k], plain(R.egRoomPairs(k)));
  }
  for (const k of kinds) {
    for (let d = 0; d < 6; d++) {
      // the die: its draws said, so the Rust replays them (an extreme die first and last)
      const seq = Array.from({ length: 12 }, () => (d === 0 ? 0 : d === 5 ? 0.999999 : rnd()));
      let i = 0;
      const p = R.egRoomDraw(k, () => seq[i++]);
      add('draw', [k, seq], p);
      const pairs = R.egRoomPairs(k);
      const pick = d < 3 ? pairs : pairs.filter((_, j) => j % 3 === d % 3);
      for (const [inI, outI] of pick.slice(0, d < 2 ? pairs.length : 2)) {
        const used = [inI, outI];
        const band = d % 4, kit = kits[(d * 3 + inI) % kits.length];
        const B = R.egRoomBuild(k, p, used, band, kit);
        const full = d < 2 && inI === pairs[0][0] && outI === pairs[0][1];
        add(full ? 'build' : 'buildsum', [k, p, used, band, kit], full ? B : sum(B));
        const t = (d + inI + outI) % 4;
        const T = R.egRoomTurned(B, inI, t);
        add(full ? 'turned' : 'turnedsum', [k, p, used, band, kit, inI, t], full ? T : sum(T));
        add('box', [k, p, used, band, kit, inI, t], R.egRoomBox(T));
        add('hero', [k, p, used, band, kit, inI, t, outI, [], `room:${k}`], R.egRoomHero(T, outI, [], `room:${k}`));
      }
    }
  }
  console.log(`netrest elite_room part ${pi + 1}: ${write(`elite_room_${pi + 1}.json`)} cases`);
});

// a room said in brief (its -0s kept: JSON.parse would lose them) (its counts, its way, its sockets, its climbs): the full room is said for the first pair of the
// first two draws; the rest by their parts the client reads most
function sum(B) {
  return ({ n: [B.floors.length, B.ramps.length, B.ceil.length, B.walls.length, B.wells.length, B.lights.length], sockets: B.sockets, way: B.way, climbs: B.climbs, alcoves: B.alcoves, vantage: B.vantage, walls: B.walls.filter((_, i) => i % 7 === 0), floors: B.floors.filter((_, i) => i % 3 === 0) });
}
