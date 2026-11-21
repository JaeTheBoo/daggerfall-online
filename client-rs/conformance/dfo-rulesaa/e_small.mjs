// The watch's smaller laws (crates/dfo-rulesaa roster::{zone_watch, fall_damage, led_health, player_spares,
// player_spares_person, Watch::saved}, civil::{civilian_hit, swing_view}): a watchman posted k times as strong (the
// same dice with and without k), his fall's bill through a real frame, the server's health taken, whom the player's
// blows spare, the swing at the street's walkers (murder, assault, a spared body, a wall), how a swing sees each
// watchman, and whom a save keeps.
const { makeRig } = await import('./rig.mjs');
const { stubCollider, rosterOf } = await import('./common.mjs');
const { setValue } = await import('../../../src/systems/settings/settings.js');
const { rulesaaCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesaaCases();
const rng = mulberry32(Number(process.env.RULESAA_SEED ?? 2105));
const r = (a) => Math.round((rng() * 2 - 1) * a * 100) / 100;
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const settle = async () => { for (let i = 0; i < 30; i++) await new Promise((res) => setImmediate(res)); };
const pe = () => ({ level: 1, reflexes: 2, skills: 30, stats: { strength: 50, agility: 50, luck: 50 }, crimeCommitted: 5, health: 100, maxHealth: 100 });
const RANDOM = Math.random;

// ZONE-WATCH: one die for the watchman's sheet (Math.random) and the pool's (rand), run twice
for (let k = 0; k < 40; k++) {
  const seed = 9000 + k, scale = pick([1, 0.5, 2, 10, 3.5, NaN]);
  const sheet = async (s) => {
    Math.random = mulberry32(seed);
    const { g } = makeRig(mulberry32(seed), { guardScale: () => s });
    const x = await g.spawnCityGuard([0, 0, 0], 0);
    Math.random = RANDOM;
    return [x.entity.maxHealth, x.entity.health, x.entity.damageScale ?? null, x.entity.healthMult ?? null, !!x.entity.zoneWatch];
  };
  add('zone', [scale, await sheet(1)], await sheet(scale));
}

for (let street = 0; street < 30; street++) {
  const p = pe();
  let raid = false, fight = false;
  const { g, trace } = makeRig(rng, { collider: stubCollider(rng), playerEntity: p, raidHere: () => raid, fightHere: () => fight,
    extra: { groundStands: () => false, oneVoice: () => true, wantNpcBodies: () => false } });
  const feet = [r(10), 0, r(10)];
  await g.spawnCityGuards(true, { playerFeet: feet, playerFwd: [0, 0, 1], pool: [] });
  await g.summonDefenders({ playerFeet: feet, pool: [], threats: [{ ai: { feet: [feet[0] + 5, 0, feet[2]] } }] });
  // the fall: a landing past the threshold bills through his own door
  const x = g.guards.find((w) => !w.dead && !w.defender);
  if (x) {
    x.entity.health = x.entity.maxHealth = 10000;
    const fall = pick([3, 5, 5.5, 6.19, 12, 40.7]);
    x.ai.landedFall = fall;
    g.update(0.016, feet, [feet[0], 1.6, feet[2]], {});
    add('fall', [fall, 10000], x.entity.health);
  }
  // the server's health
  for (const w of g.guards.slice(0, 2)) {
    const a = [pick([50, 80]), pick([50, 80]), pick([0, 0.5, 1, 120, NaN]), pick([10, 60, 90, NaN, Infinity]), rng() < 0.5];
    [w.entity.maxHealth, w.entity.health, w._gsHealth] = [a[0], a[1], a[4]];
    g.ledSync(w, { k: a[2], h: a[3] });
    add('led', a, [w.entity.maxHealth, w.entity.health]);
  }
  // whom the blows spare, and the swing's view of each watchman
  for (let k = 0; k < 3; k++) {
    const protection = rng() < 0.5;
    raid = rng() < 0.3; fight = rng() < 0.5;
    setValue('MeleeAttacks', 'MeleeAttackFriendlyProtection', protection ? 'True' : 'False');
    for (const w of g.guards) if (rng() < 0.2) w.defender = !w.defender;
    add('spares', [protection, raid, fight, g.guards.map((w) => w.defender)], [g.guards.map((w) => g.playerSpares(w)), g.playerSparesPerson({})]);
    const eye = [feet[0] + r(3), 1.6, feet[2] + r(3)];
    const seen = [];
    const weapon = { resolveHit: (live, _pe, canSee) => { for (const w of live) seen.push([g.guards.indexOf(w), canSee(w)]); return []; }, strikingWeapon: null, weapon: null };
    trace.length = 0;
    g.resolvePlayerHit(weapon, eye, [0, 0, 1], feet, (c) => c[0] > eye[0]);
    add('view', [eye, protection, raid, rosterOf(g), trace.filter((e) => e[0] === 'ray')], [...seen]);
    // the swing at the street's walkers
    const look = [Math.sin(r(3.2)), r(0.3), 0];
    look[2] = Math.cos(Math.asin(look[0]));
    const pool = Array.from({ length: Math.floor(rng() * 4) }, (_, i) => ({
      pos: [eye[0] + look[0] * (0.5 + rng() * 3) + r(0.4), 0, eye[2] + look[2] * (0.5 + rng() * 3) + r(0.4)], fwdYaw: 0, guard: rng() < 0.4,
      disable: () => trace.push(['dis', i]),
    }));
    const defenders = g.guards.filter((w) => !w.dead && w.defender).map((w) => [...w.ai.feet]);
    if (rng() < 0.3 && defenders.length === 0 && g.guards.length) {
      const w = g.guards.find((v) => !v.dead);
      if (w) { w.defender = true; w.ai.feet.splice(0, 3, eye[0] + look[0], 0, eye[2] + look[2]); defenders.push([...w.ai.feet]); }
    }
    trace.length = 0;
    const res = await g.resolveCivilianHit(weapon, eye, look, feet, pool, {});
    await settle();
    const ray = trace.find((e) => e[0] === 'ray') ?? null;
    const dis = trace.find((e) => e[0] === 'dis');
    const out = res === false ? 'missed' : res.spared ? 'spared' : `${res.crime}:${dis?.[1] ?? -1}`;
    add('civil', [eye, look, pool.map((q) => [q.pos, q.guard]), defenders, ray, raid || (protection && fight)], out);
    p.crimeCommitted = 5;
  }
  // whom a save keeps
  for (const w of g.guards) { if (rng() < 0.3) w.fleeing = true; if (rng() < 0.2) w.dead = true; }
  add('saved', [rosterOf(g)], g.snapshotWorld((f) => ({ x: f[0], z: f[2] })).map((s) => s.nativeX));
}
console.log(`dfo-rulesaa e_small: ${write('e_small.json')} cases`);
