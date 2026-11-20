// The player's reach, target picking, hands and swing input, driven through the real JS (src/combat/playerWeapon.js,
// src/combat/spineAim.js, src/combat/rigMuzzle.js). A real PlayerWeapon resolves scripted swings at scripted foes with
// every foe the game server's (`served`), so the selection runs and no blow is rolled; its gesture runs scripted drags
// and clicks with the machine's start stubbed. crates/dfo-combat/tests/reach.rs replays each and compares every answer.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  PlayerWeapon, WEAPON_REACH, DEFAULT_WEAPON_REACH, SPHERE_CAST_RADIUS, SWING_MODS, playerMeleeCanHit,
  friendlyProtected, foeUnaware, playerAttackOptions, usingRightHandFromSaveVars, USING_RIGHT_HAND_TEXT,
  USING_LEFT_HAND_TEXT,
} from '../../src/combat/playerWeapon.js';
import { blowReaches } from '../../src/combat/technique/techniqueBlow.js';
import { isShieldTemplate } from '../../src/systems/armorMaterials.js';
import { equipDelayFor } from '../../src/systems/equip.js';
import { spinePitchFactor } from '../../src/combat/spineAim.js';
import { farthestVertexIndex, viewOffsetOf, worldPointOf } from '../../src/combat/rigMuzzle.js';

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures/combat/reach');
mkdirSync(out, { recursive: true });
const enc = (k, v) =>
  typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? (Object.is(v, -0) ? '-0' : String(v)) : v;
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data, enc) + '\n');
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

// ---- the rules -----------------------------------------------------------------------------------------------------
const states = ['Idle', 'StrikeDown', 'StrikeDownLeft', 'StrikeLeft', 'StrikeRight', 'StrikeDownRight', 'StrikeUp', 'Nope'];
const canHit = [];
for (const dist of [0, 1, 2.25, 2.5, 2.5000001, 3, NaN]) for (const inView of [false, true]) for (const los of [false, true])
  canHit.push([dist, inView, los, playerMeleeCanHit(dist, inView, los)]);
const foeOf = (o) => ({
  dead: !!o.dead,
  entity: o.hasEntity ? { team: o.ally ? 'PlayerAlly' : 'Enemy', revenant: o.watchful ? { edge: { watchful: true } } : undefined } : undefined,
  ai: o.hasAi ? { isHostile: o.hostile, detected: o.detected } : undefined,
  puppet: o.puppet,
});
const views = [];
const q = rng(70);
for (let i = 0; i < 64; i++) {
  const o = {
    dead: q() < 0.1, hasEntity: q() < 0.9, ally: q() < 0.2, hasAi: q() < 0.8,
    hostile: [true, false, undefined][Math.floor(q() * 3)], puppet: q() < 0.15,
    detected: [true, false, undefined][Math.floor(q() * 3)], watchful: q() < 0.15,
  };
  const foe = foeOf(o);
  views.push({ ...o, prot: friendlyProtected(foe, { protection: true }), noProt: friendlyProtected(foe, { protection: false }), unaware: foeUnaware(foe) });
}
write('rules.json', {
  reach: { WEAPON_REACH, DEFAULT_WEAPON_REACH, SPHERE_CAST_RADIUS, USING_RIGHT_HAND_TEXT, USING_LEFT_HAND_TEXT },
  mods: states.map((s) => [s, SWING_MODS[s] ?? null, playerAttackOptions(null, s)]),
  canHit, views,
  save: [[{ usingLeftHandWeapon: true }, usingRightHandFromSaveVars({ usingLeftHandWeapon: true })], [{}, usingRightHandFromSaveVars({})], [null, usingRightHandFromSaveVars(null)]],
});

// ---- resolveHit's selection -----------------------------------------------------------------------------------------
const swings = [];
const q2 = rng(71);
for (let n = 0; n < 120; n++) {
  const pw = new PlayerWeapon();
  const tech = q2() < 0.4 ? { arc: 'view', reach: 2 + q2() * 3, single: q2() < 0.5 } : null;
  pw.techniqueBlow = tech;
  const protection = q2() < 0.6;
  const list = Array.from({ length: Math.floor(q2() * 7) }, () => {
    const o = { dead: q2() < 0.1, hasEntity: q2() < 0.92, ally: q2() < 0.25, hasAi: q2() < 0.9, hostile: q2() < 0.3 ? false : true, puppet: false, detected: true, watchful: false };
    const sight = { dist: Math.round(q2() * 50) / 10, inView: q2() < 0.85, losClear: q2() < 0.85 };
    const body = q2() < 0.15;
    return { o, sight, body };
  });
  const foes = list.map(({ o, body }) => ({ ...foeOf(o), ...(body ? { duel: true } : {}) }));
  const sights = new Map(foes.map((f, i) => [f, list[i].sight]));
  const res = pw.resolveHit(foes, null, (f) => sights.get(f), Math.random, () => 0, null, null, { protection, served: () => true });
  swings.push({
    tech: tech ? { single: tech.single } : null, protection,
    foes: list.map(({ o, sight, body }, i) => ({ ...o, ...sight, body, techReach: tech ? blowReaches(tech, foes[i], sight) : false })),
    struck: res.map((r) => foes.indexOf(r.foe)),
  });
}
write('swings.json', swings);

// ---- the hands --------------------------------------------------------------------------------------------------------
const items = [null, { templateIndex: 113 + 3, group: 'Weapons' }, { templateIndex: 113 + 9, group: 'Weapons' }, { templateIndex: 109, group: 'Armor' }, { templateIndex: 111, group: 'Armor' }, { templateIndex: 113 + 16, group: 'Weapons' }];
const hands = [];
for (let n = 0; n < 12; n++) {
  const q3 = rng(80 + n);
  const pw = new PlayerWeapon();
  const steps = [];
  for (let i = 0; i < 60; i++) {
    const roll = q3();
    if (roll < 0.5) {
      const ri = Math.floor(q3() * items.length), li = Math.floor(q3() * items.length);
      if (q3() < 0.1) pw.handRestored = true;
      const restored = pw.handRestored;
      pw.updateHands(items[ri], items[li]);
      steps.push({ k: 'update', ri, li, restored, leftShield: !!items[li] && isShieldTemplate(items[li].templateIndex) });
    } else if (roll < 0.65) {
      steps.push({ k: 'follow', moved: pw.followHeldHand() });
    } else {
      const two = q3() < 0.3, bow = q3() < 0.5;
      pw.handsMode = two ? 'dual' : 'single';
      pw._lastHand = 'R';
      const entity = { equipCountdown: 0 };
      const msg = pw.toggleHand({ bowSwitching: bow, entity, apply: false });
      steps.push({ k: 'toggle', two, bow, rd: equipDelayFor(pw.currentRightHandWeapon), ld: equipDelayFor(pw.currentLeftHandWeapon), msg, bill: entity.equipCountdown, ends: pw._lastHand === null });
    }
    const id = (it) => (it == null ? null : items.indexOf(it));
    Object.assign(steps[steps.length - 1], { right: pw.usingRightHand, shield: pw.holdingShield, R: id(pw.currentRightHandWeapon), L: id(pw.currentLeftHandWeapon) });
  }
  hands.push(steps);
}
write('hands.json', hands);

// ---- the swing input --------------------------------------------------------------------------------------------------
const gestures = [];
for (let n = 0; n < 8; n++) {
  const q4 = rng(90 + n);
  const pw = new PlayerWeapon();
  pw._attack = () => true;
  const mode = n % 3, threshold = [0.005, 0.05, 0.001, 0.2][n % 4], longest = [1920, 640, 1000][n % 3];
  const steps = [];
  for (let i = 0; i < 200; i++) {
    const held = q4() < 0.75, dx = Math.round((q4() * 2 - 1) * 40), dy = Math.round((q4() * 2 - 1) * 40) * (q4() < 0.3 ? 0.5 : 1);
    const dt = [1 / 60, 1 / 30, 0.1, 0.4][Math.floor(q4() * 4)], roll = q4();
    const strike = pw.gesture(dx, dy, held, dt, longest, { attackThreshold: threshold, swingMode: mode, rolls: () => roll });
    steps.push([dx, dy, held, dt, roll, strike, pw._gx, pw._gy, pw._gtravel, pw._gnow]);
  }
  gestures.push({ mode, threshold, longest, steps });
}
write('gesture.json', gestures);

// ---- the spine and the muzzle -----------------------------------------------------------------------------------------
const spine = [];
for (const upper of ['None', 'AttackWindUp', 'AttackRelease', 'AttackEnd', 'Casting', 'WeaponEquipped'])
  for (const weaponType of [-3, -1, 1, 9, 10, 11, 12])
    for (const group of [null, 'attack1', 'bowandarrow', 'crossbow'])
      for (const [time, startTime, minAttackTime, completion] of [[-1, -1, -1, 0], [0.2, 0.1, 0.5, 0.05], [0.6, 0.1, 0.5, 0.5], [0.05, 0.1, 0.5, 0.95], [0.3, 0.3, 0.3, 1]])
        spine.push([{ upper, weaponType, group, time, startTime, minAttackTime, completion }, spinePitchFactor({ upper, weaponType, group, time, startTime, minAttackTime, completion })]);
const q5 = rng(99);
const mat = () => Array.from({ length: 16 }, () => Math.fround(q5() * 4 - 2));
const muzzle = [];
for (let i = 0; i < 20; i++) {
  const src = Array.from({ length: Math.floor(q5() * 12) }, () => q5() * 100 - 50);
  const point = [q5() * 10, q5() * 10, q5() * 10], model = mat(), view = mat();
  muzzle.push({ src, far: farthestVertexIndex(src), point, model, view, off: viewOffsetOf(point, model, view, 70), world: worldPointOf(point, model) });
}
write('aim.json', { spine, muzzle });
