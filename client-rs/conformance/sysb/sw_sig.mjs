// The signature spells' records (crates/dfo-sysb/src/sw/signature_spells.rs): signatureSpells.js. The records are
// the spell maker's own build, so this part also writes them as the crate's data (data/signature-spells.json).
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import * as sig from '../../../src/systems/signatureSpells.js';
import { PATHS } from '../../../src/systems/arcanePaths.js';
import { sysbCases } from './cases.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const records = PATHS.map((p) => [p.id, sig.signatureSpell(p.id)]);
writeFileSync(join(here, '../../crates/dfo-sysb/data/signature-spells.json'), JSON.stringify(records));

const c = sysbCases();
for (const id of [...PATHS.map((p) => p.id), 'nope', '']) c.add('signatureSpell', [id], sig.signatureSpell(id));
console.log(`sysb sw_sig: ${c.write('sw_sig.json')} cases`);
