// @ts-check
// The steps a found sheet takes: the music box's tunes (musicBox.js) and the songs (instruments/songSheets.js) share the
// Sheet music item, so they share how one drops on a kill, which one it is, and how reading it spends it.
import { playerDoor } from './playerDoor.js';
import { addItem } from './inventory.js';

/** Today as a whole UTC day: the day a sheet was read. */
export const sheetReadDay = () => Math.floor(Date.now() / 86_400_000);

/** Which one a sheet found is: one of `fresh` `share` of the time while any is left, else any of `pool`. */
export function pickFound(/** @type {readonly any[]} */ pool, /** @type {readonly any[]} */ fresh, /** @type {number} */ share, rolls = Math.random) {
  const from = fresh.length && rolls() < share ? fresh : pool;
  return from[Math.min(from.length - 1, Math.floor(rolls() * from.length))];
}

/** A sheet read and spent: taken out of `list`, the pack it was used from. */
export function spendSheet(/** @type {any} */ item, /** @type {any[]} */ list) {
  const i = Array.isArray(list) ? list.indexOf(item) : -1;
  if (i >= 0) list.splice(i, 1);
}

/**
 * A drop on a foe of my killing blow: `mint(door, rolls)` into my pack `chance` of the time, once a body, and the
 * scene told `found(sheet)`. Answers `(entity, door, rolls)` that gives the sheet or null.
 * @param {{ chance: number, mint: (door: any, rolls: () => number) => any, found: (sheet: any) => string }} o
 */
export function sheetDropper({ chance, mint, found }) {
  const rolled = new WeakSet();
  return (/** @type {any} */ entity, /** @type {any} */ door = playerDoor(), /** @type {() => number} */ rolls = Math.random) => {
    if (!entity || typeof entity !== 'object' || rolled.has(entity)) return null;
    rolled.add(entity);
    const me = door?.player?.();
    if (!me || rolls() >= chance) return null;
    const sheet = mint(door, rolls);
    if (!sheet) return null;
    addItem((me.items ??= []), sheet);
    door?.say?.(found(sheet));
    return sheet;
  };
}
