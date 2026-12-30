// @ts-check
// An enemy fell on this page, whoever struck last. Its pool tells it as it marks the enemy dead (scenes/foeKill.js), with
// the enemy's record still whole: where it stood and what lingered on it. A leaf: it imports nothing.

/** @type {Map<string, (foe: any) => void>} */
const listeners = new Map();

/** Registers who hears of each fall, by name; null takes them off. @param {string} name
 *  @param {((foe: any) => void) | null} listener handed the pool's record of the enemy */
export function registerFoeFellListener(name, listener) {
  if (listener) listeners.set(name, listener);
  else listeners.delete(name);
}

/** Tells that an enemy fell. @param {any} foe its pool's record */
export function tellFoeFell(foe) {
  for (const listener of listeners.values()) listener(foe);
}
