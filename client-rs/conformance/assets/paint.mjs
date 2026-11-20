// PAINT.DAT through src/formats/paintFile.js: every 40-byte record and the first index past the end.
import { PaintFile } from '../../../src/formats/paintFile.js';
import { fnv, readArena2 } from './_util.mjs';

export default function (arena2) {
  const f = new PaintFile(readArena2(arena2, 'PAINT.DAT'));
  const records = [];
  for (let i = 0; f.read(i); i++) records.push(fnv(f.read(i)));
  return { length: f.data.length, records, pastEnd: f.read(records.length), negative: f.read(-1) };
}
