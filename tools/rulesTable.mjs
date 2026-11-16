// THE RULES TABLE: three classic rules files as a code table - SPELLS.STD's spells, MAGIC.DEF's magic items and
// CLASSES.DAT's class-question weights - read through the game's own readers. Rules: names and the numbers the
// game's logic runs on (effects, durations, chances, magnitudes, enchantments, weights): Daggerfall's own values,
// kept in code so the game needs no rules file.
//
//   ARENA2_PATH=... node tools/rulesTable.mjs            prints the module
//   ARENA2_PATH=... node tools/rulesTable.mjs --write    writes src/systems/rules/rulesTable.js
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { readSpellsStd } from '../src/formats/spellsStd.js';
import { readMagicDef } from '../src/formats/magicDef.js';
import { transform } from './format.mjs';

const MODULE = 'src/systems/rules/rulesTable.js';

/** The three files' records: `spells` and `magicItems` as their readers give them, `classes` CLASSES.DAT's bytes. */
export function measureRulesTable(arena2) {
  const bytes = (name) => new Uint8Array(readFileSync(join(arena2, name)));
  return {
    spells: readSpellsStd(bytes('SPELLS.STD')),
    magicItems: readMagicDef(bytes('MAGIC.DEF')),
    classes: [...bytes('CLASSES.DAT')],
  };
}

/** The module's text, its table replaced by `table`'s. */
export function rulesTableModule(source, table) {
  const at = /(export const RULES_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no RULES_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table)}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = transform(rulesTableModule(readFileSync(MODULE, 'utf8'), measureRulesTable(arena2)), MODULE);
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}
