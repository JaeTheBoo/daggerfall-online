// The fauna past the Bay (systems/tamrielFauna.js) against the Rust port. It also writes the rosters, the stand-ins
// and the levels as the game loads them to crates/dfo-rulesc/src/systems/tamriel_fauna.json, the table the Rust reads.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import * as F from '../../../src/systems/tamrielFauna.js';
import { BIOMES } from '../../../src/world/tamriel/tamrielBiomes.js';
import { rulescCases } from './cases.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const { add, write } = rulescCases();

const standin = {};
for (let id = 256; id < 512; id++) {
  const r = F.faunaRoster([[id, 'C']], false);
  standin[id] = r.length ? r[0][0] : null;
}
const levels = {};
const aquatic = [];
for (let id = 0; id < 512; id++) {
  const l = [F.faunaLevelIn(id, false, false), F.faunaLevelIn(id, true, false), F.faunaLevelIn(id, true, true)];
  if (l.some((x) => x != null)) levels[id] = l;
  if (F.isAquatic(id)) aquatic.push(id);
}
const data = {
  biomes: BIOMES.map((b) => [b.key, b.province]),
  rosters: F.ROSTERS,
  town: F.TOWN_ROSTERS,
  standin,
  levels,
  aquatic,
};
writeFileSync(join(here, '../../crates/dfo-rulesc/src/systems/tamriel_fauna.json'), JSON.stringify(data));

for (const id of [0, 5, 42, 128, 140, 256, 260, 275, 290, 300, 400, -1]) {
  add('faunaLevelIn', [id, false, false], F.faunaLevelIn(id, false, false));
  add('faunaLevelIn', [id, true, false], F.faunaLevelIn(id, true, false));
  add('faunaLevelIn', [id, true, true], F.faunaLevelIn(id, true, true));
  add('isAquatic', [id], F.isAquatic(id));
  add('isDexId', [id], F.isDexId(id));
}
const someEntries = [
  [[0, 'C'], [256, 'U'], [257, 'C', 22], [258, 'R', null], [131, 'U'], [5, 'V']],
  [[256, 'U'], [256, 'C'], [260, 'C']],
  [],
];
for (const e of someEntries) for (const dex of [false, true]) add('faunaRoster', [e, dex], F.faunaRoster(e, dex));
for (const [key, r] of Object.entries(F.ROSTERS))
  for (const k of ['day', 'night']) for (const dex of [false, true]) add('faunaRosterOf', [key, k, dex], F.faunaRoster(r[k], dex));
const tables = [
  [[0, 'C'], [3, 'U'], [20, 'R'], [131, 'U'], [12, 'V']],
  [[0, 'C']],
  [[131, 'C']],
  [],
  [[0, 'V'], [1, 'V'], [2, 'V']],
  [[30, 'C'], [31, 'U'], [10, 'C'], [11, 'C'], [6, 'U'], [140, 'R']],
];
for (const e of tables) for (const salt of ['a', 'skyrimTundra/1', 'x/2']) {
  add('faunaTable', [e, salt, 0, 6, 2], [...F.faunaTable(e, salt)]);
  add('faunaTable', [e, salt, 1, 4, 1], [...F.faunaTable(e, salt, (id) => F.faunaLevelIn(id, true, true), { windowSlots: 4, windowMax: 1 })]);
}
for (let i = 95; i < 100 + 3 * BIOMES.length + 3; i++)
  for (const [dex, mudex] of [[false, false], [true, false], [true, true]]) {
    const t = F.biomeTable(i, dex, mudex);
    add('biomeTable', [i, dex, mudex], t ? [...t] : null);
  }
for (const b of BIOMES) add('biomeBand', [b.key], [...F.BIOME_BANDS.get(b.key)]);
add('biomeBand', ['nowhere'], F.BIOME_BANDS.get('nowhere') ?? null);
console.log('b_tamriel_fauna', write('b_tamriel_fauna.json'));
