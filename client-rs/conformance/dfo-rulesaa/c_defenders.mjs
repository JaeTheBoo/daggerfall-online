// The town's defenders and the villain hunt (crates/dfo-rulesaa spawn::{summon_defenders, stand_defender,
// hunt_guard}; roster::{Watch::dismiss_defenders, frighten, defender_count, any_watch_standing}): the real doors of a
// createCityGuards run in random orders over random streets - summons against live and dead threats, a raid's one
// defender in its band, the squad stood down and called back, a hunter on the ring, a crime's watch frightened off.
// Every die, stand and walker disabled is traced in order; the Rust replays it and ends on the same roster.
const { makeRig } = await import('./rig.mjs');
const { stubCollider, rosterOf } = await import('./common.mjs');
const { fieldOfView } = await import('../../../src/ui/viewSettings.js');
const { villainMirror } = await import('../../../src/systems/wild/villainHunt.js');
const { rulesaaCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesaaCases();
const rng = mulberry32(Number(process.env.RULESAA_SEED ?? 2103));
const r = (a) => Math.round((rng() * 2 - 1) * a * 100) / 100;
const fov = (fieldOfView() * 180) / Math.PI;
const flags = () => (rng() < 0.7 ? null : { isPlayerInsideDungeon: rng() < 0.2, isPlayerInside: rng() < 0.3 });

for (let street = 0; street < 50; street++) {
  let ee = null;
  const { g, trace } = makeRig(rng, { collider: stubCollider(rng), enterExitFlags: () => ee });
  for (let c = 0; c < 6; c++) {
    ee = flags();
    const feet = [r(60), r(2), r(60)];
    const a = r(3.2);
    const fwd = [Math.sin(a), 0, Math.cos(a)];
    const pool = Array.from({ length: Math.floor(rng() * 5) }, (_, i) => ({
      pos: rng() < 0.8 ? [feet[0] + r(70), feet[1] + r(2), feet[2] + r(70)] : [r(300), r(3), r(300)],
      fwdYaw: r(3.2), guard: rng() < 0.6,
      disable: () => trace.push(['dis', i]),
    }));
    const threats = Array.from({ length: Math.floor(rng() * 4) }, () => ({ ai: rng() < 0.9 ? { feet: [feet[0] + r(40), feet[1], feet[2] + r(40)] } : null, dead: rng() < 0.15 }));
    const live = threats.filter((t) => t?.ai?.feet && !t.dead).map((t) => t.ai.feet);
    const before = rosterOf(g);
    trace.length = 0;
    const k = rng();
    const kind = k < 0.35 ? 'summon' : k < 0.5 ? 'stand' : k < 0.65 ? 'hunt' : k < 0.8 ? 'dismiss' : k < 0.9 ? 'frighten' : 'crimeSpawn';
    const band = [5 + Math.floor(rng() * 10), 20 + Math.floor(rng() * 30)];
    const level = 1 + Math.floor(rng() * 40);
    const args = { feet, fwd, pool: pool.map(({ pos, fwdYaw, guard }) => ({ pos, fwdYaw, guard })), threats: live, ee, fov, before, band, level };
    let answer = null;
    if (kind === 'summon') answer = await g.summonDefenders({ playerFeet: feet, playerFwd: fwd, pool, threats });
    else if (kind === 'stand') {
      const back = g.guards.find((w) => !w.dead && w.leaving);
      const s = await g.standDefender({ playerFeet: feet, playerFwd: fwd, threats, minDistance: band[0], maxDistance: band[1] });
      answer = s == null ? null : s === back ? 'back' : true;
    } else if (kind === 'hunt') {
      const m = villainMirror({ level, skills: {}, stats: {} }, { skill: () => 40, stat: () => 50 });
      answer = (await g.huntGuard(feet, fwd, m)) != null;
    } else if (kind === 'dismiss') answer = g.dismissDefenders();
    else if (kind === 'frighten') answer = g.frighten(feet);
    else await g.spawnCityGuards(true, { playerFeet: feet, playerFwd: fwd, pool });
    add(kind, [args, [...trace]], { answer, after: rosterOf(g), defenders: g.defenderCount(), standing: g.anyWatchStanding(), active: g.activeCount() });
  }
}
console.log(`dfo-rulesaa c_defenders: ${write('c_defenders.json')} cases`);
