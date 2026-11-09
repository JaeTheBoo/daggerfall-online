// @ts-check
// The skill uses the relay's referees count. A blow a referee believed (src/net/siege/siegeRef.js refereeBlow for the
// duels, the sieges, their foes and the Wild Zone; the arena's refBlow; the dragon's applyDragonHit) earns its striker's
// realm character the weapon's skill and Critical Strike, as the game server counts a seat's (src/net/refereeUses.js),
// through a bucket per target. A room gathers them by character and hands them to each home once a REFEREE_SEND_MS
// (characterHome.js _relayed). The referees test reach on the page's poses with no wall between, a miss never reaches
// them, and a spell earns nothing here. The counts are not weighed: no pupil factor, challenge or spam counter.
import { refereeUses, swingSkillOf, SWING_SKILLS } from '../../src/net/refereeUses.js';
import { askHome } from './characterHome.js';

/** How long a room gathers its referees' uses before it hands them to the homes. */
export const REFEREE_SEND_MS = 1000;
/** A blow's kinds as every referee numbers them (siegeRef.js SIEGE_HIT, arenaLaw.js ARENA_HIT, gateBrain.js HIT_KINDS). */
export const BLOW_KINDS = Object.freeze({ Melee: 0, Shaft: 1, Spell: 2 });
/** The strikers a room keeps buckets for; past it the one heard least lately is let go. */
export const STRIKERS_MAX = 256;

/** The skill a believed blow of kind `r` counts beside Critical Strike: a shaft's Archery, else its weapon's (`w`, -1 bare hands, null unnamed). */
export const blowSkillOf = (/** @type {number} */ r, /** @type {number | null} */ w) =>
  r === BLOW_KINDS.Shaft ? SWING_SKILLS.Archery : swingSkillOf(w);

/**
 * A blow a referee in `room` believed: striker attachment `a` (its realm character `a.ci`) on `target`, of kind `r`
 * with weapon template `w`. Answers whether it earned a credit.
 * @param {any} room the relay's Room @param {any} a @param {string} target @param {number} r @param {number | null} w
 * @param {number} now
 */
export function creditBlow(room, a, target, r, w, now) {
  const ci = typeof a?.ci === 'string' && a.ci ? a.ci : null;
  if (!ci || r === BLOW_KINDS.Spell || !room?.env?.CHARACTERS) return false;
  /** @type {{ by: Map<string, Map<string, { n: number, at: number }>>, due: Map<string, Record<string, number>>, timer: any }} */
  const c = (room._refCredits ??= { by: new Map(), due: new Map(), timer: null });
  let mine = c.by.get(ci);
  if (mine) c.by.delete(ci);
  else {
    mine = new Map();
    if (c.by.size >= STRIKERS_MAX) c.by.delete(/** @type {string} */ (c.by.keys().next().value));
  }
  c.by.set(ci, mine);
  const u = refereeUses(mine, String(target), blowSkillOf(r, w), now);
  if (!u) return false;
  const due = c.due.get(ci) ?? {};
  for (const [s, n] of Object.entries(u)) due[s] = (due[s] ?? 0) + n;
  c.due.set(ci, due);
  c.timer ??= setTimeout(() => void flushCredits(room), REFEREE_SEND_MS);
  return true;
}

/** Hands each character's gathered uses to its home, once: a home that does not answer loses them. @param {any} room */
export async function flushCredits(room) {
  const c = room?._refCredits;
  if (!c) return;
  c.timer = null;
  const due = [...c.due];
  c.due.clear();
  await Promise.all(due.map(([ci, u]) => askHome(room.env, ci, { t: 'rel', evs: [{ ci, k: 'use', u, r: 1 }] })));
}
