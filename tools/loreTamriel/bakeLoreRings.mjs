// @ts-check
// Bakes the authored continent's rings (src/world/tamriel/loreRingsData.js) from the lore land: each map square takes
// its cells' province, the squares are cleaned so every piece is whole, and the lines between pieces are walked and
// simplified into named vertices, the coast, the islands, the borders and each province's rings.
// Run: node tools/loreTamriel/bakeLoreRings.mjs
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { isMain } from '../lib/isMain.mjs';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../../src/world/tamriel/loreLand.js';
import { loreProvinces, PROVINCE_IDS } from '../../src/world/tamriel/loreBorders.js';

/** The most a simplified line strays from the squares' edges, in map squares. */
export const RING_TOLERANCE = 0.9;
/** The fewest squares a piece of land keeps; a smaller one joins the piece or sea around it. */
export const MIN_PIECE = 8;
/** Islands the lore names, by a square on each. */
export const NAMED_ISLANDS = Object.freeze([
  { name: 'solstheim', at: [195.4, 64.36] },
  { name: 'strosMKai', at: [77.7, 143.5] },
  { name: 'sumurset', at: [67.45, 186.03] },
]);

const PROVINCE_OF = Object.fromEntries(Object.entries(PROVINCE_IDS).map(([key, id]) => [id, key]));

/**
 * Each map square's province id, 0 at sea: the most common province of its cells when land holds half of them. Land
 * of no province counts as sea.
 * @param {typeof LORE_LAND} lore
 * @returns {{ width: number, height: number, labels: Uint8Array }}
 */
export function squareLabels(lore) {
  const cells = decodeLoreCells(lore);
  const per = lore.cellsPerUnit;
  const fine = loreProvinces(cells, lore.width, lore.height, per);
  const width = lore.width / per;
  const height = lore.height / per;
  const labels = new Uint8Array(width * height);
  const counts = new Int32Array(16);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      counts.fill(0);
      for (let j = 0; j < per; j++)
        for (let i = 0; i < per; i++) counts[fine[(y * per + j) * lore.width + x * per + i]]++;
      let land = 0;
      let best = 0;
      for (let id = 1; id <= 9; id++) {
        land += counts[id];
        if (counts[id] > 0 && (best === 0 || counts[id] > counts[best])) best = id;
      }
      labels[y * width + x] = land * 2 >= per * per && best ? best : 0;
    }
  return { width, height, labels };
}

/**
 * Labels the 4-connected pieces of equal ids; squares off the grid are sea and join every sea piece on the edge.
 * @param {Uint8Array} labels @param {number} width @param {number} height
 * @returns {{ piece: Int32Array, sizes: number[], ids: number[] }}
 */
export function pieces(labels, width, height) {
  const piece = new Int32Array(width * height).fill(-1);
  const sizes = [];
  const ids = [];
  const stack = [];
  for (let start = 0; start < piece.length; start++) {
    if (piece[start] >= 0) continue;
    const n = sizes.length;
    const id = labels[start];
    let size = 0;
    piece[start] = n;
    stack.push(start);
    while (stack.length) {
      const index = /** @type {number} */ (stack.pop());
      size++;
      const x = index % width;
      for (const next of [index - width, index + width, x > 0 ? index - 1 : -1, x < width - 1 ? index + 1 : -1])
        if (next >= 0 && next < piece.length && piece[next] < 0 && labels[next] === id) {
          piece[next] = n;
          stack.push(next);
        }
    }
    sizes.push(size);
    ids.push(id);
  }
  return { piece, sizes, ids };
}

/**
 * Cleans the squares in place until nothing changes: a land piece under MIN_PIECE squares and a sea piece off the
 * open sea take the id most common round them, and two squares meeting only at a corner are joined.
 * @param {Uint8Array} labels @param {number} width @param {number} height
 */
export function cleanLabels(labels, width, height) {
  for (let round = 0; round < 64; round++) {
    let changed = joinCorners(labels, width, height);
    const { piece, sizes, ids } = pieces(labels, width, height);
    const open = new Set();
    for (let x = 0; x < width; x++) open.add(piece[x]).add(piece[(height - 1) * width + x]);
    for (let y = 0; y < height; y++) open.add(piece[y * width]).add(piece[y * width + width - 1]);
    const around = sizes.map(() => new Int32Array(16));
    for (let index = 0; index < labels.length; index++) {
      const x = index % width;
      for (const next of [index - width, index + width, x > 0 ? index - 1 : -1, x < width - 1 ? index + 1 : -1])
        if (next >= 0 && next < labels.length && piece[next] !== piece[index]) around[piece[index]][labels[next]]++;
    }
    for (let n = 0; n < sizes.length; n++) {
      const small = ids[n] > 0 ? sizes[n] < MIN_PIECE : ids[n] === 0 && !open.has(n);
      if (!small) continue;
      let best = -1;
      for (let id = 0; id < 16; id++) if (id !== ids[n] && around[n][id] > (best < 0 ? 0 : around[n][best])) best = id;
      if (best < 0) best = 0;
      for (let index = 0; index < labels.length; index++) if (piece[index] === n) labels[index] = best;
      changed = true;
    }
    if (!changed) return;
  }
  throw new Error('bakeLoreRings: the squares did not settle');
}

/** Joins every pair of equal squares that meet only at a corner, through the land of the pair across it. */
function joinCorners(labels, width, height) {
  let changed = false;
  for (let y = 0; y + 1 < height; y++)
    for (let x = 0; x + 1 < width; x++) {
      const a = y * width + x;
      const [tl, tr, bl, br] = [labels[a], labels[a + 1], labels[a + width], labels[a + width + 1]];
      const down = tl === br && tl !== tr && tl !== bl;
      const up = tr === bl && tr !== tl && tr !== br;
      if (!down && !up) continue;
      if (down && (tl > 0 || !up)) labels[a + 1] = tl;
      else labels[a] = tr;
      changed = true;
    }
  return changed;
}

/** Douglas-Peucker over a run of points, its ends kept. @param {number[][]} run @returns {number[][]} */
function simplify(run, tolerance) {
  if (run.length < 3) return run;
  const keep = new Uint8Array(run.length);
  keep[0] = keep[run.length - 1] = 1;
  const stack = [[0, run.length - 1]];
  while (stack.length) {
    const [i, j] = /** @type {number[]} */ (stack.pop());
    const [ax, ay] = run[i];
    const [bx, by] = run[j];
    const dx = bx - ax;
    const dy = by - ay;
    const length = Math.sqrt(dx * dx + dy * dy) || 1;
    let far = -1;
    let farthest = tolerance;
    for (let k = i + 1; k < j; k++) {
      const d = Math.abs(dy * (run[k][0] - ax) - dx * (run[k][1] - ay)) / length;
      if (d > farthest) {
        farthest = d;
        far = k;
      }
    }
    if (far < 0) continue;
    keep[far] = 1;
    stack.push([i, far], [far, j]);
  }
  return run.filter((_, k) => keep[k]);
}

/**
 * The lines between pieces: each a run of grid corners from one meeting of three pieces to another (or round a whole
 * loop), with the pieces on its left and right as it runs, simplified.
 * @param {Int32Array} piece @param {number} width @param {number} height
 */
function walkLines(piece, width, height) {
  const W = width + 1;
  const at = (x, y) => (x < 0 || y < 0 || x >= width || y >= height ? -1 : piece[y * width + x]);
  // a corner's steps out: [dx, dy, left piece, right piece] where the two squares beside the step differ
  const steps = (gx, gy) => {
    const out = [];
    if (at(gx - 1, gy - 1) !== at(gx, gy - 1)) out.push([0, -1, at(gx - 1, gy - 1), at(gx, gy - 1)]);
    if (at(gx - 1, gy) !== at(gx, gy)) out.push([0, 1, at(gx, gy), at(gx - 1, gy)]);
    if (at(gx - 1, gy - 1) !== at(gx - 1, gy)) out.push([-1, 0, at(gx - 1, gy), at(gx - 1, gy - 1)]);
    if (at(gx, gy - 1) !== at(gx, gy)) out.push([1, 0, at(gx, gy - 1), at(gx, gy)]);
    return out;
  };
  const meeting = (gx, gy) => new Set([at(gx - 1, gy - 1), at(gx, gy - 1), at(gx - 1, gy), at(gx, gy)]).size >= 3;
  const used = new Set();
  const key = (gx, gy, dx, dy) => (gy * W + gx) * 4 + (dx === 1 ? 0 : dx === -1 ? 1 : dy === 1 ? 2 : 3);
  const edgeKey = (gx, gy, dx, dy) => (dx + dy > 0 ? key(gx, gy, dx, dy) : key(gx + dx, gy + dy, -dx, -dy));
  const lines = [];
  const walk = (gx, gy, step) => {
    const [dx0, dy0, left, right] = step;
    const run = [[gx, gy]];
    let [x, y, dx, dy] = [gx, gy, dx0, dy0];
    for (;;) {
      used.add(edgeKey(x, y, dx, dy));
      x += dx;
      y += dy;
      run.push([x, y]);
      if (meeting(x, y) || (x === gx && y === gy)) break;
      const next = steps(x, y).find(([sx, sy]) => !(sx === -dx && sy === -dy));
      if (!next) throw new Error('bakeLoreRings: a line ends at no meeting');
      [dx, dy] = next;
    }
    lines.push({ run, left, right });
  };
  for (let gy = 0; gy <= height; gy++)
    for (let gx = 0; gx <= width; gx++) {
      if (!meeting(gx, gy)) continue;
      for (const step of steps(gx, gy)) if (!used.has(edgeKey(gx, gy, step[0], step[1]))) walk(gx, gy, step);
    }
  for (let gy = 0; gy <= height; gy++)
    for (let gx = 0; gx <= width; gx++)
      for (const step of steps(gx, gy)) if (!used.has(edgeKey(gx, gy, step[0], step[1]))) walk(gx, gy, step);
  return lines;
}

/**
 * The rings of the lore land, as loreRingsData.js holds them.
 * @param {typeof LORE_LAND} lore
 */
export function bakeLoreRings(lore = LORE_LAND) {
  const { width, height, labels } = squareLabels(lore);
  cleanLabels(labels, width, height);
  const { piece: found, sizes, ids } = pieces(labels, width, height);
  const piece = found.map((n) => (ids[n] === 0 ? -1 : n));
  const seaOf = (n) => n < 0 || ids[n] === 0;
  // a run simplified keeps a bend between its ends, so a small piece's ring stays at least four corners
  const bent = (run) => {
    const out = simplify(run, RING_TOLERANCE);
    return out.length > 2 || run.length < 3 ? out : [run[0], run[Math.floor(run.length / 2)], run[run.length - 1]];
  };
  const lines = walkLines(piece, width, height).map((line) => {
    const loop = line.run[0][0] === line.run[line.run.length - 1][0] && line.run[0][1] === line.run[line.run.length - 1][1];
    let run = line.run;
    if (loop) {
      let far = 0;
      let farthest = -1;
      for (let k = 0; k < run.length; k++) {
        const d = (run[k][0] - run[0][0]) ** 2 + (run[k][1] - run[0][1]) ** 2;
        if (d > farthest) [far, farthest] = [k, d];
      }
      run = [...bent(run.slice(0, far + 1)), ...bent(run.slice(far)).slice(1)];
    } else run = bent(run);
    return { ...line, run, loop };
  });
  // the lines round a piece, the piece on the right: one ring a piece
  const ringOf = (n, take) => {
    const out = [];
    const from = new Map();
    for (const line of lines) {
      if (!take(line)) continue;
      if (line.right === n) from.set(line.run[0].join(), line.run);
      else if (line.left === n) from.set(line.run[line.run.length - 1].join(), [...line.run].reverse());
    }
    const start = [...from.keys()].sort()[0];
    let corner = start;
    do {
      const run = from.get(corner);
      if (!run) throw new Error(`bakeLoreRings: the ring of piece ${n} breaks at ${corner}`);
      from.delete(corner);
      out.push(...run.slice(0, -1));
      corner = run[run.length - 1].join();
    } while (corner !== start);
    if (from.size) throw new Error(`bakeLoreRings: piece ${n} has a hole`);
    return out;
  };
  // a land mass: the land pieces joined across their borders; its coast the lines between it and the sea
  const mass = new Int32Array(sizes.length).fill(-1);
  const masses = [];
  for (let n = 0; n < sizes.length; n++) {
    if (seaOf(n) || mass[n] >= 0) continue;
    const members = [n];
    mass[n] = masses.length;
    for (let k = 0; k < members.length; k++)
      for (const line of lines) {
        const other = line.left === members[k] ? line.right : line.right === members[k] ? line.left : -1;
        if (other >= 0 && !seaOf(other) && mass[other] < 0) {
          mass[other] = masses.length;
          members.push(other);
        }
      }
    masses.push(members);
  }
  const coastOf = (members) => {
    const set = new Set(members);
    const from = new Map();
    for (const line of lines) {
      if (set.has(line.right) && seaOf(line.left)) from.set(line.run[0].join(), line.run);
      else if (set.has(line.left) && seaOf(line.right)) from.set(line.run[line.run.length - 1].join(), [...line.run].reverse());
    }
    const start = [...from.keys()].sort()[0];
    const out = [];
    let corner = start;
    do {
      const run = from.get(corner);
      if (!run) throw new Error('bakeLoreRings: a coast breaks at ' + corner);
      from.delete(corner);
      out.push(...run.slice(0, -1));
      corner = run[run.length - 1].join();
    } while (corner !== start);
    return out;
  };
  const area = (members) => members.reduce((sum, n) => sum + sizes[n], 0);
  const order = masses.map((members, m) => m).sort((a, b) => area(masses[b]) - area(masses[a]));
  // names: the mainland's coast c001.., each island's own, then the inland meetings and the borders' bends
  const names = new Map();
  const vertices = {};
  const name = (corner, label) => {
    const k = corner.join();
    if (!names.has(k)) {
      names.set(k, label);
      vertices[label] = [corner[0], corner[1]];
    }
    return names.get(k);
  };
  const pad = (n, digits) => String(n).padStart(digits, '0');
  const coast = coastOf(masses[order[0]]).map((corner, k) => name(corner, 'c' + pad(k + 1, 3)));
  const islands = {};
  const islandAt = (members) => {
    const named = NAMED_ISLANDS.find((isle) => members.includes(piece[Math.floor(isle.at[1]) * width + Math.floor(isle.at[0])]));
    return named?.name;
  };
  let unnamed = 0;
  for (const m of order.slice(1)) {
    const isle = islandAt(masses[m]) ?? 'isle' + ++unnamed;
    islands[isle] = coastOf(masses[m]).map((corner, k) => name(corner, isle + '_' + pad(k + 1, 2)));
  }
  const counters = { j: 0, b: 0 };
  const fresh = (corner, prefix, digits) =>
    names.get(corner.join()) ?? name(corner, prefix + pad(++counters[prefix], digits));
  const borders = {};
  const borderCount = {};
  for (const line of lines) {
    if (seaOf(line.left) || seaOf(line.right)) continue;
    const pair = [PROVINCE_OF[ids[line.left]], PROVINCE_OF[ids[line.right]]].sort();
    const base = pair.join('_');
    borderCount[base] = (borderCount[base] ?? 0) + 1;
    const run = line.run.map((corner, k) =>
      k === 0 || k === line.run.length - 1 ? fresh(corner, 'j', 2) : fresh(corner, 'b', 3),
    );
    borders[borderCount[base] === 1 ? base : `${base}_${borderCount[base]}`] = { between: pair, run };
  }
  const rings = {};
  for (const key of Object.values(PROVINCE_OF)) rings[key] = [];
  for (let n = 0; n < sizes.length; n++) {
    if (seaOf(n)) continue;
    rings[PROVINCE_OF[ids[n]]].push({ size: sizes[n], ring: ringOf(n, () => true).map((corner) => names.get(corner.join())) });
  }
  for (const key of Object.keys(rings)) rings[key] = rings[key].sort((a, b) => b.size - a.size).map((r) => r.ring);
  return { vertices, coast, islands, borders, rings };
}

/** The data module's text. @param {ReturnType<typeof bakeLoreRings>} baked */
export function ringsModule(baked) {
  const { vertices, coast, islands, borders, rings } = baked;
  const list = (names) => `[${names.map((n) => `'${n}'`).join(', ')}]`;
  const lines = [
    '// @ts-check',
    '// GENERATED by tools/loreTamriel/bakeLoreRings.mjs from the lore land (loreLandData.js); do not edit, re-run the bake.',
    '// Map squares on the lore grid; a vertex is a corner of the squares.',
    'export const LORE_RINGS = Object.freeze({',
    '  vertices: Object.freeze({',
    ...Object.entries(vertices).map(([n, [x, y]]) => `    ${n}: [${x}, ${y}],`),
    '  }),',
    `  coast: Object.freeze(${list(coast)}),`,
    '  islands: Object.freeze({',
    ...Object.entries(islands).map(([n, r]) => `    ${n}: Object.freeze(${list(r)}),`),
    '  }),',
    '  borders: Object.freeze({',
    ...Object.entries(borders).map(([n, b]) => `    ${n}: Object.freeze({ between: ${list(b.between)}, run: Object.freeze(${list(b.run)}) }),`),
    '  }),',
    '  rings: Object.freeze({',
    ...Object.entries(rings).map(([n, rs]) => `    ${n}: Object.freeze([${rs.map((r) => `Object.freeze(${list(r)})`).join(', ')}]),`),
    '  }),',
    '});',
    '',
  ];
  return lines.join('\n');
}

if (isMain(import.meta.url)) {
  const baked = bakeLoreRings();
  const out = fileURLToPath(new URL('../../src/world/tamriel/loreRingsData.js', import.meta.url));
  writeFileSync(out, ringsModule(baked));
  const count = (o) => Object.values(o).reduce((s, r) => s + r.length, 0);
  console.log(
    `${Object.keys(baked.vertices).length} vertices, coast ${baked.coast.length}, ${Object.keys(baked.islands).length} islands (${count(baked.islands)}), ${Object.keys(baked.borders).length} borders -> ${out}`,
  );
}
