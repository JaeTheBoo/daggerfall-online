// src/ai/enhancedMotor.js against crates/dfo-rulesd/src/ai/enhanced_motor.rs: navWalkable as cases, and scripted runs of
// EnhancedEnemyAI on the motor level (ai_level.mjs) over a navmesh baked from the level's own soup, fresh (spans) or
// hydrated (walkmask). Each run records the soup the bake read, so the Rust bakes the same one; every frame writes the
// motor's state and the route's. The Enhanced AI switch is off here: the route is the motor's, not the brain's.
import { EnhancedEnemyAI, navWalkable, makeNavWorld } from '../../../src/ai/enhancedMotor.js';
import { navInputFromCollider, bakeSoup } from '../../../src/ai/nav/navBake.js';
import { bakeNavData, hydrateBakedNav } from '../../../src/ai/nav/navmesh.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { tickTactics } from '../../../src/ai/tactics.js';
import { rulesdCases, mulberry32, recorder } from './cases.mjs';
import { level, build, FIELDS } from './ai_level.mjs';

setPref('enhancedAI', false);

/** The level's soup (less `exclude`), baked as navClient bakes it; `hydrated` ships and hydrates it as a host does. */
function bake(col, exclude, anchor, hydrated) {
  const input = navInputFromCollider(col, { exclude: new Set(exclude) });
  const r = bakeSoup(input.positions, input.indices, { floor: input.minY - 10, anchor });
  let chf = r.chf;
  if (hydrated) {
    chf = hydrateBakedNav(bakeNavData(r.chf), r.cols);
    const floor = input.minY - 10;
    chf.ground = { at: () => floor, min: floor };
  }
  return { chf, soup: { positions: [...input.positions], indices: [...input.indices], minY: input.minY } };
}

// ---- navWalkable --------------------------------------------------------------------------------------------------
{
  const { add, write } = rulesdCases();
  const col = build(level());
  const R = mulberry32(7);
  for (const hydrated of [false, true]) {
    const { chf, soup } = bake(col, ['door'], [0, 0, 0], hydrated);
    add('soup', [hydrated], soup);
    for (let n = 0; n < 300; n++) {
      const x = R() < 0.1 ? [-31, 31, 6.1, 2.5][n % 4] : -32 + R() * 64;
      const z = R() < 0.1 ? [-31, 31, 0, -6.5][n % 4] : -32 + R() * 64;
      add('navWalkable', [hydrated, x, z], navWalkable(chf, x, z));
    }
  }
  console.log(`ai_enhanced_motor: ${write('ai_enhanced_motor.json')} cases`);
}

// ---- the scripted runs --------------------------------------------------------------------------------------------
const ROUTE = (ai) => [ai.path ? ai.path.map((p) => [p[0], p[1], p[2]]) : null, ai.pathI, ai.repathT, ai.pathEpoch ?? null,
  ai.stuckT, ai.lastX, ai.lastZ, ai._wasFollowing, ai.navStats.repaths, ai.navStats.fails, ai.navStats.stuckFires, ai.navStats.offMesh];

function run(name, spec) {
  const o = spec.offset ?? [0, 0, 0];
  const sh = (p) => p.map((v, i) => v + o[i]);
  const col = build(level(o));
  if (spec.doorOpen) col.removeBucket('door');
  const feet = sh(spec.feet);
  const { chf, soup } = bake(col, spec.exclude ?? [], feet, !!spec.hydrated);
  const world = makeNavWorld();
  let navOn = spec.navFrom == null;
  const motor = recorder(spec.seed);
  const goal = spec.navGoal ? sh(spec.navGoal) : null;
  const ai = new EnhancedEnemyAI(col, feet, spec.yaw ?? 0, {
    liveSpeed: spec.liveSpeed ?? 50, isHostile: spec.hostile ?? true, height: 1.8, rolls: motor.roll, isActionDoor: (k) => k === 'door',
    nav: () => (navOn ? chf : null), navWorld: world, navSeed: spec.navSeed ?? 0, navGoal: goal ? () => goal : null,
  });
  const sensesRolls = recorder(spec.seed + 1);
  const shared = { minute: undefined };
  let tallies = 0;
  const P = mulberry32(spec.seed + 2);
  let player = sh(spec.player);
  let heading = 0;
  const frames = [];
  for (let f = 0; f < spec.frames; f++) {
    const ev = (spec.events?.[f] ?? []).map((e) => ({ ...e }));
    for (const e of ev) {
      if (e.k === 'hostile') ai.makeHostileToPlayer(e.ticks, player);
      if (e.k === 'follow') ai.follow = { feet: () => player, trail: () => [], stop: e.stop };
      if (e.k === 'standAt') ai.standAt(sh(e.feet));
      if (e.k === 'resume') ai.resumeLive();
      if (e.k === 'epoch') world.navEpoch++;
      if (e.k === 'navOn') navOn = true;
      if (e.k === 'navOff') navOn = false;
    }
    if (spec.walk) {
      if (P() < 0.03) heading += (P() - 0.5) * 2;
      player = [player[0] + Math.sin(heading) * spec.walk / 60, player[1], player[2] + Math.cos(heading) * spec.walk / 60];
      for (const k of [0, 2]) {
        const lo = -24 + o[k], hi = 24 + o[k];
        if (player[k] < lo || player[k] > hi) { heading += Math.PI; player[k] = Math.max(lo, Math.min(hi, player[k])); }
      }
    }
    // the host refills the budget each frame; a starved frame now and then
    world.pathBudget = spec.starve && f % spec.starve === 0 ? 0 : world.budgetPerFrame;
    const senses = {
      gameMinutes: Math.floor(f / 40), playerStealth: 40, movingLessThanHalfSpeed: false, playerBlending: false,
      playerInvisible: false, playerShade: false, sharedStealth: shared, tallyStealth: () => tallies++, rolls: sensesRolls.roll,
      insideDungeonCastle: false,
    };
    ai.update(1 / 60, player, senses, false, false);
    tickTactics(1 / 60);
    frames.push({ ev, player: [...player], nav: navOn, budget: world.pathBudget, epoch: world.navEpoch,
      motorRolls: motor.rolls.splice(0), sensesRolls: sensesRolls.rolls.splice(0), tallies, s: FIELDS(ai), r: ROUTE(ai) });
  }
  return { name, spec: { ...spec, soup }, frames };
}

const runs = [
  // behind the wall, its doorway shut in the bake: the route goes round its end
  ['around', { seed: 51, frames: 420, feet: [-2, 0, 0], player: [12, 0, 8], exclude: [], events: { 0: [{ k: 'hostile', ticks: 400 }], 300: [{ k: 'standAt', feet: [-4, 0, -14] }] } }],
  // the door open and out of the bake, hydrated: through the doorway, a walking player, starved frames, an epoch
  ['doorway', { seed: 52, frames: 480, feet: [0, 0, 8], player: [12, 0, -3], walk: 1.5, doorOpen: true, exclude: ['door'], hydrated: true, starve: 7, events: { 0: [{ k: 'hostile', ticks: 600 }], 200: [{ k: 'epoch' }], 330: [{ k: 'resume' }], 340: [{ k: 'hostile', ticks: 600 }] } }],
  // the pillar out of the bake: the route runs into it and the classic detour takes it round
  ['pillar', { seed: 53, frames: 360, feet: [2.5, 0, -11], player: [2.5, 0, -2], exclude: ['door', 'pillar'], navSeed: 128, events: { 0: [{ k: 'hostile', ticks: 600 }] } }],
  // a foe slowed to a crawl makes no progress on its route: the stuck watch nudges it, by the ledge's drop and away
  ['rooted', { seed: 54, frames: 300, feet: [-12.6, 2, -5], player: [-12.6, 2, 5], liveSpeed: -149.6, exclude: ['door'], events: { 0: [{ k: 'hostile', ticks: 600 }] } }],
  ['rooted2', { seed: 59, frames: 300, feet: [-17, 0, 9], player: [-17, 0, 18], liveSpeed: -149.6, navSeed: 128, exclude: ['door'], hydrated: true, events: { 0: [{ k: 'hostile', ticks: 600 }] } }],
  // the goal on the tower with no navGoal: no route, the back-off
  ['island', { seed: 60, frames: 200, feet: [8, 0, 8], player: [16, 7, 16], exclude: ['door'], events: { 0: [{ k: 'hostile', ticks: 600 }] } }],
  // a follower routed to its leader behind the wall, with no trail
  ['follow', { seed: 55, frames: 420, feet: [-2, 0, 0], player: [10, 0, 6], hostile: false, exclude: [], walk: 1, events: { 0: [{ k: 'follow', stop: 2.5 }] } }],
  // the goal on the tower, off the mesh: the host's navGoal names the foot of it
  ['offmesh', { seed: 56, frames: 360, feet: [4, 0, 4], player: [16, 7, 16], exclude: ['door'], navGoal: [13.4, 0, 16], events: { 0: [{ k: 'hostile', ticks: 600 }] } }],
  // the bake lands late, goes and comes back
  ['late', { seed: 57, frames: 360, feet: [-6, 0, 9], player: [12, 0, 4], navFrom: 60, exclude: [], events: { 0: [{ k: 'hostile', ticks: 600 }], 60: [{ k: 'navOn' }], 200: [{ k: 'navOff' }], 230: [{ k: 'navOn' }] } }],
  // TAMRIEL-WIDE: the level far past the Iliac Bay
  ['far', { seed: 58, frames: 360, offset: [409600, 12, -307200], feet: [-2, 0, 0], player: [12, 0, 8], exclude: [], hydrated: true, events: { 0: [{ k: 'hostile', ticks: 400 }] } }],
];
const N = 4;
const files = Array.from({ length: N }, () => []);
runs.forEach(([name, spec], i) => files[i % N].push(run(name, spec)));
files.forEach((rs, i) => {
  const c = rulesdCases();
  for (const x of rs) c.add('run', [x.name, x.spec], x.frames);
  console.log(`ai_enhanced_motor_runs${i}: ${c.write(`ai_enhanced_motor_runs${i}.json`)} cases`);
});
