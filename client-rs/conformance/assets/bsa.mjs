// BSA directories of every *.BSA in ARENA2: name, id, size, position of each record and a hash of its bytes.
import { readdirSync } from 'node:fs';
import { BsaFile } from '../../../src/formats/bsaFile.js';
import { fnv, readArena2 } from './_util.mjs';

export default function (arena2) {
  const out = {};
  for (const name of readdirSync(arena2).filter((n) => /\.BSA$/i.test(n)).sort()) {
    const f = new BsaFile(readArena2(arena2, name));
    const entries = [];
    for (let i = 0; i < f.count; i++) {
      entries.push({ name: f.getRecordName(i), size: f.getRecordLength(i), position: f.getRecordPosition(i), hash: fnv(f.getRecordView(i)) });
    }
    out[name.toUpperCase()] = { directoryType: f.directoryType, directoryStart: f.directoryStart, entries };
  }
  return out;
}
