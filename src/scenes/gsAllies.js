// A foe of the page's own that fights for its player, as the game server is asked to hold it (scenes/gsLedHost.js,
// game-server/src/heldBlows.js): a summon, a raid's refugee, a road fight's ally, a town's defender. The server
// stands it on its asker's side and rolls every blow it lands on a held foe and every blow a held foe lands on it.
// Pure: what kind of ally an ask can name, and the marks that name it.
import { FOE_LEVEL_MAX } from '../net/wire.js';

/** Whether a foe fights on its player's side: its own team is the players' ally's. */
export const isAlly = (f) => f?.entity?.team === 'PlayerAlly';

/**
 * Whether an ally is of a kind the server holds: a plain foe turned to its player's side, a town's defender among
 * them (a watchman turned, whom a crime turns back: his marks change, so he is asked for again as the watch).
 * An ask names an ally with no other mark, so one that is also an elite, a champion, a revenant, a bout's fighter
 * or a foe of the wilds stays the page's own. A companion is held by its saved health, which no ask names yet.
 * A dungeon's own ally stays its page's: the server's foes there hunt seats alone.
 */
export function allyKind(f) {
  const e = f.entity;
  if (f.companion != null || f._loose != null) return false;
  if (e.mobileTeam != null && e.mobileTeam !== 'PlayerAlly') return false;
  if (e.revenant || e.bout || e.zoneGiant != null || e.wildGiant || e.villainHunter) return false;
  if (e.eliteFoe || e.staffBoss || e.raidLeader || e.champion != null || e.progression) return false;
  return !(Array.isArray(e.bossTraits) && e.bossTraits.length > 0);
}

/** Whether a foe is a quest's, as an ask says it (`q`). */
const questFoe = (f) => !!(f.isQuestFoe || f._questMarker || f.questBehaviour != null);

/**
 * The marks an ask names an ally by (net/gsWire.js readGsStand): `al`, the level its maker stood it at (`lv`) where
 * its pool keeps one, and `q` for a quest's. The server holds that level to its asker's own.
 */
export function allyMarks(f) {
  const level = Number.isInteger(f.builtLevel) ? { lv: Math.max(1, Math.min(FOE_LEVEL_MAX, f.builtLevel)) } : {};
  return { al: 1, ...level, ...(questFoe(f) ? { q: 1 } : {}) };
}
