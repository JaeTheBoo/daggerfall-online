// The acts a seat's page tells of where the server stands nothing on the other side (src/net/gsDeedLaw.js): a pocket
// picked, a question asked in a tone, a plea before a court, a front door's lock. The server rolls what the game rolls
// for them on the room's dice and the seat's own record, and counts each act's skill as DFU tallies it, once in the
// act's own unit, so under `skills:server` these uses are the server's. The person, the conversation, the court and
// the door are the page's word, as a page-run foe's Stealth check is (seatSenses.js sneakSeat); a foe the server
// holds is its own. Only a seat in a room whose foes the server runs, standing on its record, counts.
import { SKILLS, skillValue } from '../../src/systems/skills.js';
import { calculatePickpocketingChance, dice100 } from '../../src/combat/formulas.js';
import { tallyUse, decline } from './seatEvents.js';
import { takeAllowance } from './allowances.js';
import { tell } from './measure.js';
import { picksOf, snapsOwed } from './seatPicks.js';
import { frontDoorHeld } from './frontDoors.js';
import { enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { heldMeet } from './seatSenses.js';
import { pocketCrime } from './seatCrimes.js';
import { seatBash } from './seatBash.js';

/**
 * A `deed` frame off the seat's socket, read (gsDeedLaw.js readGsDeed): one from a seat the server runs no foes for,
 * or out of the fight where it does, does nothing. @param {any} rooms @param {any} seat @param {any} d
 */
export function deedFrame(rooms, seat, d) {
  const room = rooms.get(seat.roomKey);
  if (!seat.shadow || !room?.foes || room.foes.vitals?.refuses?.(seat, 'deed')) return undefined;
  return seatDeed(room, seat, d);
}

/** Steal mode's reach to a person (PlayerActivate.PickpocketDistance, 128 classic units), and slack for lag. */
export const PICKPOCKET_REACH_M = 3.2;
export const PICKPOCKET_SLACK_M = 1.5;
/**
 * The people whose pockets a character may pick. The server holds no townsfolk, so the person is the page's word. A
 * thief who goes from one to the next tries one in about six seconds: this holds some ten minutes of that at once.
 * @type {import('./allowances.js').Allowance}
 */
export const PERSON_POCKETS = Object.freeze({ name: 'personPockets', most: 120, everyMs: 15_000 });
/** The marks a character's deeds keep in a room; past it the oldest is let go, so memory stays bounded. */
export const DEED_MARKS_MAX = 4096;
/** DFU's 33 in a hundred for a pocket with nothing of value in it (PlayerActivate.Pickpocket, Dice100.FailedRoll(33)). */
const NOTHING_CHANCE = 33;

/** No attempt, said once a seat (seatEvents.js decline). */
function declined(/** @type {any} */ seat, /** @type {string} */ why) {
  decline(seat, why);
  return null;
}

/** The tone's skill: polite or debate is Etiquette, blunt or lie Streetwise (TalkManager, DaggerfallCourtWindow). */
const toneSkill = (/** @type {number} */ o) => (o === 0 ? SKILLS.Etiquette : SKILLS.Streetwise);

/** The deeds the seat's character did in the room, kept for the room's life: one set a character, shared by its seats. */
function deedsOf(/** @type {any} */ room, /** @type {any} */ seat) {
  const key = `${seat.account ?? ''}\n${seat.ci ?? ''}`;
  room.deeds ??= new Map();
  let marks = room.deeds.get(key);
  if (!marks) room.deeds.set(key, (marks = new Set()));
  return marks;
}

/** Whether `mark` is new to the character's deeds in the room: it is kept then. */
function fresh(/** @type {Set<string>} */ marks, /** @type {string} */ mark) {
  if (marks.has(mark)) return false;
  if (marks.size >= DEED_MARKS_MAX) marks.delete(/** @type {string} */ (marks.values().next().value));
  marks.add(mark);
  return true;
}

/**
 * A pocket picked, rolled as PlayerActivate.Pickpocket rolls it: the use is tallied first, whatever comes of it;
 * FormulaHelper.CalculatePickpocketingChance on the record's live Pickpocket, with the level against a foe's; then
 * 33 in a hundred for nothing of value, else Random.Range(0, 6) + 1 gold. A person is tried once, as DFU's
 * PickpocketByPlayerAttempted holds it, and only while the character's allowance of people lasts; a foe is tried once
 * a body, must be a class foe, and must stand within steal mode's reach.
 * Answers the roll, or null for an attempt that is no attempt.
 * @param {any} room the room (rooms.js), whose foes the server runs @param {any} seat @param {{ m?: string, i?: number, xs?: boolean }} d
 * @returns {{ ok: boolean, g: number } | null}
 */
export function pickPocket(room, seat, d, nowMs = performance.now()) {
  const foes = room.foes;
  const rolls = foes?.rolls ?? Math.random;
  let targetLevel = null;
  if (d.i !== undefined) {
    const f = d.xs ? foes?.rest?.get(d.i) : foes?.foes?.[d.i];
    const at = seat.shadow?.motor?.pos;
    if (!f || f.dead || !at) return null;
    // a monster breaks out of the hand (PlayerActivate.ActivateMobileEnemy): only a class foe has a pocket
    if (enemyEntityType(f.t) !== 'class') return declined(seat, 'a pocket on a monster');
    const far = Math.hypot(f.ai.feet[0] - at[0], f.ai.feet[1] - at[1], f.ai.feet[2] - at[2]);
    if (far > PICKPOCKET_REACH_M + PICKPOCKET_SLACK_M) return declined(seat, 'a pocket out of reach');
    f.picked ??= new Set();
    if (!fresh(f.picked, `${seat.account ?? ''}\n${seat.ci ?? ''}`)) return declined(seat, 'a pocket it tried before');
    targetLevel = Math.max(0, Math.trunc(Number(f.entity?.level) || 0));
  } else if (!fresh(deedsOf(room, seat), `pp:${d.m}`)) return declined(seat, 'a pocket it tried before');
  else if (!takeAllowance(seat, PERSON_POCKETS, foes?.wallMs?.() ?? Date.now())) {
    tell('cheat', 'pockets', seat);
    return declined(seat, 'more pockets than there are people');
  }
  tallyUse(seat, SKILLS.Pickpocket, 1, false, nowMs);
  const level = Math.max(1, Math.trunc(Number(seat.level ?? seat.sheet?.level) || 1));
  const chance = calculatePickpocketingChance(skillValue(seat.sheet, SKILLS.Pickpocket), level, targetLevel);
  if (!dice100(chance, rolls())) return { ok: false, g: 0 };
  if (dice100(NOTHING_CHANCE, rolls())) return { ok: true, g: 0 };
  return { ok: true, g: Math.floor(rolls() * 6) + 1 };
}

/** A foe's sight (enemyMotor.js SIGHT_RADIUS, 4096 classic units): a held foe meets a seat no farther off, with slack for lag. */
export const TONGUE_REACH_M = 102.4 + 8;

/**
 * A held foe's first contact with the seat (the `tg` deed): its language check, rolled by the server on the room's
 * dice and the record's own skill, once a body and character (seatSenses.js heldMeet). A success calms it on the
 * server, so its swing clock stops. Only a foe whose brain is its page's: the server rolls its own foes' meetings.
 * Answers `{ calmed, lang }`, or null for no roll at all.
 * @param {any} room @param {any} seat @param {{ i?: number, xs?: boolean }} d
 */
export function heldTongue(room, seat, d, nowMs = performance.now()) {
  const foes = room.foes;
  const f = d.xs ? foes?.rest?.get(d.i) : foes?.foes?.[/** @type {number} */ (d.i)];
  const at = seat.shadow?.motor?.pos;
  if (!f || f.dead || !at || !seat.sheet || seat.stock) return null;
  if (!f.led) return declined(seat, 'a meeting with a foe the server senses itself');
  if (f.ai?.isHostile === false) return null;
  const far = Math.hypot(f.ai.feet[0] - at[0], f.ai.feet[1] - at[1], f.ai.feet[2] - at[2]);
  if (!(far <= TONGUE_REACH_M)) return declined(seat, 'a meeting with a foe out of its sight');
  const r = heldMeet(foes, f, seat, nowMs);
  if (r === false) return declined(seat, 'a foe it met before');
  return r;
}

/**
 * One `deed` frame (gsDeedLaw.js readGsDeed) in `room` (rooms.js): a pocket and a meeting get a roll, the rest a count.
 *   tg  a held foe's meeting, answered with the server's language roll (heldTongue).
 *   tk  Etiquette or Streetwise once a tone a conversation: TalkManager's tally on a tone's first question
 *       (GetReactionToPlayer_0_1_2, toneReactionForTalkSession empty).
 *   pl  Etiquette or Streetwise once a court: DaggerfallCourtWindow's Not Guilty plea.
 *   dr  Lockpicking for a front door opened in the street, once a door, its snaps held to the record's lockpicks
 *       (seatPicks.js). bs  a front door bashed in the street, answered with the server's rolls (seatBash.js).
 * @param {any} room @param {any} seat @param {NonNullable<ReturnType<typeof import('../../src/net/gsDeedLaw.js').readGsDeed>>} d
 */
export function seatDeed(room, seat, d, nowMs = performance.now()) {
  if (!room?.foes || seat.unserved || !seat.events) return undefined;
  if (d.k === 'pp') {
    const r = pickPocket(room, seat, d, nowMs);
    seat.send?.({ t: 'deed', k: 'pp', q: d.q, ok: r?.ok ? 1 : 0, g: r?.g ?? 0, ...(r ? {} : { no: 1 }) });
    // a townsperson's pocket that failed is a crime its home keeps (seatCrimes.js)
    pocketCrime(seat, d, r);
    // the coin pinched reaches the character's home as the rooms' loot does, once: the page adds none of its own
    if (r?.ok && r.g > 0) seat.events.onEvent({ ci: seat.ci, k: 'loot', gold: r.g });
    return r;
  }
  // a Create Item's piece, for a cast the server saw land: its seat's home mints it (server/src/homeServedPieces.js)
  if (d.k === 'ci') {
    const r = room.foes.spells?.conjureTaken?.(seat) ?? null;
    if (r == null) return decline(seat, 'a conjured piece with no Create Item cast');
    seat.events.onEvent({ ci: seat.ci, k: 'conj', x: d.x, r });
    return undefined;
  }
  // an Identify's pass, for a cast the server saw land: each staged piece rolled on the room's dice, and the home lays
  // the flag on the ones the roll took (server/src/homeServedPieces.js)
  if (d.k === 'id') {
    const pass = room.foes.spells?.identifyTaken?.(seat, nowMs) ?? { refused: 'no Identify cast' };
    if (!('chance' in pass)) return decline(seat, `an identification with ${pass.refused}`);
    const rolls = room.foes.rolls ?? Math.random;
    const y = (d.u ?? []).filter(() => dice100(pass.chance, rolls()));
    seat.events.onEvent({ ci: seat.ci, k: 'idfy', u: d.u, y });
    return undefined;
  }
  if (d.k === 'tg') {
    const r = heldTongue(room, seat, d, nowMs);
    seat.send?.({ t: 'deed', k: 'tg', q: d.q, ok: r?.calmed ? 1 : 0, ...(r ? { s: r.lang } : { no: 1 }) });
    return r;
  }
  // a front door bashed: the server rolls both arms and tells the crime noticed (seatBash.js)
  if (d.k === 'bs') return seatBash(room, seat, /** @type {any} */ (d));
  const marks = deedsOf(room, seat);
  if (d.k === 'tk') {
    if (fresh(marks, `tk:${d.m}:${d.c}:${d.o}`)) tallyUse(seat, toneSkill(/** @type {number} */ (d.o)), 1, false, nowMs);
    else decline(seat, 'a tone it spoke before in that conversation');
    return undefined;
  }
  if (d.k === 'pl') {
    if (fresh(marks, `pl:${d.c}`)) tallyUse(seat, toneSkill(/** @type {number} */ (d.o)), 1, false, nowMs);
    else decline(seat, 'a plea it made before that court');
    return undefined;
  }
  if (!room.level?.field) return decline(seat, 'a front door away from the street');
  if (!frontDoorHeld(room.level, d.m)) return decline(seat, 'a front door its street does not hold');
  const lot = picksOf(room, seat);
  const key = `front:${d.m}`;
  if (lot.locks.has(key)) return decline(seat, 'a lock it picked before');
  lot.locks.add(key);
  const owed = snapsOwed(lot, seat.sheet, d.sn ?? 0);
  if (owed < (d.sn ?? 0)) decline(seat, 'snaps past its lockpicks');
  tallyUse(seat, SKILLS.Lockpicking, 1 + owed, false, nowMs);
  return undefined;
}
