// Every block in BLOCKS.BSA as src/formats/blocksFile.js reads it from the archive (readClassicBlock: no world-data
// door, no puddle drying). Per block: name, type, the count of every subrecord kind and an FNV-1a hash of the decoded
// DFBlock's canonical JSON (_canon.mjs). A block the reader refuses is ok: false. Also the name helpers on each name.
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import { readArena2 } from './_util.mjs';
import { canonHash } from './_canon.mjs';

/** @param {any} b */
function counts(b) {
  if (b.rmbBlock) {
    const c = { subRecords: b.rmbBlock.subRecords.length, misc3d: b.rmbBlock.misc3dObjectRecords.length };
    c.miscFlat = b.rmbBlock.miscFlatObjectRecords.length;
    for (const side of ['exterior', 'interior']) {
      for (const kind of ['block3dObjectRecords', 'blockFlatObjectRecords', 'blockSection3Records', 'blockPeopleRecords', 'blockDoorRecords']) {
        c[`${side}.${kind}`] = b.rmbBlock.subRecords.reduce((n, s) => n + s[side][kind].length, 0);
      }
    }
    return c;
  }
  if (b.rdbBlock) {
    const objects = b.rdbBlock.objectRootList.flatMap((r) => r.rdbObjects ?? []);
    return {
      modelReferences: b.rdbBlock.modelReferenceList.filter((m) => m.modelIdNum !== 0).length,
      unknownObjects: b.rdbBlock.unknownObjectList.length,
      objectRoots: b.rdbBlock.objectRootList.length,
      objects: objects.length,
      models: objects.filter((o) => o.type === 1).length,
      lights: objects.filter((o) => o.type === 2).length,
      flats: objects.filter((o) => o.type === 3).length,
    };
  }
  return { rdiBytes: b.rdiBlock.data.length };
}

export default function (arena2) {
  const f = new BlocksFile();
  if (!f.load(readArena2(arena2, 'BLOCKS.BSA'))) throw new Error('BLOCKS.BSA did not load');
  const blocks = [];
  for (let i = 0; i < f.count; i++) {
    const name = f.getBlockName(i);
    const b = f.readClassicBlock(i);
    const row = { name, type: f.getBlockType(i), rdbType: f.getRdbType(name), index: f.getBlockIndex(name), ok: !!b };
    if (b) Object.assign(row, { counts: counts(b), hash: canonHash(b) });
    blocks.push(row);
  }
  // Names that do not resolve as they stand: the alternate-name search answers them (or '').
  const odd = ['TVRNAL99.RMB', 'GENRAA01.RMB', 'RESIZZ07.RMB', 'NOPE.RMB', 'W0000020.RDB', ''];
  const checkName = Object.fromEntries(odd.map((n) => [n, f.checkName(n)]));
  return { count: f.count, blocks, checkName };
}
