// The authored continent's rings (src/world/tamriel/loreRingsData.js) are the bake's output over the lore land, so
// the shipped shape and the land under it cannot drift apart.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { bakeLoreRings, ringsModule, cleanLabels, pieces, NAMED_ISLANDS, MIN_PIECE } from '../../tools/loreTamriel/bakeLoreRings.mjs';
import { LORE_RINGS } from '../../src/world/tamriel/loreRingsData.js';

const baked = bakeLoreRings();

test('lore rings: the shipped data is the bake of the shipped lore land, to the byte', () => {
  const text = readFileSync(new URL('../../src/world/tamriel/loreRingsData.js', import.meta.url), 'utf8');
  assert.equal(text, ringsModule(baked), 're-run node tools/loreTamriel/bakeLoreRings.mjs');
});

test('lore rings: every name a ring, the coast, an island or a border uses is a vertex; the named islands are there', () => {
  const { vertices, coast, islands, borders, rings } = LORE_RINGS;
  const all = [coast, ...Object.values(islands), ...Object.values(borders).map((b) => b.run), ...Object.values(rings).flat()];
  for (const list of all) for (const n of list) assert.ok(vertices[n], `${n} is a vertex`);
  for (const { name } of NAMED_ISLANDS) assert.ok(islands[name]?.length >= 4, `${name} is an island`);
  assert.deepEqual(Object.keys(rings).sort(), ['BlackMarsh', 'Elsweyr', 'Hammerfell', 'HighRock', 'Imperial', 'Morrowind', 'Skyrim', 'Sumurset', 'Valenwood']);
  for (const [key, rs] of Object.entries(rings)) for (const r of rs) assert.ok(r.length >= 4 && new Set(r).size === r.length, `${key}: a ring of four or more, no vertex twice`);
});

test('lore rings: the cleaning leaves every piece of land whole and at least MIN_PIECE squares (mutant: a lone square kept)', () => {
  const width = 12, height = 8;
  const labels = new Uint8Array(width * height);
  for (let y = 2; y < 6; y++) for (let x = 2; x < 8; x++) labels[y * width + x] = 1;
  labels[1 * width + 10] = 2;
  labels[4 * width + 4] = 0;
  const clean = labels.slice();
  cleanLabels(clean, width, height);
  assert.equal(clean[1 * width + 10], 0, 'a single square of land goes to the sea');
  assert.equal(clean[4 * width + 4], 1, 'a lake of one square is filled');
  const { sizes, ids } = pieces(clean, width, height);
  for (let n = 0; n < sizes.length; n++) if (ids[n] > 0) assert.ok(sizes[n] >= MIN_PIECE, `a piece of ${sizes[n]} squares`);
});
