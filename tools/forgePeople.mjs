// THE FORGE'S PEOPLE, MEASURED: every person a forged dungeon's own blocks stand, read once off the freeware's
// BLOCKS.BSA, so the game carries them in src/world/forge/forgePeople.js and never reads the block file for them.
// A person is a flat of a person's archive that talks or does nothing (action None or Dialogue) and is no link of an
// action chain: a figure that shows a riddle or opens a way is a puzzle's piece, which the Forge does not lay.
//
//   ARENA2_PATH=... node tools/forgePeople.mjs     prints the table's module
import { pathToFileURL } from 'node:url';
import { loadData } from './climbDungeonProbe.mjs';
import { hostFlatSize } from './dungeonFireProbe.mjs';
import { RDB_RESOURCE_TYPES } from '../src/formats/blocksFile.js';
import { isNpcFlat, ACTION_FLAGS } from '../src/world/rdbLayout.js';
import { forgeTakes } from '../src/world/forge/forgeDungeon.js';

const CARRIED = new Set([ACTION_FLAGS.None, ACTION_FLAGS.Dialogue]);

/** One block's people, in the block's own order: each flat's fields and its lift (half its height, m, to the cm). */
export function blockPeople(block, sizeOf) {
  const objects = (block?.rdbBlock?.objectRootList ?? []).flatMap((g) => g?.rdbObjects ?? []);
  const targets = new Set();
  for (const o of objects) {
    targets.add(o.resources?.flatResource?.nextObjectOffset);
    targets.add(o.resources?.modelResource?.actionResource?.nextObjectOffset);
  }
  const out = [];
  for (const o of objects) {
    const f = o.type === RDB_RESOURCE_TYPES.Flat ? o.resources?.flatResource : null;
    if (!f || !isNpcFlat(f.textureArchive) || !CARRIED.has(f.action)) continue;
    if (f.nextObjectOffset > 0 || targets.has(o.position)) continue;
    const size = sizeOf(f.textureArchive, f.textureRecord);
    out.push({
      flat: [f.textureArchive, f.textureRecord],
      flags: f.flags,
      magnitude: f.magnitude,
      sound: f.soundIndex,
      faction: f.factionOrMobileId,
      action: f.action,
      seed: f.position,
      lift: size ? Math.round(size.h * 50) / 100 : 0.9,
    });
  }
  return out;
}

/** Every forged dungeon's people by its source block's name, the names sorted. */
export function measureForgePeople(arena2) {
  const data = loadData(arena2);
  const sizeOf = hostFlatSize(arena2);
  const table = {};
  for (let r = 0; r < data.maps.regionCount; r++)
    for (let l = 0; l < (data.maps.getRegion(r)?.locationCount ?? 0); l++) {
      const loc = data.maps.getLocation(r, l);
      if (!forgeTakes(loc)) continue;
      for (const b of loc.dungeon.blocks) {
        if (b.blockName in table) continue;
        const people = blockPeople(data.blocks.getBlockByName(b.blockName), sizeOf);
        if (people.length) table[b.blockName] = people;
      }
    }
  return Object.fromEntries(
    Object.keys(table)
      .sort()
      .map((k) => [k, table[k]]),
  );
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const table = measureForgePeople(arena2);
  const rows = Object.entries(table).map(
    ([name, people]) =>
      `  '${name}': [\n${people.map((p) => `    ${JSON.stringify(p).replace(/"(\w+)":/g, '$1: ')},`).join('\n')}\n  ],`,
  );
  console.log(rows.join('\n'));
}
