// THE KIT'S CENSUS (tools/kitProbe.mjs reads it): what Daggerfall's own interior blocks are made of. A block is an 8 x 8
// grid of 6.4 m cells, and its pieces mostly fill one cell each at a quarter turn; a room piece spans several. The
// census cuts each block into CHUNKS: a cell, or the cells a room piece joins, with every object whose origin stands in
// them. Each chunk's open faces are measured on its own geometry: SOCKETS, each floor level a body walks out on and
// which of five spots along the face are open at it. A chunk whose action chains reach outside it, or that holds the
// way in, is marked as one that may not travel.
import { layoutRdbBlock } from '../../src/world/rdbLayout.js';
import { RDB_RESOURCE_TYPES } from '../../src/formats/blocksFile.js';
import { GLOBAL_SCALE } from '../../src/world/meshReader.js';
import { transformPoint, trs } from '../../src/world/mat4.js';
import { buildSoup, floorsAt, clear, headroom } from './kitRays.mjs';

export const KIT_CELL_M = 6.4;
export const KIT_GRID = 8;
/** Faces, as +x, -x, +z, -z, and the face across from each. */
export const KIT_DIRS = Object.freeze([
  [1, 0],
  [-1, 0],
  [0, 1],
  [0, -1],
]);
export const KIT_OPPOSITE = Object.freeze([1, 0, 3, 2]);
/** Where a face is asked along its length (m from the cell's middle), how far in (m), and the floor's height step (m):
 *  Daggerfall's floors stand on a 1.6 m step, and a face is named by the levels it opens at, not where along it. */
const SLOTS_M = Object.freeze([-1.6, -0.8, 0, 0.8, 1.6]);
const INSET_M = 0.6;
const STEP_M = 1.6;
/** A body's height (m): a floor with less headroom over it is no way out; nor one with no ceiling within ROOF_M (the
 *  top of a roof, out in the void). */
const BODY_M = 1.8;
const ROOF_M = 16;
/** How far a model's box must reach into a neighbouring cell (m) for its cells to join one chunk. */
const JOIN_M = 0.4;
/** Records that never leave their block: the way in (199.10), the entrance (199.8). */
const START_RECORDS = new Set([10, 8]);
const EXIT_DOOR_MODEL_ID = 70300;

const cellOf = (v) => Math.max(0, Math.min(KIT_GRID - 1, Math.floor(v / KIT_CELL_M)));
const objectXZ = (o) => [o.xPos * GLOBAL_SCALE, o.zPos * GLOBAL_SCALE];

/** The quarter turn `q` (DFU's yRotation += 512 q) as the matrix the layout's own model matrix uses for it. */
export function quarterMatrix(q) {
  return trs(0, 0, 0, 0, -90 * (((q % 4) + 4) % 4), 0);
}

/** A model's box in the block's frame, from its model's corners under its matrix. */
function boxOf(model, matrix) {
  if (!model?.positions?.length) return null;
  let lo = [Infinity, Infinity, Infinity],
    hi = [-Infinity, -Infinity, -Infinity];
  const p = model.positions;
  for (let i = 0; i < p.length; i += 3) {
    for (let k = 0; k < 3; k++) {
      lo[k] = Math.min(lo[k], p[i + k]);
      hi[k] = Math.max(hi[k], p[i + k]);
    }
  }
  const out = { min: [Infinity, Infinity, Infinity], max: [-Infinity, -Infinity, -Infinity] };
  for (const x of [lo[0], hi[0]])
    for (const y of [lo[1], hi[1]])
      for (const z of [lo[2], hi[2]]) {
        const w = transformPoint(matrix, x, y, z);
        for (let k = 0; k < 3; k++) {
          out.min[k] = Math.min(out.min[k], w[k]);
          out.max[k] = Math.max(out.max[k], w[k]);
        }
      }
  return out;
}

/** The objects of an RDB block, in its own order. */
const objectsOf = (rdb) => (rdb?.objectRootList ?? []).flatMap((r) => r.rdbObjects ?? []);

/** The positions an object's action chain names: a model's next and previous, a flat's next. */
function linksOf(o) {
  if (o.type === RDB_RESOURCE_TYPES.Model) {
    const a = o.resources?.modelResource?.actionResource;
    return [a?.nextObjectOffset, a?.previousObjectOffset];
  }
  if (o.type === RDB_RESOURCE_TYPES.Flat) return [o.resources?.flatResource?.nextObjectOffset];
  return [];
}

/**
 * One block's chunks. `dfBlock` as BlocksFile.getBlock answers it; `getModel(id)` the host's model reader. Answers
 * `[{ block, letter, cells: [[gx, gz]...], objects, placements, keep }]`: `keep` false for a chunk that may not travel.
 */
export function blockChunks(name, dfBlock, getModel) {
  const rdb = dfBlock.rdbBlock;
  const lay = layoutRdbBlock(dfBlock, 0, false, getModel);
  const parent = Array.from({ length: KIT_GRID * KIT_GRID }, (_, i) => i);
  const find = (i) => (parent[i] === i ? i : (parent[i] = find(parent[i])));
  const join = (a, b) => {
    parent[find(a)] = find(b);
  };
  const models = [...lay.placements, ...lay.actionDoors.map((d) => ({ ...d, door: true }))];
  for (const p of models) {
    const box = boxOf(getModel(p.modelIdNum), p.matrix);
    if (!box) continue;
    const home = cellOf(p.matrix[12]) + KIT_GRID * cellOf(p.matrix[14]);
    const x0 = cellOf(box.min[0] + JOIN_M),
      x1 = cellOf(box.max[0] - JOIN_M);
    const z0 = cellOf(box.min[2] + JOIN_M),
      z1 = cellOf(box.max[2] - JOIN_M);
    for (let gx = x0; gx <= x1; gx++) for (let gz = z0; gz <= z1; gz++) join(home, gx + KIT_GRID * gz);
  }
  const groups = new Map();
  for (let i = 0; i < KIT_GRID * KIT_GRID; i++) {
    const r = find(i);
    if (!groups.has(r)) groups.set(r, { cells: [], objects: [], placements: [] });
    groups.get(r).cells.push([i % KIT_GRID, Math.floor(i / KIT_GRID)]);
  }
  const groupOfCell = (gx, gz) => groups.get(find(gx + KIT_GRID * gz));
  const owner = new Map(); // object position -> group
  for (const o of objectsOf(rdb)) {
    const [x, z] = objectXZ(o);
    const g = groupOfCell(cellOf(x), cellOf(z));
    g.objects.push(o);
    owner.set(o.position, g);
  }
  for (const p of models) groupOfCell(cellOf(p.matrix[12]), cellOf(p.matrix[14])).placements.push(p);
  const acting = new Set([...lay.actionLinks.keys()]);
  const out = [];
  for (const g of groups.values()) {
    let keep = true;
    for (const o of g.objects) {
      if (o.type === RDB_RESOURCE_TYPES.Flat && o.resources?.flatResource?.textureArchive === 199 && START_RECORDS.has(o.resources.flatResource.textureRecord)) keep = false;
      if (o.type === RDB_RESOURCE_TYPES.Model && rdb.modelReferenceList[o.resources.modelResource.modelIndex]?.modelIdNum === EXIT_DOOR_MODEL_ID) keep = false;
      for (const k of linksOf(o)) if (acting.has(k) && owner.get(k) !== g) keep = false;
    }
    // a chain from outside that names one of this chunk's objects
    for (const o of objectsOf(rdb)) if (owner.get(o.position) !== g) for (const k of linksOf(o)) if (acting.has(k) && owner.get(k) === g) keep = false;
    // a model tilted on x or z keeps its own turn: a quarter turn of its chunk is no longer a change of its yaw alone
    const tilted = g.objects.some((o) => o.type === RDB_RESOURCE_TYPES.Model && (o.resources.modelResource.xRotation || o.resources.modelResource.zRotation));
    out.push({ block: name, letter: name[0].toUpperCase(), cells: g.cells, objects: g.objects, placements: g.placements, refs: rdb.modelReferenceList, keep, tilted });
  }
  return out;
}

/** A chunk's cells' box: its lowest and highest cell on each axis. */
export function cellBox(cells) {
  const xs = cells.map((c) => c[0]),
    zs = cells.map((c) => c[1]);
  return { x0: Math.min(...xs), x1: Math.max(...xs), z0: Math.min(...zs), z1: Math.max(...zs) };
}

/**
 * The transform that takes a chunk from where its block stands it to `turn` quarter turns about its own cells' box,
 * that box's low corner at cell (tx, tz): `point(x, z)` in metres, `cell(gx, gz)` for a cell, and the matrix to put
 * before each model's own.
 */
export function chunkTransform(cells, turn, tx = 0, tz = 0) {
  const b = cellBox(cells);
  const w = b.x1 - b.x0 + 1,
    d = b.z1 - b.z0 + 1;
  const odd = turn % 2 === 1;
  const w2 = odd ? d : w,
    d2 = odd ? w : d;
  const pivot = [((b.x0 + b.x1 + 1) / 2) * KIT_CELL_M, ((b.z0 + b.z1 + 1) / 2) * KIT_CELL_M];
  const to = [(tx + w2 / 2) * KIT_CELL_M, (tz + d2 / 2) * KIT_CELL_M];
  const R = quarterMatrix(turn);
  const point = (x, z) => {
    const r = transformPoint(R, x - pivot[0], 0, z - pivot[1]);
    return [r[0] + to[0], r[2] + to[1]];
  };
  const cell = (gx, gz) => {
    const p = point((gx + 0.5) * KIT_CELL_M, (gz + 0.5) * KIT_CELL_M);
    return [Math.floor(p[0] / KIT_CELL_M), Math.floor(p[1] / KIT_CELL_M)];
  };
  // the matrix that moves a model's placed matrix: back to the pivot, the turn, out to the target
  const matrix = (m) => {
    const back = trs(-pivot[0], 0, -pivot[1], 0, 0, 0);
    const out = trs(to[0], 0, to[1], 0, 0, 0);
    return mul(out, mul(R, mul(back, m)));
  };
  return { point, cell, matrix, w: w2, d: d2 };
}

/** 4x4 column-major product a * b. */
function mul(a, b) {
  const o = new Array(16).fill(0);
  for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k];
  return o;
}

/**
 * A chunk's sockets at a turn: for each of its cells' faces that open onto a cell it does not hold, each floor level a
 * body walks out on, and which of five spots along the face are open at it - `level:bits`, levels ascending. Answers `[{ cell: [ox, oz], dir, key }]`, cells counted from the
 * turned box's low corner; `key` '' for a closed face.
 */
export function chunkSockets(chunk, turn, getModel) {
  const T = chunkTransform(chunk.cells, turn);
  const soup = buildSoup(
    chunk.placements.filter((p) => !p.door).map((p) => ({ modelIdNum: p.modelIdNum, matrix: T.matrix(p.matrix) })),
    getModel,
  );
  const held = new Set(chunk.cells.map(([gx, gz]) => T.cell(gx, gz).join(',')));
  const out = [];
  for (const key of held) {
    const [ox, oz] = key.split(',').map(Number);
    KIT_DIRS.forEach(([dx, dz], dir) => {
      if (held.has(`${ox + dx},${oz + dz}`)) return;
      const cx = (ox + 0.5) * KIT_CELL_M,
        cz = (oz + 0.5) * KIT_CELL_M;
      const edge = KIT_CELL_M / 2;
      const ways = new Map(); // level -> the samples along the face open at it, as bits
      SLOTS_M.forEach((s, sample) => {
        const along = dx !== 0 ? [0, s] : [s, 0];
        const px = cx + dx * (edge - INSET_M) + along[0],
          pz = cz + dz * (edge - INSET_M) + along[1];
        for (const fy of soup.n ? floorsAt(soup, px, pz) : []) {
          const room = headroom(soup, px, fy, pz);
          if (room < BODY_M || room > ROOF_M) continue;
          const y = fy + 1;
          if (!clear(soup, [px, y, pz], [px + dx * (INSET_M + 0.3), y, pz + dz * (INSET_M + 0.3)])) continue;
          const level = Math.round(fy / STEP_M);
          ways.set(level, (ways.get(level) ?? 0) | (1 << sample));
        }
      });
      out.push({ cell: [ox, oz], dir, key: [...ways].sort((a, b) => a[0] - b[0]).map(([level, bits]) => `${level}:${bits}`).join(',') });
    });
  }
  return out;
}

/**
 * Is a one-cell chunk joined inside? Its floor sampled on a grid and flooded (a step no higher than a stair's, nothing
 * between), every opening its sockets show reaches every other. A chunk joined inside passes a body from any face it
 * opens to any other, so a run of them joined face to face is a walk. Rock, with no opening, is joined.
 */
export function joinedInside(chunk, turn, getModel) {
  const T = chunkTransform(chunk.cells, turn);
  const soup = buildSoup(
    chunk.placements.filter((p) => !p.door).map((p) => ({ modelIdNum: p.modelIdNum, matrix: T.matrix(p.matrix) })),
    getModel,
  );
  const step = 0.8,
    n = Math.round(KIT_CELL_M / step);
  const nodes = [];
  const cols = [];
  for (let iz = 0; iz < n; iz++)
    for (let ix = 0; ix < n; ix++) {
      const x = (ix + 0.5) * step,
        z = (iz + 0.5) * step;
      const here = [];
      for (const fy of soup.n ? floorsAt(soup, x, z) : []) {
        const room = headroom(soup, x, fy, z);
        if (room < BODY_M || room > ROOF_M) continue;
        here.push(nodes.length);
        nodes.push([x, fy, z]);
      }
      cols.push(here);
    }
  const parent = nodes.map((_, i) => i);
  const find = (i) => (parent[i] === i ? i : (parent[i] = find(parent[i])));
  for (let iz = 0; iz < n; iz++)
    for (let ix = 0; ix < n; ix++)
      for (const [jx, jz] of [
        [ix + 1, iz],
        [ix, iz + 1],
      ]) {
        if (jx >= n || jz >= n) continue;
        for (const a of cols[iz * n + ix])
          for (const b of cols[jz * n + jx]) {
            const [ax, ay, az] = nodes[a],
              [bx, by, bz] = nodes[b];
            if (Math.abs(ay - by) > 0.85) continue;
            const y = Math.max(ay, by) + 0.6;
            if (clear(soup, [ax, y, az], [bx, y, bz])) parent[find(a)] = find(b);
          }
      }
  // each open face's openings: the node nearest the face at the opening's level
  const ports = new Set();
  for (const s of chunkSockets(chunk, turn, getModel)) {
    if (!s.key) continue;
    const [dx, dz] = KIT_DIRS[s.dir];
    for (const part of s.key.split(',')) {
      const level = Number(part.split(':')[0]);
      let best = -1,
        score = Infinity;
      nodes.forEach(([x, y, z], i) => {
        const toFace = dx > 0 ? KIT_CELL_M - x : dx < 0 ? x : dz > 0 ? KIT_CELL_M - z : z;
        const off = Math.abs(y - level * STEP_M);
        if (toFace > 1.2 || off > 1) return;
        if (toFace + off < score) {
          score = toFace + off;
          best = i;
        }
      });
      if (best < 0) return false;
      ports.add(find(best));
    }
  }
  return ports.size <= 1;
}
