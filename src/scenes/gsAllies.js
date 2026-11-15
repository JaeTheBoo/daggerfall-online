// A foe of the page's own that fights for its player, as the game server is asked to hold it (scenes/gsLedHost.js,
// game-server/src/heldBlows.js): a summon, a raid's refugee, a road fight's ally, a town's defender. The server
// stands it on its asker's side and rolls every blow it lands on a held foe or on a foe of the server's own, and
// every blow such a foe lands on it (game-server/src/allyHunt.js).
// Pure: what kind of ally an ask can name, and the marks that name it.
import { FOE_LEVEL_MAX } from '../net/wire.js';

/** Whether a foe fights on its player's side: its own team is the players' ally's. */
export const isAlly = (f) => f?.entity?.team === 'PlayerAlly';

/**
 * Whether an ally is of a kind the server holds: a foe turned to its player's side, a town's defender among them
 * (a watchman turned, whom a crime turns back: his marks change, so he is asked for again as the watch), a quest's
 * bodyguard, whose own kind's copy of its team a quest leaves, and a dungeon's own ally, a summon among them. An ask
 * names an ally with no other mark, so one that stood as an elite, a champion or a leader, or in the wilds' scaling,
 * is held as a plain ally of its kind: no ask makes an ally stronger than a summon at its asker's level. A revenant,
 * a bout's fighter, a giant and a villain's hunter stay the page's own, as does a companion, held by its saved health.
 */
export function allyKind(f) {
  const e = f.entity;
  if (f.companion != null) return false;
  return !(e.revenant || e.bout || e.zoneGiant != null || e.wildGiant || e.villainHunter);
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
