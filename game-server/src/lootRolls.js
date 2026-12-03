// The game server rolls a dungeon's loot as an online page rolls it. The page's loot hooks are installed once a
// thread, in the order the client's boot installs them (scenes/shared.js and its ensureAudio). The game's magic
// tables are read once from ARENA2_PATH, as the client reads them (loadMagicRegistries). Each roll runs as an online
// page: the lane's switches read online and the sigils are awake. Outside a roll the server stays as it was.
import { readFile, readdir } from 'node:fs/promises';
import { join } from 'node:path';
import '../../src/systems/item/itemLaw.js';
import '../../src/systems/card/cardSources.js';
import '../../src/scenes/physicalItemsLayer.js';
import { loadMagicRegistries } from '../../src/scenes/shared.js';
import { loadBookPrices } from '../../src/systems/books.js';
import { installForaging } from '../../src/systems/foraging/foragingInstall.js';
import { installRoleplayRealismItems } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { installSmithing } from '../../src/systems/smithItems.js';
import { installHealingSupply } from '../../src/systems/healingSupply.js';
import { installRestItemLoot } from '../../src/systems/rest/restItems.js';
import { setSigilOnline, setSigilRenown, sigilOnline, sigilRenown } from '../../src/systems/sigil/sigil.js';

/** The page an online client plays on. */
const ONLINE_PAGE = '?online';

// The page installs Foraging and the Items mod before the enemy mods, and the last foe-equipment arm installed is
// the one a foe wears. A room's foes install the enemy mods (mods.js), so these two come at import, before any room.
installForaging();
installRoleplayRealismItems();

/**
 * A game file by its flat name, as the page's file server finds it: a book's text lives in the books folder, and the
 * folder and the file are found whatever case the disk gives them.
 * @param {string} arena2
 */
function gameFiles(arena2) {
  /** @type {Promise<(name: string) => string> | null} */
  let books = null;
  const bookPath = async () => {
    const top = await readdir(arena2).catch(() => []);
    const dir = join(arena2, top.find((n) => n.toUpperCase() === 'BOOKS') ?? 'BOOKS');
    const files = await readdir(dir).catch(() => []);
    return (name) => join(dir, files.find((f) => f.toUpperCase() === name.toUpperCase()) ?? name);
  };
  return async (name) => {
    try {
      return new Uint8Array(await readFile(join(arena2, name)));
    } catch (err) {
      if (!/^BOK\d+\.TXT$/i.test(name)) throw err;
      books ??= bookPath();
      return new Uint8Array(await readFile((await books)(name)));
    }
  };
}

let installed = false;
/** @type {Promise<boolean> | null} */
let tables = null;

/**
 * Installs the hooks the page installs after the enemy mods, and reads the magic tables and the books' prices, once
 * a thread. Answers whether the tables were read: a server without the game's files rolls no magic item, as a
 * client without them rolls none.
 * @param {{ arena2?: string }} [opts]
 */
export function lootReady({ arena2 = process.env.ARENA2_PATH ?? '' } = {}) {
  if (!installed) {
    installed = true;
    installSmithing();
    installHealingSupply();
    installRestItemLoot();
  }
  const bytes = gameFiles(arena2);
  tables ??= Promise.all([loadMagicRegistries(bytes), loadBookPrices(bytes).catch(() => 0)]).then(
    ([read]) => !!read.magicItemTemplates,
    () => false,
  );
  return tables;
}

/**
 * The page's loot hooks and the books' prices alone, for a thread that reads the magic tables its own way
 * (magicFiles.js): a judge's, which rolls a place's stock (stockRolls.js).
 * @param {{ arena2?: string }} [opts]
 */
export async function stockReady({ arena2 = process.env.ARENA2_PATH ?? '' } = {}) {
  if (!installed) {
    installed = true;
    installSmithing();
    installHealingSupply();
    installRestItemLoot();
  }
  await loadBookPrices(gameFiles(arena2)).catch(() => 0);
}

/**
 * Runs `fn` as an online page: `location` reads `?online`, and the sigils are awake at `renown` (null while the page
 * knows none). Both are put back after, whatever `fn` does.
 * @template T @param {() => T} fn @param {number|null} [renown]
 */
export function asOnlinePage(fn, renown = null) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  const online = sigilOnline();
  const known = sigilRenown();
  Object.defineProperty(globalThis, 'location', { value: { search: ONLINE_PAGE }, configurable: true, writable: true });
  setSigilOnline(true);
  setSigilRenown(renown);
  try {
    return fn();
  } finally {
    setSigilOnline(online);
    setSigilRenown(known);
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete globalThis.location;
  }
}
