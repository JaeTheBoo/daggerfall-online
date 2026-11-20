// FACTION.TXT through src/formats/factionFile.js: every faction in dictionary order, children included.
import { FactionFile } from '../../../src/formats/factionFile.js';
import { readArena2 } from './_util.mjs';

export default function (arena2) {
  const f = new FactionFile();
  f.load(readArena2(arena2, 'FACTION.TXT'));
  const factions = [...f.factionDict.values()];
  const names = [...f.factionNameToId.entries()];
  return { factions, names };
}
