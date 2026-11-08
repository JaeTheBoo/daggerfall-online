// What the game server sees a seat's character do, for the character's home (server/src/characterHome.js, through
// homeFeed.js on the main thread): the skill uses it counts as the page counts them, each kill and each death. A melee
// blow it took and every loose count the weapon's skill and Critical Strike (src/scenes/hostCombat.js tallySwingSkills).
// A foe's attack that reaches the seat counts Dodging, and a cast counts the school of each of its effects. The
// replayed body counts its jumps, a use each quarter second it runs, and one each game minute it swims
// (src/systems/worldTick.js). Uses gather on the seat and go at most once a USES_SEND_MS; a kill or a death goes at
// once. A seat with no realm character, or a server with no home feed, counts nothing.
import { SKILLS } from '../../src/systems/skills.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { EFFECT_COST_TABLE, castSchool } from '../../src/systems/spellcost.js';
import { attackSkillOf } from '../../src/scenes/hostCombat.js';
import { OWN_USES_MAX } from '../../src/net/realm/ownedFields.js';

/** The least time between two use events of one seat. */
export const USES_SEND_MS = 1000;
/** A run counts a use each quarter second (PlayerEntity.cs:309-320). */
const RUN_USE_S = 0.25;

/**
 * Opens the seat's count when its room table sends events (`onEvent`) and the seat plays a realm character.
 * @param {any} seat @param {((ev: object) => void) | null} onEvent
 */
export function openSeatEvents(seat, onEvent) {
  seat.events = onEvent && seat.ci ? { onEvent, uses: new Map(), sentMs: -Infinity, runS: 0, swimMin: 0 } : null;
}

/** `n` uses of skill `skill` by the seat. */
export function tallyUse(/** @type {any} */ seat, /** @type {number} */ skill, n = 1) {
  const e = seat?.events;
  if (!e || !(n > 0)) return;
  e.uses.set(skill, (e.uses.get(skill) ?? 0) + n);
}

/** A blow or a loose the server took: the weapon's skill, Hand-to-Hand with none, and Critical Strike. */
export function tallySwing(/** @type {any} */ seat, /** @type {any} */ weapon) {
  if (!seat?.events) return;
  tallyUse(seat, attackSkillOf(weapon));
  tallyUse(seat, SKILLS.CriticalStrike);
}

/** A foe's blow in reach of the seat, or its shaft on the seat, hit or miss (dungeonContext.js, foeShaft.js). */
export const tallyDodge = (/** @type {any} */ seat) => tallyUse(seat, SKILLS.Dodging);

/** A cast the server took: each effect the cost table knows counts its school (hostMagic.js tallyCastSkills). */
export function tallyCast(/** @type {any} */ seat, /** @type {any} */ spell) {
  if (!seat?.events) return;
  for (const e of spell?.effects ?? []) {
    if (!(e?.type >= 0) || !EFFECT_COST_TABLE[`${e.type},${e.subType & 0xff}`]) continue;
    tallyUse(seat, castSchool(seat.sheet, spell, e));
  }
}

/**
 * One replayed step of the seat's body (shadow.js), `dt` seconds of it: a jump it started, its run, its swim.
 * @param {any} seat @param {{ jumped?: boolean, isRunning?: boolean, swimming?: boolean }} m @param {number} dt
 */
export function tallyMotion(seat, m, dt) {
  const e = seat?.events;
  if (!e || !(dt > 0)) return;
  if (m.jumped) tallyUse(seat, SKILLS.Jumping);
  if (m.isRunning) {
    e.runS += dt;
    const n = Math.floor(e.runS / RUN_USE_S);
    if (n > 0) {
      e.runS -= n * RUN_USE_S;
      tallyUse(seat, SKILLS.Running, n);
    }
  }
  if (m.swimming) {
    e.swimMin += dt * CLASSIC_MINUTES_PER_SECOND;
    const n = Math.floor(e.swimMin);
    if (n > 0) {
      e.swimMin -= n;
      tallyUse(seat, SKILLS.Swimming, n);
    }
  }
}

/** Sends the seat's uses once USES_SEND_MS passed since its last, or at once with `now` (the seat leaves). */
export function sendUses(/** @type {any} */ seat, /** @type {number} */ nowMs, now = false) {
  const e = seat?.events;
  if (!e?.uses.size || (!now && nowMs - e.sentMs < USES_SEND_MS)) return;
  /** @type {Record<string, number>} */
  const u = {};
  for (const [skill, n] of e.uses) u[skill] = Math.min(n, OWN_USES_MAX);
  e.uses.clear();
  e.sentMs = nowMs;
  e.onEvent({ ci: seat.ci, k: 'use', u });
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
