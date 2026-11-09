// @ts-check
// A curse's spells asked of the realm (the curseSpells act) until it answers. A curse starts or ends at the game's
// moment, never the player's, so a refusal is not shown. When the realm does not answer, a book the act would only
// shorten (a cure's) is written here at once, for the home takes a book with spells gone. New spells only the server
// adds: they are asked again, and a boot gives them where no ask was heard (game-server/src/actVerdict.js).
import { bookAct } from './bookActs.js';
import { curseBookOf } from './spellActs.js';
import { setCurseBookDoor } from './curseBookDoor.js';

/** The waits before each ask again, the last repeated. */
export const CURSE_ASK_AGAIN_MS = Object.freeze([5_000, 15_000, 30_000, 60_000]);

/** @type {ReturnType<typeof setTimeout> | null} */
let again = null;
let tries = 0;
/** The ask's own count: a later ask or a new session leaves an older answer unread. */
let round = 0;

function stop() {
  if (again) clearTimeout(again);
  again = null;
}

/** The curse's spells asked of the realm for `entity`, and asked again until it answers. Answers whether it is done. @param {any} entity */
export function askCurseBook(entity) {
  stop();
  const mine = ++round;
  return bookAct(entity, 'curseSpells', {}).then((r) => {
    if (mine !== round) return r.ok;
    if (r.ok) {
      tries = 0;
      return true;
    }
    const was = Array.isArray(entity?.spells) ? entity.spells : [];
    const next = curseBookOf(entity);
    if (next.every((s) => was.includes(s))) {
      entity.spells = next;
      tries = 0;
      return true;
    }
    const wait = CURSE_ASK_AGAIN_MS[Math.min(tries++, CURSE_ASK_AGAIN_MS.length - 1)];
    again = setTimeout(() => {
      if (mine === round) askCurseBook(entity);
    }, wait);
    return false;
  });
}

/** The host's door as a session starts: the realm character whose book its home keeps, or null with no home. @param {any} entity */
export function openCurseBookDoor(entity) {
  stop();
  tries = 0;
  round++;
  setCurseBookDoor(entity, entity ? askCurseBook : null);
}
