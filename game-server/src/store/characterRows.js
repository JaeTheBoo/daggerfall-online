// A character as rows. Today a character is one save text; in the game server's database it is a row for the
// character, a row for each single item under its server id, and a row for each stack. `rowsOf` takes a save apart
// and `saveOf` puts it back together, so the game still loads the save it knows. What goes into rows is what the
// character holds (systems/item/possessedItems.js): everything else in a save stays in `rest` as it was. Pure.
import { SERVER_FIELDS } from '../../../src/net/realm/saveOwners.js';
import { stacks, stackKeyOf, countOf, isPurse, PIECE_UID_RE } from '../../../src/net/realm/pieceBook.js';
import { deedsOfHouses } from '../../../src/net/homeLaw.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const arrayOf = (/** @type {unknown} */ v) => (Array.isArray(v) ? v : []);
const objectOf = (/** @type {unknown} */ v) => (record(v) ? /** @type {Record<string, any>} */ (v) : {});
/** The rooms that are a character's own by their name alone (possessedItems.js OWN_ROOM_RE). */
const OWN_ROOM_RE = /^(OnlineHome|Caravan|SailingCabin) \[/;
const interiorSceneName = (/** @type {unknown} */ mapId, /** @type {unknown} */ key) => `DaggerfallInterior [MapID=${mapId}, BuildingKey=${key}]`;
/** The ship's two cabins and their building key, as possessedItems.js keeps them. */
const SHIP_CABINS = Object.freeze([1050578, 2102157]);
const SHIP_KEY = 1 << 24;
/** The stack rows that are no stack: the purse's own records, and whatever a list held that is no item. */
export const PURSE_KIND = 'purse';
export const RAW_KIND = 'raw';

/**
 * Every place a character holds items, by a name that stays the same from one save to the next: `list` the place's
 * own array inside `save`, or `hold` and `key` where the place is one piece under a key. The walk is the one
 * possessedItemLists makes, with every deed's room counted.
 * @param {any} save
 * @returns {{ place: string, list?: any[], hold?: Record<string, any>, key?: string }[]}
 */
export function placesOf(save) {
  /** @type {{ place: string, list?: any[], hold?: Record<string, any>, key?: string }[]} */
  const out = [];
  const add = (/** @type {string} */ place, /** @type {unknown} */ list) => {
    if (Array.isArray(list)) out.push({ place, list });
  };
  add('pack', save?.items);
  add('wagon', save?.wagonItems);
  add('bag', save?.bagItems);
  add('furnishings', save?.furnishings);
  add('repair', save?.otherItems);
  // the rooms of every deed held, crossed or not, and the rooms rented
  const rooms = new Set(arrayOf(save?.rentedRooms).map((r) => interiorSceneName(r?.mapId, r?.buildingKey)));
  if (save?.ownedShip === 0 || save?.ownedShip === 1) rooms.add(interiorSceneName(SHIP_CABINS[save.ownedShip], SHIP_KEY));
  for (const slot of deedsOfHouses(save?.houses)) rooms.add(interiorSceneName(slot.mapId, slot.buildingKey));
  for (const sc of arrayOf(save?.sceneCache?.scenes)) {
    const name = sc?.sceneName;
    for (const [id, piece] of Object.entries(objectOf(sc?.decorOwn))) if (record(piece)) out.push({ place: `set:${name}#${id}`, hold: sc.decorOwn, key: id });
    for (const [id, held] of Object.entries(objectOf(sc?.decorItems))) add(`decor:${name}#${id}`, held);
    const mine = (typeof name === 'string' && OWN_ROOM_RE.test(name)) || rooms.has(name);
    if (mine) for (const [k, c] of arrayOf(sc?.lootContainers).entries()) add(`room:${name}#${k}`, c?.items);
  }
  const csa = save?.modData?.['come-sail-away'];
  for (const [i, boat] of arrayOf(csa?.placedBoats).entries()) add(`boat:#${i}`, boat?.Items);
  for (const [uid, cargo] of Object.entries(objectOf(csa?.packedCargoes))) add(`cargo:#${uid}`, cargo);
  for (const [i, c] of arrayOf(save?.modData?.NavalCombat?.party?.party).entries()) add(`crew:#${i}`, c?.items);
  for (const [i, r] of arrayOf(save?.modData?.Revenant?.list).entries()) {
    if (!r?.sworn || r.defeated) continue;
    add(`sworn:#${i}`, r.companion?.items);
    for (const [slot, it] of Object.entries(objectOf(r.companion?.gear))) if (record(it)) out.push({ place: `gear:#${i}#${slot}`, hold: r.companion.gear, key: slot });
  }
  add('dragon', save?.dragonKeep?.bags);
  return out;
}

/**
 * A save taken apart. `sheet` is the server's fields, `rest` everything else with the character's item lists
 * emptied; `items` a row for each single piece under its id, `stacks` a row for each stack, purse record and stray
 * entry. A piece with no id, or one whose id was met already, is given one by `mint`; `minted` counts them.
 * @param {any} save @param {{ mint: () => string, taken?: (uid: string) => boolean }} o `taken`: an id another character holds
 */
export function rowsOf(save, { mint, taken = () => false }) {
  const copy = globalThis.structuredClone(save);
  /** @type {{ uid: string, place: string, pos: number, item: any }[]} */
  const items = [];
  /** @type {{ place: string, pos: number, kind: string, n: number, item: any }[]} */
  const piles = [];
  const seen = new Set();
  let minted = 0;
  const emit = (/** @type {string} */ place, /** @type {number} */ pos, /** @type {any} */ it) => {
    if (!record(it)) return void piles.push({ place, pos, kind: RAW_KIND, n: 0, item: it ?? null });
    if (isPurse(it)) return void piles.push({ place, pos, kind: PURSE_KIND, n: countOf(it), item: it });
    if (stacks(it)) return void piles.push({ place, pos, kind: stackKeyOf(it), n: countOf(it), item: it });
    let uid = typeof it.uid === 'string' && PIECE_UID_RE.test(it.uid) ? it.uid : null;
    if (!uid || seen.has(uid) || taken(uid)) {
      do uid = mint();
      while (seen.has(uid) || taken(uid));
      minted++;
    }
    seen.add(uid);
    const item = { ...it };
    delete item.uid;
    items.push({ uid, place, pos, item });
  };
  for (const p of placesOf(copy)) {
    if (p.list) {
      for (const [pos, it] of p.list.entries()) emit(p.place, pos, it);
      p.list.length = 0;
    } else if (p.hold && p.key !== undefined) {
      emit(p.place, 0, p.hold[p.key]);
      delete p.hold[p.key];
    }
  }
  // a level, a purse and a name that are well formed become columns; one that is not stays where it was
  const column = { level: Number.isSafeInteger(copy.level), goldPieces: Number.isSafeInteger(copy.goldPieces), name: typeof copy.name === 'string' };
  /** @type {Record<string, unknown>} */
  const sheet = {};
  /** @type {Record<string, unknown>} */
  const rest = {};
  for (const [k, v] of Object.entries(copy)) {
    if (column[/** @type {keyof typeof column} */ (k)] === true) continue;
    if (Object.hasOwn(SERVER_FIELDS, k)) sheet[k] = v;
    else rest[k] = v;
  }
  return {
    name: column.name ? /** @type {string} */ (copy.name) : null,
    level: column.level ? /** @type {number} */ (copy.level) : null,
    gold: column.goldPieces ? /** @type {number} */ (copy.goldPieces) : null,
    sheet,
    rest,
    items,
    stacks: piles,
    minted,
  };
}

/** The list a place names inside `save`, or the holder and key of a single piece's place; null when it is not there. */
function placeIn(/** @type {any} */ save, /** @type {string} */ place) {
  const own = { pack: 'items', wagon: 'wagonItems', bag: 'bagItems', furnishings: 'furnishings', repair: 'otherItems' };
  if (Object.hasOwn(own, place)) return { list: (save[/** @type {keyof typeof own} */ (own[/** @type {keyof typeof own} */ (place)])] ??= []) };
  if (place === 'dragon') return save.dragonKeep ? { list: (save.dragonKeep.bags ??= []) } : null;
  const at = place.indexOf(':');
  const kind = place.slice(0, at);
  const hash = place.lastIndexOf('#');
  const name = place.slice(at + 1, hash);
  const key = place.slice(hash + 1);
  const scene = () => arrayOf(save.sceneCache?.scenes).find((s) => s?.sceneName === name) ?? null;
  const csa = save.modData?.['come-sail-away'];
  if (kind === 'room') return { list: scene()?.lootContainers?.[Number(key)]?.items ?? null };
  if (kind === 'decor') return { list: scene()?.decorItems?.[key] ?? null };
  if (kind === 'set') return { hold: scene()?.decorOwn ?? null, key };
  if (kind === 'boat') return { list: csa?.placedBoats?.[Number(key)]?.Items ?? null };
  if (kind === 'cargo') return { list: csa?.packedCargoes?.[key] ?? null };
  if (kind === 'crew') return { list: save.modData?.NavalCombat?.party?.party?.[Number(key)]?.items ?? null };
  if (kind === 'sworn') return { list: save.modData?.Revenant?.list?.[Number(key)]?.companion?.items ?? null };
  if (kind === 'gear') {
    const [i, slot] = place.slice(at + 2).split('#');
    return { hold: save.modData?.Revenant?.list?.[Number(i)]?.companion?.gear ?? null, key: slot };
  }
  return null;
}

/**
 * The save the rows make: `rowsOf` undone. A row whose place is gone from `rest` (a room that was let go) lands in
 * the pack, so nothing a character holds is lost; `strays` counts them.
 * @param {{ name: string | null, level: number | null, gold: number | null, sheet: any, rest: any, items: any[], stacks: any[] }} rows
 */
export function saveOf(rows) {
  const save = globalThis.structuredClone({ ...rows.rest, ...rows.sheet });
  if (rows.level != null) save.level = rows.level;
  if (rows.name != null) save.name = rows.name;
  if (rows.gold != null) save.goldPieces = rows.gold;
  const all = [
    ...rows.items.map((r) => ({ place: r.place, pos: r.pos, it: { ...globalThis.structuredClone(r.item), uid: r.uid } })),
    ...rows.stacks.map((r) => ({ place: r.place, pos: r.pos, it: globalThis.structuredClone(r.item) })),
  ].sort((a, b) => (a.place < b.place ? -1 : a.place > b.place ? 1 : a.pos - b.pos));
  let strays = 0;
  for (const r of all) {
    const at = placeIn(save, r.place);
    if (at?.list) at.list.push(r.it);
    else if (at?.hold && at.key !== undefined) at.hold[at.key] = r.it;
    else {
      (save.items ??= []).push(r.it);
      strays++;
    }
  }
  return { save, strays };
}

/** The fields of `rest` that are large and change apart from one another: each is kept as a part of its own. */
export const OWN_PARTS = Object.freeze(['quest', 'automap', 'discovery', 'talk', 'sceneCache', 'world']);
/** The part that holds every small field together. */
export const MISC_PART = 'misc';
/** A mod's own record is a part of its own, named by the mod. */
const MOD_PART = 'mod:';

/**
 * `rest` as parts: each large field by its name, each mod's record under `mod:<name>`, and the small fields together
 * as `misc`. A part is what changes together, so a save writes only the parts that moved. @param {Record<string, any>} rest
 * @returns {Record<string, unknown>}
 */
export function partsOf(rest) {
  /** @type {Record<string, unknown>} */
  const parts = {};
  /** @type {Record<string, unknown>} */
  const misc = {};
  for (const [k, v] of Object.entries(rest)) {
    if (OWN_PARTS.includes(k)) parts[k] = v;
    else if (k === 'modData' && record(v)) {
      // the mods' shell stays with the small fields, so a save with no mod still has its `modData`
      misc.modData = {};
      for (const [mod, data] of Object.entries(v)) parts[`${MOD_PART}${mod}`] = data;
    } else misc[k] = v;
  }
  parts[MISC_PART] = misc;
  return parts;
}

/** `partsOf` undone: the parts as one `rest`. @param {Record<string, any>} parts */
export function restOf(parts) {
  /** @type {Record<string, any>} */
  const rest = { ...(record(parts[MISC_PART]) ? parts[MISC_PART] : {}) };
  for (const [name, v] of Object.entries(parts)) {
    if (name === MISC_PART) continue;
    if (name.startsWith(MOD_PART)) (rest.modData ??= {})[name.slice(MOD_PART.length)] = v;
    else rest[name] = v;
  }
  return rest;
}
