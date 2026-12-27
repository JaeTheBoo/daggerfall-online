// The Imperial City's causeway raised in the lore land (world/tamriel/loreCauseway.js). Past the city's span the
// heightmap draws a channel, an islet and Lake Rumare's west arm, so the city's isle had no way out by land. The
// causeway carries Talos Bridge's line on west to the lake's west shore, two cells wide, and moves no other cell.
import test from 'node:test';
import assert from 'node:assert/strict';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../../src/world/tamriel/loreLand.js';
import { carveLoreNiben } from '../../src/world/tamriel/loreNiben.js';
import { LORE_CAUSEWAY, LORE_CAUSEWAY_HALF, LORE_CAUSEWAY_BYTE, raiseLoreCauseway } from '../../src/world/tamriel/loreCauseway.js';
import { raiseLoreIsles } from '../../src/world/tamriel/loreIsles.js';
import { loreCells, loreTraceAlone } from '../../src/world/tamriel/loreTrace.js';
import { installLoreWorld, NO_ARENA2 } from '../loreWorld.mjs';

const { width: W, height: H, cellsPerUnit: C } = LORE_LAND;
const cellOf = (u, v) => Math.floor(v * C) * W + Math.floor(u * C);
const [CITY_END, SHORE_END] = LORE_CAUSEWAY;
/** The lore land's cells but the causeway: decoded, the Niben carved, the isles raised (far from the causeway). */
const unraised = () => raiseLoreIsles(carveLoreNiben(decodeLoreCells(LORE_LAND), LORE_LAND), LORE_LAND);

/** The land cells (height above 0) 4-connected to the point `from`, in map squares. @param {Uint8Array} cells @param {readonly number[]} from */
function landFrom(cells, from) {
  const seen = new Uint8Array(W * H), start = cellOf(from[0], from[1]), stack = [start];
  assert.ok(cells[start] > 0, 'the flood starts on land');
  seen[start] = 1;
  while (stack.length) {
    const i = stack.pop(), x = i % W, y = (i - x) / W;
    for (const j of [x > 0 ? i - 1 : -1, x < W - 1 ? i + 1 : -1, y > 0 ? i - W : -1, y < H - 1 ? i + W : -1])
      if (j >= 0 && !seen[j] && cells[j] > 0) { seen[j] = 1; stack.push(j); }
  }
  return seen;
}

test('lore causeway: the heightmap leaves the city\'s end cut off from the west shore, and the causeway joins them', () => {
  const before = unraised(), after = loreCells(LORE_LAND), shore = cellOf(SHORE_END[0], SHORE_END[1]);
  assert.ok(before[shore] > 0, 'the west end stands on the shore');
  assert.equal(landFrom(before, CITY_END)[shore], 0, 'cut off without the causeway');
  assert.equal(landFrom(after, CITY_END)[shore], 1, 'joined over it');
});

test('lore causeway: two cells wide along a due-west course, each raised cell water before and the shore\'s byte after, nothing else moved', () => {
  assert.equal(CITY_END[1], SHORE_END[1], 'due west');
  assert.ok(SHORE_END[0] < CITY_END[0]);
  const before = unraised(), after = loreCells(LORE_LAND);
  const row = CITY_END[1] * C, west = SHORE_END[0] * C, east = CITY_END[0] * C;
  // the shore's byte: the lowest the heightmap gives any land
  let shore = 255;
  for (const v of before) if (v > 0 && v < shore) shore = v;
  assert.equal(LORE_CAUSEWAY_BYTE, shore, 'the shore\'s byte');
  let raised = 0;
  for (let i = 0; i < before.length; i++) {
    if (before[i] === after[i]) continue;
    raised++;
    const x = (i % W) + 0.5, y = Math.floor(i / W) + 0.5;
    const along = Math.max(west - x, 0, x - east), off = Math.hypot(along, y - row);
    assert.ok(off <= LORE_CAUSEWAY_HALF, `cell ${x},${y} raised ${off} cells off the course`);
    assert.deepEqual([before[i], after[i]], [0, shore], `cell ${x},${y}`);
  }
  assert.equal(raised, 30, 'the cells raised: two rows over the west arm and the channel');
  // every cell along the course's middle is land, so the way over it has no gap
  for (let t = 0; t <= 1; t += 0.02) assert.ok(after[cellOf(SHORE_END[0] + t * (CITY_END[0] - SHORE_END[0]), row / C)] > 0, `${t}`);
});

test('lore causeway: land keeps its own height, and a grid the course misses is untouched', () => {
  const grid = { width: 4 * C, height: 4 * C, cellsPerUnit: C };
  const small = new Uint8Array(grid.width * grid.height).fill(0);
  assert.deepEqual(raiseLoreCauseway(small, grid), new Uint8Array(grid.width * grid.height), 'past the course, no cell moves');
  const before = unraised(), after = loreCells(LORE_LAND);
  let kept = 0;
  for (let x = Math.floor(SHORE_END[0] * C); x <= Math.floor(CITY_END[0] * C); x++) {
    const i = Math.floor(CITY_END[1] * C) * W + x;
    if (before[i] > 0) { kept++; assert.equal(after[i], before[i], `cell ${x} kept its height`); }
  }
  assert.ok(kept > 0, 'the course crosses land on its way');
});

test('lore causeway: the trace without the Bay labels it as the city\'s own province', () => {
  const alone = loreTraceAlone(LORE_LAND), city = alone.labels[cellOf(CITY_END[0], CITY_END[1])];
  assert.ok(city > 0);
  for (let t = 0; t <= 1; t += 0.05) {
    const u = SHORE_END[0] + t * (CITY_END[0] - SHORE_END[0]);
    assert.equal(alone.labels[cellOf(u, CITY_END[1])], city, `${u.toFixed(2)}`);
  }
});

// ── WITH ARENA2: the ground the host reads ─────────────────────
test('lore causeway on the ground the host reads: on the city\'s centre row, from inside its span to the west shore, land all the way', { skip: NO_ARENA2 }, async () => {
  const { setTamrielTrace } = await import('../../src/world/tamriel/tamrielLand.js');
  const { setTamrielFit, bayToPicture, pictureToBay } = await import('../../src/world/tamriel/tamrielFrame.js');
  const { groundWoods } = await import('../../src/world/tamriel/tamrielGround.js');
  const { WATER_BYTE } = await import('../../src/world/roadsProducer.js');
  const { capitalCentrePixel } = await import('../../src/world/tamrielCapitals.js');
  const { IMPERIAL_SPAN } = await import('../../src/world/imperialCity.js');
  const { woods } = await installLoreWorld();
  try {
    const ground = groundWoods(woods), city = capitalCentrePixel(0);
    assert.ok(Math.abs(bayToPicture(city.px + 0.5, city.py + 0.5)[1] - CITY_END[1]) < 1e-3, 'the city\'s centre row');
    const east = Math.floor(pictureToBay(CITY_END[0], CITY_END[1])[0]), west = Math.floor(pictureToBay(SHORE_END[0], SHORE_END[1])[0]);
    assert.ok(east >= city.px - (IMPERIAL_SPAN - 1) / 2 && east < city.px, 'its east end inside the span');
    for (let x = west; x <= city.px; x++) assert.ok(ground.getHeightMapValue(x, city.py) > WATER_BYTE, `${x},${city.py} is land`);
  } finally {
    setTamrielTrace(null);
    setTamrielFit(null);
  }
});
