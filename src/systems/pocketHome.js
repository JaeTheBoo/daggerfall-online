// @ts-check
// The page's side of a pocket the home rolls (net/realm/pocketLaw.js). Where the server counts Pickpocket
// (practiceDoor.js serverCounts) and the game server rolls no pocket of the one met (deedDoor.js), the page asks the
// home and acts its answer out. It rolls none of it: with no answer nothing happens, and its coin comes from the home.
import { serverCounts } from './practiceDoor.js';
import { SKILLS } from './skills.js';
import { stockSession } from './stockLists.js';
import { markOf } from './deedDoor.js';
import { FOE_LEVEL_MAX } from '../net/wire.js';

/** Whether the server rolls every pocket: the page then rolls none of its own. */
export const pocketHeld = () => serverCounts(SKILLS.Pickpocket);

/**
 * A pocket picked, asked of the home: `person` a townsperson, or `foe` a foe's entity the game server does not hold.
 * Answers `{ ok, g }` as the game server's roll is told (talk.js pickpocket `told`), or null for no answer.
 * @param {{ person?: any, foe?: any }} who @returns {Promise<{ ok: boolean, g: number } | null>}
 */
export async function askHomePocket({ person = null, foe = null }) {
  const session = stockSession();
  if (typeof session?.pocket !== 'function') return null;
  const lv = foe ? Math.min(FOE_LEVEL_MAX, Math.max(1, Math.trunc(Number(foe.level) || 1))) : undefined;
  const a = await session.pocket(markOf(foe ?? person), lv);
  return a?.ok ? { ok: a.got === true, g: a.g } : null;
}
