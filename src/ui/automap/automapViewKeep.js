// MAP-VIEW-KEEP: A DUNGEON'S MAP OPENS THE WAY IT WAS CLOSED.
//
// Both dungeon maps - the classic 3D window (automapWindow.js) and the
// held map's dungeon sheet (automapSheet.js) - used to re-centre on the
// player at every open, so a map panned, turned or zoomed to look at
// one corner jumped back the moment it was opened again. Each now keeps
// its view per dungeon (the automap record's key) in this browser's
// storage, and opens on it: closing the map, leaving the dungeon,
// coming back or signing in again all find the same view. The newest
// VIEW_KEEP dungeons are kept; an older one simply opens fresh.
// No storage (a private window, node tests) means the view lasts the
// session at most - never an error.

const VIEW_KEEP = 30;

function readAll(store) {
  try {
    const all = JSON.parse(globalThis.localStorage?.getItem(store) ?? '{}');
    return all && typeof all === 'object' && !Array.isArray(all) ? all : {};
  } catch { return {}; }
}

/** The view `store` kept for dungeon `key`, or null. */
export function readKeptView(store, key) {
  if (!key) return null;
  const v = readAll(store)[key];
  return v && typeof v === 'object' ? v : null;
}

/** Keep `value` as dungeon `key`'s view; the oldest past VIEW_KEEP go. */
export function writeKeptView(store, key, value) {
  if (!key || !value) return;
  try {
    const all = readAll(store);
    delete all[key];   // re-added last: insertion order is the age
    all[key] = value;
    const keys = Object.keys(all);
    for (const k of keys.slice(0, Math.max(0, keys.length - VIEW_KEEP))) delete all[k];
    globalThis.localStorage?.setItem(store, JSON.stringify(all));
  } catch { /* storage full or refused: the view is simply not kept */ }
}
