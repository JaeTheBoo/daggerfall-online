// BIO.DAT, RUMOR.DAT and every BIOG##T#.TXT through src/formats/bioFile.js, rumorFile.js and biogFile.js.
import { BioFile } from '../../../src/formats/bioFile.js';
import { parseBiog } from '../../../src/formats/biogFile.js';
import { RumorFile } from '../../../src/formats/rumorFile.js';
import { fnv, readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

const latin1 = (b) => Array.from(b, (c) => String.fromCharCode(c)).join('');

export default function (arena2) {
  const bio = new BioFile();
  bio.load(readArena2(arena2, 'BIO.DAT'));
  const biog = {};
  for (const name of names(arena2, /^BIOG\d\dT\d\.TXT$/i)) {
    biog[name] = parseBiog(latin1(readArena2(arena2, name)), Number(name.slice(4, 6)));
  }
  let rumors;
  try {
    rumors = new RumorFile().load(readArena2(arena2, 'RUMOR.DAT')).rumors.map((r) => ({ ...r, rumorText: fnv(r.rumorText) }));
  } catch {
    rumors = { error: true };
  }
  return { bio: bio.lines, biog, rumors };
}
