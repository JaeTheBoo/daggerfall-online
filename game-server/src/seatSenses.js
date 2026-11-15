// What a server foe senses of the seat it hunts. Its brain hunts with the seat's senses, as a page's foe hunts its
// player (senseBag): the seat's Stealth, its pace, and what hides it as the server knows it (seatConceal.js). Each
// foe keeps for each seat what the page's foe keeps of its player: the spawn band, and whether it detects the seat.
// The Stealth check counts once a game minute a seat. A foe's first detection of a seat is its first contact
// (EnemySenses.cs:503-528): a foe with a language rolls the page's check once for that body and character, on the
// room's dice, and a success calms it for the room. A foe the seat's own page runs, as a quest's, checks on the page,
// and its `sneak` frame counts here in the same minute.
import { SKILLS, skillValue } from '../../src/systems/skills.js';
import { tongueUses } from '../../src/systems/skillUses.js';
import { enemyLanguageSkill, calculateEnemyPacification, dice100 } from '../../src/combat/formulas.js';
import { STEALTH_MAX_DISTANCE, STEALTH_SKIP, STEALTH_SEEN, STEALTH_TALLY, stealthMinute, stealthChance, wouldBeSpawnedInClassic, canHearTarget } from '../../src/characters/enemy/enemyMotor.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { tallyUse } from './seatEvents.js';
import { concealOf } from './seatConceal.js';

/** The realm's game minute at wall time `ms`: the page's foes check Stealth on its clock. */
export const realmMinute = (/** @type {number} */ ms) => Math.floor(sharedClassicMinutes(ms));

/** The key a foe meets a seat by: its realm character, else its account. */
const keyOf = (/** @type {any} */ seat) => seat.ci ?? seat.account;

/** What foe `f` keeps of the seat: its spawn band, whether it detects it, and its last Stealth minute. */
function senseOf(/** @type {any} */ f, /** @type {any} */ seat) {
  const key = keyOf(seat);
  let st = (f.sense ??= new Map()).get(key);
  if (!st) f.sense.set(key, (st = { band: false, det: false, min: null }));
  return st;
}

/** The sheet the seat's checks read: its own, with the mentor overlay its tally holds (mentorMode.js). */
const reader = (/** @type {any} */ seat) => {
  const m = seat.events?.tally?._mentor;
  return m ? Object.create(seat.sheet, { _mentor: { value: m } }) : seat.sheet;
};

/**
 * One step of foe `f` hunting `body` (`{ seat, feet, height }`) in `room`, after its brain ran: contact or Stealth.
 * A seat with a sheet and a hostile foe take part, but not a seat on the stock sheet, which holds no language.
 * @param {any} room @param {any} f @param {any} body @param {number} minute the realm's game minute @param {number} nowMs
 */
export function senseSeat(room, f, body, minute, nowMs) {
  const seat = body.seat;
  if (!seat?.sheet || seat.stock || f.ai.isHostile === false) return;
  const st = senseOf(f, seat);
  const ai = f.ai;
  // The classic spawn band, from the transforms, each step as the page's foe keeps it (enemyMotor.js _classicSenses).
  const yDiff = ai.feet[1] + ai.centreOffset - (body.feet[1] + body.height / 2);
  const dist = Math.hypot(body.feet[0] - ai.feet[0], yDiff, body.feet[2] - ai.feet[2]);
  st.band = wouldBeSpawnedInClassic(dist, yDiff, st.band === true, ai.spawnDistanceType, ai.playerInside ?? true);
  // a brain that hunted with the seat's senses this step detected it or not by the page's own rules
  if (st.bag === nowMs) st.det = ai.detected === true;
  else if (ai.inSight) st.det = true;
  // The page asks the ear only while its foe detects the seat: hearing would undo classic stealth.
  else if (!(st.det && hears(f, body, minute))) st.det = stealthCheck(room, f, body, st, minute, nowMs);
  // The page's foe meets its player on any detection, a failed Stealth roll too (enemyMotor.js _encounterEdge).
  if (st.det && !f.met?.has(keyOf(seat))) meet(room, f, seat, nowMs);
}

/**
 * The foe's first contact with the seat's character: its language check, when it speaks one (hostCombat.js), rolled
 * fresh on the room's dice as the page rolls fresh. `met` keeps it to one roll a body and character, so a seat that
 * joins again rolls no second time; a risen foe is a new body and meets the seat anew.
 */
function meet(/** @type {any} */ room, /** @type {any} */ f, /** @type {any} */ seat, /** @type {number} */ nowMs) {
  const r = meetRoll(room, f, seat, nowMs);
  if (r?.calmed) seat.send?.({ t: 'calm', i: f.i, m: f.t, s: r.lang, ...(f.enc ? { xs: 1 } : {}) });
}

/** The meeting's language roll and its uses (meet, above): `{ calmed, lang }`, or null for a foe with no tongue. */
function meetRoll(/** @type {any} */ room, /** @type {any} */ f, /** @type {any} */ seat, /** @type {number} */ nowMs) {
  (f.met ??= new Set()).add(keyOf(seat));
  if (f.entity.pacifyImmune) return null;
  const lang = enemyLanguageSkill(f.entity);
  if (lang === -1) return null;
  const comprehend = room.spells?.tongueChance?.(seat, nowMs) ?? 0;
  const calmed = calculateEnemyPacification(reader(seat), lang, seat.shadow?.sheathed === true, room.rolls(), comprehend);
  if (calmed) f.ai.isHostile = false;
  const n = tongueUses(calmed, lang);
  if (n) tallyUse(seat, lang, n, false, nowMs);
  return { calmed, lang };
}

/**
 * A held foe's first contact with the seat, which its page saw (the `tg` deed): a held foe's brain is its page's, so
 * only the page knows when it detected the seat. The roll and its uses are the server's, once for that body and
 * character, as meet's. Answers `{ calmed, lang }`, null for a foe with no tongue, or false for one met before.
 * @param {any} room the room's foes (foes.js), whose dice roll it @param {any} f @param {any} seat @param {number} nowMs
 */
export function heldMeet(room, f, seat, nowMs) {
  if (f.met?.has(keyOf(seat))) return false;
  return meetRoll(room, f, seat, nowMs);
}

/**
 * The page's _stealthCheck for a foe that neither sees nor hears the seat: whether it detects it now. Once a game
 * minute a foe rolls the seat's Stealth on the room's dice, and the seat's Stealth counts once that minute across
 * its foes. A slow mover's odd minute keeps what the foe had, and a fast mover a foe has met is seen outright.
 */
function stealthCheck(/** @type {any} */ room, /** @type {any} */ f, /** @type {any} */ body, /** @type {any} */ st, /** @type {number} */ minute, /** @type {number} */ nowMs) {
  const ai = f.ai;
  if (!st.band || !(ai._dist <= STEALTH_MAX_DISTANCE)) return false;
  if (st.min === minute) return st.det;
  const seat = body.seat;
  const step = stealthMinute(seat.shadow?.motor?.movingLessThanHalfSpeed === true, f.met?.has(keyOf(seat)) === true, minute);
  if (step === STEALTH_SKIP) return st.det;
  if (step === STEALTH_SEEN) return true;
  countStealth(seat, minute, nowMs);
  st.min = minute;
  return !dice100(stealthChance(ai._dist, skillValue(reader(seat), SKILLS.Stealth)), (room.rolls ?? Math.random)());
}

/** The seat's Stealth for `minute`, once that minute across every foe, the page's own among them. */
export function countStealth(/** @type {any} */ seat, /** @type {number} */ minute, /** @type {number} */ nowMs) {
  const c = seat.events?.carry;
  if (!c || c.stealthMin === minute) return false;
  c.stealthMin = minute;
  tallyUse(seat, SKILLS.Stealth, 1, false, nowMs);
  return true;
}

/**
 * A Stealth check that a foe the seat's own page runs made at it (the `sneak` frame): a quest's foe, which the
 * server stands none of. It counts as a server foe's check counts, once a game minute across all foes, and not on a
 * slow mover's odd minute. The foe is the page's word. Answers whether it counted.
 * @param {any} seat @param {number} minute the realm's game minute @param {number} nowMs
 */
export function sneakSeat(seat, minute, nowMs) {
  if (!seat?.sheet || seat.stock) return false;
  if (stealthMinute(seat.shadow?.motor?.movingLessThanHalfSpeed === true, false, minute) !== STEALTH_TALLY) return false;
  return countStealth(seat, minute, nowMs);
}

/** Whether the foe can hear the body, asked once a minute a foe and seat (the page asks each frame it detects it). */
function hears(/** @type {any} */ f, /** @type {any} */ body, /** @type {number} */ minute) {
  if (f.earMin !== minute || f.earSeat !== body.seat) {
    const ai = f.ai;
    f.earMin = minute;
    f.earSeat = body.seat;
    f.ear = canHearTarget(ai.collider, ai.feet, ai.height, body.feet, ai._dist, ai.centreOffset, body.height / 2);
  }
  return f.ear;
}

/** What a foe's brain keeps of the seat it hunts, and what it keeps of a seat it has not hunted yet. */
const MIND = Object.freeze(['detected', 'hasEncounteredPlayer', '_lastStealthMinute', 'wouldBeSpawned']);
const FRESH = Object.freeze([false, false, -1, false]);

/**
 * The brain's memory of held ally `a` loaded for a step that hunts it (allyHunt.js), the memory it held put by:
 * an ally it turns to is one it has yet to detect, and a seat it turns back to is as it left it.
 * @param {any} f @param {any} a
 */
export function mindOnAlly(f, a) {
  if (f.mindOf === a) return;
  const ai = f.ai;
  const was = f.mindOf != null ? f.sense?.get(f.mindOf) : null;
  if (was) was.mind = MIND.map((k) => ai[k]);
  let st = (f.sense ??= new Map()).get(a);
  if (!st) f.sense.set(a, (st = { band: false, det: false, min: null }));
  const now = st.mind ?? FRESH;
  MIND.forEach((k, j) => (ai[k] = now[j]));
  f.mindOf = a;
}

/** Each seat's senses for one step, so the foes of a room read them once. @type {WeakMap<object, any>} */
const bags = new WeakMap();

/**
 * The senses foe `f`'s brain hunts `body` with this step, as a page's foe hunts its player (scenes/shared.js
 * sensesContext): the seat's Stealth from its sheet, whether it moves under half speed, the game minute, the room's
 * dice, and what hides it as the server knows it. The brain's memory of each seat is kept apart, so a seat it turns
 * to is one it has yet to detect. Null for a seat with no sheet or on the stock sheet: the brain hears it as before.
 * @param {any} room @param {any} f @param {any} body @param {number} minute the realm's game minute @param {number} nowMs
 */
export function senseBag(room, f, body, minute, nowMs) {
  const seat = body.seat;
  if (!seat?.sheet || seat.stock) return null;
  const ai = f.ai;
  const key = keyOf(seat);
  if (f.mindOf !== key) {
    const was = f.mindOf != null ? f.sense?.get(f.mindOf) : null;
    if (was) was.mind = MIND.map((k) => ai[k]);
    const now = senseOf(f, seat).mind ?? FRESH;
    MIND.forEach((k, j) => (ai[k] = now[j]));
    f.mindOf = key;
  }
  senseOf(f, seat).bag = nowMs;
  const had = bags.get(seat);
  if (had?.at === nowMs) return had.bag;
  const hid = concealOf(room, seat, nowMs);
  const bag = {
    gameMinutes: minute,
    playerStealth: skillValue(reader(seat), SKILLS.Stealth),
    movingLessThanHalfSpeed: seat.shadow?.motor?.movingLessThanHalfSpeed === true,
    playerInvisible: hid.invisible,
    playerBlending: hid.blending,
    playerShade: hid.shade,
    // the minute's Stealth counts once a seat across every foe (countStealth)
    sharedStealth: { minute: null },
    tallyStealth: () => countStealth(seat, minute, nowMs),
    rolls: room.rolls ?? Math.random,
  };
  bags.set(seat, { at: nowMs, bag });
  return bag;
}
