// The terms of a seat's melee blow, as its page's swing rolled them (src/combat/playerWeapon.js resolveHit), read
// from what the server knows itself: the foe's back to the body the server believes, the hands the record holds,
// and a technique its weapon or its martial path carries, on the server's own clock of it. The page's `hit` names
// the swing's way, its hand and its technique (net/gsWire.js readGsSwingTerms); a name the record cannot carry is
// rolled plain and logged once, never trusted. Every rule here is the page's own, imported.
import { isHandWraps } from '../../src/characters/handWrapsIds.js';
import { playerAttackOptions, foeUnaware, WEAPON_REACH } from '../../src/combat/playerWeapon.js';
import { backstabSkillOf } from '../../src/scenes/hostCombat.js';
import { offHandToHit, OFF_HAND_BLOW } from '../../src/combat/twoHands/handsLaw.js';
import { liveStat } from '../../src/systems/statMods.js';
import { blowMult, scaleBlowDamage, bodyRadius } from '../../src/combat/technique/techniqueBlow.js';
import { techniqueById, techniqueFamily } from '../../src/combat/technique/techniqueRoster.js';
import { bareHandPiece, swingBlow, techniqueFatigue } from '../../src/combat/techniques.js';
import { signatureFor } from '../../src/systems/martialPaths.js';
import { techniqueCooldown } from '../../src/systems/loot/attackSpeed.js';
import { techniqueOf } from '../../src/systems/loot/lootRarity.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { GS_SWING_WAYS } from '../../src/net/gsWire.js';
import { holdsPair } from './seatHands.js';
import { seatBehind } from './seatEvents.js';
import { bodySees, swingNear, CHEST_M } from './sight.js';
import { SHOT_CLOCK_SLACK_MS } from './shots.js';

/** The mechanics whose blow is a melee swing: a strike where the body stands, a leap's landing, a dash's end. */
const MELEE_MECHS = Object.freeze(['swing', 'leap', 'dash']);
/** How long the blows of one press may keep coming: its page strikes every foe it reaches on one hit frame. */
export const PRESS_MS = 1000;
/** How far past a reach a blow may land, and how much height it reaches across: the room's own melee slack. */
const SLACK_M = 1;
const UP_M = 3;
/** A foe's height where its brain names none: a player's capsule. */
const FOE_HEIGHT_M = 1.8;
/** The ticks of a foe's feet a blow is judged against: the half second a page's copy trails the server's foe. */
const TRAIL_TICKS = 10;

/** The plain terms: no swing modifiers, as the server rolled every blow before a swing named its own. */
const PLAIN = Object.freeze({ opts: Object.freeze({}), far: false, times: 1, weigh: (/** @type {number} */ d) => d });

/** What a sheet wears on its hands: the piece a bare hand's technique is read from. */
export function glovesOf(/** @type {any} */ sheet) {
  try {
    return equipTableOf(sheet)?.[EQUIP_SLOTS.Gloves] ?? null;
  } catch {
    return null;
  }
}

/**
 * The melee technique a seat's swing may be, by the id its page names: the line on the weapon it struck with (the
 * gauntlets' with a bare hand), or the signature of the seat's martial path for the weapon's family, as the page's
 * technique key reads them (combat/techniques.js techniqueInHand). Answers `{ id, rule, value }`, or null for none of these.
 * @param {any} sheet @param {any} weapon the piece the swing struck with, null for a bare hand @param {string} id
 */
export function swingTechnique(sheet, weapon, id) {
  if (typeof id !== 'string') return null;
  const wraps = isHandWraps(weapon) ? weapon : null;
  const line = techniqueOf(wraps || !weapon ? bareHandPiece(wraps, glovesOf(sheet)) : weapon);
  let rule = line?.param === id ? techniqueById(id) : null;
  const value = rule ? line.value : 0;
  if (!rule && sheet) {
    const family = weapon ? techniqueFamily(weapon) : 'handToHand';
    const signature = family ? signatureFor(sheet, family) : null;
    if (signature?.id === id) rule = signature;
  }
  return rule && (rule.zone || MELEE_MECHS.includes(rule.mech)) ? { id, rule, value } : null;
}

/** How far a technique's blow reaches from the feet to a foe's capsule edge: its own reach, a leap's ring about the
 *  landing, or the whole of a dash's lane, which its body passed on its way. */
export function techniqueReach(/** @type {any} */ blow, /** @type {any} */ rule) {
  return rule.mech === 'dash' && rule.aim === 'lane' ? rule.length + rule.halfW : blow.reach;
}

/** Whether a blow from the body the server believes reaches foe `f` within `reach` of its capsule's edge, anywhere
 *  along its trail, with no wall between: the room's own test (foes.js reaches) at the technique's reach. */
export function reachesAt(/** @type {any} */ room, /** @type {any} */ seat, /** @type {any} */ f, /** @type {number} */ reach) {
  const m = seat.shadow?.anchored ? seat.shadow.motor : null;
  if (!m || !f.ai?.feet) return false;
  const half = (f.ai.height ?? FOE_HEIGHT_M) / 2;
  const far = reach + bodyRadius(f) + SLACK_M;
  const n = Math.min(f.trailN ?? 0, TRAIL_TICKS);
  for (let k = -1; k < n; k++) {
    const p = k < 0 ? f.ai.feet : f.trail.subarray(k * 3, k * 3 + 3);
    if (!swingNear(m.pos, p, half, far, UP_M)) continue;
    const marks = [[p[0], p[1] + CHEST_M, p[2]], [p[0], p[1] + half, p[2]]];
    if (bodySees((a, b) => room.sees(a, b), m.pos, marks)) return true;
  }
  return false;
}

/** Each seat's reasons for a swing rolled plain, so each is logged once. @type {WeakMap<object, Set<string>>} */
const told = new WeakMap();
function plainFor(/** @type {any} */ room, /** @type {any} */ seat, /** @type {string} */ why) {
  let seen = told.get(seat);
  if (!seen) told.set(seat, (seen = new Set()));
  if (!seen.has(why)) {
    seen.add(why);
    room.log?.(`swing: ${seat.name ?? '?'} in ${room.key} named ${why}: rolled as a plain swing`);
  }
}

/**
 * The technique's press this blow is part of, judged on the seat's technique clocks (shots.js, which its bow's
 * techniques share): the first blow of a press opens it once its cooldown has run, and pays its fatigue; a later blow
 * of the same press (`tu`) lands while the press is fresh, on a foe the press has not struck. Answers why it may not.
 */
function judgePress(/** @type {any} */ room, /** @type {any} */ seat, /** @type {any} */ f, /** @type {any} */ hit, /** @type {any} */ tech, /** @type {number} */ nowMs) {
  const clocks = room.shots?._seat(seat, nowMs);
  if (!clocks) return 'a technique where the room keeps no clock';
  const slot = tech.rule.path ? `sig:${tech.rule.path}` : tech.id;
  const open = clocks.press;
  if (open && open.slot === slot && open.u === (hit.tu ?? null) && nowMs - open.at <= PRESS_MS) {
    if (open.struck.has(f) || (tech.rule.single && open.struck.size > 0)) return 'a foe its press already struck';
    open.struck.add(f);
    room.vitals?.pressed?.(seat, tech.rule, open.struck.size, nowMs);
    return null;
  }
  if (nowMs < (clocks.ready.get(slot) ?? -Infinity)) return 'a technique before its cooldown';
  clocks.ready.set(slot, nowMs + techniqueCooldown(seat.sheet, tech.rule) * 1000 - SHOT_CLOCK_SLACK_MS);
  clocks.press = { slot, u: hit.tu ?? null, at: nowMs, struck: new Set([f]) };
  room.vitals?.spent(seat, 'f', techniqueFatigue(tech.rule), nowMs);
  // what the record's path gives for each foe its press strikes (seatVitals.js pressed)
  room.vitals?.pressed?.(seat, tech.rule, 1, nowMs);
  return null;
}

/**
 * The terms of the seat's melee blow `hit` on foe `f`, struck with `weapon` as the record holds it: `opts` for
 * the formula (the swing's way, the backstab by the server's own reading of the foe's back, the off hand's share,
 * a technique's to-hit), `far` where a technique reaches the foe past a plain swing's reach, and `weigh`, which
 * weighs the rolled damage by the technique, a miss staying a miss, `times` over.
 * @param {any} room @param {any} seat @param {any} f @param {any} hit @param {any} weapon @param {number} nowMs
 */
export function seatSwing(room, seat, f, hit, weapon, nowMs) {
  if (!seat || !f?.entity) return PLAIN;
  const sheet = seat.sheet ?? null;
  let tech = hit.tc != null ? swingTechnique(sheet, weapon, hit.tc) : null;
  // one that acts by itself strikes the room's enemies on its own (seatZones.js): no swing at one is ever its
  if (tech?.rule.zone) tech = null;
  if (hit.tc != null && !tech) plainFor(room, seat, 'a technique its record does not carry');
  const late = tech ? judgePress(room, seat, f, hit, tech, nowMs) : null;
  if (late) {
    plainFor(room, seat, late);
    tech = null;
  }
  const blow = tech ? swingBlow(tech.id, tech.value, null) : null;
  // a technique strikes the way its own swing goes; a plain swing the way its page says
  const way = blow ? tech.rule.strike : GS_SWING_WAYS[hit.sw ?? -1];
  const behind = sheet ? seatBehind(seat, f) : false;
  const opts = playerAttackOptions(weapon, way, sheet ? backstabSkillOf(sheet, behind, f) : 0);
  delete opts.weapon;
  delete opts.rolls;
  // the server knows a foe's awareness where its own brain steps it; a led foe's is its page's
  if (!f.led && foeUnaware(f)) opts.unaware = true;
  // the off hand's blow is a pair's, as the record holds it, a technique's from that hand with it
  const pair = hit.oh === 1 && holdsPair(sheet);
  if (hit.oh === 1 && !pair) plainFor(room, seat, 'an off hand its record does not hold');
  if (pair) {
    opts.toHitMod += offHandToHit(liveStat(sheet, 'agility'));
    Object.assign(opts, OFF_HAND_BLOW);
  }
  if (blow && Number.isFinite(blow.toHit)) opts.toHitMod += blow.toHit;
  const reach = blow ? techniqueReach(blow, tech.rule) : WEAPON_REACH;
  const far = reach > WEAPON_REACH && reachesAt(room, seat, f, reach);
  const times = blow ? blowMult(blow, f) : PLAIN.times;
  const weigh = blow ? (/** @type {number} */ d) => scaleBlowDamage(d, times) : PLAIN.weigh;
  return { opts, far, weigh, times, technique: tech?.id ?? null };
}
