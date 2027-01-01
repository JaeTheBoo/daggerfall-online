// @ts-check
// A shield of magic that damage used up: a Shield spell's pool (characters/playerEntity.js damageShieldPool) or the Ward
// of the gear (loot/supportGuards.js wardTaken). Whoever answers one hears of it here. A leaf: it imports nothing.

/** @type {Map<string, (entity: any) => void>} */
const listeners = new Map();

/** Registers who hears of a broken shield, by name; null takes them off. @param {string} name
 *  @param {((entity: any) => void) | null} listener handed the entity that wore the shield */
export function registerShieldBrokeListener(name, listener) {
  if (listener) listeners.set(name, listener);
  else listeners.delete(name);
}

/** Tells that damage used up a shield of magic. The hurt that broke it is still landing, so a listener only takes note.
 *  @param {any} entity who wore it */
export function tellShieldBroke(entity) {
  for (const listener of listeners.values()) listener(entity);
}
