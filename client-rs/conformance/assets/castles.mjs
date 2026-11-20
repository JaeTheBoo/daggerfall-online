// The capitals' castles (dfo_scene::castles) against src/world/capitalCastles.js: each capital's castle blocks, the
// port copies' names and indices, and each copy of a Bay palace block (BLOCKS.BSA's) object by object - kept or not,
// re-seated or not. Hashes of what the JS keeps, never the game's bytes. Matched by crates/dfo-scene/tests/castles.rs.
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import * as C from '../../../src/world/capitalCastles.js';
import { NPC_FLAT_ARCHIVES } from '../../../src/world/npcFlatArchives.js';
import { NATURE_ARCHIVE_MIN, NATURE_ARCHIVE_MAX } from '../../../src/world/natureArchives.js';
import { readArena2, fnv } from './_util.mjs';

const text = (v) => fnv(new TextEncoder().encode(JSON.stringify(v)));
/** An object as the copy keeps it: its place, its type and the flat fields the seat changes. */
const row = (o) => {
  const f = o.resources?.flatResource;
  return [o.position, o.type, f ? [f.textureArchive, f.textureRecord, f.textureBitfield, f.factionOrMobileId, f.magnitude, f.soundIndex] : null];
};

export default async function (arena2) {
  const blocks = new BlocksFile();
  if (!blocks.load(readArena2(arena2, 'BLOCKS.BSA'))) throw new Error('BLOCKS.BSA did not load');
  return {
    npc: NPC_FLAT_ARCHIVES,
    nature: [NATURE_ARCHIVE_MIN, NATURE_ARCHIVE_MAX],
    castles: [0, 1, 2, 3, 4, 5, 6, 7].map((k) => C.capitalCastleBlocks(k)?.map((b) => [b.blockName, b.x, b.z, b.isStartingBlock]) ?? null),
    copies: C.CASTLE_BLOCKS.map((c) => {
      const copy = C.castleBlockOf(blocks.getBlockByName(c.from), c);
      const objs = copy.rdbBlock.objectRootList.map((g) => (g.rdbObjects ? g.rdbObjects.map(row) : null));
      return [c.name, c.from, c.index, copy.name, copy.index, objs.flat().filter(Boolean).length, text(objs)];
    }),
  };
}
