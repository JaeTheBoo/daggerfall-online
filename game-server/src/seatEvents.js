// What the game server sees a seat's character do, for the character's home (server/src/characterHome.js, through
// homeFeed.js on the main thread): the skill uses it counts as the page counts them, each kill and each death. A melee
// blow it took and every loose count the weapon's skill and Critical Strike (src/scenes/hostCombat.js tallySwingSkills),
// and one from behind counts Backstabbing. A foe's attack that reaches the seat counts Dodging, and a cast counts the
// school of each of its effects. The replayed body counts its jumps, a use each quarter second it runs, and one each
// game minute it swims (src/systems/worldTick.js). Each use is weighed by the page's own rule (skills.js
// skillUseGain), and each goes with the value and mastery it was weighed at. Uses gather on the seat and go at most once
// a USES_SEND_MS; a kill or a death goes at once. A seat counts only on its record and in the fight, and its swings and
// loosed shafts earn one credit a SWING_FLOOR_S across all its foes. A seat with no realm character, or a server with
// no home feed, counts nothing. These counts stand on served rooms: the relay's GAME_SERVER_FOES must send this server's
// dungeons to it (server/src/gsDungeons.js), or the page fights a client's foes that no count here sees.
import { SKILLS, skillUseGain } from '../../src/systems/skills.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { EFFECT_COST_TABLE, castSchool } from '../../src/systems/spellcost.js';
import { attackSkillOf } from '../../src/scenes/hostCombat.js';
import { OWN_USES_MAX } from '../../src/net/realm/ownedFields.js';
import { challengeTier } from '../../src/systems/skillSoftcap.js';
import { copyChallengeLevel, termsOf } from './seatChallenge.js';
import { backstabCounts } from '../../src/systems/skillUses.js';
import { isBackFacing } from '../../src/characters/enemy/enemyMotor.js';
import { isMasteredSkill } from '../../src/systems/masterSkills.js';
import { SWING_CREDIT_BANK, takeSwingCredit } from '../../src/net/refereeUses.js';

/** The least time between two use events of one seat. */
export const USES_SEND_MS = 1000;
/** A run counts a use each quarter second (PlayerEntity.cs:309-320). */
const RUN_USE_S = 0.25;

/**
 * What the page's tally rule reads of a seat: its sheet's skills and masteries, online, the mentor and pupil levels
 * the room's other seats give it, and the tally's own carries (the fractions, the spam counter, the last challenge,
 * the ground covered). The carries and the mentor's levels stay off the sheet, which the seat's blows are rolled on.
 */
export class SeatTally {
  constructor(/** @type {any} */ seat) {
    this.seat = seat;
    this._online = true;
    /** @type {any} */
    this._pupil = null;
    /** @type {any} */
    this._mentor = null;
    /** @type {any} */
    this._odometer = null;
  }
  get skills() {
    return this.seat.sheet?.skills;
  }
  get masteredSkills() {
    return this.seat.sheet?.masteredSkills;
  }
  get career() {
    return this.seat.sheet?.career;
  }
  get level() {
    return this.seat.level ?? this.seat.sheet?.level ?? 1;
  }
  get stats() {
    return this.seat.sheet?.stats;
  }
  get maxHealth() {
    return this.seat.sheet?.maxHealth;
  }
  get rawMaxHealth() {
    return this.seat.sheet?.rawMaxHealth;
  }
  get evenHp() {
    return this.seat.sheet?.evenHp;
  }
}

/**
 * Opens the seat's count when its room table sends events (`onEvent`) and the seat plays a realm character.
 * @param {any} seat @param {((ev: object) => void) | null} onEvent
 */
export function openSeatEvents(seat, onEvent) {
  seat.events =
    onEvent && seat.ci
      ? { onEvent, uses: new Map(), at: new Map(), sentMs: -Infinity, runS: 0, swimMin: 0, tally: new SeatTally(seat), partners: [], stealthMin: null, swing: { n: SWING_CREDIT_BANK, at: 0 }, joined: false, out: null, declined: new Set() }
      : null;
}

/** The seat earns no credit for `why`: said once a seat, and never refused. */
export function decline(/** @type {any} */ seat, /** @type {string} */ why) {
  const e = seat?.events;
  if (!e || e.declined.has(why)) return;
  e.declined.add(why);
  seat.log?.(`uses: ${seat.name ?? '?'} in ${seat.roomKey ?? '?'} earned no credit for ${why}`);
}

/** Whether the seat's uses count now: it stands on its record, and the fight holds it (seatVitals.js out). */
function counting(/** @type {any} */ seat, /** @type {any} */ e) {
  if (seat.sheetFrom !== 'record') return false;
  if (!e.out?.()) return true;
  decline(seat, 'uses out of the fight');
  return false;
}

/** The value and mastery the seat's skill `skill` is weighed at. */
const weighedAt = (/** @type {any} */ e, /** @type {number} */ skill) => [Math.max(0, Math.trunc(Number(e.tally.skills?.[skill]) || 0)), isMasteredSkill(e.tally, skill) ? 1 : 0];

/**
 * `n` uses of skill `skill` by the seat, weighed as the page weighs them: a pupil's factor below 100, and past 100
 * the foe's challenge and the spam counter, or the ground covered for a `movement` use. `nowMs` is the server's clock.
 */
export function tallyUse(/** @type {any} */ seat, /** @type {number} */ skill, n = 1, movement = false, nowMs = performance.now()) {
  const e = seat?.events;
  if (!e || !(n > 0) || !counting(seat, e)) return;
  // A use gathered at another value or mastery goes first, so each event says what its uses were weighed at.
  const at = weighedAt(e, skill);
  const was = e.at.get(skill);
  if (was && (was[0] !== at[0] || was[1] !== at[1])) sendUses(seat, nowMs, true);
  const whole = skillUseGain(e.tally, skill, n, movement, nowMs);
  if (!(whole > 0)) return;
  e.uses.set(skill, (e.uses.get(skill) ?? 0) + whole);
  e.at.set(skill, at);
}

/** The copy a note's tier is read off, one for every note. */
const COPY = { challengeLevel: 0 };

/**
 * The seat traded a blow or a spell with server foe `f` of `room`: its uses past 100 are weighed for a while by the
 * tier its own page copy of the foe teaches at (seatChallenge.js), noted in place as the page's note keeps it.
 */
export function noteChallenge(/** @type {any} */ seat, /** @type {any} */ f, nowMs = performance.now(), /** @type {any} */ room = null) {
  const e = seat?.events;
  if (!e || !f?.entity) return;
  COPY.challengeLevel = copyChallengeLevel(e, f, termsOf(room));
  const tier = challengeTier(COPY);
  if (!(tier > 0)) return;
  const c = e.tally._skillChallenge;
  if (c) {
    c.tier = tier;
    c.at = nowMs;
  } else e.tally._skillChallenge = { tier, at: nowMs };
}

/**
 * A blow or a loose the server took: the weapon's skill, Hand-to-Hand with none, and Critical Strike. The seat earns one
 * credit a SWING_FLOOR_S across all its foes, melee and bow alike, two banked; past it the blow lands and earns none.
 */
export function tallySwing(/** @type {any} */ seat, /** @type {any} */ weapon, nowMs = performance.now()) {
  const e = seat?.events;
  if (!e) return;
  if (!takeSwingCredit(e.swing, nowMs)) return decline(seat, 'swings past the swing floor');
  tallyUse(seat, attackSkillOf(weapon), 1, false, nowMs);
  tallyUse(seat, SKILLS.CriticalStrike, 1, false, nowMs);
}

/** Whether foe `f` faces away from the seat's body, by the page's test (enemyMotor.js isBackFacing). */
export function seatBehind(/** @type {any} */ seat, /** @type {any} */ f) {
  const feet = seat?.shadow?.motor?.pos;
  return !!feet && isBackFacing(f.ai.yaw, f.ai.feet, feet);
}

/** A blow the server took on foe `f`, from behind when `behind`: Backstabbing by the page's rule (hostCombat.js). */
export function tallyBackstab(/** @type {any} */ seat, /** @type {boolean} */ behind, /** @type {any} */ f, nowMs = performance.now()) {
  if (backstabCounts(behind, f)) tallyUse(seat, SKILLS.Backstabbing, 1, false, nowMs);
}

/** A foe's blow in reach of the seat, or its shaft on the seat, hit or miss (dungeonContext.js, foeShaft.js). */
export const tallyDodge = (/** @type {any} */ seat, nowMs = performance.now()) => tallyUse(seat, SKILLS.Dodging, 1, false, nowMs);

/**
 * A cast the server took: each effect the cost table knows counts its school (hostMagic.js tallyCastSkills). An item's
 * cast past its piece's condition (`within` false, spells.js _use) lands and earns none.
 */
export function tallyCast(/** @type {any} */ seat, /** @type {any} */ spell, nowMs = performance.now(), within = true) {
  if (!seat?.events) return;
  if (!within) return decline(seat, "item casts past the piece's condition");
  for (const e of spell?.effects ?? []) {
    if (!(e?.type >= 0) || !EFFECT_COST_TABLE[`${e.type},${e.subType & 0xff}`]) continue;
    tallyUse(seat, castSchool(seat.sheet, spell, e), 1, false, nowMs);
  }
}

/**
 * One replayed step of the seat's body (shadow.js), `dt` seconds of it: a jump it started, its run, its swim.
 * @param {any} seat @param {{ jumped?: boolean, isRunning?: boolean, swimming?: boolean, odometer?: any }} m @param {number} dt
 */
export function tallyMotion(seat, m, dt) {
  const e = seat?.events;
  if (!e || !(dt > 0)) return;
  // Past 100 a motion's use counts the ground the replayed body covered, as the page's counts its own motor's.
  e.tally._odometer = m.odometer ?? null;
  if (m.jumped) tallyUse(seat, SKILLS.Jumping, 1, true);
  if (m.isRunning) {
    e.runS += dt;
    const n = Math.floor(e.runS / RUN_USE_S);
    if (n > 0) {
      e.runS -= n * RUN_USE_S;
      for (let i = 0; i < n; i++) tallyUse(seat, SKILLS.Running, 1, true);
    }
  }
  if (m.swimming) {
    e.swimMin += dt * CLASSIC_MINUTES_PER_SECOND;
    const n = Math.floor(e.swimMin);
    if (n > 0) {
      e.swimMin -= n;
      for (let i = 0; i < n; i++) tallyUse(seat, SKILLS.Swimming, 1, true);
    }
  }
}

/** Sends the seat's uses once USES_SEND_MS passed since its last, or at once with `now` (the seat leaves). */
export function sendUses(/** @type {any} */ seat, /** @type {number} */ nowMs, now = false) {
  const e = seat?.events;
  if (!e?.uses.size || (!now && nowMs - e.sentMs < USES_SEND_MS)) return;
  /** @type {Record<string, number>} */
  const u = {};
  /** @type {Record<string, number[]>} */
  const w = {};
  for (const [skill, n] of e.uses) {
    u[skill] = Math.min(n, OWN_USES_MAX);
    const at = e.at.get(skill);
    if (at) w[skill] = at;
  }
  e.uses.clear();
  e.at.clear();
  e.sentMs = nowMs;
  // The wall clock, shared by every thread: the home folds a seat's last uses by it once a newer seat read the record.
  e.onEvent({ ci: seat.ci, k: 'use', u, w, n: seat.nonce, m: Date.now() });
}

/** The seat stands on its record, so its home hears it plays the character, once (src/net/realm/ownSeats.js). */
export function seatJoined(/** @type {any} */ seat) {
  const e = seat?.events;
  if (!e || e.joined || seat.left || seat.sheetFrom !== 'record') return;
  e.joined = true;
  e.onEvent({ ci: seat.ci, k: 'join', n: seat.nonce });
}

/** The seat left: its home hears it no longer plays the character, after its last uses. */
export function seatLeft(/** @type {any} */ seat) {
  const e = seat?.events;
  if (!e?.joined) return;
  e.joined = false;
  e.onEvent({ ci: seat.ci, k: 'leave', n: seat.nonce });
}

/** The seat's blow killed foe `f`: its kind and its level. */
export function tellKill(/** @type {any} */ seat, /** @type {any} */ f) {
  const e = seat?.events;
  if (!e) return;
  const t = Number.isInteger(f?.t) && f.t >= 0 ? f.t : 0;
  const l = Math.max(0, Math.trunc(Number(f?.entity?.level) || 0));
  e.onEvent({ ci: seat.ci, k: 'kill', t, l });
}

/** The seat died: on the server's count under enforce, or by its client's own word. */
export function tellDeath(/** @type {any} */ seat) {
  const e = seat?.events;
  if (e) e.onEvent({ ci: seat.ci, k: 'death' });
}
