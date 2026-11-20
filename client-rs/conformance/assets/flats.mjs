// FLATS.CFG as src/formats/flatsFile.js reads it: the count and, per flat in the reader's order, its archive, record
// and an FNV-1a hash of its canonical JSON (the caption is game text, so only its hash is kept).
import { FlatsFile, flatGender, flatCensored } from '../../../src/formats/flatsFile.js';
import { readArena2 } from './_util.mjs';
import { canonHash } from './_canon.mjs';

export default function (arena2) {
  const f = new FlatsFile().load(readArena2(arena2, 'FLATS.CFG'));
  const flats = [...f.flats.values()].map((flat) => ({
    archive: flat.archive,
    record: flat.record,
    hash: canonHash(flat),
    gender: flatGender(flat.gender),
    censored: flatCensored(flat.gender),
  }));
  return { count: f.count, flats };
}
