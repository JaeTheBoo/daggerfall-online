// THE FORGE'S GRID: a block of DFO Online's own, laid on a grid of its own - 16 x 16 cells of 3.2 m (half Daggerfall's
// 6.4 m cell) in the same 51.2 m square, in storeys 6.4 m apart going down. Rock is the default; rooms are carved on
// each storey by a seeded split of the square, joined to each other, to the block's edge openings and to the stairs
// that join the storeys, by the cheapest way through the rock. The outer ring of cells stays rock but where an edge
// opening passes, so a block closes its own edges. Pure: the same spec, the same block, on every client.
import { laneRandom } from '../dungeon/plan/seedLanes.js';

export const FORGE = Object.freeze({
  cellM: 3.2, // a cell's side (m)
  grid: 16, // cells to a block's side: 16 x 3.2 = RDB_SIDE
  storeyM: 6.4, // between two storeys' floors (m)
  corridorH: 3.2, // a corridor's and a stair's height (m)
  maxStoreys: 3,
  stairCells: 3, // a stair run: one storey down over three cells
  edgeLo: 2, // an edge opening's cell along its side, clear of the corners
  edgeHi: 13,
  loops: 0.3, // the share of extra ways past the spanning tree
});

/** What a cell is. */
export const CELL = Object.freeze({ ROCK: 0, ROOM: 1, CORRIDOR: 2, STAIR: 3 });
/** The four sides, by index: east (+x), south (+z), west (-x), north (-z). */
export const SIDES = Object.freeze([
  [1, 0],
  [0, 1],
  [-1, 0],
  [0, -1],
]);
export const OPPOSITE = Object.freeze([2, 3, 0, 1]);

/** The style a layout reads when its type gives none: room sizes in cells, heights in metres. */
export const DEFAULT_STYLE = Object.freeze({
  rooms: [2, 4], // rooms a storey
  roomCells: [3, 6], // a room's side
  roomH: [3.2, 5.6], // a room's height
  minLeaf: 5, // a split's smallest part
});

const CELLS = FORGE.grid;
const at = (x, z) => z * CELLS + x;
const inGrid = (x, z) => x >= 0 && x < CELLS && z >= 0 && z < CELLS;
const onRim = (x, z) => x === 0 || z === 0 || x === CELLS - 1 || z === CELLS - 1;

/** The rim cell an opening on `side` at `cell` passes through. */
export function openingCell(side, cell) {
  if (side === 0) return [CELLS - 1, cell];
  if (side === 1) return [cell, CELLS - 1];
  if (side === 2) return [0, cell];
  return [cell, 0];
}

/** An empty block: every cell rock. */
function emptyBlock(storeys) {
  return {
    storeys,
    kind: Array.from({ length: storeys }, () => new Uint8Array(CELLS * CELLS)),
    room: Array.from({ length: storeys }, () => new Int16Array(CELLS * CELLS).fill(-1)),
    height: Array.from({ length: storeys }, () => new Float32Array(CELLS * CELLS)),
    rooms: [],
    stairs: [],
    openings: [],
  };
}

/** Splits a rectangle (cells, the rim left out) into leaves no smaller than `minLeaf` on the lane. */
function splitLeaves(rng, rect, minLeaf, want) {
  const leaves = [rect];
  for (let tries = 0; leaves.length < want && tries < want * 8; tries++) {
    leaves.sort((a, b) => b.w * b.d - a.w * a.d);
    const area = leaves[0];
    const across = area.w === area.d ? rng.next() < 0.5 : area.w > area.d;
    const len = across ? area.w : area.d;
    if (len < minLeaf * 2) break;
    const cut = minLeaf + Math.floor(rng.next() * (len - minLeaf * 2 + 1));
    leaves.shift();
    if (across) leaves.push({ ...area, w: cut }, { ...area, x: area.x + cut, w: area.w - cut });
    else leaves.push({ ...area, d: cut }, { ...area, z: area.z + cut, d: area.d - cut });
  }
  return leaves.sort((a, b) => a.z - b.z || a.x - b.x);
}

/** Carves a room into each leaf, a cell of rock kept on every side of it. */
function carveRooms(block, level, rng, style) {
  const want = rng.int(style.rooms[0], style.rooms[1]);
  const leaves = splitLeaves(rng, { x: 1, z: 1, w: CELLS - 2, d: CELLS - 2 }, style.minLeaf, want);
  for (const leaf of leaves.slice(0, want)) {
    const maxW = Math.min(style.roomCells[1], leaf.w - 2),
      maxD = Math.min(style.roomCells[1], leaf.d - 2);
    if (maxW < 2 || maxD < 2) continue;
    const w = rng.int(Math.min(style.roomCells[0], maxW), maxW),
      depth = rng.int(Math.min(style.roomCells[0], maxD), maxD);
    const x = leaf.x + 1 + Math.floor(rng.next() * (leaf.w - w - 1)),
      z = leaf.z + 1 + Math.floor(rng.next() * (leaf.d - depth - 1));
    const tall = Math.round((style.roomH[0] + rng.next() * (style.roomH[1] - style.roomH[0])) / 0.4) * 0.4;
    const id = block.rooms.length;
    const shape = roomShape(rng, style.shape, w, depth);
    block.rooms.push({ id, storey: level, x, z, w, d: depth, h: tall, shape: shape.name });
    for (let cellZ = z; cellZ < z + depth; cellZ++)
      for (let cellX = x; cellX < x + w; cellX++) {
        if (block.kind[level][at(cellX, cellZ)] === CELL.STAIR) continue; // a stairwell in the room
        if (!shape.takes(cellX - x, cellZ - z)) continue;
        block.kind[level][at(cellX, cellZ)] = CELL.ROOM;
        block.room[level][at(cellX, cellZ)] = id;
        block.height[level][at(cellX, cellZ)] = shape.name === 'cave' ? caveHeight(rng, tall) : tall;
      }
  }
}

/** A cave's ceiling over one of its cells: the room's own height a step or two up or down, kept under the storey above. */
const caveHeight = (rng, tall) => Math.min(5.6, Math.max(FORGE.corridorH, tall + 0.4 * rng.int(-2, 2)));

/**
 * The cells a room takes inside its rectangle, by its style's `shape`: 'rect' all of them; 'mixed' a rectangle or, two
 * times in five, an L (a corner quarter left rock); 'cave' a rough blob - its edge cells kept or left by chance, its
 * corners mostly left. A room cut in two by its own shape is joined as two pieces.
 */
function roomShape(rng, kind = 'rect', w, depth) {
  if (kind === 'cave') {
    // a rough ellipse: each cell's centre inside the rectangle's own ellipse, its rim pushed in or out by chance
    const keep = new Set();
    const radiusX = w / 2,
      radiusZ = depth / 2;
    for (let z = 0; z < depth; z++)
      for (let x = 0; x < w; x++) {
        const off = ((x + 0.5 - radiusX) / radiusX) ** 2 + ((z + 0.5 - radiusZ) / radiusZ) ** 2;
        if (off <= 0.75 + rng.next() * 0.5) keep.add(`${x},${z}`);
      }
    return { name: 'cave', takes: (x, z) => keep.has(`${x},${z}`) };
  }
  if (kind === 'mixed' && w >= 4 && depth >= 4 && rng.next() < 0.4) {
    const cutW = Math.floor(w / 2),
      cutD = Math.floor(depth / 2);
    const right = rng.next() < 0.5,
      far = rng.next() < 0.5;
    return {
      name: 'ell',
      takes: (x, z) => !((right ? x >= w - cutW : x < cutW) && (far ? z >= depth - cutD : z < cutD)),
    };
  }
  return { name: 'rect', takes: () => true };
}

/** A stair down from storey `s`: three cells in a line through rock on both storeys, a landing cell at each end, never
 *  on a cell `kept` holds (an edge opening's way in). */
function placeStair(block, level, rng, kept) {
  const free = (x, z) =>
    inGrid(x, z) &&
    !onRim(x, z) &&
    !kept.has(at(x, z)) &&
    block.kind[level][at(x, z)] === CELL.ROCK &&
    block.kind[level + 1][at(x, z)] === CELL.ROCK;
  const tries = [];
  for (let z = 1; z < CELLS - 1; z++)
    for (let x = 1; x < CELLS - 1; x++) for (let dir = 0; dir < 4; dir++) tries.push([x, z, dir]);
  for (let i = tries.length - 1; i > 0; i--) {
    const j = Math.floor(rng.next() * (i + 1));
    [tries[i], tries[j]] = [tries[j], tries[i]];
  }
  for (const [x, z, dir] of tries) {
    const [dx, dz] = SIDES[dir];
    const run = [0, 1, 2].map((k) => [x + dx * k, z + dz * k]);
    const top = [x - dx, z - dz],
      bottom = [x + dx * FORGE.stairCells, z + dz * FORGE.stairCells];
    if (!run.every(([cellX, cellZ]) => free(cellX, cellZ))) continue;
    if (!inGrid(...top) || onRim(...top) || block.kind[level][at(...top)] === CELL.STAIR) continue;
    if (!inGrid(...bottom) || onRim(...bottom) || block.kind[level + 1][at(...bottom)] === CELL.STAIR) continue;
    for (const [cellX, cellZ] of run) {
      block.kind[level][at(cellX, cellZ)] = CELL.STAIR;
      block.kind[level + 1][at(cellX, cellZ)] = CELL.STAIR;
      block.height[level][at(cellX, cellZ)] = FORGE.corridorH;
      block.height[level + 1][at(cellX, cellZ)] = FORGE.storeyM + FORGE.corridorH;
    }
    for (const [landX, landZ, landLevel] of [
      [...top, level],
      [...bottom, level + 1],
    ])
      if (block.kind[landLevel][at(landX, landZ)] === CELL.ROCK) {
        block.kind[landLevel][at(landX, landZ)] = CELL.CORRIDOR;
        block.height[landLevel][at(landX, landZ)] = FORGE.corridorH;
      }
    block.stairs.push({ top: level, dir, cells: run, topLanding: top, bottomLanding: bottom });
    return true;
  }
  return false;
}

/** The cheapest way between two cells of a storey, through rock, rooms and corridors but never the rim, a stair or a
 *  cell outside the grid; the cells it takes, or null. Rock costs more than an open cell, so ways reuse ways. */
function route(block, level, from, to, allowRim = []) {
  const kind = block.kind[level];
  const rim = new Set(allowRim.map(([x, z]) => at(x, z)));
  const cost = (i) => (kind[i] === CELL.ROCK ? 3 : kind[i] === CELL.ROOM ? 2 : 1);
  const dist = new Float64Array(CELLS * CELLS).fill(Infinity),
    prev = new Int32Array(CELLS * CELLS).fill(-1);
  const start = at(...from),
    goal = at(...to);
  dist[start] = 0;
  const open = [start];
  const guess = (i) => Math.abs((i % CELLS) - to[0]) + Math.abs(Math.floor(i / CELLS) - to[1]);
  while (open.length) {
    let bestAt = 0;
    for (let k = 1; k < open.length; k++)
      if (dist[open[k]] + guess(open[k]) < dist[open[bestAt]] + guess(open[bestAt])) bestAt = k;
    const i = open.splice(bestAt, 1)[0];
    if (i === goal) break;
    const x = i % CELLS,
      z = Math.floor(i / CELLS);
    for (const [dx, dz] of SIDES) {
      const nextX = x + dx,
        nextZ = z + dz;
      if (!inGrid(nextX, nextZ)) continue;
      const j = at(nextX, nextZ);
      if (kind[j] === CELL.STAIR || (onRim(nextX, nextZ) && !rim.has(j) && j !== goal)) continue;
      const via = dist[i] + cost(j);
      if (via < dist[j]) {
        dist[j] = via;
        prev[j] = i;
        if (!open.includes(j)) open.push(j);
      }
    }
  }
  if (!Number.isFinite(dist[goal])) return null;
  const path = [];
  for (let i = goal; i !== -1; i = prev[i]) path.push([i % CELLS, Math.floor(i / CELLS)]);
  return path.reverse();
}

/** Carves a way's rock into corridor. */
function carve(block, level, path) {
  for (const [x, z] of path) {
    const i = at(x, z);
    if (block.kind[level][i] !== CELL.ROCK) continue;
    block.kind[level][i] = CELL.CORRIDOR;
    block.height[level][i] = FORGE.corridorH;
  }
}

/** A room's pieces, where a stairwell cuts it: each piece's cells, by a flood over its own room's cells. */
function roomPieces(block, area) {
  const seen = new Set(),
    pieces = [];
  for (let z = area.z; z < area.z + area.d; z++)
    for (let x = area.x; x < area.x + area.w; x++) {
      if (block.room[area.storey][at(x, z)] !== area.id || seen.has(at(x, z))) continue;
      const piece = [],
        todo = [[x, z]];
      seen.add(at(x, z));
      while (todo.length) {
        const [cellX, cellZ] = todo.pop();
        piece.push([cellX, cellZ]);
        for (const [dx, dz] of SIDES) {
          const nextX = cellX + dx,
            nextZ = cellZ + dz;
          if (
            inGrid(nextX, nextZ) &&
            block.room[area.storey][at(nextX, nextZ)] === area.id &&
            !seen.has(at(nextX, nextZ))
          ) {
            seen.add(at(nextX, nextZ));
            todo.push([nextX, nextZ]);
          }
        }
      }
      pieces.push(piece.sort((a, b) => a[1] - b[1] || a[0] - b[0]));
    }
  return pieces;
}
/** A room's cell nearest its middle that a stairwell does not take. */
function roomCell(block, area) {
  const midX = area.x + (area.w - 1) / 2,
    midZ = area.z + (area.d - 1) / 2;
  let best = null;
  for (let z = area.z; z < area.z + area.d; z++)
    for (let x = area.x; x < area.x + area.w; x++) {
      if (block.kind[area.storey][at(x, z)] !== CELL.ROOM) continue;
      const off = Math.abs(x - midX) + Math.abs(z - midZ);
      if (!best || off < best[2]) best = [x, z, off];
    }
  return best ? [best[0], best[1]] : null;
}

/** The chance each pair a tree leaves apart is joined too: fewer as a storey holds more nodes. */
const loopShare = (n) => Math.min(FORGE.loops, 2 / n);
/** Joins a storey's nodes: a spanning tree by distance, then a share of the rest as loops. */
function joinStorey(block, level, rng, nodes, rimCells) {
  if (nodes.length < 2) return;
  const apart = (a, b) => Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]);
  const inTree = new Set([0]);
  const edges = [];
  while (inTree.size < nodes.length) {
    let best = null;
    for (const i of inTree)
      for (let j = 0; j < nodes.length; j++)
        if (!inTree.has(j) && (!best || apart(nodes[i], nodes[j]) < best[2])) best = [i, j, apart(nodes[i], nodes[j])];
    inTree.add(best[1]);
    edges.push(best);
  }
  for (let i = 0; i < nodes.length; i++)
    for (let j = i + 1; j < nodes.length; j++)
      if (!edges.some(([a, b]) => (a === i && b === j) || (a === j && b === i)) && rng.next() < loopShare(nodes.length))
        edges.push([i, j, apart(nodes[i], nodes[j])]);
  for (const [i, j] of edges) {
    const path = route(block, level, nodes[i], nodes[j], rimCells);
    if (path) carve(block, level, path);
  }
}

/**
 * THE BLOCK'S LAYOUT. `spec`: `seed` (the block's lane seed), `storeys` (1..FORGE.maxStoreys), `openings` (the edge
 * contract's: `{ side, cell, storey }`), `style` (DEFAULT_STYLE's shape). Answers the cell grid per storey (`kind`,
 * `room`, `height`), the rooms, the stairs and the openings.
 */
export function forgeBlockLayout({ seed, storeys = 1, openings = [], style = DEFAULT_STYLE }) {
  const n = Math.max(1, Math.min(FORGE.maxStoreys, storeys | 0));
  const rng = laneRandom(seed);
  const block = emptyBlock(n);
  // the stairs first, through the rock of an empty block, so a storey an edge's contract counts on is always there
  const kept = new Set(
    openings.map((opening) => {
      const [x, z] = openingCell(opening.side, opening.cell);
      return at(x - SIDES[opening.side][0], z - SIDES[opening.side][1]);
    }),
  );
  for (let level = 0; level + 1 < n; level++)
    if (!placeStair(block, level, rng, kept)) block.error = `no stair from storey ${level}`;
  for (let level = 0; level < n; level++) carveRooms(block, level, rng, style);
  for (const opening of openings) {
    if (opening.storey >= block.storeys) {
      block.error = `an opening on storey ${opening.storey} of ${block.storeys}`;
      continue;
    }
    const [x, z] = openingCell(opening.side, opening.cell);
    block.kind[opening.storey][at(x, z)] = CELL.CORRIDOR;
    block.height[opening.storey][at(x, z)] = FORGE.corridorH;
    block.openings.push({ ...opening });
  }
  for (let level = 0; level < block.storeys; level++) {
    const nodes = [
      ...block.rooms
        .filter((area) => area.storey === level)
        .flatMap((area) => roomPieces(block, area).map((piece) => piece[Math.floor(piece.length / 2)])),
      ...block.stairs.filter((stair) => stair.top === level).map((stair) => stair.topLanding),
      ...block.stairs.filter((stair) => stair.top + 1 === level).map((stair) => stair.bottomLanding),
      ...block.openings
        .filter((opening) => opening.storey === level)
        .map((opening) => openingCell(opening.side, opening.cell)),
    ];
    const rimCells = block.openings
      .filter((opening) => opening.storey === level)
      .map((opening) => openingCell(opening.side, opening.cell));
    joinStorey(block, level, rng, nodes, rimCells);
  }
  return block;
}

/** The block's open cells as one graph: neighbours on a storey, and each stair's landings. Answers each open cell's
 *  component (a number per storey and cell, -1 for rock), and how many components there are. */
export function forgeComponents(block) {
  const parent = new Int32Array(block.storeys * CELLS * CELLS).map((_, i) => i);
  const find = (i) => {
    while (parent[i] !== i) i = parent[i] = parent[parent[i]];
    return i;
  };
  const join = (a, b) => (parent[find(a)] = find(b));
  const id = (level, x, z) => level * CELLS * CELLS + at(x, z);
  const open = (level, x, z) => inGrid(x, z) && block.kind[level][at(x, z)] !== CELL.ROCK;
  for (let level = 0; level < block.storeys; level++)
    for (let z = 0; z < CELLS; z++)
      for (let x = 0; x < CELLS; x++) {
        if (!open(level, x, z) || block.kind[level][at(x, z)] === CELL.STAIR) continue;
        if (open(level, x + 1, z) && block.kind[level][at(x + 1, z)] !== CELL.STAIR)
          join(id(level, x, z), id(level, x + 1, z));
        if (open(level, x, z + 1) && block.kind[level][at(x, z + 1)] !== CELL.STAIR)
          join(id(level, x, z), id(level, x, z + 1));
      }
  for (const stair of block.stairs) join(id(stair.top, ...stair.topLanding), id(stair.top + 1, ...stair.bottomLanding));
  const comp = new Int32Array(block.storeys * CELLS * CELLS).fill(-1);
  const roots = new Map();
  for (let level = 0; level < block.storeys; level++)
    for (let i = 0; i < CELLS * CELLS; i++) {
      const k = block.kind[level][i];
      if (k === CELL.ROCK || k === CELL.STAIR) continue;
      const area = find(level * CELLS * CELLS + i);
      if (!roots.has(area)) roots.set(area, roots.size);
      comp[level * CELLS * CELLS + i] = roots.get(area);
    }
  return { comp, count: roots.size };
}

/** What is wrong with a block's layout, or null: every room, landing and opening one walk apart. */
export function forgeLayoutError(block) {
  if (block.error) return block.error;
  const { comp, count } = forgeComponents(block);
  if (count !== 1) return `${count} parts that no walk joins`;
  for (const area of block.rooms) {
    const cell = roomCell(block, area);
    if (!cell || comp[area.storey * CELLS * CELLS + at(...cell)] < 0) return `room ${area.id} is rock`;
  }
  for (const opening of block.openings)
    if (comp[opening.storey * CELLS * CELLS + at(...openingCell(opening.side, opening.cell))] < 0)
      return 'an opening onto rock';
  return null;
}
