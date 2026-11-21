// Writes crates/dfo-mobiles/src/anims.json from src/characters/anims.js's clip tables:
// `node conformance/assets/_gen_anims.mjs > crates/dfo-mobiles/src/anims.json`.
// Not a conformance part (the leading _ keeps run-all from running it); conformance/assets/anims.mjs checks it.
import * as A from '../../../src/characters/anims.js';

const GROUPS = ['REACTIONS', 'ATTACKS_FP', 'ATTACKS_RANGED', 'ATTACKS_2H', 'ATTACKS_1H'];
const clip = (c) => ({ dur: c.dur, tracks: Object.entries(c.tracks).map(([p, keys]) => [p, keys]) });
const out = {};
for (const g of GROUPS) out[g] = Object.entries(A[g]).map(([n, c]) => [n, clip(c)]);
process.stdout.write(JSON.stringify(out) + '\n');
