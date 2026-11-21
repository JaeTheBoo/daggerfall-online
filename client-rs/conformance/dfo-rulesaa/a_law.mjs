// The indoor watch's fan (crates/dfo-rulesaa law::indoor_watch_spot): the real indoorWatchSpot over random doors and
// lanes, with no collider, and with a stub collider whose floor and walls are plain arithmetic the Rust test repeats
// (the floor at y = floor(x) * 0.25; a step past x = 3 is not grounded; a sideways step over 1.5 answers nothing).
await import('../../../test/modsOff.js');
const C = await import('../../../src/scenes/cityGuards.js');
const { rulesaaCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesaaCases();
const rng = mulberry32(Number(process.env.RULESAA_SEED ?? 2101));
const r = (a) => Math.round((rng() * 2 - 1) * a * 1000) / 1000;
const stub = {
  raycast: (o, d, max) => {
    const drop = o[1] - Math.floor(o[0]) * 0.25;
    return d[1] < 0 && drop >= 0 && drop <= max ? drop : Infinity;
  },
  move: (spot, dx, _dy, dz) => {
    spot[0] += dx;
    spot[2] += dz;
    if (Math.abs(dz) > 1.5) return null;
    return { grounded: !(spot[0] > 3) };
  },
};
add('consts', [], [C.GUARD_INDOOR_DOOR_OFFSET, C.GUARD_INDOOR_INSET, C.GUARD_INDOOR_LANE, C.GUARD_NPC_SPAWN_RANGE, C.GUARD_BEHIND_ANGLE, C.GUARD_SEEN_ANGLE, C.GUARD_FALLBACK_MIN_DIST, C.GUARD_FALLBACK_MAX_DIST, C.GUARD_PLACE_ATTEMPTS, C.MAX_ACTIVE_GUARD_SPAWNS, C.GUARD_MOBILE_TYPE, C.FRIGHTENED_RUN_SECONDS, C.DEFENDER_LEAVE_LEG_SECONDS]);
for (let k = 0; k < 400; k++) {
  const at = [r(6), r(3), r(6)];
  const n = rng() < 0.1 ? [0, 1, 0] : [r(1), r(0.2), r(1)];
  const i = Math.floor(rng() * 7);
  const withCol = rng() < 0.6;
  add('spot', [at, n, i, withCol], C.indoorWatchSpot(at, n, i, withCol ? stub : null));
}
console.log(`dfo-rulesaa a_law: ${write('a_law.json')} cases`);
