// @ts-check
// An Identify spell's pass over the pieces staged in the trade window, where the server holds it: the cast landed on the
// game server, which counts one pass owed, and the staged pieces go up as a deed (seatDeeds.js `id`). The server rolls
// each, the character's home lays the flag on the pieces the roll took and tells them as a numbered change, and the
// page lays it and says the home's tally (server/src/homeServedPieces.js). Where no game server runs the room, or the
// home holds no rules, the page rolls the pass itself as it always did (tradeModes.js identifySpellPass).
import { identifySpellPass, identifiedTallyText } from './tradeModes.js';
import { deedServed, tellDeed } from './deedDoor.js';
import { servedCasts } from './servedCasts.js';
import { homeLaysServed } from './soulHome.js';
import { DEED_IDENTIFY_MOST } from '../net/gsDeedLaw.js';
import { hudText } from './notify.js';

const UID_RE = /^[0-9a-f]{16}$/;

/** Whether an Identify cast's pass now is the server's: its cast went to a game server and the home lays what it rolls. */
export const identifyPassServed = () => homeLaysServed() && deedServed() && !!servedCasts();

/** Whether a pass over `staged` now is the server's: such a pass, whose deed can name every piece. @param {any[]} staged */
export const identifyServed = (staged) =>
  identifyPassServed() && staged.length >= 1 && staged.length <= DEED_IDENTIFY_MOST
  && staged.every((it) => typeof it?.uid === 'string' && UID_RE.test(it.uid));

/**
 * The pass over `staged` at `chance`: told to the game server where it holds the cast, and answered with nothing
 * identified here and no tally said (`said` false); else rolled here, its pieces known, as the window rolled it.
 * The magicka is the window's to spend either way. @param {any[]} staged @param {number} chance
 */
export function identifyCast(staged, chance) {
  const list = staged ?? [];
  if (identifyServed(list)) {
    tellDeed({ k: 'id', u: list.map((it) => it.uid) });
    return { successCount: 0, total: list.length, identified: [], spendMagicka: list.length > 0, said: false };
  }
  const pass = identifySpellPass(list, chance, Math.random);
  for (const it of pass.identified) it.isIdentified = true;
  return { ...pass, said: true };
}

/** The home's tally of a pass it laid, said on the HUD. @param {any} f */
export function identifyTold(f) {
  if (f?.w !== 'idfy' || !Number.isSafeInteger(f.s) || !Number.isSafeInteger(f.n)) return false;
  hudText(identifiedTallyText(f.s, f.n));
  return true;
}
