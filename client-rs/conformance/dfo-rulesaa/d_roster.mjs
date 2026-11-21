// The roster's frames and the damage door (crates/dfo-rulesaa roster::Watch::{begin_frame, walk_off, run_over,
// prune, door, fell, attacked_by_player}): one case is a whole street's script - the watch stood (a crime, the town's
// defenders, a hunter), its flags set at random (walking off, frightened, set upon, a Standard-Bearer, talked down),
// frames under a crime held or cleared, an arrest, a beast, a surrender shown, witnesses' countdowns arriving here or
// in another pixel, and blows of the player's, a peer's and a monster's. The Rust runs the same script on its roster.
const { makeRig } = await import('./rig.mjs');
const { stubCollider, rosterOf } = await import('./common.mjs');
const { fieldOfView } = await import('../../../src/ui/viewSettings.js');
const { villainMirror } = await import('../../../src/systems/wild/villainHunt.js');
const { rulesaaCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesaaCases();
const rng = mulberry32(Number(process.env.RULESAA_SEED ?? 2104));
const r = (a) => Math.round((rng() * 2 - 1) * a * 100) / 100;
const fov = (fieldOfView() * 180) / Math.PI;
const settle = async () => { for (let i = 0; i < 30; i++) await new Promise((res) => setImmediate(res)); };
const pick = (xs) => xs[Math.floor(rng() * xs.length)];

for (let street = 0; street < 26; street++) {
  const pe = { level: 1, reflexes: 2, skills: 30, stats: { strength: 50, agility: 50, luck: 50 }, crimeCommitted: 0, health: 100 };
  let pixel = 'p0', yaw = null, raid = false;
  const { g, trace } = makeRig(rng, {
    collider: stubCollider(rng), playerEntity: pe, currentPixelKey: () => pixel, raidHere: () => raid,
    extra: { groundStands: () => false, oneVoice: () => true, wantNpcBodies: () => false, viewYaw: () => yaw, makeAreaHostile: () => trace.push(['area']) },
  });
  const ops = [];
  const feet0 = [r(20), 0, r(20)];
  let next = null;
  for (let k = 0; k < 16; k++) {
    const kind = next ?? (k < 3 ? pick(['spawn', 'summon', 'hunt']) : pick(['spawn', 'summon', 'hunt', 'set', 'set', 'set', 'frame', 'frame', 'frame', 'door', 'door', 'witness', 'frighten', 'dismiss']));
    next = kind === 'witness' ? 'frame' : null;   // a countdown is met by the frames that run it out
    const feet = [feet0[0] + r(8), 0, feet0[2] + r(8)];
    const a = r(3.2);
    const fwd = [Math.sin(a), 0, Math.cos(a)];
    const pool = Array.from({ length: Math.floor(rng() * (kind === 'witness' ? 7 : 4)) }, (_, i) => ({
      pos: [feet[0] + r(50), 0, feet[2] + r(50)], fwdYaw: kind === 'witness' && rng() < 0.7 ? Math.PI + a : r(3.2), guard: kind === 'witness' ? rng() < 0.2 : rng() < 0.6, disable: () => trace.push(['dis', i]),
    }));
    const plain = pool.map(({ pos, fwdYaw, guard }) => ({ pos, fwdYaw, guard }));
    trace.length = 0;
    const op = { kind, feet, fwd };
    if (kind === 'spawn') { op.pool = plain; await g.spawnCityGuards(true, { playerFeet: feet, playerFwd: fwd, pool }); }
    else if (kind === 'witness') { op.pool = plain; op.pixel = pixel; await g.spawnCityGuards(false, { playerFeet: feet, playerFwd: fwd, pool }); }
    else if (kind === 'summon') {
      op.pool = plain; op.threats = [[feet[0] + r(30), 0, feet[2] + r(30)]];
      await g.summonDefenders({ playerFeet: feet, playerFwd: fwd, pool, threats: op.threats.map((f) => ({ ai: { feet: f } })) });
    } else if (kind === 'hunt') {
      op.level = 1 + Math.floor(rng() * 30);
      await g.huntGuard(feet, fwd, villainMirror({ level: op.level }, { skill: () => 40, stat: () => 50 }));
    } else if (kind === 'set') {
      if (!g.guards.length) continue;
      const i = Math.floor(rng() * g.guards.length), x = g.guards[i];
      op.i = i;
      op.set = { leaving: rng() < 0.4, fleeing: rng() < 0.2, fleeLeft: pick([0, 0, 1.5, -0.2]), defender: rng() < 0.4, bearer: rng() < 0.15, hostile: rng() < 0.85,
        ally: rng() < 0.3, target: pick([null, 'player', 'foe', 'deadFoe']), feet: [feet[0] + r(150), r(2), feet[2] + r(150)] };
      Object.assign(x, { leaving: op.set.leaving, fleeing: op.set.fleeing, defender: op.set.defender, raidBearer: op.set.bearer });
      x.ai.fleeLeft = op.set.fleeLeft; x.ai.isHostile = op.set.hostile;
      x.entity.team = op.set.ally ? 'PlayerAlly' : 'CityWatch';
      x.ai.target = op.set.target === 'player' ? { isPlayer: true } : op.set.target === 'foe' ? { dead: false, ai: { feet: [0, 0, 0] } } : op.set.target === 'deadFoe' ? { dead: true, ai: { feet: [0, 0, 0] } } : null;
      x.ai.feet.splice(0, 3, ...op.set.feet);
    } else if (kind === 'frame') {
      op.dt = pick([0.016, 2, 6, 12, 12]);
      op.crime = pick([0, 0, 4, 5]); op.arrested = rng() < 0.2; op.surrender = rng() < 0.5; op.viewYaw = rng() < 0.6 ? r(3.2) : null;
      pixel = op.pixel = rng() < 0.8 ? pixel : pick(['p0', 'p1']);
      yaw = op.viewYaw;
      Object.assign(pe, { crimeCommitted: op.crime, arrested: op.arrested, haveShownSurrenderDialogue: op.surrender, chargedCrime: 3, watchSlain: true });
      g.update(op.dt, feet, [feet[0], 1.6, feet[2]], {});
      await settle();
      op.out = { surrender: pe.haveShownSurrenderDialogue, charged: pe.chargedCrime, slain: pe.watchSlain };
    } else if (kind === 'door') {
      const live = g.guards.map((x, i) => i).filter((i) => !g.guards[i].dead);
      if (!live.length) continue;
      const i = pick(live), x = g.guards[i];
      raid = rng() < 0.3;
      op.i = i; op.dmg = pick([0, 3, 12, 40, 1000]); op.fromPlayer = rng() < 0.7; op.peer = !op.fromPlayer && rng() < 0.5; op.raid = raid;
      op.crime = pe.crimeCommitted = pick([0, 0, 4]); pe.watchSlain = false;
      op.hunterMark = !!x.entity.villainHunter; op.hp0 = x.entity.health; op.items = (x.entity.items ?? []).length;
      g.hurtGuard(x, op.dmg, feet, null, { fromPlayer: op.fromPlayer, peer: op.peer });
      op.out = { hp: x.entity.health, crime: pe.crimeCommitted, slain: pe.watchSlain, killedBy: x.killedBy ?? null, stripped: op.items > 0 && (x.entity.items ?? []).length === 0, area: trace.filter((e) => e[0] === 'area').length };
      await settle();
    } else if (kind === 'frighten') op.out = g.frighten(feet);
    else if (kind === 'dismiss') op.out = g.dismissDefenders();
    // a frame's own probes (the watch's spacing) are drawing, and a body's dice and ground (its kit, its marker) the
    // host's: the door rolls nothing of the law's
    op.trace = kind === 'door' ? [] : trace.filter((e) => e[0] !== 'area' && !((kind === 'frame' || kind === 'door') && (e[0] === 'ray' || e[0] === 'cover')));
    op.after = rosterOf(g);
    op.defenders = g.defenderCount();
    ops.push(op);
  }
  add('street', [fov, ops], null);
}
console.log(`dfo-rulesaa d_roster: ${write('d_roster.json')} cases`);
