// @ts-check
// The line a player reads when the home takes pieces back out of the pack (packWatch.js): the first piece by its
// name, how many more went with it, and why, in plain words. One line an answer, so a busy read never floods the
// screen. A piece the home refuses is never gone with no word.
import { hudText } from './notify.js';
import { itemLongName } from './item/itemInfo.js';

/** Why the home refused a piece, as the player reads it. A reason not named here reads as `source`. */
export const REFUSED_WHY = Object.freeze({
  law: 'The game does not make a piece like it.',
  gold: 'You did not have the gold it costs.',
  gone: 'It had already left your pack.',
  changed: 'It changed after you put it down.',
  source: 'The server does not know where it came from.',
  wait: 'Its owner never let it go.',
  kept: 'It comes back when the quest step that gives it is done.',
});

/** A piece's name as the inventory shows it, or its own field's. @param {any} it */
function nameOf(it) {
  try {
    const name = itemLongName(it);
    if (typeof name === 'string' && name.trim()) return name.trim();
  } catch {
    // a record the names cannot read is named by its own field
  }
  return typeof it?.name === 'string' && it.name.trim() ? it.name : 'a piece';
}

/**
 * The one line for an answer's refusals, or '' for none. Each refusal is a piece, how many of it left the pack, and
 * the home's reason. @param {{ it: any, n: number, no: string }[]} refused
 */
export function refusedLine(refused) {
  const gone = refused.filter((r) => r && Number.isSafeInteger(r.n) && r.n > 0);
  if (!gone.length) return '';
  const first = gone[0];
  const why = Object.hasOwn(REFUSED_WHY, first.no) ? REFUSED_WHY[/** @type {keyof typeof REFUSED_WHY} */ (first.no)] : REFUSED_WHY.source;
  const what = first.n > 1 ? `${nameOf(first.it)} (${first.n})` : nameOf(first.it);
  const more = gone.length - 1;
  const and = more === 0 ? '' : more === 1 ? ' and one more piece' : ` and ${more} more pieces`;
  return `The server took back ${what}${and}. ${why}`;
}

/** Tells the player the line for `refused`, if there is one. @param {{ it: any, n: number, no: string }[]} refused */
export function tellRefused(refused) {
  const line = refusedLine(refused);
  try {
    if (line) hudText(line);
  } catch (e) {
    // a host that cannot speak loses the line, never the watch's answer
    console.warn('[realm] the refused line was not shown', e);
  }
  return line;
}
