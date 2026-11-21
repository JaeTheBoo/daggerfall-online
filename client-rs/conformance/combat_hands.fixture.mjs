// The two hands' laws (src/combat/twoHands/handsLaw.js, mixedArm.js, spellHand.js) and the Diverse Weapons sprite pick
// (src/combat/diverseWeapons/diverseWeapons.js), driven over scripted inputs. Each case is `{ f, a, r }`: the law, its
// inputs and the JS's answer. crates/dfo-combat/tests/hands.rs runs the Rust port over the same inputs and compares
// every number bit for bit. Numbers JSON cannot hold are written as strings: "NaN", "Inf", "-Inf", "-0".
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as L from '../../src/combat/twoHands/handsLaw.js';
import * as M from '../../src/combat/twoHands/mixedArm.js';
import { spellHandOf, guardDrop, tellSpellHand, tellCastPending, spellHandBusy, castPending, spellHandUp, _resetSpellHand } from '../../src/combat/twoHands/spellHand.js';
import { moddedWeaponFilename, atlasFileName, customTextureNames } from '../../src/combat/diverseWeapons/diverseWeapons.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { ARTIFACTS, hasArtifactEffect } from '../../src/systems/artifactEffects.js';
import { isLookCopy } from '../../src/net/appearanceLaw.js';
import { WEAPONS } from '../../src/characters/weapons.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'combat', 'hands');

const enc = (v) => {
  if (typeof v === 'number') {
    if (Number.isNaN(v)) return 'NaN';
    if (v === Infinity) return 'Inf';
    if (v === -Infinity) return '-Inf';
    if (Object.is(v, -0)) return '-0';
    return v;
  }
  if (Array.isArray(v)) return v.map(enc);
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, enc(x)]));
  return v === undefined ? null : v;
};
const cases = [];
const put = (f, a, r) => cases.push({ f, a: enc(a), r: enc(r) });

/** xorshift128 on 32-bit words, the seeded stream every fixture shares. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
const R = rng(7);
const NUMS = [0, -0, 1, -1, 0.5, 2.5, 7.5, 50, 49, 51, 55, 100, 150, 1e-9, 0.0625, 0.199, 0.4, 0.09, 123.456, -3.75, 1e9, NaN, Infinity, -Infinity];
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const num = () => (R() < 0.3 ? pick(NUMS) : (R() - 0.3) * 200);

// ---- hand descriptions ---------------------------------------------------------------------------------------------
/** A hand desc in the fixture's words, and the JS object the law reads. */
const descs = [null, { item: false, ti: null, sh: false, ha: null, ty: null }];
for (const ti of [563, 120, null]) for (const ty of [0, 1, 2, 4, 13, 15, 19, 20, null]) for (const ha of [1, 4, null]) for (const sh of [false, true])
  descs.push({ item: true, ti, sh, ha, ty });
const jsDesc = (d) => (d == null ? null : { item: d.item ? (d.ti == null ? {} : { templateIndex: d.ti }) : null, shield: d.sh, hands: d.ha ?? undefined, type: d.ty ?? undefined });

for (const d of descs) put('dualEligible', [d], L.dualEligible(/** @type {any} */ (jsDesc(d))));
for (let i = 0; i < 600; i++) {
  const r = pick(descs), l = pick(descs), claws = R() < 0.1, leftBusy = R() < 0.1;
  put('handsModeOf', [r, l, claws, leftBusy], L.handsModeOf({ right: jsDesc(r), left: jsDesc(l), claws, leftBusy }));
  put('gunHandOf', [r, l], L.gunHandOf(jsDesc(r), jsDesc(l)));
  const lead = pick(['L', 'R']);
  put('spellHandOf', [lead, r, l, leftBusy], spellHandOf({ lead, right: jsDesc(r), left: jsDesc(l), leftBusy }));
}

const HANDS = ['L', 'R'];
const MODES = ['single', 'fists', 'dual'];
for (let i = 0; i < 300; i++) {
  const mode = pick(MODES), lead = pick(HANDS), last = pick([null, 'L', 'R']), since = pick([0, 0.5, 0.75, 0.7500001, 2, Infinity, NaN]);
  const s = L.strikeHandOf({ mode, lead, last, sinceLast: since });
  put('strikeHandOf', [mode, lead, last, since], s);
  const gunHand = pick([null, 'L', 'R']), gunReady = R() < 0.5;
  put('mixedStrike', [s, gunHand, gunReady, lead], L.mixedStrike(s, { gunHand, gunReady, lead }));
}
for (const m of MODES) put('twoHanded', [m], L.twoHanded(m));
const STATES = ['Idle', 'StrikeDown', 'StrikeDownLeft', 'StrikeLeft', 'StrikeRight', 'StrikeDownRight', 'StrikeUp', 'Other'];
const painted = (fists) => (state) => (fists ? (L.MELEE_PAINTED_ARM[{ Idle: 0, StrikeDown: 1, StrikeDownLeft: 2, StrikeLeft: 3, StrikeRight: 4, StrikeDownRight: 5, StrikeUp: 6 }[state] ?? 0] ?? 'R') : 'R');
for (const st of STATES) {
  put('mirrorStrike', [st], L.mirrorStrike(st));
  for (const hand of HANDS) for (const lh of [false, true]) for (const fists of [false, true])
    put('strikePicture', [hand, st, lh, fists], L.strikePicture(hand, st, { leftHanded: lh, painted: painted(fists) }));
}
for (let i = 0; i < 40; i++) {
  const r = { x: num(), y: 1, w: num(), h: 2 }, width = num(), x0 = num();
  put('mirrorRect', [r.x, r.w, width, x0], L.mirrorRect(r, width, x0).x);
}
for (const a of [...NUMS, 0, 10, 20, 35, 44, 45, 46, 54.9, 55, 65, 75, 95, 150, -100]) put('offHandToHit', [a], L.offHandToHit(a));
for (let i = 0; i < 200; i++) {
  const w = pick([0, 1, 2.5, 3, 7.5, 12, NaN, -2, num()]), s = pick([0, 30, 50, 80, 100, 140, NaN, num()]);
  put('offHandBurden', [w, s], L.offHandBurden(w, s));
}
for (let i = 0; i < 300; i++) {
  const burden = pick([1, 1.1, 1.25, 1.5, 3, NaN, 0.5, num()]), ticks = pick([0, 3, 5, 8, num()]), tick = pick([0, 0.09, 0.199, 0.4, -1, num()]), carry = pick([0, 0.3, 0.999, NaN, -1, num()]);
  put('offHandHold', [burden, ticks, tick, carry], L.offHandHold({ burden, ticks, tick, carry }));
}
for (const d of [...NUMS, 1, 2, 3, 4, 5, 6, 7, 0.4, 0.6, 1.3, 12.5, 2.5]) put('offHandDamage', [d], L.offHandDamage(d));
for (let i = 0; i < 200; i++) {
  const v = num(), t = num(), tau = pick([0, 0.05, 0.14, -1, NaN, num()]), dt = pick([0, 0.016, 0.1, -0.1, NaN, num()]);
  put('easeTo', [v, t, tau, dt], L.easeTo(v, t, tau, dt));
  const g = pick([0, 0.3, 1, num()]), on = R() < 0.5;
  put('guardStep', [g, on, dt], L.guardStep(g, on, dt));
  const side = pick(['left', 'right']), time = num(), bounce = pick([0, 0.5, 1, -1, num()]), hand = pick(HANDS), height = pick([null, 0, 120, NaN, num()]);
  put('guardOffset', [g, side === 'left', time, bounce, hand, height], L.guardOffset(g, side, { time, bounce, hand, height }));
  put('guardDrop', [g, height ?? 0], guardDrop(g, height ?? 0));
}
// pairSpreadAngle: the inner edges as a line in the angle, sampled by the callback
for (let i = 0; i < 60; i++) {
  const k = pick([-2, -0.5, 0, 0.3, 1, 3]), c = pick([-0.2, -0.05, 0, 0.02, 0.1]), fov = pick([0.8, 1.2, 1.5707963267948966, 2]);
  const none = R() < 0.1;
  const inner = (a) => (none ? null : { L: k * a + c, R: k * a + c });
  put('pairSpreadAngle', [k, c, none, fov], L.pairSpreadAngle(inner, fov));
}
for (let i = 0; i < 200; i++) {
  const phase = pick([0, 1, 6.2, 7, -1, NaN, num()]), speed = pick([0, 1, 5, 9, -1, NaN, num()]), dt = pick([0, 0.016, 0.1, -1, num()]), bob = pick([0, 1.2, 7, NaN, num()]), fresh = R() < 0.2;
  put('runPhaseOfBob', [phase], L.runPhaseOfBob(phase));
  put('runPhaseStep', [phase, speed, dt], L.runPhaseStep(phase, speed, dt));
  put('runPhaseFollow', [phase, bob, speed, dt, fresh], L.runPhaseFollow(phase, bob, speed, dt, fresh));
  const hand = pick(HANDS);
  put('pumpOf', [phase, hand], L.pumpOf(phase, hand));
  put('pumpTarget3D', [phase, hand], L.pumpTarget3D(phase, hand));
  const w = pick([0, 0.5, 1, num()]), wanted = R() < 0.5, punching = R() < 0.3;
  put('runWeightStep', [w, wanted, punching, dt], L.runWeightStep(w, wanted, punching, dt));
  const wa = R() < 0.5, al = R() < 0.5, ww = R() < 0.5, air = pick([0, 0.6, 0.61, 2, NaN]);
  put('runHandsKept', [wa, al, ww, air], L.runHandsKept({ wanted: wa, aloft: al, wasWanted: ww, airSeconds: air }));
  const o = { running: R() < 0.8, standing: R() < 0.1, grounded: R() < 0.9, crouching: R() < 0.1, riding: R() < 0.1, swimming: R() < 0.1, climbing: R() < 0.1, speed: pick([0, 0.99, 1, 5, NaN]), emptyHands: R() < 0.8, attacking: R() < 0.1 };
  put('runHandsWanted', [o], L.runHandsWanted(o));
}

// ---- mixedArm.js -------------------------------------------------------------------------------------------------
const pieces = [null, { holdAs: 'rifle', type: 19 }, { holdAs: 'pistol', type: 20 }, { holdAs: null, type: 1 }, { holdAs: 'bow', type: 18 }, { holdAs: null, type: null }];
for (let i = 0; i < 400; i++) {
  const weapon = pick(pieces), offWeapon = pick(pieces), dual = R() < 0.6, offShown = R() < 0.7, spellHand = R() < 0.3;
  const wj = weapon && { ...weapon, type: weapon.type ?? undefined }, oj = offWeapon && { ...offWeapon, type: offWeapon.type ?? undefined };
  const gunArm = M.gunArmOf({ dual, weapon: wj, offWeapon: oj });
  put('gunArmOf', [dual, weapon, offWeapon], gunArm);
  const hold = M.gunHoldOf({ weapon: wj, offWeapon: oj, dual, offShown, spellHand });
  put('gunHoldOf', [weapon, offWeapon, dual, offShown, spellHand], hold && { row: hold.row === oj ? 'L' : 'R', pair: hold.pair, only: hold.only, lone: hold.lone });
  put('offStanceTypeOf', [weapon, offWeapon], M.offStanceTypeOf({ weapon: wj, offWeapon: oj }));
  const hand = pick([null, 'L', 'R']), attacking = R() < 0.6;
  put('gunAimShooting', [attacking, hold && { only: hold.only }, dual, hand], M.gunAimShooting({ attacking, hold, dual, hand }));
  put('blowWeaponOf', [hand, !!oj], M.blowWeaponOf({ hand, weapon: 'W', offWeapon: oj ? 'O' : null }) === 'O' ? 'L' : 'R');
  const offType = pick([null, 1, 19, NaN, Infinity]);
  put('blowTypeOf', [gunArm, pick(HANDS), offType], null);
  const last = cases[cases.length - 1];
  last.r = enc(M.blowTypeOf({ gunArm, hand: last.a[1], offType }));
}
const SLOTS = [[], ['weapon'], ['offweapon'], ['weapon', 'offweapon'], ['offweapon', 'weapon'], ['shield', 'weapon']];
for (const slots of SLOTS) for (const hand of HANDS) {
  const ps = slots.map((slot) => ({ slot }));
  const p = M.muzzlePieceOf(ps, hand);
  put('muzzlePieceOf', [slots, hand], p ? ps.indexOf(p) : null);
}

// ---- spellHand.js live -------------------------------------------------------------------------------------------
_resetSpellHand();
for (let i = 0; i < 60; i++) {
  const up = R() < 0.4, fits = R() < 0.4, busy = R() < 0.5, pend = R() < 0.5;
  tellSpellHand({ up, fits, busy });
  tellCastPending(pend);
  put('spellHandLive', [up, fits, busy, pend], { up: spellHandUp(), busy: spellHandBusy(), pending: castPending() });
}

// ---- diverseWeapons.js -------------------------------------------------------------------------------------------
const SPECIAL = ENCHANTMENT_TYPES.SpecialArtifactEffect;
const ENCH = [[], [null], [{ type: SPECIAL, param: ARTIFACTS.Wabbajack }], [{ type: SPECIAL, param: 1 }], [{ type: 3, param: 0 }], [{ type: SPECIAL, param: 1 }, { type: 3 }], [{ type: SPECIAL, param: 2 }, { type: SPECIAL, param: ARTIFACTS.Wabbajack }]];
const encEnch = (es) => es.map((e) => (e ? { kind: e.type ?? null, param: e.param ?? null } : { kind: null, param: null }));
put('constants', [], { special: SPECIAL, wabbajack: ARTIFACTS.Wabbajack, weapons: WEAPONS });
for (let ti = 110; ti <= 133; ti++) for (const enchanted of [false, true]) for (const artifact of [false, true]) for (const es of ENCH) {
  const item = artifact ? { templateIndex: ti, artifact, enchantments: es } : { templateIndex: ti, enchantments: es };
  // the port takes the JS's isArtifact as read by the caller: an enchantment can make an item an artifact by itself
  const isArt = !isLookCopy(item) && (item.artifact === true || hasArtifactEffect(item));
  put('moddedWeaponFilename', [ti, enchanted, isArt, encEnch(es)], moddedWeaponFilename(item, enchanted));
  if (es.length === 0) for (const enabled of [false, true]) put('atlasFileName', [ti, enchanted, isArt, enabled], atlasFileName(item, 'CLASSIC.CIF', enabled, enchanted));
}
for (const enabled of [false, true]) put('atlasFileNameEmpty', [enabled], atlasFileName(null, 'CLASSIC.CIF', enabled, false));
for (const metal of ['', 'Iron', 'Daedric']) for (const ds of [false, true]) put('customTextureNames', ['WEAPON04.CIF', 3, 2, metal, ds], customTextureNames('WEAPON04.CIF', 3, 2, metal, ds));

mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'hands.json'), JSON.stringify(cases));
