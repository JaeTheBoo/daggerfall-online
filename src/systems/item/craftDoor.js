// @ts-check
// The windows' door to the realm's crafts (systems/item/craftAsk.js): set by the realm home's host
// (scenes/realmHomeHost.js), null where no host set it. A leaf with no imports, so loading the pack or the Reforge's
// window never loads the acts' graph, which installs the item law on the wire's door (systems/loot/loot.js
// setItemLaw) for every reader in the same page or test.

/** @typedef {{ served: (piece?: any) => boolean, presses: (deps: any) => any }} CraftDoor */

let _door = /** @type {CraftDoor | null} */ (null);

/** The host's door, or null. @param {CraftDoor | null} d */
export const setCraftDoor = (d) => {
  _door = d && typeof d.served === 'function' && typeof d.presses === 'function' ? d : null;
};

/** Whether the crafts are the realm's now: acts go through a home. With `piece`, whether that piece's craft is.
 *  @param {any} [piece] */
export const craftDoorServed = (piece) => !!_door?.served(piece);

/** A window's presses `deps`, asked of the realm where the crafts are the realm's; else as the host built them. A
 *  window that names `piece` gets its own presses back where the realm cannot name that piece.
 *  @template T @param {T} deps @param {any} [piece] @returns {T} */
export const craftDoorPresses = (deps, piece) => (_door && _door.served(piece) ? _door.presses(deps) : deps);

/** A press's answer now, or once the realm gives it: `then` runs on it either way.
 *  @param {any} done @param {(r: any) => void} then */
export const craftSettled = (done, then) =>
  done && typeof done.then === 'function' ? done.then(then, () => then({ ok: false })) : then(done);
