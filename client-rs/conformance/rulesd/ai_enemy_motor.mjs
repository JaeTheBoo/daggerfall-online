// src/characters/enemy/enemyMotor.js against crates/dfo-rulesd/src/ai/enemy_motor.rs: the exported laws as cases, and
// scripted runs of EnemyAI on one small level built on a real collider.js Collider (a floor, a wall with a door, a
// ledge, a ramp, a pillar, a pool), the Rust building the same level on dfo-motor's Collider. Each run drives update()
// frame by frame with recorded dice and writes every frame's state. The Enhanced AI switch is off here (the classic
// motor); ai_tactics_brain.mjs runs it on.
import { Collider } from '../../../src/player/collider.js';
import * as M from '../../../src/characters/enemy/enemyMotor.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { tickTactics } from '../../../src/ai/tactics.js';
import { rulesdCases, mulberry32, recorder } from './cases.mjs';

setPref('enhancedAI', false);
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

/** The level, as named buckets of triangles (x, y, z per corner), shifted by `o` (a run past the Iliac Bay). */
export function level(o = [0, 0, 0]) {
  const buckets = {};
  const put = (key) => (buckets[key] ??= []);
  const quad = (key, a, b, c, d) => {
    const t = put(key);
    for (const p of [a, b, c, a, c, d]) t.push(p[0] + o[0], p[1] + o[1], p[2] + o[2]);
  };
  const box = (key, x0, z0, x1, z1, y0, y1) => {
    quad(key, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
    quad(key, [x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]);
    quad(key, [x0, y0, z1], [x0, y1, z1], [x1, y1, z1], [x1, y0, z1]);
    quad(key, [x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]);
    quad(key, [x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]);
  };
  quad('floor', [-30, 0, -30], [-30, 0, 30], [30, 0, 30], [30, 0, -30]);
  box('wall', 6, -12, 6.3, -1, 0, 3); // a wall at x = 6 with a doorway at z -1..1
  box('wall', 6, 1, 6.3, 12, 0, 3);
  box('door', 6.05, -1, 6.25, 1, 0, 2.4); // the action door in it
  box('ledge', -20, -6, -12, 6, 0, 2); // a 2 m platform
  quad('ramp', [-4, 0, 12], [0, 0, 12], [0, 2, 18], [-4, 2, 18]); // a ramp up to a landing
  box('ramp', -4, 18, 0, 22, 0, 2);
  box('pillar', 2, -7, 3, -6, 0, 3);
  box('tower', 14, 14, 18, 18, 0, 7); // a drop past the fall damage threshold
  return buckets;
}

function build(buckets, ground) {
  const col = new Collider(ground ? (x, z) => 0.02 * (x - ground) : undefined);
  for (const [k, t] of Object.entries(buckets)) col.addMesh(k, t, t.map((_, i) => i).filter((i) => i < t.length / 3), IDENTITY);
  // dfo-motor's MoveOut carries no `sides` (CollidedSides), so the door crouch never starts on the Rust side: it is
  // dropped here too, and tests/ai_enemy_motor.rs holds HeightAdjust on its own.
  const move = col.move.bind(col);
  col.move = (...a) => ({ ...move(...a), sides: false });
  return col;
}

const { add, write } = rulesdCases();
const R = mulberry32(5);
const r = (a, b) => a + R() * (b - a);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const v3 = (p) => (p ? [p[0], p[1], p[2]] : null);

// ---- the exported laws ------------------------------------------------------------------------------------------
for (let n = 0; n < 120; n++) {
  const d = pick([r(0, 40), r(0, 2), NaN, Infinity, -0, 25.6, 1024 * 0.025]);
  const s = pick([r(0, 100), 0, 100, -5, NaN]);
  add('stealthChance', [d, s], M.stealthChance(d, s));
}
for (const slow of [true, false]) for (const met of [true, false]) for (const min of [0, 1, 2, 3, 7.5, -1, NaN, 2 ** 33 + 1])
  add('stealthMinute', [slow, met, min], M.stealthMinute(slow, met, min));
for (let n = 0; n < 300; n++) {
  const dist = pick([r(0, 30), r(0, 120), 27.35, 1094 * 0.025, 0]);
  const y = pick([r(-dist, dist), r(-25, 25), -0, 0]);
  const type = pick([0, 1, 2, 3, 4, 5, 6, 7, 35, -1, 1.5, NaN]);
  const already = R() < 0.5, inside = R() < 0.8;
  add('wouldBeSpawnedInClassic', [dist, y, already, type, inside], M.wouldBeSpawnedInClassic(dist, y, already, type, inside));
}
for (let n = 0; n < 80; n++) {
  const flags = { invisible: R() < 0.2, blending: R() < 0.4, shade: R() < 0.4 };
  const roll = R();
  const sees = R() < 0.2;
  let drew = false;
  const got = M.blockedByIllusionEffect(sees, flags, () => { drew = true; return roll; });
  add('blockedByIllusionEffect', [sees, flags, roll], [got, drew]);
}
for (let n = 0; n < 150; n++) {
  const yaw = pick([r(-7, 7), 0, Math.PI, -Math.PI, 1e6]);
  const dx = pick([r(-5, 5), 0, -0]), dz = pick([r(-5, 5), 0]);
  const deg = pick([5.625, 22.5, 90, 20, 0, 360]);
  add('withinYaw', [yaw, dx, dz, deg], M.withinYaw(yaw, dx, dz, deg));
  add('turnTowards', [yaw, dx, dz, deg], M.turnTowards(yaw, dx, dz, deg));
  add('yawOf', [dx, dz], M.yawOf(dx, dz));
}
for (const v of [0, 50, -150, 100.5, NaN]) add('enemyMoveSpeed', [v], M.enemyMoveSpeed(v));
for (const v of [0, 0.01, 1 / 60, 0.05, 0.1, 1, -1, NaN]) add('foeFrameDt', [v], M.foeFrameDt(v));
for (const deg of [0, 45, -45, 90, 135, 180, 315, -270, 22.5]) {
  const dir = [r(-1, 1), r(-0.3, 0.3), r(-1, 1)];
  add('rotY', [dir, deg], M.EnemyAI._rotY(dir, deg));
}
for (let n = 0; n < 40; n++) {
  const door = R() < 0.9 ? { state: pick(['start', 'end', 'moving']), currentLockValue: pick([0, 0, 5, undefined]), center: [r(4, 8), r(0, 2), r(-2, 2)] } : null;
  const feet = [r(3, 9), 0, r(-2, 2)], can = R() < 0.8, fires = R() < 0.7;
  let asked = 0;
  const got = M.openDoorsStep(feet, can, door, () => { asked++; return fires; });
  add('openDoorsStep', [feet, can, door ? { ...door, currentLockValue: door.currentLockValue ?? null } : null, fires], [got, asked]);
}

// sight and hearing on the level
const LEVEL = level();
const col = build(LEVEL);
for (let n = 0; n < 200; n++) {
  const feet = [r(-25, 25), pick([0, 0, 2, 1]), r(-25, 25)];
  const tf = [r(-25, 25), pick([0, 0, 2]), r(-25, 25)];
  const yaw = r(-Math.PI, Math.PI), h = pick([1.8, 0.9, 2.6]), th = pick([1.8, 0.9]);
  const radius = pick([undefined, 10, -1]);
  const blk = { key: null };
  const seen = M.canSeeTarget(col, feet, yaw, h, tf, th, blk, null, radius);
  const plain = M.canSeeTarget(col, feet, yaw, h, tf, th, null, null, radius);
  const dist = Math.hypot(tf[0] - feet[0], tf[1] - feet[1], tf[2] - feet[2]);
  add('canSeeTarget', [feet, yaw, h, tf, th, radius ?? null], [seen, blk.key, plain]);
  add('canHearTarget', [feet, h, tf, dist, h / 2, th / 2], M.canHearTarget(col, feet, h, tf, dist, h / 2, th / 2));
}
console.log(`ai_enemy_motor: ${write('ai_enemy_motor.json')} cases`);

// ---- the scripted runs ------------------------------------------------------------------------------------------
const FIELDS = (ai) => [
  ai.feet[0], ai.feet[1], ai.feet[2], ai.yaw, ai.moving, ai.detected, ai.inSight, ai.obstacleDetected, ai.fallDetected,
  ai.giveUpTimer, ai.avoidObstaclesTimer, v3(ai.destination), ai.searchMult, ai.velY, ai.isGrounded, ai.lastHadLOSTimer,
  ai.doorKey ?? null, ai.landedFall, ai.wouldBeSpawned, ai.hasEncounteredPlayer, ai.justEncountered, ai.canAct ?? null,
  ai.hurtKnock, ai.knockbackSpeed, ai.fleeLeft, ai.walkArrived ?? null, v3(ai.predictedTargetPos), ai.stopDistance,
  ai.lastGroundedY, ai._dist, ai._following, ai.checkingClockwise, v3(ai.detourDestination), ai.foundDoor,
];

/** One run: a foe, a player walking a path, events by frame. The JS drives; the frames go to the fixture. */
function run(name, spec) {
  const o = spec.offset ?? [0, 0, 0];
  const buckets = level(o);
  const col = build(buckets, spec.ground);
  const motor = recorder(spec.seed);
  const water = spec.water ? (x, z) => (x < -24 + o[0] ? 3 + o[1] : null) : null;
  const ai = new M.EnemyAI(col, spec.feet.map((v, i) => v + o[i]), spec.yaw ?? 0, {
    ...spec.opts, rolls: motor.roll, waterSurfaceY: water, isActionDoor: (k) => k === 'door',
    canCastRangedSpell: () => !!spec.caster, hasMagickaToCast: () => !!spec.magicka,
  });
  const sensesRolls = recorder(spec.seed + 1);
  const shared = { minute: undefined };
  let tallies = 0;
  let trail = [];
  let seat = null;
  ai.seat = () => seat;
  const frames = [];
  const P = mulberry32(spec.seed + 2);
  let player = spec.player.map((v, i) => v + o[i]);
  let heading = spec.heading ?? 0;
  for (let f = 0; f < spec.frames; f++) {
    const ev = (spec.events?.[f] ?? []).map((e) => ({ ...e }));
    for (const e of ev) {
      if (e.k === 'knock') { ai.knockbackSpeed = e.speed; ai.knockbackDir = e.dir; }
      if (e.k === 'flee') ai.flee(e.from.map((v, i) => v + o[i]), e.seconds, e.pace);
      if (e.k === 'walkTo') ai.walkTo(e.point.map((v, i) => v + o[i]), { pace: e.pace });
      if (e.k === 'hostile') ai.makeHostileToPlayer(e.ticks, e.feet ? e.feet.map((v, i) => v + o[i]) : null);
      if (e.k === 'levitate') ai.levitating = e.on;
      if (e.k === 'openDoor') col.removeBucket('door');
      if (e.k === 'follow') ai.follow = { feet: () => player, trail: () => trail, stop: e.stop, leash: e.leash };
      if (e.k === 'offset') { ai.offsetOrigin(e.o); player = player.map((v, i) => v + e.o[i]); }
      if (e.k === 'resume') ai.resumeLive();
      if (e.k === 'seat') seat = e.on ? { feet: player.map((v, i) => v + [1, 0, 0][i]), yaw: 0.5 } : null;
      if (e.k === 'hostileFlag') ai.isHostile = e.on;
    }
    // the player walks: a heading that turns now and then, at a run, its trail a crumb a metre
    if (spec.walk !== false) {
      if (P() < 0.03) heading += (P() - 0.5) * 2;
      const sp = spec.speed ?? 4;
      player = [player[0] + Math.sin(heading) * sp / 60, player[1], player[2] + Math.cos(heading) * sp / 60];
      for (const k of [0, 2]) {
        const lo = -24 + o[k], hi = 24 + o[k];
        if (player[k] < lo || player[k] > hi) { heading += Math.PI; player[k] = Math.max(lo, Math.min(hi, player[k])); }
      }
      const last = trail[trail.length - 1];
      if (!last || Math.hypot(last[0] - player[0], last[2] - player[2]) >= 1) trail = [...trail.slice(-40), [...player]];
    }
    const dt = spec.dts ? spec.dts[f % spec.dts.length] : 1 / 60;
    const paralyzed = !!spec.paralyzed?.(f), paused = !!spec.paused?.(f);
    let senses = null;
    if (spec.senses) {
      senses = {
        gameMinutes: Math.floor(f / 40), playerStealth: spec.stealth ?? 40, movingLessThanHalfSpeed: f % 120 < 60,
        playerBlending: !!spec.blending, playerInvisible: !!spec.invisible?.(f), playerShade: !!spec.shade,
        sharedStealth: shared, tallyStealth: () => tallies++, rolls: sensesRolls.roll,
        insideDungeonCastle: !!spec.castle, playerHeight: spec.crouch?.(f) ? 0.9 : undefined, playerUnseen: !!spec.unseen?.(f),
      };
    }
    let armed = null;
    if (spec.armed && senses) {
      const foe = Math.floor(f / 90) % 2 === 1;
      DUMMY.ai.feet[0] = -2 + o[0] + Math.sin(f / 50) * 6; DUMMY.ai.feet[2] = -12 + o[2] + Math.cos(f / 50) * 4;
      senses.targeting = (a) => { a.target = foe ? DUMMY : PLAYER; };
      armed = { foe, feet: [...DUMMY.ai.feet] };
    }
    const held = !!spec.hold?.(f);
    if (held) ai.holdFrame();
    else ai.update(dt, player, senses, paralyzed, paused);
    tickTactics(dt);
    let shot = null;
    if (spec.shoot && f % 37 === 36) shot = [ai.hasClearPathToShootProjectile(35, 0, 0.15), v3(ai.predictNextTargetPos(25))];
    frames.push({
      ev, dt, player: [...player], paralyzed, paused, held,
      senses: senses && { gameMinutes: senses.gameMinutes, playerStealth: senses.playerStealth, moving: senses.movingLessThanHalfSpeed,
        blending: senses.playerBlending, invisible: senses.playerInvisible, shade: senses.playerShade, castle: senses.insideDungeonCastle,
        playerHeight: senses.playerHeight ?? null, unseen: senses.playerUnseen }, trail: ai.follow ? trail.map((c) => [...c]) : null,
      seat: seat ? { feet: seat.feet, yaw: seat.yaw } : null, armed,
      motorRolls: motor.rolls.splice(0), sensesRolls: sensesRolls.rolls.splice(0), tallies, shot, s: FIELDS(ai),
    });
  }
  return { name, spec: { ...spec, paralyzed: undefined, paused: undefined, crouch: undefined, invisible: undefined, unseen: undefined, hold: undefined }, frames };
}

const PLAYER = { isPlayer: true };
const DUMMY = { ai: { feet: [0, 0, 0], height: 1.2, centreOffset: 0.6 }, entity: { skills: 30 }, concealment: () => ({ blending: true }) };
const OPTS = (o = {}) => ({ liveSpeed: 50, isHostile: true, height: 1.8, ...o });
const runs = [
  ['chase', { seed: 11, frames: 420, feet: [-5, 0, 0], player: [3, 0, 4], opts: OPTS(), senses: true, events: { 0: [{ k: 'hostile', ticks: 200, feet: [3, 0, 4] }] } }],
  ['door', { seed: 12, frames: 360, feet: [2, 0, 0], yaw: 1.57, player: [12, 0, 0], walk: false, opts: OPTS(), senses: true, events: { 0: [{ k: 'hostile', ticks: 200, feet: [12, 0, 0] }], 200: [{ k: 'openDoor' }] } }],
  ['ledge', { seed: 13, frames: 300, feet: [-16, 2, 0], yaw: -1.57, player: [-26, 0, 0], walk: false, opts: OPTS(), senses: false, events: { 120: [{ k: 'knock', speed: 9, dir: [-1, 0, 0] }] } }],
  ['ramp', { seed: 14, frames: 300, feet: [-2, 0, 6], player: [-2, 2, 20], walk: false, opts: OPTS(), senses: false }],
  ['flyer', { seed: 15, frames: 300, feet: [0, 3, -10], player: [0, 0, 5], opts: OPTS({ behaviour: 'Flying', height: 1.6, centreOffset: 0.9 }), senses: true, paralyzed: (f) => f > 200 && f < 240, events: { 0: [{ k: 'hostile', ticks: 200, feet: [0, 0, 5] }] } }],
  ['swimmer', { seed: 16, frames: 240, feet: [-27, 1, 0], player: [-27, 0, 8], walk: false, water: true, opts: OPTS({ behaviour: 'Aquatic', mobileId: 11 }), senses: false, events: { 100: [{ k: 'knock', speed: 6, dir: [0, 0.6, 0.8] }] } }],
  ['levitate', { seed: 17, frames: 240, feet: [-8, 0, -8], player: [-8, 1, 8], walk: false, opts: OPTS(), senses: false, events: { 30: [{ k: 'levitate', on: true }], 160: [{ k: 'levitate', on: false }] } }],
  ['archer', { seed: 18, frames: 300, feet: [-10, 0, -15], player: [10, 0, 15], opts: OPTS({ hasBowAttack: true }), shoot: true, senses: true, events: { 0: [{ k: 'hostile', ticks: 200, feet: [10, 0, 15] }] } }],
  ['caster', { seed: 19, frames: 240, feet: [-10, 0, 10], player: [0, 0, -10], caster: true, magicka: true, opts: OPTS(), shoot: true, senses: true, stealth: 95, blending: true, events: { 0: [{ k: 'hostile', ticks: 200 }] } }],
  ['flee', { seed: 20, frames: 300, feet: [0, 0, 0], player: [2, 0, 2], opts: OPTS(), senses: true, events: { 10: [{ k: 'flee', from: [2, 0, 2], seconds: 3, pace: 1.5 }], 60: [{ k: 'knock', speed: 12, dir: [0, 0, 1] }] } }],
  ['walk', { seed: 21, frames: 300, feet: [-4, 0, -20], player: [20, 0, 20], walk: false, opts: OPTS(), senses: true, events: { 0: [{ k: 'walkTo', point: [4, 0, 2], pace: 0.6 }] } }],
  ['follow', { seed: 22, frames: 420, feet: [0, 0, -3], player: [0, 0, 0], speed: 5, opts: OPTS({ isHostile: false }), senses: true, events: { 0: [{ k: 'follow', stop: 2.5 }] } }],
  ['stealth', { seed: 23, frames: 400, feet: [-15, 0, 15], yaw: 3, player: [-14, 0, 6], speed: 1.5, opts: OPTS({ height: 1.6 }), senses: true, stealth: 70, crouch: (f) => f % 200 < 100, invisible: (f) => f > 300 && f < 340, unseen: (f) => f > 350 && f < 360, hold: (f) => f === 380 || f === 381 }],
  ['paused', { seed: 24, frames: 240, feet: [8, 0, 8], player: [20, 0, 20], opts: OPTS({ seesThroughInvisibility: true }), senses: true, paused: (f) => f % 50 < 10, dts: [1 / 60, 1 / 30, 0.005, 0.11, 0.3], events: { 0: [{ k: 'hostile', ticks: 600 }], 120: [{ k: 'seat', on: true }], 125: [{ k: 'seat', on: false }], 150: [{ k: 'resume' }], 160: [{ k: 'hostileFlag', on: false }], 200: [{ k: 'hostileFlag', on: true }], 210: [{ k: 'offset', o: [3, 0.5, -2] }] } }],
  ['castle', { seed: 25, frames: 200, feet: [0, 0, 8], player: [0, 0, 0], opts: OPTS({ isHostile: false, spawnDistanceType: 4 }), senses: true, castle: true }],
  ['tower', { seed: 27, frames: 200, feet: [17.4, 7, 16], player: [24, 0, 16], walk: false, opts: OPTS(), senses: false, events: { 20: [{ k: 'knock', speed: 9.5, dir: [1, 0, 0] }] } }],
  ['pillar', { seed: 28, frames: 360, feet: [2.5, 0, -11], player: [2.5, 0, -2], walk: false, opts: OPTS(), senses: true, events: { 0: [{ k: 'hostile', ticks: 200, feet: [2.5, 0, -2] }] } }],
  ['wall', { seed: 29, frames: 420, feet: [0, 0, 8], player: [12, 0, 8], walk: false, opts: OPTS(), senses: true, events: { 0: [{ k: 'openDoor' }, { k: 'hostile', ticks: 400, feet: [12, 0, 8] }] } }],
  ['armed', { seed: 30, frames: 400, feet: [-6, 0, -4], player: [4, 0, 4], opts: OPTS({ isHostile: false }), senses: true, armed: true }],
  // TAMRIEL-WIDE: the same level standing far past the Iliac Bay, on the terrain's slope
  ['far', { seed: 26, frames: 300, offset: [409600, 12, -307200], ground: 409590, feet: [-5, 0, 0], player: [12, 0, 4], opts: OPTS(), senses: true, events: { 0: [{ k: 'hostile', ticks: 200, feet: [12, 0, 4] }] } }],
];
const files = Array.from({ length: 9 }, () => []);
runs.forEach(([name, spec], i) => files[i % 9].push(run(name, spec)));
files.forEach((rs, i) => {
  const c = rulesdCases();
  c.add('level', [LEVEL], null);
  for (const x of rs) c.add('run', [x.name, x.spec], x.frames);
  console.log(`ai_enemy_motor_runs${i}: ${c.write(`ai_enemy_motor_runs${i}.json`)} cases`);
});
