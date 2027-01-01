// @ts-check
// The dungeon packs that are open, by number. A leaf: who only asks loads no blocks and no models (packBlocks.js).

/**
 * An open pack: its list entry, its pack.json, where a file of its folder is, and the model bundles its blocks place.
 * @typedef {{ entry: import('./packList.js').PackEntry, pack: import('./packFormat.js').DungeonPack, url: (file: string) => string,
 *   filesOf: (blocks: Iterable<string>) => string[] }} OpenPack
 */

/** @type {Map<number, OpenPack>} */
const _open = new Map();
/** @type {readonly OpenPack[]} the same in the order of their numbers, the order a day's draw asks them in */
let _ordered = [];

/** @param {OpenPack} open */
export function packOpened(open) {
  _open.set(open.entry.number, open);
  _ordered = [..._open.values()].sort((a, b) => a.entry.number - b.entry.number);
}
export const openedPacks = () => _ordered;
/** @param {number | undefined} number @returns {?OpenPack} */
export const packOfNumber = (number) => _open.get(Number(number)) ?? null;

/** Tests: no pack is open. Its blocks and models stay on their doors until those are reset. */
export function _resetPacks() {
  _open.clear();
  _ordered = [];
}
