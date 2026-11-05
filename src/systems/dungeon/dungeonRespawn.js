// @ts-check
// A dungeon's respawn. A dead foe and an emptied container each come back on their own clock, from the moment it
// fell or was emptied, whoever comes and goes: twenty minutes in a normal dungeon, forty in an elite one, and the
// wire's RESPAWN_MS in the zone's halls and a Super dungeon. The foes' sweep lives here too, so the client that holds
// a dungeon's authority and the game server stand a dead foe again by one rule. Pure.
import { RESPAWN_MS } from '../../net/wire.js';
import { dungeonTier } from './dungeonTier.js';

export const DUNGEON_RESPAWN_MS = 20 * 60_000;
export const ELITE_DUNGEON_RESPAWN_MS = 40 * 60_000;
/** How often a dungeon's respawn sweep runs, in seconds. */
export const RESPAWN_SWEEP_S = 1;
/** The most dead foes one sweep starts to rebuild. Each rebuild reads its art, so a room cleared in one sitting comes
 *  back over a few seconds, not in one. */
export const RESPAWN_BURST = 4;

/** The respawn time of a dungeon: `{ elite, wild, superTier }` its kind. */
export const dungeonRespawnMs = ({ elite = false, wild = false, superTier = false } = {}) =>
  wild || superTier ? RESPAWN_MS : elite ? ELITE_DUNGEON_RESPAWN_MS : DUNGEON_RESPAWN_MS;

/** The respawn time of a dungeon location, by its own tier; `wild` when it lies in the zone. */
export const dungeonRespawnMsAt = (loc, { wild = false } = {}) =>
  dungeonRespawnMs({ elite: !!loc?.elite, wild, superTier: dungeonTier(loc) === 'super' });

/** Is a stamp (when it fell, when it was emptied) past the dungeon's respawn time by `nowMs` on the same clock: the
 *  relay's on a client, the tick's on the game server? False for no stamp or no clock (offline: nothing respawns,
 *  DFU's own), as respawnDue. */
export const dungeonRespawnDue = (stampMs, nowMs, ms) =>
  Number.isFinite(stampMs) && Number.isFinite(nowMs) && nowMs - stampMs >= ms;

/**
 * One sweep over a dungeon's first `layout` foes: each dead one that `isDue` names goes to `standAgain(i)`, until
 * RESPAWN_BURST rebuilds have started. A falsy answer is a refusal and starts nothing. Answers how many started.
 * @param {ArrayLike<any>} foes @param {number} layout @param {(foe: any) => boolean} isDue
 * @param {(i: number) => unknown} standAgain
 */
export function sweepRespawns(foes, layout, isDue, standAgain) {
  let n = 0;
  for (let i = 0; i < Math.min(layout, foes.length) && n < RESPAWN_BURST; i++) {
    const foe = foes[i];
    if (foe?.dead && isDue(foe) && standAgain(i)) n++;
  }
  return n;
}
