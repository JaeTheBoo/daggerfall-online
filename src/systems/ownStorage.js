// @ts-check
// The character's own storage: a cupboard of its own house, a placed chest, a ship's store, a companion's pack. What
// lies there is the character's, and its home counts it with the purse (net/realm/homeChange.js countGold): coin
// taken out of it is moved, not gained. So it is claimed of nobody, and a checkpoint weighs the purse and the storage
// together against the home's count, which a page that calls a stranger's pile its storage cannot pass. A list is
// marked as the window that holds it as storage (`loot.storage`) hands it out.

/** @type {WeakSet<object>} */
const own = new WeakSet();

/** `list`, marked as the character's own storage. @template T @param {T} list @returns {T} */
export function ownStorageList(list) {
  if (list && typeof list === 'object') own.add(/** @type {any} */ (list));
  return list;
}

/** Whether `list` is one a window handed out as the character's own storage. @param {unknown} list */
export const isOwnStorage = (list) => !!list && typeof list === 'object' && own.has(list);

/** A window's loot that is the character's own storage: every list it hands out is marked so. @param {any} loot */
export function ownStorageWindow(loot) {
  if (loot?.storage !== true || typeof loot.items !== 'function' || loot.items.ownStorage === true) return;
  const items = loot.items;
  loot.items = Object.assign(() => ownStorageList(items()), { ownStorage: true });
}
