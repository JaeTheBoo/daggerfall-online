// src/ai/tactics.js's brain against crates/dfo-rulesd/src/ai/tactics_brain.rs: the Enhanced AI switch on, several
// foes on the enemy-motor level (ai_level.mjs) fighting the player or each other, their hosts striking, shooting,
// asking for aimed shots and landing blows on wind-ups. Math.random is the brain's die here, recorded per frame;
// every foe's motor and brain state is written each frame.
import * as M from '../../../src/characters/enemy/enemyMotor.js';
import * as T from '../../../src/ai/tactics.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { rulesdCases, mulberry32, recorder } from './cases.mjs';
import { level, build } from './ai_level.mjs';

setPref('enhancedAI', true);
const v3 = (p) => (p ? [p[0], p[1], p[2]] : null);
const dice = recorder(99);
Math.random = dice.roll;

// ---- the gap-closers and the shapes on the level ----------------------------------------------------------------
const { add, write } = rulesdCases();
const col0 = build(level());
const R = mulberry32(3);
const r = (a, b) => a + R() * (b - a);
for (let n = 0; n < 160; n++) {
  const feet = [r(-25, 25), R() < 0.2 ? 2 : 0, r(-25, 25)];
  const dx = r(-14, 14), dz = r(-14, 14), dist = Math.hypot(dx, dz) * (R() < 0.8 ? 1 : r(0.5, 2));
  const kind = ['charge', 'leap', 'lunge', 'pyre'][n % 4];
  const mt = [4, 6, 7, 16, 24, 28, 135, 129][n % 8];
  const ent = { mobileType: mt, level: R() < 0.7 ? 12 : 3, eliteFoe: R() < 0.5, maxHealth: 80, health: 80 };
  const ai = { feet, collider: col0, inSight: R() < 0.7, hasBowAttack: R() < 0.5, _armedTargeting: false, target: null };
  const near = R() < 0.4;
  const fly = ENEMY_BASICS[mt]?.behaviour === 'Flying';
  add('gapCloses', [feet, kind, dist, dx, dz, mt, fly], T.gapCloses(ai, kind, dist, dx, dz, ent));
  add('blowPool', [feet, ent, dist, near, dx, dz, fly], T.blowPool(ai, ent, dist, near, dx, dz));
  add('signatureReaches', [feet, kind, dist, near, dx, dz, ai.inSight, mt, fly], T.signatureReaches(ai, ent, kind, dist, near, dx, dz));
  add('aimsShots', [ent, ai.hasBowAttack], T.aimsShots(ai, ent));
}
for (const u of [undefined, null, NaN, Infinity, -1, 0, 2.5, 7, 1e9]) for (const o of [undefined, NaN, 3, 9]) for (const now of [0, 2.5, 5, 8]) {
  const ent = { staggerUntil: u, overreachUntil: o };
  const w = (v) => (v === undefined ? null : v);
  add('tellTaken', [w(u), w(o), now], [T.staggeredNow(ent, now), T.overreachedNow(ent, now), (T.staggeredNow(ent, now) ? 1.25 : 1) * (T.overreachedNow(ent, now) ? 1.3 : 1)]);
}
dice.rolls.length = 0;
console.log(`ai_tactics_brain: ${write('ai_tactics_brain.json')} cases`);

// ---- the scripted fights ----------------------------------------------------------------------------------------
const KEY = (k, cands) => (k == null ? null : k === T.LOCAL_TARGET ? 'local' : cands.indexOf(k));
const BRAIN = (ai, cands) => {
  const s = ai._tac;
  const b = s?.blow;
  return [
    s?.state ?? null, s?.kind ?? null, KEY(s?.key, cands), b ? [b.kind, b.land, !!b.feint, b.guard, b.yaw, b.origin[1]] : null,
    ai._tacStrike ?? null, ai._tacShoot ?? null, !!ai._aimReady, ai._blowHold ?? null, ai._blowVerdict ?? null,
    ai._blowMult ?? null, !!ai._blowSwing, ai.staggerUntil, ai.overreachUntil, ai._tacDir ? [...ai._tacDir] : null,
    ai._tacSpeed, ai._blowShot ? [ai._blowShot.yaw, ai._blowShot.at] : null, ai._blowLandedAt ?? null, s?.blowReady ?? null,
  ];
};
const MOTOR = (ai) => [ai.feet[0], ai.feet[1], ai.feet[2], ai.yaw, ai.moving, ai.detected, ai.inSight, ai.giveUpTimer,
  v3(ai.destination), ai.velY, ai.canAct, ai.fleeLeft, ai._dist, ai.avoidObstaclesTimer];

function fight(name, spec) {
  T.resetTactics();
  const col = build(level());
  const motors = [];
  const foes = spec.foes.map((f, i) => {
    const motor = recorder(spec.seed + 10 * i);
    motors.push(motor);
    const ent = { health: f.maxHealth ?? 60, maxHealth: f.maxHealth ?? 60, mobileType: f.mt, level: f.level ?? 12, ...(f.ent ?? {}) };
    const ai = new M.EnemyAI(col, f.feet, f.yaw ?? 0, { liveSpeed: 50, height: 1.8, hasBowAttack: !!f.bow, rolls: motor.roll,
      isActionDoor: (k) => k === 'door', vitals: () => ent });
    if (spec.bout == null) ai.makeHostileToPlayer(200, spec.player);
    return { ai, ent, spec: f };
  });
  // bout-mates: each foe's candidate, read by the other's target machine
  const cands = foes.map((x) => ({ ai: x.ai, entity: x.ent }));
  const sensesRolls = recorder(spec.seed + 1);
  const P = mulberry32(spec.seed + 2);
  let player = [...spec.player];
  let heading = 0;
  const frames = [];
  for (let f = 0; f < spec.frames; f++) {
    if (P() < 0.03) heading += (P() - 0.5) * 2;
    const sp = spec.speed ?? 2;
    player = [player[0] + Math.sin(heading) * sp / 60, player[1], player[2] + Math.cos(heading) * sp / 60];
    for (const k of [0, 2]) if (Math.abs(player[k]) > 24) { heading += Math.PI; player[k] = Math.max(-24, Math.min(24, player[k])); }
    const fwd = [Math.sin(heading + (spec.turned ? Math.PI : 0)), 0, Math.cos(heading + (spec.turned ? Math.PI : 0))];
    T.noteLocalPlayer(player, fwd);
    const out = [];
    foes.forEach((x, i) => {
      const { ai, ent } = x;
      const host = {};
      // the host's attack component and the doors, scripted
      if (ai._tacStrike && ai._dist < 2.7 && f % 30 === i) host.swung = ai._tacSwung = (ai._tacSwung ?? 0) + 1;
      if (ai._tacShoot && f % 45 === i) host.shot = ai._tacShot = (ai._tacShot ?? 0) + 1;
      if (x.spec.bow && f % 50 === 10) host.want = ai._wantAimed = true;
      if (x.spec.hurt?.[f] != null) host.health = ent.health = Math.max(1, ent.health - x.spec.hurt[f]);
      if (f % (spec.strikeEvery ?? 17) === 0 && f > 0) host.struck = T.windupStruck(ai, ent, ENEMY_BASICS[ent.mobileType]?.weight ?? 0, spec.poiseHit ?? 30);
      if (x.spec.roar === f) host.roar = T.beginRoar(ai, ent, 1.5);
      if (x.spec.knock === f) { ai.knockbackSpeed = 8; ai.knockbackDir = [1, 0, 0]; host.knock = true; }
      const senses = {
        gameMinutes: Math.floor(f / 40), playerStealth: 20, movingLessThanHalfSpeed: false, playerBlending: false,
        playerInvisible: false, playerShade: false, sharedStealth: { minute: undefined }, tallyStealth: () => {},
        rolls: sensesRolls.roll, insideDungeonCastle: false,
      };
      if (spec.bout != null) senses.targeting = (a) => { a.target = cands[1 - i]; };
      ai.update(1 / 60, player, senses, !!x.spec.paralyzed?.includes(f), false);
      out.push({ host, motorRolls: motor_take(motors[i]), m: MOTOR(ai), b: BRAIN(ai, cands), ent: [ent.health, ent.staggerUntil ?? null, ent.overreachUntil ?? null] });
    });
    T.tickTactics(1 / 60);
    frames.push({ player: [...player], fwd, foes: out, dice: dice.rolls.splice(0), sensesRolls: sensesRolls.rolls.splice(0),
      tokens: [T.tokensOut(T.LOCAL_TARGET, 'melee'), T.tokensOut(T.LOCAL_TARGET, 'ranged'), T.tokensOut(T.LOCAL_TARGET, 'waiting'), T.boardsHeld()],
      track: foes.map((x) => T.poiseTrack(x.ai)), glint: foes.map((x) => { const g = T.foeGlint(x.ai); return g ? [...g] : null; }) });
  }
  const foeSpecs = spec.foes.map((f) => ({ ...f, paralyzed: f.paralyzed ?? null, weight: ENEMY_BASICS[f.mt]?.weight ?? 0, flying: ENEMY_BASICS[f.mt]?.behaviour === 'Flying' }));
  return { name, spec: { ...spec, foes: foeSpecs }, frames };
}
const motor_take = (m) => m.rolls.splice(0);

const SIG = { kind: 'charge', iron: false, color: [0.6, 0.2, 1], mult: 2, windPitch: 0.8, cooldown: [6, 9] };
const fights = [
  ['melee', { seed: 41, frames: 600, player: [0, 0, 4], foes: [
    { mt: 7, feet: [-6, 0, -2] }, { mt: 16, feet: [6, 0, -3], ent: { eliteFoe: true } }, { mt: 8, feet: [0, 0, -9], ent: { champion: 'stalwart' }, knock: 200 },
  ] }],
  ['turned', { seed: 42, frames: 500, player: [0, 0, 0], speed: 0.5, turned: true, strikeEvery: 11, poiseHit: 90, foes: [
    { mt: 24, feet: [-3, 0, 0], ent: { eliteFoe: true }, paralyzed: [120, 121, 122, 123] }, { mt: 135, feet: [3, 0, 1], level: 20, ent: { eliteFoe: true } },
    { mt: 129, feet: [0, 0, 5], level: 15, ent: { champion: 'yes' } },
  ] }],
  ['ranged', { seed: 43, frames: 600, player: [0, 0, 0], speed: 3, foes: [
    { mt: 129, feet: [-12, 0, -12], bow: true, ent: { eliteFoe: true } }, { mt: 129, feet: [12, 0, -12], bow: true, level: 16 },
    { mt: 129, feet: [0, 0, 14], bow: true, ent: { eliteFoe: true } },
  ] }],
  ['hurt', { seed: 44, frames: 500, player: [0, 0, 0], speed: 1, foes: [
    { mt: 4, feet: [-4, 0, -4], maxHealth: 100, hurt: { 60: 30, 70: 30, 200: 25 } }, { mt: 7, feet: [4, 0, -4], maxHealth: 100, hurt: { 90: 20, 100: 20, 300: 50 } },
    { mt: 0, feet: [0, 0, 6], level: 3, maxHealth: 20, hurt: { 150: 17 } },
  ] }],
  ['closers', { seed: 45, frames: 600, player: [0, 0, 0], speed: 0.8, foes: [
    { mt: 6, feet: [-8, 0, 0], ent: { eliteFoe: true } }, { mt: 4, feet: [9, 0, 0], ent: { eliteFoe: true } },
    { mt: 7, feet: [0, 0, -10], ent: { revenant: { rank: 3, edge: { closes: true }, sigBlow: SIG } }, roar: 400 },
  ] }],
  ['bout', { seed: 46, frames: 600, player: [20, 0, 20], speed: 0, bout: 'b1', foes: [
    { mt: 7, feet: [-4, 0, 0], yaw: 1.57, ent: { bout: { id: 'b1', side: 0 }, eliteFoe: true } }, { mt: 24, feet: [4, 0, 0], yaw: -1.57, ent: { bout: { id: 'b1', side: 1 }, eliteFoe: true } },
  ] }],
];
fights.forEach(([name, spec], i) => {
  const x = fight(name, spec);
  const c = rulesdCases();
  c.add('fight', [x.name, x.spec], x.frames);
  console.log(`ai_tactics_brain_fight${i}: ${c.write(`ai_tactics_brain_fight${i}.json`)} cases`);
});
