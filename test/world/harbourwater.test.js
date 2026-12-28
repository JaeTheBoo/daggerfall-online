// Harbour water (src/world/tamriel/tamrielLand.js pictureHarbours, harbourWaterAt): the trace's water a ship reaches from
// the open sea through channels two fine cells wide. A port stands beside it (world/arenaPlaces.js harbourSea), a shore
// capital's harbour faces it (world/tamrielCapitals.js), and a lane leaves an inlet by a bent way (scenes/naval/
// worldLanes.js moorPath). The water is found over runs of cells
// (src/world/tamriel/traceWater.js) and held here to its rules a cell at a time.
import '../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { pictureHarbours, harbourWaterAt, pictureLakes, setTamrielTrace, tamrielTrace, landLaw } from '../../src/world/tamriel/tamrielLand.js';
import { harbourWaterCells, openSeaCells } from '../../src/world/tamriel/traceWater.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { moorPath, MOOR_PATH_PX } from '../../src/scenes/naval/worldLanes.js';
import { SEA_RING } from '../../src/net/fortLaw.js';
import { NO_ARENA2, installLoreWorld } from '../loreWorld.mjs';

const SCALE = 8;

/**
 * A fine trace of `w` x `h` squares: land everywhere but the water cells `water` names.
 * @param {number} w @param {number} h @param {(column: number, row: number) => boolean} water
 */
function fineTrace(w, h, water) {
  const columns = w * SCALE;
  const labels = new Uint8Array(columns * h * SCALE);
  for (let row = 0; row < h * SCALE; row++)
    for (let column = 0; column < columns; column++) labels[row * columns + column] = water(column, row) ? 0 : 1;
  return { w, h, land: new Uint8Array(w * h).fill(1), province: new Uint8Array(w * h), cellsPerUnit: SCALE, labels };
}

/** The four ways on from a cell, and the four corners. */
const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const CORNERS = [[1, 1], [1, -1], [-1, 1], [-1, -1]];
const isOnGrid = (column, row, columns, rows) => column >= 0 && row >= 0 && column < columns && row < rows;

/**
 * The cells a grid's border reaches, a cell at a time.
 * @param {number} columns @param {number} rows @param {(column: number, row: number) => boolean} isOpen
 * @param {number[][]} ways the steps on from a cell
 */
function reachedByRule(columns, rows, isOpen, ways) {
  const mask = new Uint8Array(columns * rows);
  const waiting = [];
  const reach = (column, row) => {
    if (!isOnGrid(column, row, columns, rows) || mask[row * columns + column] || !isOpen(column, row)) return;
    mask[row * columns + column] = 1;
    waiting.push([column, row]);
  };
  for (let row = 0; row < rows; row++)
    for (let column = 0; column < columns; column++) if (row === 0 || column === 0 || row === rows - 1 || column === columns - 1) reach(column, row);
  while (waiting.length) {
    const [column, row] = waiting.pop();
    for (const [dx, dy] of ways) reach(column + dx, row + dy);
  }
  return mask;
}

/**
 * Harbour water, a cell at a time: a cell has room in an all-water two-by-two block, the border's roomy cells reach on
 * through roomy cells four ways round, and the water touching what they reach is a harbour's too.
 * @param {Uint8Array} labels @param {number} columns @param {number} rows
 */
function harbourWaterByRule(labels, columns, rows) {
  const isWater = (column, row) => !isOnGrid(column, row, columns, rows) || labels[row * columns + column] === 0;
  const isBlock = (column, row) => isWater(column, row) && isWater(column + 1, row) && isWater(column, row + 1) && isWater(column + 1, row + 1);
  const hasRoom = (column, row) => isBlock(column, row) || isBlock(column - 1, row) || isBlock(column, row - 1) || isBlock(column - 1, row - 1);
  const reached = reachedByRule(columns, rows, hasRoom, SIDES);
  const isReached = (column, row) => isOnGrid(column, row, columns, rows) && reached[row * columns + column] === 1;
  return reached.map((own, cell) => {
    const column = cell % columns, row = Math.floor(cell / columns);
    return own || (isWater(column, row) && [...SIDES, ...CORNERS].some(([dx, dy]) => isReached(column + dx, row + dy))) ? 1 : 0;
  });
}

/** A square of cells, inclusive. */
const inBox = (column, row, [c0, r0, c1, r1]) => column >= c0 && column <= c1 && row >= r0 && row <= r1;

// 32 x 32 cells. The sea along the top; a bay behind a mouth two cells wide; an inlet behind a mouth one cell wide; a
// pocket whose channel from the sea meets it at a corner alone; a pond in the land.
const SEA = [0, 0, 31, 3];
const BAY_MOUTH = [4, 4, 5, 9];
const BAY = [2, 10, 9, 15];
const INLET_MOUTH = [20, 4, 20, 9];
const INLET = [18, 10, 25, 15];
const CORNER_CHANNEL = [26, 4, 27, 5];
const CORNER_POCKET = [28, 6, 30, 9];
const POND = [10, 20, 14, 26];
const WATERS = [SEA, BAY_MOUTH, BAY, INLET_MOUTH, INLET, CORNER_CHANNEL, CORNER_POCKET, POND];
const harbourTrace = () => fineTrace(4, 4, (column, row) => WATERS.some((box) => inBox(column, row, box)));

/** A picture point at a fine cell's centre. */
const cellPoint = (column, row) => [(column + 0.5) / SCALE, (row + 0.5) / SCALE];

afterEach(() => {
  setTamrielTrace(null);
  setTamrielFit(null);
});

test('HARBOUR WATER: the sea and a bay behind a mouth two cells wide are a ship\'s; an inlet behind a mouth one cell wide and a pond are not, but the water touching what a ship reaches is; kept a trace (mutants: the mouth\'s width unasked, the flood eight ways, the touching water left out)', () => {
  const trace = harbourTrace();
  const mask = pictureHarbours(trace);
  const at = (column, row) => mask[row * 32 + column];
  assert.equal(at(16, 1), 1, 'the open sea');
  assert.equal(at(4, 6), 1, 'the bay\'s mouth');
  assert.equal(at(6, 12), 1, 'the bay');
  assert.equal(at(22, 12), 0, 'the inlet behind its one-cell mouth');
  assert.equal(at(20, 8), 0, 'the mouth\'s narrows');
  assert.equal(at(20, 4), 1, 'the narrows\' first cell, touching the sea');
  assert.equal(at(27, 5), 1, 'the channel to the corner');
  assert.equal(at(29, 8), 0, 'the pocket past the corner');
  assert.equal(at(12, 23), 0, 'the pond');
  assert.equal(at(16, 16), 0, 'the land');
  assert.equal(pictureHarbours(trace), mask, 'kept a trace');
});

test('HARBOUR WATER at a picture point: its cell\'s answer; a land cell where the smooth shore crosses it, if a cell beside it is harbour water; off the picture the sea\'s (mutants: the shore\'s cell refused, any land cell taken, a water cell beside it taken)', () => {
  const trace = harbourTrace();
  assert.equal(harbourWaterAt(trace, ...cellPoint(6, 12)), true, 'the bay');
  assert.equal(harbourWaterAt(trace, ...cellPoint(12, 23)), false, 'the pond');
  assert.equal(harbourWaterAt(trace, ...cellPoint(20, 5)), false, 'the narrows past their first cell');
  assert.equal(harbourWaterAt(trace, ...cellPoint(10, 12)), true, 'the land beside the bay');
  assert.equal(harbourWaterAt(trace, ...cellPoint(15, 23)), false, 'the land beside the pond alone');
  assert.equal(harbourWaterAt(trace, ...cellPoint(16, 18)), false, 'the land away from any water');
  assert.equal(harbourWaterAt(trace, -1, -1), true, 'off the picture');
});

test('THE WATER THE BORDER REACHES, over runs of cells, is its rule\'s cell for cell on grids of every size and share of water: the open sea eight ways round, harbour water four through all-water blocks (mutants: either flood\'s ways the other\'s, the mouth\'s width unasked, runs that touch left apart, the off-grid sea forgotten, the touching water left out or reached from)', () => {
  const roll = seededRolls('water over runs of cells');
  for (let grid = 0; grid < 1500; grid++) {
    const columns = 1 + Math.floor(roll() * 24);
    const rows = 1 + Math.floor(roll() * 24);
    const waterShare = roll();
    const labels = Uint8Array.from({ length: columns * rows }, () => (roll() < waterShare ? 0 : 1 + Math.floor(roll() * 9)));
    const name = `grid ${grid}: ${columns} x ${rows}, ${waterShare.toFixed(2)} water`;
    const isWater = (column, row) => labels[row * columns + column] === 0;
    assert.deepEqual(openSeaCells(labels, columns, rows), reachedByRule(columns, rows, isWater, [...SIDES, ...CORNERS]), `the open sea, ${name}`);
    assert.deepEqual(harbourWaterCells(labels, columns, rows), harbourWaterByRule(labels, columns, rows), `harbour water, ${name}`);
  }
});

test('THE PICTURE\'S LAKES on a trace with fine cells: a square of water that holds no cell of the open sea; a square a strait narrower than itself joins to the sea is none (mutant: a square\'s first row of cells alone read)', () => {
  // the sea along the top; the strait down through land squares and west into the last row of square (1, 2); a pond in (3, 2)
  const strait = [23, 4, 23, 23];
  const straitEnd = [12, 23, 22, 23];
  const pond = [26, 18, 29, 21];
  const trace = fineTrace(4, 4, (column, row) => [SEA, strait, straitEnd, pond].some((box) => inBox(column, row, box)));
  trace.land = Uint8Array.from({ length: 16 }, (_, square) => ([0, 1, 2, 3, 9, 11].includes(square) ? 0 : 1));
  assert.deepEqual([...pictureLakes(trace)], Array.from({ length: 16 }, (_, square) => (square === 11 ? 1 : 0)), 'the pond\'s square alone');
});

test('HARBOUR WATER on a trace with no fine cells: its open sea squares, its lakes left out', () => {
  const w = 6, h = 6, land = new Uint8Array(w * h).fill(1);
  for (let x = 0; x < w; x++) land[x] = 0;   // the sea along the top
  land[3 * w + 3] = 0;   // a lake
  const trace = { w, h, land, province: new Uint8Array(w * h) };
  const mask = pictureHarbours(trace);
  assert.equal(mask[2], 1, 'the sea');
  assert.equal(mask[3 * w + 3], 0, 'the lake');
  assert.equal(pictureLakes(trace)[3 * w + 3], 1, 'which the lakes name');
  assert.equal(harbourWaterAt(trace, 3.5, 3.5), false);
  assert.equal(harbourWaterAt(trace, 2.5, 0.5), true);
});

test('THE WAY OUT OF AN INLET (moorPath): a roadstead no straight leg moors runs up its bending channel a pixel at a time, each step held, to the nearest pixel a straight leg moors; none past its reach (mutants: a step unheld, a dry pixel entered, the reach unbounded)', () => {
  setTamrielFit({ ox: 0, oy: 0, ppu: 1 });   // a picture cell a map pixel
  // the sea on rows 0..2; a channel east along row 10 from the roadstead, then north up column 14 to the sea
  const water = (x, y) => y <= 2 || (y === 10 && x >= 10 && x <= 14) || (x === 14 && y >= 3 && y <= 10);
  const sea = (x, y) => y <= 2;
  const native = (p) => ({ x: p[0], z: p[1] });
  const holds = (a, b) => {
    for (let s = 0; s <= 32; s++) if (!water(Math.floor(a.x + ((b.x - a.x) * s) / 32), Math.floor(a.z + ((b.z - a.z) * s) / 32))) return false;
    return true;
  };
  const wet = (p) => water(Math.floor(p.x), Math.floor(p.z));
  const way = moorPath({ x: 10, y: 10 }, sea, native, holds, wet);
  assert.ok(way, 'a way out');
  assert.deepEqual(way.cell, [14, 2], 'the sea\'s cell at the channel\'s head');
  assert.equal(way.own, false);
  assert.deepEqual(way.path.at(-1), [14.5, 4.5], 'to the first pixel a straight leg moors');
  let from = [10.5, 10.5];
  for (const p of way.path) {
    assert.ok(Math.max(Math.abs(p[0] - from[0]), Math.abs(p[1] - from[1])) === 1, 'a pixel at a time');
    assert.ok(holds(native(from), native(p)), 'each step on the water');
    from = p;
  }
  // a leg's ends are never asked of the water (seaLanes.js holdsLine), so a step a pixel long holds wherever it runs:
  // each pixel entered is asked itself
  const lax = moorPath({ x: 10, y: 10 }, sea, native, () => true, wet);
  assert.ok(lax.path.every((p) => water(Math.floor(p[0]), Math.floor(p[1]))), 'no pixel of dry land entered');
  // wet pixels that touch at a corner alone, both pixels beside the corner dry: the step's leg crosses land
  const corner = (x, y) => y <= 2 || (x === 10 && y === 10) || (x === 11 && y >= 3 && y <= 9);
  const cornerHolds = (a, b) => {
    for (let s = 0; s <= 32; s++) if (!corner(Math.floor(a.x + ((b.x - a.x) * s) / 32), Math.floor(a.z + ((b.z - a.z) * s) / 32))) return false;
    return true;
  };
  const cornerWet = (p) => corner(Math.floor(p.x), Math.floor(p.z));
  assert.equal(moorPath({ x: 10, y: 10 }, sea, native, cornerHolds, cornerWet), null, 'no way past a dry corner');
  // the same channel, its roadstead farther up than MOOR_PATH_PX
  const far = (x, y) => y <= 2 || (y === 10 && x >= 0 && x <= 14) || (x === 14 && y >= 3 && y <= 10);
  const farHolds = (a, b) => {
    for (let s = 0; s <= 32; s++) if (!far(Math.floor(a.x + ((b.x - a.x) * s) / 32), Math.floor(a.z + ((b.z - a.z) * s) / 32))) return false;
    return true;
  };
  assert.ok(14 - 0 > MOOR_PATH_PX);
  const farWet = (p) => far(Math.floor(p.x), Math.floor(p.z));
  assert.equal(moorPath({ x: 0, y: 10 }, sea, native, farHolds, farWet), null, 'past its reach');
});

test('THE PORTS on the lore land read the land near them alone: the login stands every place without making the whole coast\'s fields (mutant: each province\'s coast read ahead)', { skip: NO_ARENA2 }, async () => {
  await installLoreWorld();
  const { arenaPlaces, standArenaPixels } = await import('../../src/world/arenaPlaces.js');
  const trace = tamrielTrace();
  const law = landLaw(trace);
  const stood = standArenaPixels(arenaPlaces(), trace);
  assert.ok(stood.stood.filter((place) => place.port).length > 50, 'the ports stand');
  // the whole coast's fields are some 300 tiles, each a slow read
  assert.ok(law.tilesMade() < 150, `${law.tilesMade()} tiles of the land's fields made`);
});

test('HARBOUR WATER on the lore land: every port past the Bay stands beside water a ship reaches, Alinor\'s harbour faces it, and a shore whose water no hull reaches (a Summerset inlet whose mouth no hull passes) bears no port (mutants: a port by any picture sea, a capital\'s sea any water)', { skip: NO_ARENA2 }, async () => {
  const { trace } = await installLoreWorld();
  const { arenaPixels, harbourSea, pictureSea, setArenaStanding } = await import('../../src/world/arenaPlaces.js');
  const { capitalPixel, CAPITALS } = await import('../../src/world/tamrielCapitals.js');
  setArenaStanding(true);
  try {
    const ports = arenaPixels().stood.filter((p) => p.port);
    assert.equal(ports.length, 54);
    // within the ring the sea bears on a town from (net/fortLaw.js SEA_RING)
    const near = (p) => { for (let dy = -SEA_RING; dy <= SEA_RING; dy++) for (let dx = -SEA_RING; dx <= SEA_RING; dx++) if (harbourSea(trace, p.bx + dx, p.by + dy)) return true; return false; };
    for (const p of ports) assert.ok(near(p), `${p.name}: beside harbour water`);
    // no place on this land stands by water no hull reaches, so a shore pixel stands witness: Summerset's land beside an
    // inlet whose mouth no hull passes, the picture's sea within its ring and no harbour water
    const inletShore = { bx: -127, by: 1108 };
    const anySea = (p) => { for (let dy = -SEA_RING; dy <= SEA_RING; dy++) for (let dx = -SEA_RING; dx <= SEA_RING; dx++) if (pictureSea(trace, p.bx + dx, p.by + dy)) return true; return false; };
    assert.ok(!pictureSea(trace, inletShore.bx, inletShore.by) && anySea(inletShore), 'the inlet\'s shore: land beside the picture\'s sea');
    assert.ok(!near(inletShore), 'the inlet\'s shore: no harbour water, no port');
    const alinor = capitalPixel(CAPITALS.find((c) => c.key === 'alinor'));
    assert.deepEqual(alinor, { px: -171, py: 1748 }, 'Alinor on the shore its harbour faces');
  } finally {
    setArenaStanding(false);
  }
});
