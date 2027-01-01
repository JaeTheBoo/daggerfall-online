// @ts-check
// The way up to the game server for what only this page knows of its player's gems (net/gemWire.js GemWord). The page's
// host opens it while a server holds the fights (scenes/gsGemHost.js). A leaf: it imports nothing.

/** @type {((word: import('../../net/gemWire.js').GemWord) => boolean) | null} */
let send = null;

/** Opens the way up, or closes it with null. @param {((word: import('../../net/gemWire.js').GemWord) => boolean) | null} way */
export function setGemLink(way) {
  send = way;
}

/** Tells the game server a word, if one listens. Answers whether it went.
 *  @param {import('../../net/gemWire.js').GemWord} word */
export const tellGemServer = (word) => send?.(word) === true;
