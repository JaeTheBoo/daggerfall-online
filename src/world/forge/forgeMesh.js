// THE FORGE'S MESH: a block's geometry from its cell grid (forgeGrid.js) - floors, ceilings and walls where an open cell
// meets rock or a lower ceiling, the stairs' treads, risers and wells, a trim band at the foot and the head of every
// wall. Each face is drawn with the dungeon's own textures: it names a swappable archive (120, 122, 123, 124, 168 -
// world/dungeon/dungeonTextures.js remaps them per dungeon) and a record by its role, as every Daggerfall dungeon
// model does (0 and 1 walls, 2 floor, 3 ceiling, 4 trim). UVs run in world metres, so neighbouring faces meet without a
// seam. The answer is world/meshReader.js dfMeshToModel's shape, in the block's own frame (metres, y up), one model a
// storey. A face is front where (b - a) x (c - a) faces the viewer, as Daggerfall's own models are wound.
import { FORGE, CELL, FORGE_SIDES, openingCell } from './forgeGrid.js';

/** The texture roles, by record, in every swappable dungeon archive. */
export const FORGE_ROLE = Object.freeze({ wall: 0, wallAlt: 1, floor: 2, ceiling: 3, trim: 4 });
/** Metres a texture covers, and the trim bands' heights (m). */
export const FORGE_TILE_M = 3.2;
export const BASE_M = 0.4;
export const HEAD_M = 0.3;
/** A stair's steps: one storey down in this many. */
export const FORGE_STAIR_STEPS = 20;

const CELLS = FORGE.grid;
const CELL_M = FORGE.cellM;
const at = (x, z) => z * CELLS + x;
const inGrid = (x, z) => x >= 0 && x < CELLS && z >= 0 && z < CELLS;
const floorY = (level) => -level * FORGE.storeyM;

/** A growing mesh: its faces in buckets by texture, each wound to face its normal (the block's doors are built by it too). */
export function meshBuilder() {
  const buckets = new Map();
  const bucket = (archive, record) => {
    const key = `${archive}/${record}`;
    if (!buckets.has(key)) buckets.set(key, { archive, record, pos: [], nrm: [], uv: [], idx: [] });
    return buckets.get(key);
  };
  /** A quad p0..p3 (in order round its edge) facing `n`, with its four UVs. */
  function quad(tex, corners, n, uv) {
    const b = bucket(tex[0], tex[1]);
    const base = b.pos.length / 3;
    for (let k = 0; k < 4; k++) {
      b.pos.push(corners[k][0], corners[k][1], corners[k][2]);
      b.nrm.push(n[0], n[1], n[2]);
      b.uv.push(uv[k][0], uv[k][1]);
    }
    const edgeA = [corners[1][0] - corners[0][0], corners[1][1] - corners[0][1], corners[1][2] - corners[0][2]],
      edgeB = [corners[2][0] - corners[0][0], corners[2][1] - corners[0][1], corners[2][2] - corners[0][2]];
    const crossX = edgeA[1] * edgeB[2] - edgeA[2] * edgeB[1],
      crossY = edgeA[2] * edgeB[0] - edgeA[0] * edgeB[2],
      crossZ = edgeA[0] * edgeB[1] - edgeA[1] * edgeB[0];
    if (crossX * n[0] + crossY * n[1] + crossZ * n[2] >= 0)
      b.idx.push(base, base + 1, base + 2, base, base + 2, base + 3);
    else b.idx.push(base, base + 2, base + 1, base, base + 3, base + 2);
  }
  /** A triangle p0..p2 facing `n`, with its three UVs (a prop's gables, roofs and rocks). */
  function tri(tex, corners, n, uv) {
    const b = bucket(tex[0], tex[1]);
    const base = b.pos.length / 3;
    for (let k = 0; k < 3; k++) {
      b.pos.push(corners[k][0], corners[k][1], corners[k][2]);
      b.nrm.push(n[0], n[1], n[2]);
      b.uv.push(uv[k][0], uv[k][1]);
    }
    const edgeA = [corners[1][0] - corners[0][0], corners[1][1] - corners[0][1], corners[1][2] - corners[0][2]],
      edgeB = [corners[2][0] - corners[0][0], corners[2][1] - corners[0][1], corners[2][2] - corners[0][2]];
    const facing =
      (edgeA[1] * edgeB[2] - edgeA[2] * edgeB[1]) * n[0] +
      (edgeA[2] * edgeB[0] - edgeA[0] * edgeB[2]) * n[1] +
      (edgeA[0] * edgeB[1] - edgeA[1] * edgeB[0]) * n[2];
    if (facing >= 0) b.idx.push(base, base + 1, base + 2);
    else b.idx.push(base, base + 2, base + 1);
  }
  /** Packs the buckets into dfMeshToModel's shape, by texture in a fixed order. */
  function model() {
    const list = [...buckets.values()].sort((a, b) => a.archive - b.archive || a.record - b.record);
    const verts = list.reduce((n, b) => n + b.pos.length / 3, 0),
      tris = list.reduce((n, b) => n + b.idx.length, 0);
    const positions = new Float32Array(verts * 3),
      normals = new Float32Array(verts * 3),
      uvs = new Float32Array(verts * 2),
      indices = new Uint32Array(tris);
    const subMeshes = [];
    let vert = 0,
      i = 0;
    for (const b of list) {
      positions.set(b.pos, vert * 3);
      normals.set(b.nrm, vert * 3);
      uvs.set(b.uv, vert * 2);
      subMeshes.push({
        textureArchive: b.archive,
        textureRecord: b.record,
        startIndex: i,
        primitiveCount: b.idx.length / 3,
      });
      for (const k of b.idx) indices[i++] = k + vert;
      vert += b.pos.length / 3;
    }
    return { positions, normals, uvs, indices, subMeshes, doors: [] };
  }
  return { quad, tri, model };
}

/** A floor (`up`) or ceiling quad over a cell's square at `y`. */
function flatFace(mesh, tex, x, z, y, up) {
  const x0 = x * CELL_M,
    z0 = z * CELL_M,
    x1 = x0 + CELL_M,
    z1 = z0 + CELL_M;
  const corners = [
    [x0, y, z0],
    [x1, y, z0],
    [x1, y, z1],
    [x0, y, z1],
  ];
  mesh.quad(
    tex,
    corners,
    up ? [0, 1, 0] : [0, -1, 0],
    corners.map(([atX, , atZ]) => [atX / FORGE_TILE_M, atZ / FORGE_TILE_M]),
  );
}

/** A wall on a cell's `side` from `y0` up to `y1`, facing into the cell; its trims where it meets a floor (`foot`) or
 *  a ceiling (`head`). The texture's top meets `top`, so a wall's courses line up along a room. */
function wallFace(mesh, set, wallRec, x, z, side, y0, y1, { foot = false, head = false, top = y1 } = {}) {
  if (!(y1 - y0 > 1e-4)) return;
  const [dx, dz] = FORGE_SIDES[side];
  // the edge's two ends, left to right as the cell sees it
  const centreX = x * CELL_M + CELL_M / 2,
    centreZ = z * CELL_M + CELL_M / 2;
  const edgeX = centreX + (dx * CELL_M) / 2,
    edgeZ = centreZ + (dz * CELL_M) / 2;
  const leftX = edgeX - (dz * CELL_M) / 2,
    leftZ = edgeZ + (dx * CELL_M) / 2,
    rightX = edgeX + (dz * CELL_M) / 2,
    rightZ = edgeZ - (dx * CELL_M) / 2;
  const along = (atX, atZ) => (dx !== 0 ? atZ : atX) / FORGE_TILE_M;
  const n = [-dx, 0, -dz];
  const band = (low, high, rec) => {
    if (!(high - low > 1e-4)) return;
    const corners = [
      [leftX, low, leftZ],
      [rightX, low, rightZ],
      [rightX, high, rightZ],
      [leftX, high, leftZ],
    ];
    mesh.quad(
      [set, rec],
      corners,
      n,
      corners.map(([atX, atY, atZ]) => [along(atX, atZ), -(top - atY) / FORGE_TILE_M]),
    );
  };
  const low = foot ? Math.min(y1, y0 + BASE_M) : y0,
    high = head ? Math.max(low, y1 - HEAD_M) : y1;
  if (foot) band(y0, low, FORGE_ROLE.trim);
  band(low, high, wallRec);
  if (head) band(high, y1, FORGE_ROLE.trim);
}

/** A pillar's half width (m), and the room size (cells, each way) that takes a row of them. */
export const PILLAR_HALF_M = 0.35;
export const PILLAR_ROOM_CELLS = 4;

/** A square pillar at a cell corner, floor to ceiling, its four faces outward with trim at its foot and head. */
function pillarFaces(mesh, set, wallRec, cornerX, cornerZ, y0, y1) {
  const half = PILLAR_HALF_M;
  for (const [faceDx, faceDz] of FORGE_SIDES) {
    // the face's two ends, left to right as one facing it sees them
    const faceX = cornerX + faceDx * half,
      faceZ = cornerZ + faceDz * half;
    const leftX = faceX + faceDz * half,
      leftZ = faceZ - faceDx * half,
      rightX = faceX - faceDz * half,
      rightZ = faceZ + faceDx * half;
    const along = (atX, atZ) => (faceDx !== 0 ? atZ : atX) / FORGE_TILE_M;
    const band = (low, high, rec) => {
      if (!(high - low > 1e-4)) return;
      const corners = [
        [leftX, low, leftZ],
        [rightX, low, rightZ],
        [rightX, high, rightZ],
        [leftX, high, leftZ],
      ];
      mesh.quad(
        [set, rec],
        corners,
        [faceDx, 0, faceDz],
        corners.map(([atX, atY, atZ]) => [along(atX, atZ), -(y1 - atY) / FORGE_TILE_M]),
      );
    };
    band(y0, y0 + BASE_M, FORGE_ROLE.trim);
    band(y0 + BASE_M, y1 - HEAD_M, wallRec);
    band(y1 - HEAD_M, y1, FORGE_ROLE.trim);
  }
}

/** The corners a room's pillars stand on: every second inner corner of a room at least PILLAR_ROOM_CELLS each way, all
 *  four cells round it the room's own (no stairwell, no doorway); never a cave's uneven roof. */
export function pillarCorners(block, area) {
  if (area.shape === 'cave' || area.w < PILLAR_ROOM_CELLS || area.d < PILLAR_ROOM_CELLS) return [];
  const own = (x, z) => block.room[area.storey][at(x, z)] === area.id;
  const out = [];
  for (let z = area.z + 2; z < area.z + area.d - 1; z += 2)
    for (let x = area.x + 2; x < area.x + area.w - 1; x += 2)
      if (own(x, z) && own(x - 1, z) && own(x, z - 1) && own(x - 1, z - 1)) out.push([x * CELL_M, z * CELL_M]);
  return out;
}

/** A doorway's frame: the opening's half width, the jambs' depth into the corridor, and the lintel's underside (m). */
export const DOORWAY_HALF_M = 0.9;
export const JAMB_DEPTH_M = 0.3;
export const LINTEL_M = 2.8;

/** One face of a frame's solid, given by its four corners and its facing; UVs by the face's own plane. */
function solidFace(mesh, tex, corners, normal, top) {
  const flatFace = Math.abs(normal[1]) > 0.5;
  const uvOf = ([atX, atY, atZ]) =>
    flatFace
      ? [atX / FORGE_TILE_M, atZ / FORGE_TILE_M]
      : [(Math.abs(normal[0]) > 0.5 ? atZ : atX) / FORGE_TILE_M, -(top - atY) / FORGE_TILE_M];
  mesh.quad(tex, corners, normal, corners.map(uvOf));
}

/**
 * A doorway where a room meets a corridor: two jambs that narrow the cell's 3.2 m edge to 2 x DOORWAY_HALF_M, standing
 * JAMB_DEPTH_M into the corridor from the room's edge, and a lintel over the gap from LINTEL_M up to `height` (the
 * lower of the two ceilings).
 */
function doorFrame(mesh, set, wallRec, x, z, side, y, height) {
  const [dx, dz] = FORGE_SIDES[side];
  const acrossX = -dz,
    acrossZ = dx;
  const edgeX = x * CELL_M + CELL_M / 2 + (dx * CELL_M) / 2,
    edgeZ = z * CELL_M + CELL_M / 2 + (dz * CELL_M) / 2;
  const top = y + height;
  const point = (along, depth, atY) => [
    edgeX + acrossX * along + dx * depth,
    atY,
    edgeZ + acrossZ * along + dz * depth,
  ];
  const slab = (from, to, low, high, rec) => {
    const tex = [set, rec];
    const face = (fromA, fromDepth, toA, toDepth, normal) =>
      solidFace(
        mesh,
        tex,
        [
          point(fromA, fromDepth, low),
          point(toA, toDepth, low),
          point(toA, toDepth, high),
          point(fromA, fromDepth, high),
        ],
        normal,
        top,
      );
    face(from, 0, to, 0, [-dx, 0, -dz]); // the room's side
    face(from, JAMB_DEPTH_M, to, JAMB_DEPTH_M, [dx, 0, dz]); // the corridor's side
    face(from, 0, from, JAMB_DEPTH_M, [-acrossX, 0, -acrossZ]);
    face(to, 0, to, JAMB_DEPTH_M, [acrossX, 0, acrossZ]);
  };
  const half = CELL_M / 2;
  slab(-half, -DOORWAY_HALF_M, y, top, wallRec);
  slab(DOORWAY_HALF_M, half, y, top, wallRec);
  if (height > LINTEL_M + 1e-4) {
    slab(-DOORWAY_HALF_M, DOORWAY_HALF_M, y + LINTEL_M, top, FORGE_ROLE.trim);
    const under = [
      point(-DOORWAY_HALF_M, 0, y + LINTEL_M),
      point(DOORWAY_HALF_M, 0, y + LINTEL_M),
      point(DOORWAY_HALF_M, JAMB_DEPTH_M, y + LINTEL_M),
      point(-DOORWAY_HALF_M, JAMB_DEPTH_M, y + LINTEL_M),
    ];
    solidFace(mesh, [set, FORGE_ROLE.trim], under, [0, -1, 0], top);
  }
}

/** Which stair a cell is a landing of, on its storey, and the stair's own cell beside it. */
function landingOf(block, level, x, z) {
  for (const stair of block.stairs) {
    if (stair.top === level && stair.topLanding[0] === x && stair.topLanding[1] === z)
      return { st: stair, end: stair.cells[0], top: true };
    if (stair.top + 1 === level && stair.bottomLanding[0] === x && stair.bottomLanding[1] === z)
      return { st: stair, end: stair.cells[2], top: false };
  }
  return null;
}

/** A stair: its treads and risers, its well's walls and ceiling. */
function stairFaces(mesh, block, stair, set) {
  const [dx, dz] = FORGE_SIDES[stair.dir];
  const yTop = floorY(stair.top),
    yBottom = floorY(stair.top + 1);
  const shaftTop = yTop + FORGE.corridorH;
  const runM = CELL_M * FORGE.stairCells;
  const rise = (yTop - yBottom) / FORGE_STAIR_STEPS,
    tread = runM / FORGE_STAIR_STEPS;
  // the run's start edge: the top landing's side of its first cell
  const [c0x, c0z] = stair.cells[0];
  const startX = c0x * CELL_M + CELL_M / 2 - (dx * CELL_M) / 2,
    startZ = c0z * CELL_M + CELL_M / 2 - (dz * CELL_M) / 2;
  const half = CELL_M / 2;
  const across = [dz, -dx];
  const edge = (k) => [startX + dx * tread * k, startZ + dz * tread * k];
  for (let k = 0; k < FORGE_STAIR_STEPS; k++) {
    const [leftX, leftZ] = edge(k),
      [rightX, rightZ] = edge(k + 1);
    const y = yTop - rise * (k + 1);
    const leftOf = (atX, atZ, atY) => [atX + across[0] * half, atY, atZ + across[1] * half],
      rightOf = (atX, atZ, atY) => [atX - across[0] * half, atY, atZ - across[1] * half];
    const step = [
      leftOf(leftX, leftZ, y),
      rightOf(leftX, leftZ, y),
      rightOf(rightX, rightZ, y),
      leftOf(rightX, rightZ, y),
    ];
    mesh.quad(
      [set, FORGE_ROLE.floor],
      step,
      [0, 1, 0],
      step.map(([atX, , atZ]) => [atX / FORGE_TILE_M, atZ / FORGE_TILE_M]),
    );
    const riser = [
      leftOf(leftX, leftZ, y),
      rightOf(leftX, leftZ, y),
      rightOf(leftX, leftZ, y + rise),
      leftOf(leftX, leftZ, y + rise),
    ];
    mesh.quad(
      [set, FORGE_ROLE.trim],
      riser,
      [dx, 0, dz],
      riser.map(([atX, atY, atZ]) => [(dx !== 0 ? atZ : atX) / FORGE_TILE_M, -(shaftTop - atY) / FORGE_TILE_M]),
    );
  }
  // the well: side walls the whole height, a ceiling at the top storey's corridor height, and the lintel over the foot
  for (const [x, z] of stair.cells) {
    flatFace(mesh, [set, FORGE_ROLE.ceiling], x, z, shaftTop, false);
    for (let side = 0; side < 4; side++) {
      const [sdx, sdz] = FORGE_SIDES[side];
      if ((sdx === dx && sdz === dz) || (sdx === -dx && sdz === -dz)) continue;
      wallFace(mesh, set, FORGE_ROLE.wall, x, z, side, yBottom, shaftTop, { head: true, top: shaftTop });
    }
  }
  const [footX, footZ] = stair.cells[2];
  const footSide = FORGE_SIDES.findIndex(([a, b]) => a === dx && b === dz);
  const landingH = block.height[stair.top + 1][at(...stair.bottomLanding)];
  wallFace(mesh, set, FORGE_ROLE.wall, footX, footZ, footSide, yBottom + landingH, shaftTop, { top: shaftTop });
}

/**
 * THE BLOCK'S MESH, one model a storey: every open cell's floor and ceiling, its walls where it meets rock, the grid's
 * edge (but an opening's) or a lower ceiling, and every stair. `sets` names each room's archive and the corridors'
 * (`{ room: (id) => archive, corridor: archive }`); `alt(id)` whether a room's walls take the second wall record.
 */
export function forgeMeshes(block, { sets = { room: () => 122, corridor: 122 }, alt = () => false } = {}) {
  const out = [];
  for (let level = 0; level < block.storeys; level++) {
    const mesh = meshBuilder();
    const kind = block.kind[level],
      heights = block.height[level],
      room = block.room[level];
    const y = floorY(level);
    const opening = (x, z, side) =>
      block.openings.some(
        (gap) => gap.storey === level && gap.side === side && openingCell(gap.side, gap.cell).join() === `${x},${z}`,
      );
    for (let z = 0; z < CELLS; z++)
      for (let x = 0; x < CELLS; x++) {
        const k = kind[at(x, z)];
        if (k !== CELL.ROOM && k !== CELL.CORRIDOR) continue;
        const ceilH = heights[at(x, z)];
        const set = k === CELL.ROOM ? sets.room(room[at(x, z)]) : sets.corridor;
        const wallRec = k === CELL.ROOM && alt(room[at(x, z)]) ? FORGE_ROLE.wallAlt : FORGE_ROLE.wall;
        flatFace(mesh, [set, FORGE_ROLE.floor], x, z, y, true);
        flatFace(mesh, [set, FORGE_ROLE.ceiling], x, z, y + ceilH, false);
        const landing = landingOf(block, level, x, z);
        for (let side = 0; side < 4; side++) {
          const nextX = x + FORGE_SIDES[side][0],
            nextZ = z + FORGE_SIDES[side][1];
          if (!inGrid(nextX, nextZ)) {
            if (!opening(x, z, side))
              wallFace(mesh, set, wallRec, x, z, side, y, y + ceilH, { foot: true, head: true, top: y + ceilH });
            continue;
          }
          const nextKind = kind[at(nextX, nextZ)];
          if (nextKind === CELL.ROCK) {
            wallFace(mesh, set, wallRec, x, z, side, y, y + ceilH, { foot: true, head: true, top: y + ceilH });
            continue;
          }
          if (nextKind === CELL.STAIR) {
            const into = landing && landing.end[0] === nextX && landing.end[1] === nextZ;
            // into its own stair: open to the well's height; beside a well: a wall
            if (into)
              wallFace(mesh, set, wallRec, x, z, side, y + (landing.top ? FORGE.corridorH : ceilH), y + ceilH, {
                head: true,
                top: y + ceilH,
              });
            else wallFace(mesh, set, wallRec, x, z, side, y, y + ceilH, { foot: true, head: true, top: y + ceilH });
            continue;
          }
          const nextH = heights[at(nextX, nextZ)];
          if (nextH < ceilH)
            wallFace(mesh, set, wallRec, x, z, side, y + nextH, y + ceilH, { head: true, top: y + ceilH });
          if (kind[at(x, z)] === CELL.ROOM && nextKind === CELL.CORRIDOR)
            doorFrame(mesh, set, wallRec, x, z, side, y, Math.min(ceilH, nextH));
        }
      }
    for (const stair of block.stairs) if (stair.top === level) stairFaces(mesh, block, stair, sets.corridor);
    for (const area of block.rooms)
      if (area.storey === level)
        for (const [cornerX, cornerZ] of pillarCorners(block, area))
          pillarFaces(
            mesh,
            sets.room(area.id),
            alt(area.id) ? FORGE_ROLE.wallAlt : FORGE_ROLE.wall,
            cornerX,
            cornerZ,
            y,
            y + area.h,
          );
    out.push(mesh.model());
  }
  return out;
}
