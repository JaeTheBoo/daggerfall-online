// Writes crates/dfo-mobiles/src/rig/palettes.json from src/characters/palettes.js PALETTES:
// `node conformance/assets/_gen_palettes.mjs > crates/dfo-mobiles/src/rig/palettes.json`.
// Not a conformance part (the leading _ keeps run-all from running it); conformance/assets/rig.mjs checks it.
import { PALETTES } from '../../../src/characters/palettes.js';

process.stdout.write(JSON.stringify(PALETTES) + '\n');
