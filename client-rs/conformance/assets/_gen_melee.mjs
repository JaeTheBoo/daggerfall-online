// Writes crates/dfo-mobiles/src/melee.json from src/characters/bodyMotion/melee.js MELEE:
// `node conformance/assets/_gen_melee.mjs > crates/dfo-mobiles/src/melee.json`.
// Not a conformance part (the leading _ keeps run-all from running it); conformance/assets/melee.mjs checks it.
import { MELEE } from '../../../src/characters/bodyMotion/melee.js';

process.stdout.write(JSON.stringify(MELEE) + '\n');
