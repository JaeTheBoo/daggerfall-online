// @ts-check
// THE LISTS A REALM CHARACTER HOLDS (INT2, the INTEGRITY arc - bible/06-Systems/Integrity-Arc.md): what the item law
// judges and the id ledger reads (server-account/src/judge.js ledgerPieces). Moved here from the judge by AUDIT AUTO-HOLD
// (2026-10-16): the client's shelf asks the same question - which pieces does this character hold? - of the last save
// that landed (scenes/realmHoldHost.js), so a piece stowed in a ship's hold or a room's chest never lands back off a
// stale shop shelf as a second of itself. One home: the judge hands it on.
import { deedsOf } from '../../net/realm/realmGoldLaw.js';
import { deedsOfHouses } from '../../net/homeLaw.js';

const lists = (/** @type {any[]} */ ...ls) => ls.filter(Array.isArray);
const arrayOf = (/** @type {unknown} */ x) => (Array.isArray(x) ? x : []);
const objectOf = (/** @type {unknown} */ x) =>
  x && typeof x === 'object' ? /** @type {Record<string, unknown>} */ (x) : {};

/** Come Sail Away's, the sea fight's and the feud's records in a save's per-mod slot (realmGoldLaw.js's own names). */
const CSA_VENDOR = 'come-sail-away',
  NAVAL_VENDOR = 'NavalCombat',
  REVENANT_VENDOR = 'Revenant';
/** A building's interior, by the name the scene cache files it under (sceneCache.js interiorSceneName; realmGoldLaw.js
 *  keeps the same). */
const interiorSceneName = (/** @type {unknown} */ mapId, /** @type {unknown} */ buildingKey) =>
  `DaggerfallInterior [MapID=${mapId}, BuildingKey=${buildingKey}]`;
/** The ship's two cabins (banking.js SHIP_INTERIOR_MAP_IDS) and their building key, as realmGoldLaw.js keeps them. */
const SHIP_CABINS = Object.freeze([1050578, 2102157]);
const SHIP_KEY = 1 << 24;
/** The rooms that are a character's own by their name alone, whatever deed it holds: its online home, its caravan and
 *  its sailing ships' cabins (homeScene.js, caravanRoom.js, sailingCabin.js). Their chests are its storage. */
const OWN_ROOM_RE = /^(OnlineHome|Caravan|SailingCabin) \[/;
/** The room names of every deed held, crossed or not. @param {any} save */
const allDeedRooms = (save) => {
  const ship = save?.ownedShip;
  const names = ship === 0 || ship === 1 ? [interiorSceneName(SHIP_CABINS[ship], SHIP_KEY)] : [];
  for (const slot of deedsOfHouses(save?.houses)) names.push(interiorSceneName(slot.mapId, slot.buildingKey));
  return new Set(names);
};

/**
 * The records of a save that hold a piece its character left standing in the world, each with the field the piece
 * is in: a pitched camp's gear (survival/camp.js) and a light set down (scenes/droppedTorches.js), in the save's
 * world and in each scene it keeps. The piece is the character's still, and comes back to the pack as itself.
 * @param {any} save @returns {[any, string][]}
 */
export function standingHolders(save) {
  const piece = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
  /** @type {[any, string][]} */
  const out = [];
  // where the player stands, and each place the scene cache keeps for its return
  for (const place of [save?.world, ...arrayOf(save?.sceneCache?.scenes)]) {
    const pl = /** @type {any} */ (place);
    for (const rec of [...arrayOf(pl?.camps), ...arrayOf(pl?.outerCamps)])
      if (piece(rec?.gear)) out.push([rec, 'gear']);
    for (const rec of arrayOf(pl?.droppedTorches)) if (piece(rec?.piece)) out.push([rec, 'piece']);
  }
  return out;
}

/**
 * THE LISTS THE CHARACTER HOLDS - what the item law judges and the id ledger reads: its five own lists (the pack, the
 * wagon, the Materials Bag, the furnisher's deliveries, the repairer's shelf); what it set out in a room (DECOR2a
 * `decorOwn`) or stored there (DECOR1c `decorItems`); the chests of the rooms its deeds stand for and of the rooms it
 * rents (tavern.js - a room's chest is the renter's); a boat's hold and its cargo; a companion's pack; a sworn
 * revenant's pack; a tamed dragon's saddlebags (DRAGON5b). Never what lies on the ground (groundItemLists - anyone may
 * take a pile up), and never a list the world fills: a dungeon's chest, a body, a shop's shelf.
 * @param {any} save @param {{ crossed?: boolean }} [o] `crossed` counts a crossed deed's rooms too
 */
export function possessedItemLists(save, { crossed = false } = {}) {
  const out = lists(save?.items, save?.wagonItems, save?.bagItems, save?.furnishings, save?.otherItems);
  // a crossed house still stands and its chest is still the character's, for the gold walk (homeChange.js countGold)
  const deedRooms = crossed ? allDeedRooms(save) : null;
  const rooms = new Set(
    deedsOf(save)
      .map((d) => d.room)
      .filter(Boolean),
  );
  const rented = new Set(
    arrayOf(save?.rentedRooms).map((r) =>
      interiorSceneName(/** @type {any} */ (r)?.mapId, /** @type {any} */ (r)?.buildingKey),
    ),
  );
  for (const scene of arrayOf(save?.sceneCache?.scenes)) {
    const sc = /** @type {any} */ (scene);
    for (const piece of Object.values(objectOf(sc?.decorOwn)))
      if (piece && typeof piece === 'object') out.push([piece]);
    for (const held of Object.values(objectOf(sc?.decorItems))) out.push(...lists(held));
    if (rooms.has(sc) || rented.has(sc?.sceneName) || deedRooms?.has(sc?.sceneName))
      for (const c of arrayOf(sc?.lootContainers)) out.push(...lists(/** @type {any} */ (c)?.items));
    // and the chests of the rooms that are its own by name
    else if (typeof sc?.sceneName === 'string' && OWN_ROOM_RE.test(sc.sceneName))
      for (const c of arrayOf(sc?.lootContainers)) out.push(...lists(/** @type {any} */ (c)?.items));
  }
  const csa = save?.modData?.[CSA_VENDOR];
  for (const boat of arrayOf(csa?.placedBoats)) out.push(...lists(/** @type {any} */ (boat)?.Items));
  out.push(...lists(...Object.values(objectOf(csa?.packedCargoes))));
  for (const c of arrayOf(save?.modData?.[NAVAL_VENDOR]?.party?.party))
    out.push(...lists(/** @type {any} */ (c)?.items));
  for (const r of arrayOf(save?.modData?.[REVENANT_VENDOR]?.list))
    if (/** @type {any} */ (r)?.sworn && !(/** @type {any} */ (r).defeated))
      out.push(...lists(/** @type {any} */ (r).companion?.items));
  for (const r of arrayOf(save?.modData?.[REVENANT_VENDOR]?.list))
    if (/** @type {any} */ (r)?.sworn && !(/** @type {any} */ (r).defeated))
      out.push(
        ...lists(
          Object.values(objectOf(/** @type {any} */ (r).companion?.gear)).filter((it) => it && typeof it === 'object'),
        ),
      ); // RVN-GEAR: and the kit it wears (revenantGear.js)
  // what it left standing in the world, each handed wrapped as a room's own piece is
  for (const [rec, k] of standingHolders(save)) out.push([rec[k]]);
  out.push(...lists(save?.dragonKeep?.bags)); // DRAGON5b: the tamed dragon's saddlebags
  return out;
}
