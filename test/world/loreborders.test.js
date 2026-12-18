// The lore land's provinces (src/world/tamriel/loreBorders.js): authored border lines, seed floods between them, and
// islands joined to the province nearest them by sea. The cities are the codex map's, read off it in map squares and
// carried through the bend onto ESO's coasts.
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
  Imperial: { Anvil: [125.23, 140.25], Skingrad: [158.14, 131.68], Bruma: [166.47, 101.32], 'Imperial City': [174.88, 116.55], Bravil: [179.79, 144.16] },
  Hammerfell: { Rihad: [121.37, 130.3], Elinhir: [137.5, 93.52] },
  Skyrim: { Whiterun: [169.87, 82.7], Riften: [186.98, 95.12], Windhelm: [180.94, 77.19], Markarth: [144.35, 74.22] },
  HighRock: { Northpoint: [106.01, 67.04], Evermor: [119.56, 78.16] },
  Morrowind: { Vivec: [216.33, 106.97], Balmora: [214.39, 97.01], Necrom: [248.37, 106.24], Narsis: [223.66, 134.92], Tear: [242.05, 143.83] },
  BlackMarsh: { Stormhold: [214.49, 152.26], Thorn: [233.45, 149.61], Gideon: [197.35, 178.42], Helstrom: [213.86, 182.47], Archon: [231.03, 184.21] },
  Elsweyr: { Dune: [160.64, 145.85], Rimmen: [174.56, 150.34] },
  Valenwood: { Silvenar: [144.26, 156.44], Woodhearth: [116.11, 175.33], 'Elden Root': [141.36, 177.73] },
  Sumurset: { Alinor: [65.46, 183.67], Shimmerene: [77.2, 186.21] },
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

test("lore borders: Solstheim is Skyrim's, near isles join their coast, and the isles ESO's map lacks are sea", () => {
  assert.equal(provinces[cellAt([191.8, 67.1])], PROVINCE_IDS.Skyrim, 'Solstheim');
  assert.equal(provinces[cellAt([214.1, 72.2])], PROVINCE_IDS.Morrowind, "the isle off Vvardenfell's north coast");
  assert.equal(provinces[cellAt([78, 143.5])], PROVINCE_IDS.Hammerfell, "Stros M'Kai");
  assert.equal(cells[cellAt([98.8, 235.6])], 0, 'Pyandonea');
  assert.equal(cells[cellAt([24, 95.5])], 0, 'the far western isles');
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
