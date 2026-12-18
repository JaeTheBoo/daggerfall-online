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
  Imperial: { Anvil: [125.73, 140.1], Skingrad: [158.16, 131.55], Bruma: [165.61, 103.91], 'Imperial City': [174.66, 117.32], Bravil: [179.95, 143.79] },
  Hammerfell: { Rihad: [121.72, 130.11], Elinhir: [137.33, 94.86] },
  Skyrim: { Whiterun: [167.63, 87.26], Riften: [186.44, 97.91], Windhelm: [177.65, 78.42], Markarth: [143.81, 77.47] },
  HighRock: { Northpoint: [105.92, 67.67], Evermor: [119.55, 78.23] },
  Morrowind: { Vivec: [216.18, 107.19], Balmora: [214.31, 97.31], Necrom: [248.18, 106.18], Narsis: [223.1, 134.71], Tear: [241.7, 143.56] },
  BlackMarsh: { Stormhold: [214.16, 151.95], Thorn: [233.08, 149.32], Gideon: [197.87, 178.03], Helstrom: [214.17, 182.01], Archon: [230.98, 183.79] },
  Elsweyr: { Dune: [160.92, 145.43], Rimmen: [174.78, 149.87] },
  Valenwood: { Silvenar: [144.81, 156.53], Woodhearth: [116.54, 175.19], 'Elden Root': [142.02, 177.41] },
  Sumurset: { Alinor: [65.57, 183.66], Shimmerene: [77.1, 186.1] },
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
