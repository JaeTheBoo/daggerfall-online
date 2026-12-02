// The judge reads MAGIC.DEF off the game's files. With none, a quest's magic piece is a stand-in (src/systems/quest/
// item.js) that the item law refuses on its own, before the rule a test is about. DFU's own table takes the file's
// place there, so a test of what a home does with a real magic piece runs with the game's files or without them.
import { getMagicItemTemplates, setMagicItemTemplates } from '../src/systems/loot/loot.js';
import { fakeMagicTemplates } from './honestItems.mjs';

/** Registers DFU's MAGIC.DEF table when no game file filled the registry, and leaves one the files filled alone. */
export function magicWithoutFiles() {
  if (!getMagicItemTemplates()) setMagicItemTemplates(fakeMagicTemplates());
}
