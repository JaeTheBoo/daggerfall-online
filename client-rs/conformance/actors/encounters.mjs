// src/characters/encounterTables.js and encounterTableDoor.js: the tables, and the door with a scripted mod
// selector (local tables for even indices, two choices on the road for indices under 10). tests/encounters.rs
// stands the same selector.
import { ENCOUNTER_TABLES } from '../../../src/characters/encounterTables.js';
import * as D from '../../../src/characters/encounterTableDoor.js';
import { part, rng } from './enc.mjs';

const P = part('encounters');
const R = rng(141);
P.put('tables', [], ENCOUNTER_TABLES);
const ask = (label) => {
  for (let index = 0; index < 48; index++) for (const place of [null, { local: true }, { dungeon: true }, {}]) {
    const roll = R();
    let r;
    try { r = D.encounterTable(index, place, () => roll); } catch { r = 'throws'; }
    let bare;
    try { bare = D.encounterTable(index, place); } catch { bare = 'throws'; }
    P.put(label, [index, place, roll], { r, bare, choices: D.encounterTableChoices(index), gen: D.encounterTableGeneration() });
  }
};
ask('plain');
D.registerEncounterTableSelector({
  table: (i) => (i % 2 === 0 ? [i, i + 1, 128] : null),
  choices: (i) => (i < 10 ? [[i], [i, 7]] : null),
});
ask('modded');
console.log(`actors/encounters: ${P.done()} cases`);
