// Every CLASS##.CFG through src/formats/classFile.js: the whole career record.
import { ClassFile } from '../../../src/formats/classFile.js';
import { readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

export default function (arena2) {
  const out = {};
  for (const name of names(arena2, /^CLASS\d\d\.CFG$/i)) {
    const f = new ClassFile();
    f.load(readArena2(arena2, name));
    out[name] = f.career;
  }
  return out;
}
