// src/characters/dwarvenDragon.js's row and frames, for tests/dragon.rs.
import * as D from '../../../src/characters/dwarvenDragon.js';
import { part } from './enc.mjs';

const P = part('dragon');
P.put('row', [], { row: D.DWARVEN_DRAGON_ROW, frames: D.DWARVEN_DRAGON_FRAMES, id: D.DWARVEN_DRAGON_ID, archive: D.DWARVEN_DRAGON_ARCHIVE, name: D.DWARVEN_DRAGON_NAME });
console.log(`actors/dragon: ${P.done()} cases`);
