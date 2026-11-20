// The first-person rig's records, tables, body-part law, arm assembly and the item map (src/formats/morrowind/
// mwFirstPerson.js, mwItemMap.js) on a synthetic ESM written here (ours, no Morrowind data) and the repo's generated
// MW fixtures. The ESM bytes and each case's spec ride in the JSON, so crates/dfo-mw/tests/fp.rs reads the same
// inputs and matches the hashes.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { FIXTURES, TIMES } from './mw.mjs';
import { fnv } from './_util.mjs';
import { canonHash } from './_canon.mjs';
import * as FP from '../../../src/formats/morrowind/mwFirstPerson.js';
import * as IM from '../../../src/formats/morrowind/mwItemMap.js';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import { buildSkeleton, accumRootRef } from '../../../src/formats/morrowind/mwSkin.js';
import { collectTextKeys, normalizeTextKeys, extractTracks, clipGroups, resetClip, sampleTrack } from '../../../src/formats/morrowind/mwAnim.js';
import { nodeTransformOf } from '../../../src/formats/morrowind/mwCharacter.js';
import { WEAPONS } from '../../../src/characters/weapons.js';
import * as PC from '../../../src/formats/morrowind/mwPartClock.js';
import { flattenNif } from '../../../src/formats/morrowind/mwNifMesh.js';
import { ARMOR_MATERIAL } from '../../../src/systems/armorMaterials.js';
import { ARMOR_ENUM } from '../../../src/combat/enemyEquipment.js';
import { bowClip } from '../../../test/fixtures/mw/bowClip.mjs';
import { creatureModel, creatureClip } from '../../../test/fixtures/mw/creatureRig.mjs';

const file = (n) => new Uint8Array(readFileSync(join(FIXTURES, n)));
const hex = (b) => Buffer.from(b).toString('hex');
const enc = (s) => Array.from(s, (c) => c.charCodeAt(0) & 255);
const u32 = (n) => [n & 255, (n >>> 8) & 255, (n >>> 16) & 255, (n >>> 24) & 255];
const i16 = (n) => [n & 255, (n >> 8) & 255];
const f32b = (x) => Array.from(new Uint8Array(Float32Array.of(x).buffer));
const z = (s) => [...enc(s), 0];
const sub = (name, data) => [...enc(name), ...u32(data.length), ...data];
const rec = (type, subs) => {
  const body = subs.flat();
  return [...enc(type), ...u32(body.length), 0, 0, 0, 0, 0, 0, 0, 0, ...body];
};
const zeros = (n) => new Array(n).fill(0);

function body(id, model, race, part, { female = false, vampire = false, notPlayable = false, kind = 0 } = {}) {
  return rec('BODY', [sub('NAME', z(id)), sub('MODL', z(model)), sub('FNAM', z(race)), sub('BYDT', [part, vampire ? 1 : 0, (female ? 1 : 0) | (notPlayable ? 2 : 0), kind])]);
}
function race(id, flags, hm = 1, hf = 1, wm = 1, wf = 1) {
  return rec('RACE', [sub('NAME', z(id)), sub('RADT', [...zeros(120), ...f32b(hm), ...f32b(hf), ...f32b(wm), ...f32b(wf), ...u32(flags)])]);
}
function weap(id, model, type, { speed = 1, ench = false, short = false } = {}) {
  const wpdt = short ? zeros(20) : [...f32b(5), ...u32(10), ...i16(type), ...i16(77), ...f32b(speed), ...f32b(1), ...zeros(12)];
  return rec('WEAP', [sub('NAME', z(id)), ...(model ? [sub('MODL', z(model))] : []), sub('FNAM', z(id.toUpperCase())), sub('WPDT', wpdt), ...(ench ? [sub('ENAM', z('e'))] : [])]);
}
function ligh(id, model, flags) {
  return rec('LIGH', [sub('NAME', z(id)), sub('MODL', z(model)), sub('FNAM', z(id)), sub('LHDT', [...f32b(1), ...u32(5), ...u32(100), ...u32(200), ...u32(0xffaa00), ...u32(flags)])]);
}
function mgef(index, { short = false, cast = '', bolt = '', hit = '', area = '' } = {}) {
  const medt = short ? zeros(20) : [...u32(3), ...f32b(2.5), ...u32(0x0e07), ...u32(200), ...u32(100), ...u32(50), ...f32b(1), ...f32b(1.75), ...f32b(1)];
  return rec('MGEF', [sub('INDX', u32(index)), sub('MEDT', medt), sub('PTEX', z('vfx_part.dds')), ...(cast ? [sub('CVFX', z(cast))] : []), ...(bolt ? [sub('BVFX', z(bolt))] : []), ...(hit ? [sub('HVFX', z(hit))] : []), ...(area ? [sub('AVFX', z(area))] : [])]);
}
const stat = (id, model) => rec('STAT', [sub('NAME', z(id)), sub('MODL', z(model))]);
function refs(list) {
  const out = [];
  for (const [indx, male, female] of list) {
    out.push(sub('INDX', [indx]));
    if (male) out.push(sub('BNAM', z(male)));
    if (female) out.push(sub('CNAM', z(female)));
  }
  return out;
}
function clot(id, model, type, list, { ench = false } = {}) {
  return rec('CLOT', [sub('NAME', z(id)), ...(model ? [sub('MODL', z(model))] : []), sub('FNAM', z(id)), sub('CTDT', [...u32(type), ...zeros(8)]), ...(ench ? [sub('ENAM', z('e'))] : []), ...refs(list)]);
}
const armo = (id, model, list) => rec('ARMO', [sub('NAME', z(id)), sub('MODL', z(model)), sub('FNAM', z(id)), sub('AODT', zeros(24)), ...refs(list)]);
const crea = (id, model, flags, scale) => rec('CREA', [sub('NAME', z(id)), sub('MODL', z(model)), sub('FNAM', z(id)), sub('FLAG', u32(flags)), ...(scale == null ? [] : [sub('XSCL', f32b(scale))])]);
const gmst = (id, kind, v) => rec('GMST', [sub('NAME', z(id)), sub(kind, kind === 'STRV' ? enc(v) : kind === 'INTV' ? u32(v) : f32b(v))]);

/** The synthetic master: every record kind the readers take, with the edge rows each reader refuses or keeps. */
function syntheticEsm() {
  const R = [];
  R.push(rec('TES3', [sub('HEDR', zeros(300))]));
  const races = ['fprace', 'breton'];
  for (const r of races) {
    for (const [slot, part] of [['hand', 5], ['wrist', 6], ['forearm', 7], ['upperarm', 8], ['chest', 3], ['neck', 2], ['groin', 4], ['foot', 9], ['tail', 14]]) {
      R.push(body(`b_${r}_m_${slot}`, `b\\B_${r}_M_${slot}.NIF`, r, part));
      if (slot !== 'tail') R.push(body(`b_${r}_f_${slot}`, `b\\b_${r}_f_${slot}.nif`, r, part, { female: true }));
      if (part >= 5 && part <= 8) R.push(body(`b_${r}_m_${slot}.1st`, `b\\b_${r}_m_${slot}.1st.nif`, r, part));
    }
    R.push(body(`b_${r}_m_hand_late`, `b\\late_hand.nif`, r, 5));
  }
  R.push(body('b_fprace_f_hand.1st', 'b\\fhand1st.nif', 'fprace', 5, { female: true }));
  R.push(body('b_fprace_m_knee_np', 'b\\knee.nif', 'fprace', 11, { notPlayable: true }));
  R.push(body('b_fprace_m_knee_cloth', 'b\\kneec.nif', 'fprace', 11, { kind: 1 }));
  for (const id of ['breton_m_head_h04', 'breton_m_head_h0423', 'b_n_breton_m_head_02']) R.push(body(id, `b\\${id}.nif`, 'Breton', 0));
  for (const id of ['breton_m_hair_01', 'breton_m_hair_widow', 'b_n_breton_m_hair_05']) R.push(body(id, `b\\${id}.nif`, 'Breton', 1));
  R.push(body('b_n_breton_f_head_01', 'b\\fh1.nif', 'Breton', 0, { female: true }));
  R.push(body('b_v_breton_m_head_01', 'b\\vamp.nif', 'Breton', 0, { vampire: true, notPlayable: true }));
  R.push(body('b_v_breton_m_head_02', 'b\\vamp2.nif', 'Breton', 0, { vampire: true, notPlayable: true }));
  R.push(body('WerewolfHead', 'b\\wolfhead.nif', 'Wolf', 0, { notPlayable: true }));
  R.push(body('werewolfhair', 'b\\wolfhair.nif', 'Wolf', 1, { notPlayable: true }));
  R.push(rec('BODY', [sub('NAME', z('no_bydt')), sub('MODL', z('x.nif'))]));
  // the worn bodies the ARMO and CLOT references name
  for (const [id, part, kind] of [['a_steel_cuirass', 3, 2], ['a_steel_gauntlet_l', 5, 2], ['a_steel_gauntlet_r', 5, 2], ['a_steel_gauntlet_r.1st', 5, 2], ['a_iron_pauldron_l', 13, 2], ['a_iron_pauldron_r', 13, 2], ['a_iron_helmet', 0, 2], ['a_iron_boot_foot', 9, 2], ['a_iron_boot_ankle', 10, 2], ['a_shield_body', 0, 2], ['a_shield_cloth', 0, 1], ['c_shirt', 3, 1], ['c_shirt_f', 3, 1], ['c_robe', 3, 1], ['c_skirt', 4, 1], ['c_shoe', 9, 1], ['wolf_chest', 3, 1], ['wolf_hand', 5, 1], ['wolf_hand.1st', 5, 1]]) {
    R.push(body(id, `w\\${id}.nif`, '', part, { kind }));
  }
  R.push(race('fprace', 1, 1.1, 1.0, 1.2, 0.9));
  R.push(race('Breton', 1));
  R.push(race('argonian', 3, 1.05, 0.95, 1, 1));
  R.push(race('FPRACE', 3, 0.5, 0.5, 0.5, 0.5));   // the same id again: last wins, first place kept
  R.push(rec('RACE', [sub('NAME', z('shortradt')), sub('RADT', zeros(100))]));
  R.push(weap('iron dagger', 'w\\W_Dagger.nif', 0, { speed: 2.5 }));
  R.push(weap('steel shortsword', 'w\\ss.nif', 0));
  R.push(weap('silver longsword', 'w\\ls.nif', 1, { speed: 1.25 }));
  R.push(weap('steel longsword', 'w\\sls.nif', 1));
  R.push(weap('steel katana', 'w\\kat.nif', 1));
  R.push(weap('ebony longsword', 'w\\els.nif', 1, { ench: true }));
  R.push(weap('glass claymore', 'w\\gc.nif', 2));
  R.push(weap('iron war axe', 'w\\wa.nif', 7));
  R.push(weap('iron battle axe', 'w\\ba.nif', 8));
  R.push(weap('long bow', 'w\\lb.nif', 9));
  R.push(weap('adamantium arrow', 'w\\aa.nif', 12));
  R.push(weap('iron arrow', 'w\\ia.nif', 12));
  R.push(weap('short wpdt', 'w\\x.nif', 3, { short: true }));
  R.push(weap('no model', null, 3));
  R.push(crea('rat', 'r\\Rat.NIF', 0x148, 1.5));
  R.push(crea('golem', 'r\\golem.nif', 0x49, null));
  R.push(ligh('torch', 'l\\torch.nif', 0x12));
  R.push(ligh('torch_256_yellow', 'l\\t2.nif', 0x12));
  R.push(ligh('torch_256', 'l\\t1.nif', 0x2));
  R.push(ligh('light_torch_wall', 'l\\tw.nif', 0x10));
  R.push(ligh('lantern_blue', 'l\\lb.nif', 0x2));
  R.push(ligh('lantern', 'l\\l.nif', 0x3));
  R.push(rec('LIGH', [sub('NAME', z('shortlhdt')), sub('MODL', z('l.nif')), sub('LHDT', zeros(8))]));
  R.push(mgef(14, { cast: 'VFX_DestructCast', bolt: 'vfx_destructbolt', hit: 'MyHit' }));
  R.push(mgef(15, { area: 'myarea' }));
  R.push(mgef(300));
  R.push(mgef(16, { short: true }));
  R.push(stat('VFX_DestructCast', 'e\\cast.nif'));
  R.push(stat('myhit', 'e\\hit.nif'));
  R.push(stat('rock', 'x\\rock.nif'));
  R.push(stat('vfx_destructcast', 'e\\cast2.nif'));
  R.push(stat('myarea', 'e\\area.nif'));
  R.push(clot('common_shirt_01', 'c\\shirt1.nif', 2, [[3, 'c_shirt', 'c_shirt_f']]));
  R.push(clot('common_shirt_02', 'c\\shirt2.nif', 2, [[3, 'c_shirt', null]]));
  R.push(clot('expensive_shirt_01', 'c\\shirt3.nif', 2, [[3, 'c_shirt', null], [6, 'nobody', null]]));
  R.push(clot('exquisite_shirt_01', 'c\\shirt4.nif', 2, [[3, 'c_shirt', null]], { ench: true }));
  R.push(clot('common_robe_01', 'c\\robe.nif', 4, [[3, 'c_robe', null], [40, 'c_robe', null]]));
  R.push(clot('common_skirt_01', 'c\\skirt.nif', 7, [[5, 'c_skirt', null]]));
  R.push(clot('common_shoes_01', 'c\\shoes.nif', 1, [[15, 'c_shoe', null], [16, 'c_shoe', null]]));
  R.push(clot('common_pants_01', 'c\\pants.nif', 0, [[4, null, null]]));
  R.push(clot('werewolfrobe', null, 4, [[3, 'wolf_chest', null], [6, 'wolf_hand', null], [7, 'wolf_hand', null], [0, 'werewolfhead', null], [25, 'x', null], [1, 'missing', null]]));
  R.push(armo('steel_cuirass', 'a\\sc.nif', [[3, 'a_steel_cuirass', null]]));
  R.push(armo('steel_gauntlet_left', 'a\\sgl.nif', [[7, 'a_steel_gauntlet_l', null]]));
  R.push(armo('steel_gauntlet_right', 'a\\sgr.nif', [[6, 'a_steel_gauntlet_r', null]]));
  R.push(armo('iron_pauldron_left', 'a\\ipl.nif', [[24, 'a_iron_pauldron_l', null]]));
  R.push(armo('iron_pauldron_right', 'a\\ipr.nif', [[23, 'a_iron_pauldron_r', null]]));
  R.push(armo('iron_helmet', 'a\\ih.nif', [[0, 'a_iron_helmet', null]]));
  R.push(armo('iron_boots', 'a\\ib.nif', [[15, 'a_iron_boot_foot', null], [16, 'a_iron_boot_foot', null], [17, 'a_iron_boot_ankle', null], [18, 'a_iron_boot_ankle', null]]));
  R.push(armo('imperial_chain_cuirass', 'a\\icc.nif', [[3, 'a_steel_cuirass', null]]));
  R.push(armo('iron_shield', 'a\\is.nif', [[10, 'a_shield_body', null]]));
  R.push(armo('iron_towershield', 'a\\its.nif', [[10, 'a_shield_cloth', null]]));
  R.push(armo('netch_leather_shield', 'a\\nls.nif', []));
  R.push(armo('netch_leather_bracer_left', 'a\\nbl.nif', [[7, 'a_steel_gauntlet_l', null]]));
  R.push(armo('daedric_cuirass', 'a\\dc.nif', []));
  R.push(armo('ebony_greaves', 'a\\eg.nif', [[21, 'nobody', null], [99, 'x', null]]));
  R.push(gmst('i1stPersonSneakDelta', 'INTV', 10));
  R.push(gmst('i1stpersonsneakdelta', 'INTV', 99));
  R.push(gmst('fSomething', 'FLTV', 0.1));
  R.push(gmst('sName', 'STRV', 'Hello'));
  R.push(rec('GMST', [sub('NAME', z('iEmpty'))]));
  R.push([...enc('JUNK'), ...u32(1000), 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3]);   // a truncated tail ends the walk
  return Uint8Array.from(R.flat());
}

const badEsm = () => Uint8Array.from([...rec('TES3', [sub('HEDR', zeros(8))]), ...rec('CLOT', [sub('NAME', z('bad')), sub('CTDT', zeros(4))]), ...rec('ARMO', [sub('NAME', z('badarmo')), sub('MODL', z('m')), sub('INDX', [1, 2])])]);

const err = (f) => {
  try {
    return f();
  } catch (e) {
    return { error: String(e.message) };
  }
};

function records(esm) {
  return {
    walk: canonHash(FP.walkEsm(esm)),
    walkLimit: canonHash(FP.walkEsm(esm, { limit: 3 })),
    bodies: canonHash(FP.bodyParts(esm)),
    races: canonHash([...FP.raceRecords(esm)]),
    weapons: canonHash(FP.weaponRecords(esm)),
    creatures: canonHash(FP.creatureRecords(esm)),
    lights: canonHash(FP.lightRecords(esm)),
    magicEffects: canonHash(FP.magicEffectRecords(esm)),
    statics: canonHash(FP.vfxStaticRecords(esm)),
    clothes: canonHash(FP.clothingRecords(esm)),
    armors: canonHash(FP.armorRecords(esm)),
    gmst: canonHash(['i1stpersonsneakdelta', 'FSOMETHING', 'sname', 'iempty', 'nope'].map((id) => FP.gmstValue(esm, id))),
    beast: canonHash(['fprace', 'BRETON', 'argonian', 'shortradt', 'nope'].map((id) => FP.raceBeastFlag(esm, id))),
    extract: canonHash(FP.extractArmRecords(esm)),
    extractGmst: canonHash(FP.extractArmRecords(esm, { gmst: ['fsomething', 'SNAME', 'i1stpersonsneakdelta', 'nope'] })),
  };
}

const TYPES = [];
for (let t = -5; t <= 14; t++) TYPES.push(t);
const BASES = ['idle', 'runforward', 'walkback', 'turnleft', 'turnright', 'jump'];
const GROUP_SETS = [
  [],
  ['idle', 'runforward', 'walkforward', 'turnleft'],
  ['idle1h', 'idle2c', 'walkforward1h', 'walkback', 'spellturnleft', 'weapononehand', 'weapontwohand'],
  ['idle1s', 'idlehh', 'idlespell', 'runforward1s', 'walkforward2c', 'bluntonehand', 'handtohand', 'spellcast', 'bowandarrow', 'idlebow', 'jump1h'],
];

function tables() {
  const perType = TYPES.map((t) => [t, FP.weaponShortGroup(t), FP.weaponLongGroup(t), FP.weaponClass(t), FP.weaponFlags(t), FP.isRealWeapon(t), FP.isTwoHandedMelee(t), FP.weaponAttachBone(t), FP.ammoTypeFor(t), FP.arrowAttachBone(t), FP.reloadsItself(t), FP.shootsRatherThanSwings(t)]);
  const groups = [];
  for (const set of GROUP_SETS) {
    const has = (g) => set.includes(g);
    for (const t of TYPES) {
      groups.push(FP.composeWeaponGroup(t, has));
      for (const b of BASES) groups.push([FP.composeStanceGroup(b, t, has), FP.composeMovementGroup(b, t, has)]);
    }
  }
  const keys = [];
  for (const a of ['chop', 'slash', 'thrust', 'shoot']) for (const s of [0, 0.32, 0.33, 0.5, 0.66, 1]) for (const r of [false, true]) keys.push(FP.attackKeys(a, s, { reversed: r }));
  const times = [-1, 0, 0.2, 0.5, 0.8, 1, 1.5];
  const wind = [];
  for (const c of times) for (const a of times) for (const b of times) wind.push(FP.calculateWindUp(c, a, b));
  const release = [];
  for (const s of [0, 0.4, 1]) for (const a of times) for (const b of times) for (const h of [-1, 0.5, 1.2]) release.push(FP.releaseStartPoint(s, { minAttackTime: a, maxAttackTime: b, minHitTime: h, hitTime: 1 }));
  const moves = [];
  for (const forward of [0, 1, -1, 0.3]) for (const strafe of [0, 1, -1, 0.7]) for (const running of [false, true]) for (const sneaking of [false, true]) for (const turning of [0, 1, -1]) for (const thirdPerson of [false, true]) moves.push(FP.movementAnimState({ forward, strafe, running, sneaking, turning, thirdPerson }));
  const jumps = [];
  for (let m = 0; m < 64; m++) {
    const b = (i) => !!(m & (1 << i));
    jumps.push(FP.jumpAnimState({ grounded: b(0), swimming: b(1), levitating: b(2), jumpQueued: b(3), priorInAir: b(4), jumpPlaying: b(5) }));
  }
  const misc = {
    turn: [0, 1, -2, 3.14159, 10].map(FP.turnAnimSpeed),
    sneak: [[true, 10], [false, 10], [true, 0]].map(([s, d]) => FP.sneakOffset(s, d)),
    aim: [[0.7, false, 0.5], [0.7, true, 0.5], [0.1, false, 1], [null, false, 0.1]].map(([p, a, d]) => FP.aimingFactor(p, a, d)),
    neck: [0, 0.5, 1].map(FP.neckRotateFactor),
    shortGroups: FP.allWeaponShortGroups(),
    strikes: ['StrikeDown', 'StrikeDownLeft', 'StrikeDownRight', 'StrikeLeft', 'StrikeRight', 'StrikeUp', 'Nope'].map((s) => [FP.mwAttackType(s), FP.mwAttackType(s, { bow: true }), FP.strikeReversed(s)]),
  };
  return { perType: canonHash(perType), groups: canonHash(groups), keys: canonHash(keys), wind: canonHash(wind), release: canonHash(release), moves: canonHash(moves), jumps: canonHash(jumps), misc: canonHash(misc) };
}

/** A deterministic colour per record id, the samplers' stand-in on both sides (null for every id with "02"). */
export function colourOf(r) {
  const id = String(r.id);
  if (id.includes('02')) return null;
  let s = 0;
  for (const c of id) s += c.charCodeAt(0);
  return [(s * 7) % 256, (id.length * 31) % 256, (id.charCodeAt(0) * 13) % 256];
}

const WEAPONS_TABLE = Object.entries(WEAPONS);
const HAS_SETS = [null, ['meshes/w/ia.nif', 'meshes/w/lb.nif', 'meshes/w/sls.nif', 'meshes/l/t1.nif', 'meshes/l/lb.nif']];
const hasOf = (i) => (HAS_SETS[i] ? (p) => HAS_SETS[i].includes(p) : null);

function picks(rr) {
  const items = [...WEAPONS_TABLE.map(([, idx]) => ({ templateIndex: idx })), { templateIndex: 513 }, { templateIndex: 514 }, { templateIndex: 999 }, { templateIndex: 113, werecreatureClaws: true }, null];
  const weapon = items.map((it) => [FP.dfWeaponToMw(it, WEAPONS), FP.dfWeaponShape(it, WEAPONS)]);
  const pick = [];
  for (let h = 0; h < HAS_SETS.length; h++) {
    for (const t of [0, 1, 2, 7, 8, 9, 12, 3]) {
      for (const m of [null, 'Iron', 'Steel', 'Silver', 'Elven', 'Orcish', 'Daedric', 'Nope']) {
        for (const shape of [null, 'katana', 'longsword', 'waraxe']) pick.push(FP.pickWeaponRecord(rr.weapons, t, m, { has: hasOf(h), shape })?.id ?? null);
      }
    }
  }
  const lights = [0, 1].map((h) => [FP.pickTorchRecord(rr.lights, { has: hasOf(h) })?.id ?? null, FP.pickLanternRecord(rr.lights, { has: hasOf(h) })?.id ?? null]);
  return { weapon: canonHash(weapon), pick: canonHash(pick), lights: canonHash(lights) };
}

function kfSource(n) {
  const nif = parseNif(file(n));
  const keys = normalizeTextKeys(collectTextKeys(nif));
  return { keys, trackMap: extractTracks(nif), groupSet: new Set(clipGroups(keys)) };
}
const KF_SETS = [['armfpidle.kf'], ['armfpidle.kf', 'armfpweapon.kf'], ['armidle.kf', 'armfpmove.kf', 'armfpidle.kf'], []];

function sources() {
  const exists = [(p) => true, (p) => p.includes('xbase'), () => false];
  const lists = [];
  for (const e of exists) {
    for (const p of ['meshes/xbase_anim.1st.nif', 'meshes/base_anim_female.1st.NIF', 'meshes/wolf/skin.1st.nif', 'meshes/x.kf', 'meshes/xbase_anim.nif']) {
      for (const flag of [false, true]) lists.push([FP.fpAnimSources(p, e, { werewolf: flag }), FP.tpAnimSources(p, e, { werewolf: flag }), FP.creatureAnimSources(p, e, { bipedal: flag })]);
    }
  }
  const searches = KF_SETS.map((set) => {
    const srcs = set.map(kfSource);
    const groups = [...new Set(srcs.flatMap((s) => [...s.groupSet]))].sort().concat(['nope']);
    return {
      groups,
      keyTime: groups.flatMap((g) => [`${g}: start`, `${g}: stop`, `${g}: loop start`]).map((k) => FP.sourcesKeyTime(srcs, k)),
      velocity: groups.map((g) => [FP.sourcesVelocity(srcs, g), FP.sourceVelocityOf(srcs[0] ?? null, g)]),
      pick: canonHash(groups.map((g) => {
        const p = FP.pickAnimSource(srcs, g, resetClip, { loopFallback: true });
        return p ? [p.index, { ...p.state, ok: undefined }] : null;
      })),
      has: groups.map((g) => FP.anySourceHasGroup(srcs, g)),
      sweep: FP.clipSweepTimes(srcs, { startTime: 0.5, stopTime: 2 }, { perClip: 5 }),
      sweepIdle: FP.clipSweepTimes([], { startTime: 0.5, stopTime: 2 }),
    };
  });
  return { lists: canonHash(lists), searches: searches.map((s) => ({ ...s, keyTime: canonHash(s.keyTime), velocity: canonHash(s.velocity), sweep: canonHash(s.sweep), sweepIdle: canonHash(s.sweepIdle) })) };
}

// ---- the body-part law --------------------------------------------------------------------------------------------

const RACES = ['fprace', 'breton', 'BRETON', 'argonian', 'nope'];
const BODY_HAS = [null, ['meshes/b/breton_m_head_h04.nif'], ['meshes/breton_m_head_h04.nif', 'meshes/breton_m_head_h0411.nif', 'meshes/breton_m_head_h0423.nif', 'meshes/breton_m_hair_01.nif', 'meshes/breton_m_hair_0111.nif', 'meshes/breton_m_hair_widow.nif']];
const ROW_OPTS = [
  {},
  { beast: true, faceIndex: 3 },
  { faceIndex: 1, vampire: true },
  { faceIndex: -7, walk: { head: 4, hair: null } },
  { faceIndex: 2, faceMatch: { head: 'b_n_breton_m_head_02', hair: 'breton_m_hair_widow' }, faceTable: null },
  { faceIndex: 0, ownHeads: true, has: 2 },
  { faceIndex: 5, ownHeads: true, has: 1 },
];

function bodyLaw(parts) {
  const out = [];
  for (const race of RACES) {
    for (const female of [false, true]) {
      const rep = FP.armReport(parts, race, female);
      out.push({
        fp: canonHash([...FP.resolveBodyParts(parts, race, female, { firstPerson: true })]),
        tp: canonHash([...FP.resolveBodyParts(parts, race, female)]),
        report: canonHash(rep),
        paths: canonHash(FP.armMeshPaths(rep)),
        pools: BODY_HAS.map((h, i) => [false, true].map((own) => canonHash(FP.facePools(parts, race, female, { has: h && ((p) => BODY_HAS[i].includes(p)), own })))),
        rows: ROW_OPTS.map((o) => canonHash(FP.playerBodyRows(parts, race, female, { ...o, has: o.has ? (p) => BODY_HAS[o.has].includes(p) : null }))),
        vampire: canonHash(FP.vampireHeadRecord(parts, race, female)),
        curated: [0, 1, 2, 3, 9].map((i) => FP.curatedAnswersFace(FP.facePools(parts, race, female), race, female, i)),
      });
    }
  }
  return { cases: out, werewolf: canonHash(FP.werewolfHeadRows(parts)) };
}

// ---- the arm assembly ---------------------------------------------------------------------------------------------

const BOW_VARIANTS = { bow: {}, bowNoArrow: { arrow: false }, bowNoLimb: { limb: false } };
const bowBytes = Object.fromEntries(Object.entries(BOW_VARIANTS).map(([k, o]) => [k, bowClip(o)]));
const bytesOf = (n) => bowBytes[n] ?? file(n);

/** Each case: a skeleton, its parts (a file name, and the arrow's pre-clip node in the bow's file), a .kf and times. */
const ASM_CASES = [
  { skel: 'armskel.nif', parts: [{ slot: 'hand', file: 'armhand.nif' }, { slot: 'upperarm', file: 'armcuff.nif' }], kf: 'armidle.kf' },
  { skel: 'armskelx.nif', parts: [{ slot: 'hand', file: 'armhandx.nif' }, { slot: 'cuff', bones: ['Left Hand'], file: 'armcuffx.nif' }], kf: 'armidle.kf' },
  { skel: 'armskel.nif', parts: [{ slot: 'hand', bones: ['right hand'], file: 'armmixed.nif' }, { slot: 'hand', file: 'armnameless.nif' }] },
  { skel: 'armskel.nif', parts: [{ slot: 'hair', bones: ['left hand'], file: 'part.nif' }, { slot: 'chest', bones: ['Nope Bone'], file: 'part.nif' }, { slot: 'junk', file: 'armfp.esm' }] },
  { skel: 'armfp.nif', parts: [{ slot: 'hand', file: 'armfphand.nif' }, { slot: 'forearm', file: 'armfparm.nif' }, { slot: 'weapon', bones: ['Weapon Bone'], file: 'weapon.nif' }], kf: 'armfpidle.kf' },
  { skel: 'armfp.nif', parts: [{ slot: 'hand', file: 'armfphand.nif' }, { slot: 'weapon', bones: ['Weapon Bone Left'], file: 'bow' }, { slot: 'arrow', bones: ['Weapon Bone Left'], file: 'arrow.nif', ammo: true, preClip: { file: 'bow', node: 'ArrowBone' } }], kf: 'armfpweapon.kf', clocks: true },
  { skel: 'armfp.nif', parts: [{ slot: 'weapon', bones: ['Weapon Bone Left'], file: 'bowNoArrow' }, { slot: 'arrow', bones: ['Weapon Bone Left'], file: 'arrow.nif', ammo: true, preClip: { file: 'bowNoArrow', node: 'ArrowBone' } }, { slot: 'shield', bones: ['Left Hand'], file: 'bow' }], clocks: true },
  { skel: 'armfp.nif', parts: [{ slot: 'weapon', bones: ['Weapon Bone'], file: 'bowNoLimb' }, { slot: 'weapon', bones: ['Weapon Bone'], file: 'boneoffset.nif' }], clocks: true },
  { skel: 'armskelw.nif', parts: [{ slot: 'weapon', file: 'weapon.nif' }, { slot: 'hand', file: 'armhand.nif' }], kf: 'armidle.kf' },
];
const CLOCK_TIMES = [0, 0.4, 0.55, 0.7, 0.9, 1, 5];

function partOf(spec) {
  const p = { slot: spec.slot, bytes: bytesOf(spec.file) };
  if (spec.bones) p.bones = spec.bones;
  if (spec.ammo) p.ammo = true;
  if (spec.preClip) {
    const nif = parseNif(bytesOf(spec.preClip.file));
    p.preClip = { nif, node: spec.preClip.node };
    p.preTransform = nodeTransformOf(nif, spec.preClip.node);
  }
  return p;
}

/** An assembly's whole state after a pose, hashed: the rows, every piece's buffers, the bounds, the effects. */
function asmState(asm) {
  return {
    rows: canonHash(FP.armPieceRows(asm.pieces)),
    positions: asm.pieces.map((p) => fnv(p.positions)),
    normals: asm.pieces.map((p) => (p.normals ? fnv(p.normals) : null)),
    sources: asm.pieces.map((p) => (p.source ? fnv(p.source) : null)),
    boxes: canonHash(asm.pieces.map((p) => p.box ?? null)),
    bounds: canonHash(asm.bounds),
  };
}

async function assemblies() {
  const out = [];
  for (const c of ASM_CASES) {
    const asm = await FP.assembleFirstPersonArm({ skeletonBytes: file(c.skel), parts: c.parts.map(partOf) });
    const res = { ok: asm.ok, error: asm.error ?? null, notes: asm.notes ?? [], effects: (asm.effects ?? []).length };
    if (!asm.ok) {
      out.push(res);
      continue;
    }
    res.rest = asmState(asm);
    res.camera = FP.firstPersonCameraRef(asm.skeleton);
    res.mask = [...FP.blendMaskBones(asm.skeleton)].sort();
    res.poses = [];
    if (c.kf) {
      const tracks = extractTracks(parseNif(file(c.kf)));
      const accumRoot = accumRootRef(asm.skeleton, tracks);
      for (const t of TIMES) {
        FP.poseAssembly(asm, { sampleTrack, tracks, time: t, accumRoot, neckPitch: t / 3, neckAim: 0.5, neckOffset: FP.sneakOffset(t > 1, 10) });
        res.poses.push(asmState(asm));
      }
      const times = FP.clipSweepTimes([], { startTime: 0, stopTime: 2 }, { perClip: 5 });
      res.union = canonHash(FP.clipUnionBounds(asm, (t) => FP.poseAssembly(asm, { sampleTrack, tracks, time: t, accumRoot }), times));
      const rest = FP.poseAssembly(asm).bounds;
      if (rest) {
        const map = FP.frontViewMapper(rest, 320, 240, 8);
        res.mapper = canonHash(asm.pieces.flatMap((p) => [map(p.positions[0], p.positions[1], p.positions[2])]));
      }
    }
    if (c.clocks) {
      res.clocks = [];
      for (const t of CLOCK_TIMES) {
        const moved = FP.posePartClocks(asm, t, { frameTime: t * 2 });
        FP.poseAssembly(asm, { time: t });
        res.clocks.push({ moved, state: asmState(asm), gens: asm.pieces.map((p) => p.sourceGen ?? 0) });
      }
      res.clocks.push({ moved: FP.posePartClocks(asm, 0.7, { slots: new Set(['shield']) }) });
    }
    out.push(res);
  }
  return out;
}

async function creatures() {
  const out = {};
  for (const [name, o] of Object.entries({ plain: {}, normals: { normals: true }, noTriBip: { withTriBip: false, normals: true } })) {
    const bytes = creatureModel(o);
    const asm = await FP.assembleCreature({ modelBytes: bytes });
    const res = { ok: asm.ok, error: asm.error ?? null, notes: asm.notes ?? [], dropped: asm.dropped ?? [], effects: (asm.effects ?? []).length, rest: asmState(asm), poses: [] };
    const tracks = extractTracks(parseNif(creatureClip()));
    for (const t of [0, 1.5, 2.35, 2.5, 4]) {
      FP.poseAssembly(asm, { sampleTrack, tracks, time: t, accumRoot: accumRootRef(asm.skeleton, tracks) });
      res.poses.push(asmState(asm));
    }
    out[name] = { bytes: hex(bytes), ...res };
  }
  out.clip = hex(creatureClip());
  out.junk = (await FP.assembleCreature({ modelBytes: file('armfp.esm') })).ok;
  return out;
}

// ---- the part clock -----------------------------------------------------------------------------------------------

function partClock(nif) {
  const pc = PC.partClockOf(nif);
  const ix = (r) => nif.records.indexOf(r);
  const names = [...new Set(nif.records.map((r) => r?.name).filter((n) => typeof n === 'string' && n))];
  const res = { names, tracks: [...pc.tracks.keys()].map(ix), morphs: [...pc.morphs.keys()].map(ix), animated: pc.animated };
  const times = [...TIMES, ...CLOCK_TIMES];
  res.nodes = canonHash(names.map((n) => times.map((t) => [PC.nodeClockAt(nif, n, t, t + 1), PC.nodeAffineAt(nif, n, t, t + 1)])));
  let batches = [];
  try {
    batches = flattenNif(nif);
  } catch {
    batches = [];
  }
  res.batches = batches.map((b) => ({
    moves: PC.batchMoves(nif, b),
    poses: times.map((t) => {
      const out = new Float32Array(b.positions.length);
      const nrm = b.normals ? new Float32Array(b.normals.length) : null;
      const ok = PC.posePartBatch(nif, b, t, out, nrm, t + 0.25);
      return ok ? [fnv(out), nrm ? fnv(nrm) : null] : false;
    }),
  }));
  return res;
}

function partClocks() {
  const out = {};
  for (const name of readdirSync(FIXTURES).sort()) {
    if (!name.endsWith('.nif') && !name.endsWith('.kf')) continue;
    let nif;
    try {
      nif = parseNif(file(name));
    } catch {
      continue;
    }
    out[name] = partClock(nif);
  }
  for (const n of Object.keys(bowBytes)) out[n] = partClock(parseNif(bowBytes[n]));
  out.clockFor = [[0, 1, 2], [0x20, 1, 2], [0x21, 3, 4], [0x10, 5, 6]].map(([f, v, t]) => PC.clockFor(f, v, t));
  return out;
}

// ---- the item map -------------------------------------------------------------------------------------------------

const GARMENTS = ['Short Shirt', 'Long Shirt', 'Plain Robes', 'Casual Pants', 'Shoes', 'Short Skirt', 'Sash', 'Casual Cloak', 'Nope'];
const EQUIP = ['Head', 'RightArm', 'LeftArm', 'ChestArmor', 'Gloves', 'LegsArmor', 'Feet', 'RightHand', 'LeftHand', 'ChestClothes', 'LegsClothes', 'Cloak1', 'Cloak2'];
const EQUIP_SLOTS = Object.fromEntries(EQUIP.map((k, i) => [k, i]));
const LOADOUTS = [
  {},
  { Head: [107, 0x0200], ChestArmor: [102, 0x0201], Gloves: [103, 0x0201], Feet: [108, 0x0200], LeftHand: [110, 0x0200], RightHand: [113, 0] },
  { ChestClothes: [214, 0, 2], LegsClothes: [151, 0, 1], Feet: [147, 0, 3], Cloak1: [154, 0, 2], RightArm: [106, 0x0200], LeftArm: [105, 0x0200] },
  { ChestArmor: [102, 0x0207], LegsArmor: [104, 0x0201], Head: [107, 0x0201], LeftHand: [112, 0x0200], ChestClothes: [215, 0, 9] },
  { ChestClothes: [146, 0, 1], LegsClothes: [153, 0, 4], Cloak1: [155, 0, 7], Cloak2: [191, 0, 1], Feet: [149, 0, 0] },
  { ChestArmor: [520, 0x0203], LegsArmor: [516, 0x0201], Gloves: [525, 0x0201], Head: [522, 0x0209] },
];
const SKIN_ROWS = [
  { slot: 'chest', bones: ['chest'] },
  { slot: 'hand', bones: ['left hand', 'right hand'] },
  { slot: 'forearm', bones: ['left forearm', 'right forearm'] },
  { slot: 'upperarm', bones: ['left upper arm', 'right upper arm'] },
  { slot: 'foot', bones: ['left foot', 'right foot'] },
  { slot: 'knee', bones: ['left knee'] },
  { slot: 'groin', bones: ['groin'] },
  { slot: 'neck', bones: [] },
];
const slotsOf = (l) => EQUIP.map((k) => (l[k] ? { templateIndex: l[k][0], material: l[k][1], dye: l[k][2] ?? undefined } : null));

function itemMap(rr) {
  const clothing = [];
  for (const name of GARMENTS) {
    for (const dye of [null, 0, 2, 9, 12]) {
      for (const tier of [null, 0, 2, 3]) {
        for (const pick of [null, 0, 1, 5]) {
          clothing.push(IM.mwClothingRecord(rr.clothes, name, { dye, colourOf: dye === 12 ? null : colourOf, tier, pick }));
        }
      }
    }
  }
  const armorCases = [];
  for (const tmpl of [...Object.values(ARMOR_ENUM), 515, 520, 525, 526, 99]) {
    for (const m of [...Object.values(ARMOR_MATERIAL), 12345]) armorCases.push([tmpl, m]);
  }
  const armor = armorCases.map(([t, m]) => IM.mwArmorRecords(rr.armors, t, m));
  const worn = [];
  for (const l of LOADOUTS) {
    const pieces = IM.dfWornEquipment(slotsOf(l), EQUIP_SLOTS, ARMOR_ENUM);
    const cases = [];
    for (const female of [false, true]) {
      for (const beast of [false, true]) {
        for (const helmStyle of [undefined, 'open']) {
          const args = { pieces, armors: rr.armors, clothes: rr.clothes, bodyPool: rr.parts, female, colourOf, helmStyle, beast, beastWear: beast && helmStyle ? { feet: 'bare', helm: 'refuse' } : IM.BEAST_WEAR_WORN };
          const w = IM.composeWornArmor(args);
          cases.push([canonHash(w), canonHash(IM.fpWornAdds(w.adds)), canonHash(IM.composeWornModest(args, false)), canonHash(IM.shadowSkinRows(SKIN_ROWS, w.shadows).map((r) => [r.slot, r.bones]))]);
        }
      }
    }
    worn.push({ pieces: canonHash(pieces), armor: canonHash(IM.dfWornArmor(slotsOf(l), EQUIP_SLOTS, ARMOR_ENUM)), cases });
  }
  const robe = IM.werewolfRobeOf(rr.clothes);
  const pickWeapon = (ws, t, m) => FP.pickWeaponRecord(ws, t, m);
  return {
    armorCases,
    loadouts: LOADOUTS,
    skinRows: SKIN_ROWS,
    coverage: canonHash(IM.itemMapCoverage()),
    clothing: canonHash(clothing),
    armor: canonHash(armor),
    worn,
    robe: canonHash(robe),
    robeGroup: [false, true].map((f) => {
      if (!robe) return null;
      const g = IM.firstPersonPartGroup(robe, rr.parts, f);
      return canonHash([g.adds, g.reserved]);
    }),
    tiers: ['common_shirt', 'Expensive_x', 'extravagant_', 'exquisite', 'mod_shirt', ''].map(IM.clothingTierOf),
    report: [
      canonHash(IM.mwItemReport(rr.armors)),
      canonHash(IM.mwItemReport(rr.armors, { weapons: rr.weapons, clothes: rr.clothes, colourOf, pickWeapon })),
    ],
  };
}

// ---- the small readers --------------------------------------------------------------------------------------------

async function inspector() {
  const out = {};
  const recs = FP.extractArmRecords(syntheticEsm());
  out.isArm = [recs, { ...recs, version: 5 }, { ...recs, statics: null }, { ...recs, gmst: null }, null, 7, {}].map((r) => FP.isArmRecords(r));
  out.isArmJson = FP.isArmRecords(JSON.parse(JSON.stringify(recs)));
  out.skeletons = {};
  for (const n of ['armskel.nif', 'armskelx.nif', 'armskelw.nif', 'armskelcam.nif', 'armfp.nif', 'armfp.esm']) {
    const r = await FP.skeletonReport(file(n));
    out.skeletons[n] = r.ok ? { boneCount: r.boneCount, names: r.names, required: canonHash(FP.checkRequiredBones(r)) } : { ok: false, stage: r.stage };
  }
  out.previews = {};
  for (const n of ['armhand.nif', 'armcuff.nif', 'part.nif', 'bowmesh.nif', 'armfpidle.kf', 'armfp.esm', 'skinned.nif']) {
    const r = await FP.parseMeshForPreview(file(n));
    out.previews[n] = r.ok ? canonHash({ ...r, shapes: r.shapes.map((s) => ({ ...s, positions: fnv(s.positions), indices: fnv(s.indices) })) }) : { ok: false, stage: r.stage };
  }
  out.clips = {};
  const skel = buildSkeleton(parseNif(file('armfp.nif')));
  for (const n of ['armfpidle.kf', 'armfpweapon.kf', 'armfpmove.kf', 'armidle.kf', 'armfp.esm']) {
    for (const group of ['Idle', 'idle', 'WeaponOneHand', 'BowAndArrow', 'Nope']) {
      for (const sk of [null, skel]) {
        const r = await FP.clipReport({ kfBytes: file(n), skeleton: sk, group });
        out.clips[`${n}|${group}|${sk ? 1 : 0}`] = r.ok
          ? canonHash({
            header: r.header,
            rawKeys: r.rawKeys,
            keys: r.keys,
            groups: r.groups,
            group: r.group,
            clip: r.clip.ok ? { ...r.clip, ok: undefined } : { error: r.clip.reason },
            loopStopFinite: r.loopStopFinite,
            legacy: r.legacy,
            tracks: r.tracks.slice().sort((a, b) => (a.bone < b.bone ? -1 : a.bone > b.bone ? 1 : 0)),
            binding: r.binding ? { ...r.binding, unmatchedTracks: r.binding.unmatchedTracks.slice().sort() } : null,
            accumRoot: r.accumRoot,
          })
          : { ok: false };
      }
    }
  }
  out.empty = (await FP.clipReport({ kfBytes: new Uint8Array(0) })).ok;
  out.readers = readers();
  return out;
}

/** The inspector's raw readers: the BSA index (whole, cut, tiny, not a BSA), the record census and the skin verdict. */
function readers() {
  const out = { skeletons: canonHash(FP.FP_SKELETONS) };
  const bsa = file('fixture.bsa');
  for (const [k, b] of [['whole', bsa], ['cut', bsa.subarray(0, 40)], ['tiny', bsa.subarray(0, 8)], ['nif', file('armfp.nif')]]) {
    try {
      out[`bsa|${k}`] = canonHash(FP.parseBsaIndex(b));
    } catch (e) {
      out[`bsa|${k}`] = { error: String(e.message ?? e) };
    }
  }
  for (const n of readdirSync(FIXTURES).filter((f) => /\.(nif|kf)$/.test(f)).sort()) {
    out[`scan|${n}`] = canonHash([...FP.scanNifRecordTypes(file(n)).entries()]);
    out[`verdict|${n}`] = canonHash(FP.skinVerdict(file(n)));
  }
  return out;
}

export default async function () {
  const esm = syntheticEsm();
  const rr = FP.extractArmRecords(esm);
  const armfp = file('armfp.esm');
  const armparts = file('armparts.esm');
  return {
    esm: hex(esm),
    badEsm: hex(badEsm()),
    spec: { times: TIMES, clockTimes: CLOCK_TIMES, asmCases: ASM_CASES, races: RACES, bodyHas: BODY_HAS, rowOpts: ROW_OPTS, garments: GARMENTS, types: TYPES, groupSets: GROUP_SETS, bases: BASES, kfSets: KF_SETS, hasSets: HAS_SETS },
    weaponsTable: WEAPONS_TABLE,
    records: records(esm),
    armfpRecords: records(armfp),
    armpartsRecords: records(armparts),
    bad: { clothes: err(() => FP.clothingRecords(badEsm())), armors: err(() => FP.armorRecords(badEsm())), extract: err(() => FP.extractArmRecords(badEsm())) },
    tables: tables(),
    picks: picks(rr),
    sources: sources(),
    body: { synthetic: bodyLaw(rr.parts), armfp: bodyLaw(FP.bodyParts(armfp)), armparts: bodyLaw(FP.bodyParts(armparts)) },
    assemblies: await assemblies(),
    creatures: await creatures(),
    bows: Object.fromEntries(Object.entries(bowBytes).map(([k, b]) => [k, hex(b)])),
    partClocks: partClocks(),
    items: itemMap(rr),
    inspector: await inspector(),
  };
}
