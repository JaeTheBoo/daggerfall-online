// The lore land's provinces (src/world/tamriel/loreBorders.js): authored border lines, seed floods between them, and
// islands joined to the province nearest them by sea. The cities are the codex map's, read off it in map squares.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../../src/world/tamriel/loreLand.js';
import { BORDER_LINES, borderMask, loreProvinces, PROVINCE_IDS } from '../../src/world/tamriel/loreBorders.js';

const { width, height, cellsPerUnit } = LORE_LAND;
const cells = decodeLoreCells(LORE_LAND);
const provinces = loreProvinces(cells, width, height, cellsPerUnit);
/** @param {number[]} point a [u, v] point in map squares */
const cellAt = ([u, v]) => Math.floor(v * cellsPerUnit) * width + Math.floor(u * cellsPerUnit);

/** Cities well inside their provinces and off the coast, outside the Bay, where the Bay's own data rules. */
const CITIES = Object.freeze({
  Imperial: { Anvil: [125, 142], Skingrad: [149.6, 139.4], Bruma: [163.6, 104.4], 'Imperial City': [171.6, 121.6], Bravil: [175.6, 148] },
  Hammerfell: { Rihad: [121.6, 131], Elinhir: [137, 94.4] },
  Skyrim: { Whiterun: [169, 81], Riften: [187.4, 95.1], Windhelm: [180.75, 68.5], Markarth: [143.6, 72] },
  HighRock: { Northpoint: [104, 61], Evermor: [119.5, 78] },
  Morrowind: { Vivec: [217, 106], Balmora: [207, 96], Necrom: [244, 103.6], Narsis: [220, 132], Tear: [240, 142] },
  BlackMarsh: { Stormhold: [207, 149], Thorn: [230, 148], Gideon: [191, 173], Helstrom: [207, 178], Archon: [224, 181] },
  Elsweyr: { Dune: [153, 154], Rimmen: [168, 155] },
  Valenwood: { Silvenar: [140, 163], Woodhearth: [115, 179], 'Elden Root': [136, 180] },
  Sumurset: { Alinor: [68, 188], Shimmerene: [86, 180] },
});

test('lore borders: a line ends at sea or on another line, so no flood leaks round its end', () => {
  const same = (a, b) => a[0] === b[0] && a[1] === b[1];
  for (const line of BORDER_LINES)
    for (const end of [line.points[0], line.points[line.points.length - 1]]) {
      const joined = BORDER_LINES.some((other) => other !== line && other.points.some((point) => same(point, end)));
      if (!joined) assert.equal(cells[cellAt(end)], 0, `${line.between.join('|')} ends on land at ${end}`);
    }
});

test('lore borders: every province holds land, and its cities stand in it', () => {
  const land = new Array(11).fill(0);
  for (let index = 0; index < cells.length; index++) if (cells[index]) land[provinces[index]]++;
  for (const [name, id] of Object.entries(PROVINCE_IDS)) assert.ok(land[id] > 20_000, `${name} holds ${land[id]} cells`);
  for (const [province, cities] of Object.entries(CITIES))
    for (const [city, point] of Object.entries(cities)) {
      assert.ok(cells[cellAt(point)], `${city} at ${point} stands on land`);
      assert.equal(provinces[cellAt(point)], PROVINCE_IDS[/** @type {keyof typeof PROVINCE_IDS} */ (province)], `${city} is ${province}'s`);
    }
});

test('lore borders: Solstheim is Skyrim\'s, near isles join their coast, far isles have no province', () => {
  assert.equal(provinces[cellAt([201, 49])], PROVINCE_IDS.Skyrim, 'Solstheim');
  assert.equal(provinces[cellAt([185.8, 23.9])], PROVINCE_IDS.Skyrim, 'the isle north of Solstheim, by way of it');
  assert.equal(provinces[cellAt([93.4, 140.3])], PROVINCE_IDS.Hammerfell, "Stros M'Kai");
  assert.equal(provinces[cellAt([98.8, 235.6])], 0, 'Pyandonea');
  assert.equal(provinces[cellAt([24, 95.5])], 0, 'the far western isles');
});

test('lore borders: sea is no province, and no island is split between two', () => {
  const lines = borderMask(width, height, cellsPerUnit);
  const seen = new Uint8Array(cells.length);
  const stack = new Int32Array(cells.length);
  for (let start = 0; start < cells.length; start++) {
    if (!cells[start]) {
      assert.equal(provinces[start], 0, `sea cell ${start} has no province`);
      continue;
    }
    if (seen[start]) continue;
    // one land piece: the mainland has lines and many provinces; an island has neither
    const labels = new Set();
    let crossed = false;
    let top = 0;
    stack[top++] = start;
    seen[start] = 1;
    while (top) {
      const index = stack[--top];
      labels.add(provinces[index]);
      crossed ||= lines[index] === 1;
      const column = index % width;
      for (const next of [index - 1, index + 1, index - width, index + width]) {
        if (next < 0 || next >= cells.length || Math.abs((next % width) - column) > 1 || !cells[next] || seen[next]) continue;
        seen[next] = 1;
        stack[top++] = next;
      }
    }
    if (!crossed) assert.equal(labels.size, 1, `the land piece at cell ${start} holds provinces ${[...labels]}`);
  }
});
