// Writes src/basics.json: the sprite fields of every vanilla EnemyBasics row (src/characters/enemy/enemyBasics.js),
// which is DFU's table, not game data. Run from client-rs: node crates/dfo-mobiles/gen-basics.mjs
// conformance/assets/mobiles.mjs records the same rows, and the Rust test fails when this file drifts from the JS.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { spriteBasics } from '../../conformance/assets/mobiles.mjs';

writeFileSync(fileURLToPath(new URL('src/basics.json', import.meta.url)), JSON.stringify(spriteBasics(), null, 1) + '\n');
