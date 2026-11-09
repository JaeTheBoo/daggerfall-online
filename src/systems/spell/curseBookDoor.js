// @ts-check
// The door a curse's spells go through while a realm home keeps the book (net/realm/saveOwners.js, rule `book`). A
// curse that starts or ends on the page asks the server's curseSpells act (spell/curseBookAsk.js) instead of writing
// the book itself, for a spell the page adds is one the home takes back. A leaf, so vampirism.js and lycanthropy.js
// read it without the realm's modules.

/** @type {{ entity: any, ask: (entity: any) => void } | null} */
let door = null;

/** The host's door: the realm character whose book a home keeps, and its asker; null with no home. */
export function setCurseBookDoor(/** @type {any} */ entity = null, /** @type {any} */ ask = null) {
  door = entity && typeof ask === 'function' ? { entity, ask } : null;
}

/** Whether `entity`'s curse spells are the realm's to write: then they are asked of it, and true is answered. @param {any} entity */
export function curseBookAsked(entity) {
  if (!door || door.entity !== entity) return false;
  door.ask(entity);
  return true;
}
