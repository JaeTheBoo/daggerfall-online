// @ts-check
// The technique that a technique gem gives the piece it is set in, as the ladder's own technique line says it: the
// technique and its power. A piece takes a technique gem only with no technique of its own (gemFit.js). The key, the card
// and the game server read it with the piece's own line (lootRarity.js techniqueOf). A leaf over the set gems.
import { specialGemWorks } from '../../net/specialGemSwitch.js';
import { GEM_TECHNIQUE_POWER } from './effectNumbers.js';
import { setGemsIn } from './setGems.js';

/** @typedef {{ param: string, value: number }} TechniqueLine a technique's id and its power in per cent */
/** @typedef {{ words: string[], gemId: string | null, line: TechniqueLine | null }} Read what a piece's sockets held */

/** What each list of sockets held when it was last read: the technique key asks on every frame.
 *  @type {WeakMap<unknown[], Read>} */
const reads = new WeakMap();

/** Reads a piece's sockets. @param {any} item @returns {Read} */
function readSockets(item) {
  const gem = setGemsIn(item).find((held) => held.gem.type === 'technique')?.gem ?? null;
  const line = gem ? Object.freeze({ param: gem.effect, value: GEM_TECHNIQUE_POWER }) : null;
  return { words: [...item.sockets], gemId: gem?.id ?? null, line };
}

/** Whether a list of sockets still holds what it held. @param {Read} read @param {unknown[]} sockets */
function isSame({ words }, sockets) {
  if (words.length !== sockets.length) return false;
  for (let at = 0; at < words.length; at++) if (words[at] !== sockets[at]) return false;
  return true;
}

/**
 * The technique line that a gem set in a piece gives it, or null: none is set, or the gem is switched off. The same
 * object while the sockets hold the same.
 * @param {any} item @returns {TechniqueLine | null}
 */
export function techniqueGemLine(item) {
  const sockets = item?.sockets;
  if (!Array.isArray(sockets) || !sockets.length) return null;
  let read = reads.get(sockets);
  if (!read || !isSame(read, sockets)) reads.set(sockets, (read = readSockets(item)));
  return read.line && specialGemWorks(/** @type {string} */ (read.gemId)) ? read.line : null;
}
