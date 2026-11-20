// src/characters/enemy/enemyTargets.js: the target chain (getTargets) over seeded crowds, the bout gate, the
// priority, the aim points and directions. Each crowd is written as a plain spec; the JS objects are built from it.
// canSeeTarget's answer per walked candidate is recorded beside it (the Rust port takes sight as the host's
// callback). crates/dfo-actors/tests/targets.rs replays it.
import * as T from '../../../src/characters/enemy/enemyTargets.js';
import { canSeeTarget } from '../../../src/characters/enemy/enemyMotor.js';
import { CAPSULE_HEIGHT } from '../../../src/player/motor.js';
import { part, rng } from './enc.mjs';

const P = part('targets');
const Q = part('aims');
const R = rng(44);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const coin = (p = 0.5) => R() < p;
const TEAMS = ['PlayerEnemy', 'PlayerAlly', 'Orcs', 'Undead', 'CityWatch', 'Daedra', null];
// Positions near the origin and far past the Bay's own coordinates (the chain reads metres, never map pixels)
const BASE = [[0, 0, 0], [812345.5, 40, -1934567.25]];

const bout = () => (coin(0.25) ? { id: pick(['b1', 'b2', 7]), side: pick([0, 1, 2, 1.7]), out: coin(0.15), hold: coin(0.1) } : null);
const entity = () => (coin(0.1) ? null : {
  team: pick(TEAMS), mobileTeam: pick(TEAMS), suppressInfighting: coin(0.1), campId: coin(0.2) ? pick(['c1', 'c2']) : null,
  isClass: coin(0.2), spells: coin(0.2) ? 2 : 0, bout: bout(),
});
const ai = (base) => ({
  isHostile: coin(0.8), target: pick(['nobody', 'player', 'companion', 'chooser', 'other']),
  feet: coin(0.05) ? null : [base[0] + (R() - 0.5) * 70, base[1] + (R() - 0.5) * 4, base[2] + (R() - 0.5) * 70],
  height: coin(0.2) ? null : pick([1.8, 0.9, 2.6, 1.6]), centreOffset: coin(0.5) ? null : pick([0.45, 1.6, 0.9]),
  wouldBeSpawned: coin(0.5),
});
const flags = () => ({
  yielded: coin(0.04), executing: coin(0.03), sparing: coin(0.03), leaving: coin(0.03), civilian: coin(0.15),
  starWard: coin(0.08), site: pick(['s1', 's2', null]), raidGoal: pick([null, null, 'r1', 'r2']), companion: coin(0.15),
  isQuestFoe: coin(0.1), questAttackable: coin(0.5),
});

/** The JS objects of one spec, and the walk getTargets will make. */
function build(spec) {
  const self = {
    ai: { ...spec.me.ai, yaw: spec.me.yaw, collider: COLLIDER, sightRadius: spec.me.sight, target: null },
    entity: spec.me.entity ? { ...spec.me.entity, spells: Array(spec.me.entity.spells).fill({}) } : undefined,
    companion: spec.me.companion ? {} : undefined, isQuestFoe: spec.me.isQuestFoe, questAttackable: spec.me.questAttackable,
    caster: spec.me.caster ? {} : null, mobile: { basics: { hasRangedAttack1: spec.me.ranged } },
    starSite: spec.me.starSite ?? undefined, starTurned: spec.me.starTurned, raidKey: spec.me.raidKey ?? undefined,
    raidTurned: spec.me.raidTurned,
  };
  if (self.entity && self.entity.mobileTeam == null) delete self.entity.mobileTeam;
  if (self.entity && self.entity.team == null) delete self.entity.team;
  const list = spec.list.map((c) => {
    if (c.kind === 'local') return T.PLAYER_TARGET;
    if (c.kind === 'self') return self;
    if (c.kind === 'peer') return { isPlayer: true, isPeer: true, id: c.id, feet: c.feet ?? undefined, height: c.height ?? undefined, bout: c.bout ?? undefined };
    const e = c.entity ? { ...c.entity, spells: [] } : undefined;
    if (e && e.team == null) delete e.team;
    if (e && e.mobileTeam == null) delete e.mobileTeam;
    const o = { ...c.flags, companion: c.flags.companion ? {} : undefined, entity: e,
      ai: { ...c.ai, height: c.ai.height ?? undefined, centreOffset: c.ai.centreOffset ?? undefined } };
    return o;
  });
  // the candidates' own targets, as objects
  for (let i = 0; i < list.length; i++) {
    const c = list[i], s = spec.list[i];
    if (s.kind !== 'foe') continue;
    c.ai.target = { nobody: null, player: T.PLAYER_TARGET, companion: { companion: {} }, chooser: self, other: {} }[s.ai.target];
  }
  return { self, list };
}
const COLLIDER = { raycast: (o, d) => (o[0] + o[2] > 30 && d[1] > -0.2 ? 3 : Infinity) };

for (let n = 0; n < 400; n++) {
  const base = pick(BASE);
  const me = {
    ai: ai(base), yaw: (R() - 0.5) * 7, sight: pick([undefined, 25, 60, 0]), entity: entity(), companion: coin(0.15),
    isQuestFoe: coin(0.1), questAttackable: coin(0.5), caster: coin(0.15), ranged: coin(0.15),
    starSite: pick([null, 's1']), starTurned: coin(0.3), raidKey: pick([null, 'r1']), raidTurned: coin(0.3),
  };
  if (!me.ai.feet) me.ai.feet = [...base];
  const list = [];
  const k = 1 + Math.floor(R() * 7);
  for (let i = 0; i < k; i++) {
    const r = R();
    if (r < 0.08) list.push({ kind: 'local' });
    else if (r < 0.15) list.push({ kind: 'self' });
    else if (r < 0.3) list.push({ kind: 'peer', id: 'p' + i, feet: coin(0.1) ? null : [base[0] + (R() - 0.5) * 50, base[1], base[2] + (R() - 0.5) * 50], height: pick([null, 0.9, 1.8]), bout: bout() });
    else list.push({ kind: 'foe', entity: entity(), ai: ai(base), flags: flags() });
  }
  const playerFeet = coin(0.1) ? null : [base[0] + (R() - 0.5) * 40, base[1], base[2] + (R() - 0.5) * 40];
  const opts = { noTargetMode: coin(0.1), dropLocal: coin(0.1), infighting: coin(0.6), playerHeight: pick([CAPSULE_HEIGHT, 0.9, 2.6]), playerBout: bout() };
  const spec = { me, list, playerFeet, opts };
  const { self, list: objs } = build(spec);
  // the walk, and canSeeTarget at each walked candidate as getTargets measures it
  const walk = objs.includes(T.PLAYER_TARGET) ? [...objs] : [...objs, T.PLAYER_TARGET];
  const sees = walk.map((c) => {
    const isPlayer = T.isPlayerTarget(c);
    const tFeet = isPlayer ? (c.feet ?? playerFeet) : c.ai?.feet;
    if (!tFeet || c === self) return null;
    const tHeight = isPlayer ? (c.height ?? opts.playerHeight) : c.ai.height;
    const tOff = isPlayer ? tHeight / 2 : (c.ai.centreOffset ?? (c.ai.height ?? CAPSULE_HEIGHT) / 2);
    const a = self.ai, sOff = a.centreOffset ?? (a.height ?? CAPSULE_HEIGHT) / 2;
    const distance = Math.hypot(tFeet[0] - a.feet[0], (tFeet[1] + tOff) - (a.feet[1] + sOff), tFeet[2] - a.feet[2]);
    return canSeeTarget(a.collider, a.feet, a.yaw, a.height, tFeet, tHeight, null, distance, a.sightRadius);
  });
  const got = T.getTargets(self, objs, playerFeet, opts);
  P.put('get', [spec, sees], {
    target: got.target ? walk.indexOf(got.target) : null, inSight: got.targetInSight, distance: got.distanceToTarget,
    sawSecondary: got.sawSecondaryTarget,
  });
}

for (let i = 0; i < 300; i++) {
  const a = bout(), b = bout();
  Q.put('bout', [a, b], T.boutGate({ entity: { bout: a } }, { entity: { bout: b } }, false));
  const cnt = pick([0, 1, 2, 3, 7, -1, 2.5, 2 ** 31 - 1, NaN, -(2 ** 31)]), ranged = coin();
  Q.put('atk', [cnt, ranged], T.bumpAtkCount(cnt, ranged));
}
for (let i = 0; i < 400; i++) {
  const nt = coin(), seen = coin(), d = pick([0, 5, 29.5, 30, 31, -1, NaN, Infinity, R() * 40]);
  Q.put('priority', [nt, seen, d], T.targetPriority(nt, seen, d));
}
for (let t = -1; t < 150; t++) Q.put('team', [t], T.staticTeamOf(t));
Q.put('teams', [], T.MOBILE_TEAMS);
for (const t of [null, T.PLAYER_TARGET, { isPlayer: true, isPeer: true, id: 'p9' }, { entity: {} }]) Q.put('wire', [t === null ? 'nobody' : t === T.PLAYER_TARGET ? 'local' : t.isPeer ? 'peer' : 'foe'], T.wireRecipient(t));
for (let i = 0; i < 600; i++) {
  const feet = coin(0.05) ? null : [...pick(BASE)].map((v) => v + (R() - 0.5) * 20);
  const height = pick([null, 1.8, 0.9, 1.6]), centreOffset = pick([null, 0.45, 1.6]), yaw = pick([null, 0, R() * 7 - 3.5]);
  const a = { feet, height: height ?? undefined, centreOffset: centreOffset ?? undefined, yaw: yaw ?? undefined };
  const aim = coin(0.05) ? null : [...pick(BASE)].map((v) => v + (R() - 0.5) * 30);
  const tp = coin(), cr = coin();
  const pf = coin(0.1) ? null : aim, ph = pick([1.8, 0.9]);
  Q.put('aim', [feet, height, centreOffset, yaw, aim, tp, cr, pf, ph], {
    transform: T.enemyTransformPoint(a), origin: T.enemyArrowOrigin(a),
    foeAim: T.targetAimPoint({ ai: a }, null), playerAim: T.targetAimPoint(null, pf, ph),
    arrow: T.arrowAimDirection(T.enemyTransformPoint(a), aim, { targetIsPlayer: tp, playerCrouching: cr }),
    missile: feet && aim ? T.missileAimDirection(feet, aim) : null, same: feet ? T.missileAimDirection(feet, feet) : null,
  });
}
console.log(`actors/targets: ${P.done()} + ${Q.done()} cases`);
