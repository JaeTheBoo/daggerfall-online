// The weapon machine and the swing's clock (src/characters/weaponStates.js, src/combat/swingLaw.js, the two Roleplay &
// Realism swing laws) and the first-person weapon's view (src/combat/fpsWeapon.js): real fighters swing real weapons
// under each law, and scripted machines are attacked, stepped, cut and un-drawn. crates/dfo-combat/tests/swing.rs
// replays every case and compares each number bit for bit.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as WS from '../../src/characters/weaponStates.js';
import { readSwing, installSwingLaw } from '../../src/combat/swingLaw.js';
import { WEAPON_TYPES, weaponTypeForItem, getWeaponAnims, plainWeaponType, fpsWeaponQuad } from '../../src/combat/fpsWeapon.js';
import { EQUIP_SLOTS, equipTableOf } from '../../src/systems/equip.js';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { liveStat } from '../../src/systems/statMods.js';
import { setModSetting, _resetModSettings } from '../../src/systems/modSettings.js';
import { installRoleplayRealismItems } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { installRoleplayRealism } from '../../src/systems/roleplayRealism/rrInstall.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'combat', 'swing');
mkdirSync(out, { recursive: true });

/** xorshift128 on 32-bit words. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

installSwingLaw();
installRoleplayRealismItems({ fetchBytes: () => { throw new Error('no art'); } });
installRoleplayRealism();
const LAWS = ['port', 'itemsBalance', 'realismSpeed'];
function useLaw(law) {
  _resetModSettings();
  setModSetting('roleplay-realism-items', 'weaponBalance', law === 'itemsBalance');
  setModSetting('roleplay-realism', 'weaponSpeed', law === 'realismSpeed');
}
// the pace: only the case's own modifiers
WS.registerSwingPaceMod('weaponMastery', null);
WS.registerSwingPaceMod('martialPowers', null);
let pace = [];
const usePace = (p) => {
  for (let i = 0; i < 8; i++) WS.registerSwingPaceMod(`fx${i}`, null);
  p.forEach((v, i) => WS.registerSwingPaceMod(`fx${i}`, () => v));
  pace = p;
};

const weapon = (templateIndex) => mintCondition(setItemFields({ group: 'Weapons', templateIndex, material: 0 }));
function fighter(stats, held, hand) {
  const e = { isPlayer: true, level: 10, health: 80, maxHealth: 80, activeEffects: [], items: [], spells: [], skills: {}, stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, ...stats } };
  if (held != null) { const w = weapon(held); e.items = [w]; equipTableOf(e)[hand] = w; }
  return e;
}

// ---- the swing's clock over real fighters -----------------------------------------------------------------------------
const TEMPLATES = [null, ...Object.values(WEAPONS).filter((t) => t !== WEAPONS.Arrow)];
const OTHER_TYPES = [WEAPON_TYPES.Melee, WEAPON_TYPES.Werecreature, WEAPON_TYPES.Dagger, WEAPON_TYPES.Bow, WEAPON_TYPES.Thunderlock, 99];
const SPEEDS = [-20, 0, 1, 33, 50, 64, 70, 71, 85, 98, 99, 100, 115, 140];
const STRENGTHS = [0, 20, 50, 70, 71, 90, 100, 130];
const PACES = [[], [10], [30, 25], [60], [-5, NaN, 12.5]];
const r = rng(7);
const pick = (xs) => xs[Math.floor(r() * xs.length)];
const cases = [];
const ctxs = [];
for (let n = 0; n < 600; n++) {
  const template = n < TEMPLATES.length ? TEMPLATES[n] : pick(TEMPLATES);
  const right = r() < 0.8;
  const strength = pick(STRENGTHS);
  const entity = fighter({ strength }, template, right ? EQUIP_SLOTS.RightHand : EQUIP_SLOTS.LeftHand);
  const item = template == null ? null : equipTableOf(entity)[right ? EQUIP_SLOTS.RightHand : EQUIP_SLOTS.LeftHand];
  const ownType = weaponTypeForItem(item);
  const weaponType = r() < 0.75 ? ownType : pick(OTHER_TYPES);
  const law = LAWS[n % 3];
  const p = pick(PACES);
  // the item as the law reads it: its weight, hands and family, through the reader with a non-bare type
  const asItem = item ? readSwing({ entity, weaponType: WEAPON_TYPES.LongBlade, usingRightHand: right }) : null;
  // a wielder held in the hand the swing is NOT in reads an empty hand
  const ctx = { entity, weaponType, usingRightHand: right };
  const known = r() < 0.9;
  useLaw(law);
  usePace(p);
  const speed = pick(SPEEDS);
  cases.push({
    speed,
    weaponType,
    wielder: known ? { strength: liveStat(entity, 'strength'), item: asItem && { weight: asItem.weight, twoHanded: asItem.twoHanded, family: asItem.family }, pace: p, law } : null,
    read: known ? readSwing(ctx) : null,
    animTime: WS.getMeleeWeaponAnimTime(speed, known ? ctx : null),
    bowReload: WS.bowReloadSeconds(speed, known ? ctx : null),
    pacePct: WS.swingPacePct(known ? ctx : null),
  });
  ctxs.push(known ? { ctx, law, pace: p } : null);
}

// ---- the plain laws ----------------------------------------------------------------------------------------------------
const laws = [];
for (const s of [-1e9, -50, -0, 0, 0.5, 25, 49.999, 50, 50.001, 75, 99, 100, 100.5, 200, NaN, Infinity]) {
  const sv = s;
  laws.push({ kind: 'tempo', in: [sv], out: WS.swingTempo(sv) });
  laws.push({ kind: 'classic', in: [sv], out: WS.getMeleeWeaponAnimTime(sv, null) });
  laws.push({ kind: 'bowCooldown', in: [sv], out: WS.getBowCooldownTime(sv) });
  for (const h of [0.9, 1, 1.2735]) laws.push({ kind: 'frame', in: [sv, 1.1, h], out: WS.swingFrameSeconds(sv, { heft: 1.1, handling: h }) });
}
for (const w of [-1, 0, 0.5, 2.5, 3, 4.75, 7.5, 12, 40, NaN]) for (const s of [0, 10, 50, 70, 90, 100, 140, NaN]) laws.push({ kind: 'heft', in: [w, s], out: WS.swingHeft(w, s) });
for (const t of [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 21]) for (const two of [false, true]) for (const sb of [false, true]) laws.push({ kind: 'handling', in: [t, two ? 1 : 0, sb ? 1 : 0], out: WS.swingHandling(t, two, sb) });
for (let a = -800; a <= 800; a += 7.5) laws.push({ kind: 'gesture', in: [a], out: WS.gestureDirection(a) });
for (const a of [0, 15, 15.0001, 345, 345.0001, 360, -0.0001, 165, 195, 255, 285]) laws.push({ kind: 'gesture', in: [a], out: WS.gestureDirection(a) });

// ---- the machine ------------------------------------------------------------------------------------------------------
/** The machine as [state's index, frame, ticks, acc, cooldownUntil, now, animIndex, damageDone, hold]. */
const snap = (m) => [WS.WEAPON_STATES.indexOf(m.state), m.frame, m.ticks, m.acc, m.cooldownUntil, m.now, m.animIndex, m.damageDone ? 1 : 0, m.hold];
const sched = (s) => (s ? [s.seconds, s.hitAt, s.step, s.draw ? 1 : 0] : null);
const STATES = WS.WEAPON_STATES;
const DTS = [1 / 60, 1 / 30, 1 / 144, 0.05, 0.1, 0.25, 0.0005, 1.3];
const machines = [];
const ART = (t) => {
  const anims = getWeaponAnims(t);
  const records = Array.from({ length: 7 }, (_, i) => ({ width: 60 + i * 13, height: 40 + i * 7, frames: Array.from({ length: i === 3 ? 2 : 7 }, (_, k) => k) }));
  return { weaponType: t, anims, records };
};
const VIEWS = [[1280, 800], [1920, 1080], [333, 777]];
for (let n = 0; n < 110; n++) {
  const kind = n % 5; // 0 melee, 1 unarmed, 2 bow, 3 gun, 4 mixed
  const isBow = kind === 2;
  const m = WS.createWeaponMachine(isBow, kind === 1);
  if (kind === 3) { m.ranged = true; m.frames = WS.THUNDERLOCK_NUM_FRAMES; m.tick = 1 / 14; m.cooldown = 1.7; m.hitFrame = 1; }
  if (isBow) { m.bowIdleDrawn = r() < 0.5; if (r() < 0.5) m.cooldown = 0.4 + r(); }
  if (kind === 4 && r() < 0.5) m.tick = 0.07 + r() * 0.2;
  const caseIx = r() < 0.6 ? Math.floor(r() * cases.length) : null;
  const c = caseIx == null ? null : ctxs[caseIx];
  const speed = caseIx == null ? pick(SPEEDS.filter((s) => s < 115)) : cases[caseIx].speed;
  if (c) { useLaw(c.law); usePace(c.pace); } else usePace([]);
  const ctx = c ? c.ctx : null;
  const viewType = isBow ? WEAPON_TYPES.Bow : kind === 3 ? WEAPON_TYPES.Thunderlock : kind === 1 ? WEAPON_TYPES.Melee : pick([0, 1, 2, 3, 4, 5, 6, 10, 12, 13, 16, 19]);
  const view = pick(VIEWS);
  const flip = r() < 0.3;
  const offsetHeight = pick([0, 12, 37.5]);
  const init = { m: snap(m), isBow: m.isBow, isUnarmed: m.isUnarmed, bowIdleDrawn: m.bowIdleDrawn, ranged: m.ranged, frames: m.frames ? STATES.map((s) => m.frames[s]) : null, tick: m.tick, cooldown: m.cooldown, hitFrame: m.hitFrame };
  const ops = [];
  for (let k = 0; k < 60; k++) {
    const roll = r();
    let op, arg = null, res = null;
    if (roll < 0.3) { op = 'attack'; arg = pick(STATES); res = WS.machineAttack(m, arg); }
    else if (roll < 0.33) { op = 'cut'; const was = WS.machineCut(m); res = was ? snap(was) : null; }
    else if (roll < 0.35) { op = 'cancel'; res = WS.machineCancelBowDraw(m, speed); }
    else if (roll < 0.38) { op = 'hold'; arg = Math.floor(r() * 4); m.hold = arg; }
    else { op = 'step'; arg = pick(DTS); res = WS.machineStep(m, arg, speed, ctx); }
    const dt = pick(DTS);
    const q = fpsWeaponQuad({ width: view[0], height: view[1] }, ART(viewType), m.state, m.frame, { flipHorizontal: flip, offsetHeight });
    ops.push({
      op, arg, res, m: snap(m),
      dt,
      blow: sched(WS.blowSchedule(m, speed, ctx, dt)),
      shot: sched(WS.shotSchedule(m, dt)),
      strikeTicks: WS.strikeTicks(m),
      gunBusy: WS.machineGunBusy(m),
      quad: q && [q.rect.x, q.rect.y, q.rect.w, q.rect.h, viewType === WEAPON_TYPES.Bow ? 0 : getWeaponAnims(viewType)[WS.WEAPON_STATES.indexOf(m.state)].Record, q.uv ? 1 : 0],
    });
  }
  machines.push({ init, caseIx, speed, viewType, view, flip, offsetHeight, ops });
}
usePace([]);
_resetModSettings();

// ---- the anim tables --------------------------------------------------------------------------------------------------
const anims = [];
for (let t = -1; t <= 21; t++) anims.push({ t, plain: plainWeaponType(t), rows: getWeaponAnims(t).map((a) => [a.Record, a.NumFrames, a.FramePerSecond, a.Alignment, a.Offset]) });

// JSON has no NaN, infinities or -0: write those numbers as strings the test reads back
const exact = (_k, v) => (typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? (Object.is(v, -0) ? '-0' : String(v)) : v);
writeFileSync(join(out, 'swing.json'), JSON.stringify({ cases, laws, machines, anims }, exact));
