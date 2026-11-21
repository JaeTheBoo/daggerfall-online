// The crime response (crates/dfo-rulesaa spawn::spawn_city_guards, make_npc_guards_into_enemies): the real
// spawnCityGuards and makeNpcGuardsIntoEnemies of a createCityGuards over random streets - walkers and guards near and
// far, the player inside a shop or a dungeon, a building's doors - run two to four calls a street so the cap bites.
// Every die, sight ask, stand and walker disabled is traced in order; the Rust replays it and ends on the same roster.
const { makeRig } = await import('./rig.mjs');
const { stubCollider, rosterOf } = await import('./common.mjs');
const { fieldOfView } = await import('../../../src/ui/viewSettings.js');
const { rulesaaCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesaaCases();
const rng = mulberry32(Number(process.env.RULESAA_SEED ?? 2102));
const r = (a) => Math.round((rng() * 2 - 1) * a * 100) / 100;
const fov = (fieldOfView() * 180) / Math.PI;
const flags = () => (rng() < 0.3 ? null : {
  isPlayerInsideDungeon: rng() < 0.1, isPlayerInside: rng() < 0.3, insideOpenShop: rng() < 0.4, insideTavern: rng() < 0.3, insideResidence: rng() < 0.3,
});
const door = () => {
  const m = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, r(10), r(2), r(10), 1];
  return { matrix: m, centre: { x: r(1), y: r(2), z: r(1) }, normal: { x: r(1), y: 0, z: r(1) }, size: { x: 1, y: 2, z: 0.2 } };
};

for (let street = 0; street < 110; street++) {
  let ee = flags();
  const { g, trace } = makeRig(rng, { collider: stubCollider(rng), enterExitFlags: () => ee });
  const calls = 2 + Math.floor(rng() * 3);
  for (let c = 0; c < calls; c++) {
    ee = flags();
    const feet = [r(60), r(2), r(60)];
    const a = r(3.2);
    const fwd = [Math.sin(a), 0, Math.cos(a)];
    const pool = Array.from({ length: Math.floor(rng() * 7) }, (_, i) => ({
      pos: rng() < 0.8 ? [feet[0] + r(70), feet[1] + r(2), feet[2] + r(70)] : [r(300), r(3), r(300)],
      fwdYaw: r(3.2), guard: rng() < 0.5,
      disable: () => trace.push(['dis', i]),
    }));
    const interior = rng() < 0.2 ? { doors: Array.from({ length: Math.floor(rng() * 3) }, door), origin: [r(3), 0, r(3)], eligible: rng() < 0.7 } : null;
    const before = rosterOf(g);
    trace.length = 0;
    const kind = rng() < 0.15 ? 'make' : 'spawn';
    const immediate = rng() < 0.5;
    const doors = interior?.doors.map((d) => ({ matrix: d.matrix, centre: [d.centre.x, d.centre.y, d.centre.z], normal: [d.normal.x, d.normal.y, d.normal.z], size: [1, 2, 0.2] }));
    const args = { feet, fwd, pool: pool.map(({ pos, fwdYaw, guard }) => ({ pos, fwdYaw, guard })), ee, fov, before, immediate,
      interior: interior && { doors, origin: interior.origin, eligible: interior.eligible } };
    let answer = null;
    if (kind === 'make') answer = await g.makeNpcGuardsIntoEnemies({ pool, playerFeet: feet });
    else await g.spawnCityGuards(immediate, { playerFeet: feet, playerFwd: fwd, pool, interior });
    add(kind, [args, [...trace]], { answer, after: rosterOf(g) });
  }
}
console.log(`dfo-rulesaa b_spawn: ${write('b_spawn.json')} cases`);
