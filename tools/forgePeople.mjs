// THE FORGE'S CAST, MEASURED: who and what a forged dungeon's own blocks stood, read once off the freeware's BLOCKS.BSA,
// so the game carries it in src/world/forge/forgePeople.js and never reads the block file for it.
// - A person: a flat of a person's archive that talks, shows a text or does nothing, and is no link of an action chain.
//   A figure that asks a riddle or opens a way is a puzzle's piece, which the Forge lays as a set piece of its own.
// - A fixed foe: a foe marker that names its creature (199.16), but a water creature's - a Forge block has no water.
// - A castle block: its start marker's magnitude is not 0, the court DFU's PlayerEnterExit reads.
// - A riddle: a flat or a model that asks (ShowTextWithInput), once a text - the Forge's riddle vault asks it again.
//
//   ARENA2_PATH=... node tools/forgePeople.mjs            prints the module
//   ARENA2_PATH=... node tools/forgePeople.mjs --write    writes src/world/forge/forgePeople.js (format it after)
import { readFileSync, writeFileSync } from 'node:fs';
import { isMain } from './lib/isMain.mjs';
import { loadData } from './climbDungeonProbe.mjs';
import { hostFlatSize } from './dungeonFireProbe.mjs';
import { RDB_RESOURCE_TYPES } from '../src/formats/blocksFile.js';
import { isNpcFlat, ACTION_FLAGS } from '../src/world/rdbLayout.js';
import { WATER_SPECIES } from '../src/characters/dungeonEnemies.js';
import { CASTLE_SEATS } from '../src/world/capitalCastles.js';
import { forgeTakes } from '../src/world/forge/forgeDungeon.js';

const CARRIED = new Set([ACTION_FLAGS.None, ACTION_FLAGS.ShowText, ACTION_FLAGS.Dialogue]);
const FIXED_FOE = 16;
const START = 10;
const MODULE = 'src/world/forge/forgePeople.js';

const objectsOf = (block) => (block?.rdbBlock?.objectRootList ?? []).flatMap((g) => g?.rdbObjects ?? []);
const flatOf = (o) => (o.type === RDB_RESOURCE_TYPES.Flat ? o.resources?.flatResource : null);
/** The positions any action chain names: a link's next or previous. */
function chainTargets(objects) {
  const targets = new Set();
  for (const o of objects) {
    const action = o.resources?.modelResource?.actionResource;
    for (const at of [
      o.resources?.flatResource?.nextObjectOffset,
      action?.nextObjectOffset,
      action?.previousObjectOffset,
    ])
      if (at > 0) targets.add(at);
  }
  return targets;
}
const liftOf = (sizeOf, archive, record) => {
  const size = sizeOf(archive, record);
  return size ? Math.round(size.h * 50) / 100 : 0.9;
};

/** One block's people, in the block's own order: each flat's fields and its lift (half its height, m, to the cm). */
export function blockPeople(block, sizeOf) {
  const objects = objectsOf(block),
    targets = chainTargets(objects);
  const out = [];
  for (const o of objects) {
    const f = flatOf(o);
    if (!f || !isNpcFlat(f.textureArchive) || !CARRIED.has(f.action)) continue;
    if (f.nextObjectOffset > 0 || targets.has(o.position)) continue;
    out.push({
      flat: [f.textureArchive, f.textureRecord],
      flags: f.flags,
      magnitude: f.magnitude,
      sound: f.soundIndex,
      faction: f.factionOrMobileId,
      action: f.action,
      seed: f.position,
      lift: liftOf(sizeOf, f.textureArchive, f.textureRecord),
    });
  }
  return out;
}

/** One block's fixed foes, in its order: [factionOrMobileId, flags, soundIndex, action] - no water creature's. */
export function blockFoes(block) {
  const objects = objectsOf(block),
    targets = chainTargets(objects);
  const out = [];
  for (const o of objects) {
    const f = flatOf(o);
    if (!f || f.textureArchive !== 199 || f.textureRecord !== FIXED_FOE || targets.has(o.position)) continue;
    if (WATER_SPECIES.has(f.factionOrMobileId & 0xff)) continue;
    out.push([f.factionOrMobileId, f.flags, f.soundIndex, f.action]);
  }
  return out;
}

/** One block's riddles, once a text, a figure's before a model's: { index, figure, flags, faction, magnitude, lift }; a
 *  model's figure null, as the Forge stands its own riddle stone for it. */
export function blockRiddles(block, sizeOf) {
  const byIndex = new Map();
  for (const o of objectsOf(block)) {
    const f = flatOf(o),
      model = o.type === RDB_RESOURCE_TYPES.Model ? o.resources?.modelResource : null;
    if (f?.action === ACTION_FLAGS.ShowTextWithInput)
      byIndex.set(f.soundIndex, {
        index: f.soundIndex,
        figure: [f.textureArchive, f.textureRecord],
        flags: f.flags,
        faction: f.factionOrMobileId,
        magnitude: f.magnitude,
        lift: liftOf(sizeOf, f.textureArchive, f.textureRecord),
      });
    else if (model?.actionResource?.flags === ACTION_FLAGS.ShowTextWithInput && !byIndex.has(model.soundIndex))
      byIndex.set(model.soundIndex, {
        index: model.soundIndex,
        figure: null,
        flags: 2,
        faction: 0,
        magnitude: 0,
        lift: 0,
      });
  }
  return [...byIndex.values()];
}

/** Whether a block is a castle's: its first start marker's magnitude (world/rdbLayout.js castleBlock). */
export const blockIsCastle = (block) =>
  (objectsOf(block)
    .map(flatOf)
    .find((f) => f?.textureArchive === 199 && f.textureRecord === START)?.magnitude ?? 0) !== 0;

/** Every forged dungeon's cast by its source block's name, the names sorted; and the lifts of the capitals' seats. */
export function measureForgePeople(arena2) {
  const data = loadData(arena2);
  const sizeOf = hostFlatSize(arena2);
  const people = {},
    foes = {},
    riddles = {},
    castles = new Set(),
    seen = new Set();
  for (let r = 0; r < data.maps.regionCount; r++)
    for (let l = 0; l < (data.maps.getRegion(r)?.locationCount ?? 0); l++) {
      const loc = data.maps.getLocation(r, l);
      if (!forgeTakes(loc)) continue;
      for (const b of loc.dungeon.blocks) {
        if (seen.has(b.blockName) || /^B/i.test(b.blockName)) continue;
        seen.add(b.blockName);
        const block = data.blocks.getBlockByName(b.blockName);
        const here = blockPeople(block, sizeOf),
          fixed = blockFoes(block);
        if (here.length) people[b.blockName] = here;
        if (fixed.length) foes[b.blockName] = fixed;
        const asked = blockRiddles(block, sizeOf);
        if (asked.length) riddles[b.blockName] = asked;
        if (blockIsCastle(block)) castles.add(b.blockName);
      }
    }
  const sorted = (o) =>
    Object.fromEntries(
      Object.keys(o)
        .sort()
        .map((k) => [k, o[k]]),
    );
  const seatLifts = {};
  for (const seat of Object.values(CASTLE_SEATS))
    for (const [archive, record] of seat.flats ?? [])
      seatLifts[`${archive}.${record}`] = liftOf(sizeOf, archive, record);
  return {
    people: sorted(people),
    foes: sorted(foes),
    riddles: sorted(riddles),
    castles: [...castles].sort(),
    seatLifts: sorted(seatLifts),
  };
}

/** The module's text, its five tables replaced by `cast`'s; everything else as the module stands. */
export function forgePeopleModule(source, cast) {
  const literal = (value) =>
    JSON.stringify(value)
      .replace(/"([a-z]\w*)":/g, '$1: ')
      .replace(/"/g, "'");
  const swap = (text, name, value) => {
    const at = new RegExp(`(export const ${name}\\b[^=]*= Object\\.freeze\\()[\\s\\S]*?(\\);\\n)`);
    if (!at.test(text)) throw new Error(`${MODULE}: no ${name}`);
    return text.replace(at, (_, head, tail) => `${head}${literal(value)}${tail}`);
  };
  let out = swap(source, 'FORGE_PEOPLE', cast.people);
  out = swap(out, 'FORGE_FOES', cast.foes);
  out = swap(out, 'FORGE_RIDDLES', cast.riddles);
  out = swap(out, 'FORGE_CASTLES', cast.castles);
  return swap(out, 'FORGE_SEAT_LIFTS', cast.seatLifts);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = forgePeopleModule(readFileSync(MODULE, 'utf8'), measureForgePeople(arena2));
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}
