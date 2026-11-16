// THE CAREER TABLE: every creature's and class's career the freeware holds - MONSTER.BSA's ENEMY{nnn}.CFG and the
// CLASS{nn}.CFG files - read through the game's own ClassFile reader into a code table. Careers are rules: a name and
// the numbers the game's logic runs on (attributes, skills, hit points, flags), no prose: Daggerfall's own values,
// kept in code so the game needs no career file.
//
//   ARENA2_PATH=... node tools/careerTable.mjs            prints the module
//   ARENA2_PATH=... node tools/careerTable.mjs --write    writes src/characters/enemy/careerTable.js
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { BsaFile } from '../src/formats/bsaFile.js';
import { ClassFile } from '../src/formats/classFile.js';
import { transform } from './format.mjs';

const MODULE = 'src/characters/enemy/careerTable.js';

/** A record's career, its fields in the reader's order. */
function careerOf(bytes) {
  const file = new ClassFile();
  file.load(bytes);
  return file.career;
}

/** Every career, by kind and index: `monsters` from ENEMY{nnn}.CFG, `classes` from CLASS{nn}.CFG. */
export function measureCareerTable(arena2) {
  const monsters = {};
  const bsa = new BsaFile(new Uint8Array(readFileSync(join(arena2, 'MONSTER.BSA'))));
  for (let index = 0; index < bsa.count; index++) {
    const match = /^ENEMY(\d{3})\.CFG$/.exec(bsa.getRecordName(index));
    if (match) monsters[Number(match[1])] = careerOf(bsa.getRecordBytes(index));
  }
  const classes = {};
  for (let index = 0; index < 100; index++) {
    const name = join(arena2, `CLASS${String(index).padStart(2, '0')}.CFG`);
    if (existsSync(name)) classes[index] = careerOf(new Uint8Array(readFileSync(name)));
  }
  return { monsters, classes };
}

/** The module's text, its table replaced by `table`'s. */
export function careerTableModule(source, table) {
  const at = /(export const CAREER_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no CAREER_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table)}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = transform(careerTableModule(readFileSync(MODULE, 'utf8'), measureCareerTable(arena2)), MODULE);
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}
