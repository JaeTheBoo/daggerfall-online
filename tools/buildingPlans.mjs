// THE BUILDING FORGE'S PLANS, MEASURED: for each town building (ARCH3D's models under 1000 that a block places), its box,
// its doors and their picture, the pictures its walls (glass aside) and roofs wear most and its glass, and its plan -
// where it stands, read on a 0.4 m grid and gathered into wings. A wing is a run of squares whose top rises smoothly (a roof's slope, a flat top):
// solid from the ground, covered over an open way (an arch), or a platform under the ground's probe (a stoop). Each has
// its eaves (lowest top), its ridge (highest top) and its rectangles in squares ([column0, row0, column1, row1]); a
// flight of steps keeps one tread a rectangle, its top after them. Read once off the freeware's ARCH3D and TEXTURE
// files. Numbers only: where a building stands and how high, never a face of it.
//
//   ARENA2_PATH=... node tools/buildingPlans.mjs            prints the module
//   ARENA2_PATH=... node tools/buildingPlans.mjs --write    writes src/world/buildings/buildingTable.js (kept compact)
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { Arch3dFile } from '../src/formats/arch3dFile.js';
import { TextureFile, texName } from '../src/formats/textureFile.js';
import { BlocksFile } from '../src/formats/blocksFile.js';
import { dfMeshToModel } from '../src/world/meshReader.js';
import { isExteriorWindow } from '../src/world/climateSwaps.js';
import { measureDoors } from './lib/forgeDoors.mjs';
import { measureRoofs } from './lib/forgeRoofs.mjs';
import { measureSheets } from './lib/forgeSheets.mjs';
import { wingWalls, wallsWorn, measurePanes } from './lib/forgeWalls.mjs';
import { subMeshDoorType, DOOR_TYPE } from '../src/world/meshReader.js';

const MODULE = 'src/world/buildings/buildingTable.js';
/** The plan's square (m). */
export const PLAN_CELL_M = 0.4;
/** A face lies level where its normal's rise passes this; a wing whose squares' tops lie level this share or more of
 *  them climbs by treads. */
const LEVEL = 0.999;
const TREADS = 0.8;
/** A wing whose top rises more than this (m) is pitched. */
const PITCHED_M = 0.5;
/** A rectangle keeps its own wall picture where it wears it over this much (m²) and this share of its walls. */
const RECT_WALL = [4, 0.6];
/** A level mass deeper than this over a walker's height of air (m) is a block's, not a roof. */
const STOREY_M = 2.5;
/** An underside this much (m) or more under the top over it is a vault's ceiling, deeper than a roof's slab. */
const VAULT_M = 0.5;
/** A rim stands over a flat wing's top from this much to this much (m): a parapet's height, never a storey's. */
const RIM_M = [0.15, 1.5];
/** A covered way's rectangles each keep to a step this high (m) of its underside. */
const LOW_STEP_M = 0.4;
/** A vault's ceiling stepping no more than this (m) from square to square is one rectangle's. */
const VAULT_STEP_M = 0.2;
const toMm = (value) => Math.round(value * 1000) / 1000 || 0;
const toCm = (value) => Math.round(value * 100) / 100 || 0;
/** A square's four neighbours, as steps of column and row. */
const SIDES = [
  [1, 0],
  [-1, 0],
  [0, 1],
  [0, -1],
];

/** Whether a face (three points) lies level. */
function levelFace(points) {
  if (!points) return false;
  const [edgeB, edgeC] = [1, 2].map((k) => points[k].map((value, axis) => value - points[0][axis]));
  const normal = [
    edgeB[1] * edgeC[2] - edgeB[2] * edgeC[1],
    edgeB[2] * edgeC[0] - edgeB[0] * edgeC[2],
    edgeB[0] * edgeC[1] - edgeB[1] * edgeC[0],
  ];
  return Math.abs(normal[1]) > LEVEL * Math.hypot(...normal);
}

/** A ray from `from` along one axis (`axis`, `sign`) against triangles: the distances to every face it meets, each
 *  face it meets pushed to `met` in the same order where one is given. */
function crossings(tris, from, axis, sign, met = null) {
  const out = [];
  const [first, second] = [0, 1, 2].filter((other) => other !== axis);
  for (const tri of tris) {
    // The triangle's shadow on the plane across the ray, and whether the ray's foot lies in it.
    const side = (from0, to0) =>
      (to0[first] - from0[first]) * (from[second] - from0[second]) -
      (to0[second] - from0[second]) * (from[first] - from0[first]);
    const sideA = side(tri[0], tri[1]),
      sideB = side(tri[1], tri[2]),
      sideC = side(tri[2], tri[0]);
    if ((sideA < 0 || sideB < 0 || sideC < 0) && (sideA > 0 || sideB > 0 || sideC > 0)) continue;
    const area = sideA + sideB + sideC;
    if (Math.abs(area) < 1e-12) continue;
    const at = (tri[0][axis] * sideB + tri[1][axis] * sideC + tri[2][axis] * sideA) / area;
    const reach = (at - from[axis]) * sign;
    if (reach > 1e-6) {
      out.push(reach);
      met?.push(tri);
    }
  }
  return out;
}

/** One building's measure, or null for an id ARCH3D lacks. */
export function measureBuilding(arch, sizeOf, id) {
  const index = arch.getRecordIndex(id);
  if (index < 0) return null;
  const mesh = arch.getMesh(index);
  const model = dfMeshToModel(mesh, () => ({ width: 1, height: 1 }));
  const corner = (k) => [model.positions[k * 3], model.positions[k * 3 + 1], model.positions[k * 3 + 2]];
  const min = [Infinity, Infinity, Infinity],
    max = [-Infinity, -Infinity, -Infinity];
  for (let k = 0; k < model.positions.length / 3; k++)
    corner(k).forEach(
      (value, axis) => ([min[axis], max[axis]] = [Math.min(min[axis], value), Math.max(max[axis], value)]),
    );
  const tris = [],
    downward = new Set();
  const wall = new Map(),
    roof = new Map(),
    under = new Map(),
    worn = new Map(),
    faces = [];
  const all = model.subMeshes.flatMap((sub) =>
    Array.from({ length: sub.primitiveCount }, (_, tri) => ({
      points: [0, 1, 2].map((k) => corner(model.indices[sub.startIndex + tri * 3 + k])),
      key: `${sub.textureArchive}.${sub.textureRecord}`,
      down: model.normals[model.indices[sub.startIndex + tri * 3] * 3 + 1] < 0,
    })),
  );
  // A sail's faces stand as a sheet: from the ground the plan would read it a wall to its top.
  const sheets = measureSheets(all);
  const inSheet = new Set(sheets.flatMap((sheet) => sheet.faces));
  for (const face of all) {
    if (inSheet.has(face)) continue;
    const { points, key, down } = face;
    tris.push(points);
    if (down) downward.add(points);
    const edgeB = points[1].map((value, axis) => value - points[0][axis]),
      edgeC = points[2].map((value, axis) => value - points[0][axis]);
    const normal = [
      edgeB[1] * edgeC[2] - edgeB[2] * edgeC[1],
      edgeB[2] * edgeC[0] - edgeB[0] * edgeC[2],
      edgeB[0] * edgeC[1] - edgeB[1] * edgeC[0],
    ];
    const area = Math.hypot(...normal) / 2;
    const kind = Math.abs(normal[1]) / (area * 2 || 1) > 0.3 ? roof : wall;
    kind.set(key, (kind.get(key) ?? 0) + area);
    worn.set(key, (worn.get(key) ?? 0) + area);
    faces.push({ points, key });
    if (normal[1] / (area * 2 || 1) < -0.15) under.set(key, (under.get(key) ?? 0) + area);
  }
  const look = (key) => {
    const [archive, record] = key.split('.').map(Number);
    return [archive, record, ...sizeOf(archive, record)];
  };
  const most = (areas, count) =>
    [...areas]
      .sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))
      .slice(0, count)
      .map(([key]) => look(key));
  const keyOf = new Map(faces.map(({ points, key }) => [points, key]));
  const isGlass = (key) => isExteriorWindow(...key.split('.').map(Number));
  // The pictures the walls and the roofs wear most, and a list's place for any other a wing or a piece wears.
  const walls = most(new Map([...wall].filter(([key]) => !isGlass(key))), 2);
  const roofs = most(roof, 2);
  const placeIn = (list) => (picture) => {
    const at = list.findIndex((other) => other[0] === picture[0] && other[1] === picture[1]);
    return at >= 0 ? at : list.push(picture) - 1;
  };
  const wallAt = placeIn(walls),
    roofAt = placeIn(roofs);
  // The plan: each square's kind (0 open, 1 solid from the ground, 2 covered over an open way), its low and its top.
  const columns = Math.max(1, Math.round((max[0] - min[0]) / PLAN_CELL_M)),
    rows = Math.max(1, Math.round((max[2] - min[2]) / PLAN_CELL_M));
  const stepX = (max[0] - min[0]) / columns,
    stepZ = (max[2] - min[2]) / rows;
  const probe = min[1] + Math.min(0.6, (max[1] - min[1]) * 0.3);
  const level = tris.filter(
    (tri) => Math.min(...tri.map((point) => point[1])) <= probe && Math.max(...tri.map((point) => point[1])) >= probe,
  );
  // The roof pieces wear their own pictures, and their undersides the soffit's.
  const pieces = measureRoofs(faces);
  const inRoof = (x, z) =>
    pieces.some(({ outline }) => {
      for (let k = 0; k < outline.length; k += 2) {
        const [x0, z0, x1, z1] = [outline[k], outline[k + 1], ...outline.slice((k + 2) % outline.length).slice(0, 2)];
        if ((x1 - x0) * (z - z0) - (z1 - z0) * (x - x0) < -1e-3 * Math.hypot(x1 - x0, z1 - z0)) return false;
      }
      return true;
    });
  const cells = [];
  for (let row = 0; row < rows; row++) {
    const z = min[2] + (row + 0.5) * stepZ;
    const band = level.filter(
      (tri) =>
        Math.min(...tri.map((point) => point[2])) <= z + stepZ &&
        Math.max(...tri.map((point) => point[2])) >= z - stepZ,
    );
    for (let column = 0; column < columns; column++) {
      const x = min[0] + (column + 0.5) * stepX;
      const at = [x + 1e-4, probe + 1e-4, z + 2e-4];
      // Inside where a ray crosses an odd count of faces, read four ways: two will do, for a wall left open at its ends.
      const votes = [
        crossings(band, at, 0, 1),
        crossings(band, at, 0, -1),
        crossings(level, at, 2, 1),
        crossings(level, at, 2, -1),
      ].filter((hits) => hits.length % 2).length;
      const over = [];
      const up = crossings(tris, [x + 1e-4, min[1] + 0.05, z + 2e-4], 1, 1, over);
      const met = [];
      const down = crossings(tris, [x + 1e-4, max[1] + 1, z + 2e-4], 1, -1, met);
      const top = down.length ? max[1] + 1 - Math.min(...down) : null;
      // The top of the mass standing from the ground: under a slab no thicker than an eave (a roof's overhang), the
      // next face down past its underside - a terrace under a roof stands to its own top. A thicker mass over it (a
      // tower's crown) stands from the ground.
      const order = down.map((reach, k) => [reach, downward.has(met[k]), met[k]]).sort((a, b) => a[0] - b[0]);
      const lastUnder = order.findLastIndex(([, faceDown]) => faceDown);
      const below =
        lastUnder < 0 ? null : order.slice(lastUnder + 1).find(([reach]) => reach > order[lastUnder][0] + 0.3);
      const thin = lastUnder >= 0 && order[lastUnder][0] - order[0][0] <= 0.6;
      // A deeper roof with a walker's height of air under it covers a ledge too: its roof is the roof plan's. A level
      // mass deeper than a storey over the air is a block's own (a tower over a passage in it): it stands to its top.
      const aired =
        below &&
        below[0] - order[lastUnder][0] >= 1.8 &&
        !(levelFace(order[0][2]) && order[lastUnder][0] - order[0][0] > STOREY_M);
      const beneath = (thin || aired) && below && max[1] + 1 - below[0] - min[1] > 0.1;
      const stand = beneath ? max[1] + 1 - below[0] : top;
      // The underside over its floor, where the mass over it is deeper than a roof's slab (a vault's ceiling), or a
      // sloped underside a little over a floor (a vault's haunch springing from it), read again beside a vault.
      const ceiling = lastUnder >= 0 && below && !thin ? max[1] + 1 - order[lastUnder][0] : null;
      const vaulted = ceiling !== null && top - ceiling > VAULT_M && (aired || !levelFace(order[lastUnder][2]));
      const low = up.length ? min[1] + 0.05 + Math.min(...up) : null;
      // The faces met first going up all face down: an underside over open ground, not a mass's top seen from within.
      const under = up.length > 0 && up.every((reach, k) => reach > Math.min(...up) + 0.01 || downward.has(over[k]));
      // Covered: an underside over an open way at a walker's height, thicker than a roof's eave (an eave is the
      // roof's own). It stays open whatever the inside test says: a gate's passage is open at both ends.
      const covered = under && top !== null && low - min[1] > 1.8 && top - low > 0.6;
      // Low: a step or a platform under the ground probe, a hand or more high.
      const lowStand = stand !== null && stand - min[1] > 0.1 && stand < probe;
      const kind = covered ? 2 : votes >= 2 && stand !== null && stand - min[1] > 0.1 ? 1 : lowStand ? 3 : 0;
      // The picture its top wears: the face it stands to.
      const topFace = kind !== 2 && beneath ? below[2] : order[0]?.[2];
      const topKey = keyOf.get(topFace);
      cells.push({
        kind,
        low,
        top: kind === 2 ? top : stand,
        worn: topKey,
        level: levelFace(topFace),
        column,
        row,
        ...(kind === 1 && vaulted && inRoof(x, z)
          ? { ceiling, floor: max[1] + 1 - below[0], vault: aired, under: keyOf.get(order[lastUnder][2]) }
          : {}),
      });
    }
  }
  const at = (column, row) =>
    column < 0 || row < 0 || column >= columns || row >= rows ? null : cells[row * columns + column];
  // A vault: squares under a measured roof standing to a floor a walker's height under a deep underside. A haunch
  // beside one on its floor is the vault's too; each stands to its floor, and its ceiling is kept for the vault.
  for (let changed = true; changed;) {
    changed = false;
    for (const cell of cells) {
      if (cell.ceiling === undefined || cell.vault) continue;
      const beside = SIDES.map(([stepColumn, stepRow]) => at(cell.column + stepColumn, cell.row + stepRow)).some(
        (next) => next?.vault && Math.abs(next.floor - cell.floor) < 0.05,
      );
      if (!beside) continue;
      Object.assign(cell, { top: cell.floor, vault: true });
      changed = true;
    }
  }
  // Wings: squares of one kind, joined where their tops (and a covered way's lows) run on smoothly.
  const wingOf = new Array(cells.length).fill(-1);
  const wings = [];
  for (const start of cells) {
    if (!start.kind || wingOf[start.row * columns + start.column] !== -1) continue;
    const members = [start],
      id2 = wings.length;
    wingOf[start.row * columns + start.column] = id2;
    for (let k = 0; k < members.length; k++) {
      const here = members[k];
      for (const [stepColumn, stepRow] of SIDES) {
        const next = at(here.column + stepColumn, here.row + stepRow);
        if (!next || next.kind !== here.kind || wingOf[next.row * columns + next.column] !== -1) continue;
        if (Math.abs(next.top - here.top) > 0.6 || (here.kind === 2 && Math.abs(next.low - here.low) > 0.45)) continue;
        wingOf[next.row * columns + next.column] = id2;
        members.push(next);
      }
    }
    // A covered way a single square thin is a roof's lip (a dormer's, a gable's), not a way: left to the roof. One
    // beside another covered way at its low is that way's edge (a parapet over a gate's mouth) and stays.
    const spanOf = (pick) => Math.max(...members.map(pick)) - Math.min(...members.map(pick)) + 1;
    const thin =
      start.kind === 2 &&
      Math.min(
        spanOf((cell) => cell.column),
        spanOf((cell) => cell.row),
      ) < 2;
    const edge =
      thin &&
      members.some((cell) =>
        SIDES.some(([stepColumn, stepRow]) => {
          const next = at(cell.column + stepColumn, cell.row + stepRow);
          return (
            next?.kind === 2 &&
            wingOf[next.row * columns + next.column] !== id2 &&
            Math.abs(next.low - cell.low) <= 0.45
          );
        }),
      );
    if (thin && !edge) {
      for (const cell of members) wingOf[cell.row * columns + cell.column] = -2;
      continue;
    }
    wings.push(members);
  }
  const wingAt = (x, z) => {
    const [column, row] = [Math.floor((x - min[0]) / stepX), Math.floor((z - min[2]) / stepZ)];
    return column < 0 || row < 0 || column >= columns || row >= rows ? -1 : wingOf[row * columns + column];
  };
  const notWall = (key) => isGlass(key) || subMeshDoorType(...key.split('.').map(Number)) !== DOOR_TYPE.NONE;
  const wallWorn = wingWalls(faces, wingAt, notWall);
  const plan = wings.map((members, wing) => {
    const rects = [],
      lows = [];
    const taken = new Set();
    const tops = members.map((cell) => cell.top);
    // A wing that climbs from near the ground, or climbs by level treads, is a flight of steps: its rectangles keep
    // to one tread's height each.
    const treads = members.filter((cell) => cell.level).length >= members.length * TREADS;
    const climb = Math.max(...tops) - Math.min(...tops);
    const fromGround = Math.min(...tops) - min[1] < 1.2 && climb > 1;
    // A covered way climbing by level treads is a flight over a passage (a covered stair).
    const steps = members[0].kind === 2 ? treads && climb > PITCHED_M : fromGround || (treads && climb > PITCHED_M);
    // A covered way's rectangles keep to one step of its underside each (a crown's corbel stepping out).
    const covered = members[0].kind === 2;
    const wingLow = covered ? Math.min(...members.map((cell) => cell.low)) : 0;
    const tread = (cell) =>
      `${steps ? Math.round((cell.top - min[1]) / 0.2) : 0}:${
        covered ? Math.floor((cell.low - wingLow) / LOW_STEP_M + 1e-6) : 0
      }`;
    const mine = (column, row, like) =>
      wingOf[row * columns + column] === wing &&
      !taken.has(row * columns + column) &&
      tread(cells[row * columns + column]) === like;
    for (const cell of members.slice().sort((a, b) => a.row - b.row || a.column - b.column)) {
      const like = tread(cell);
      if (!mine(cell.column, cell.row, like)) continue;
      let right = cell.column;
      while (right + 1 < columns && mine(right + 1, cell.row, like)) right++;
      let bottom = cell.row;
      const rowFree = (row) => {
        for (let column = cell.column; column <= right; column++) if (!mine(column, row, like)) return false;
        return true;
      };
      while (bottom + 1 < rows && rowFree(bottom + 1)) bottom++;
      for (let row = cell.row; row <= bottom; row++)
        for (let column = cell.column; column <= right; column++) taken.add(row * columns + column);
      const rect = [cell.column, cell.row, right + 1, bottom + 1];
      // A flight from the ground stands each tread at its step; one climbing by treads, at its squares' lowest top.
      let lowest = Infinity;
      for (let row = cell.row; row <= bottom; row++)
        for (let column = cell.column; column <= right; column++)
          lowest = Math.min(lowest, cells[row * columns + column].top);
      const stepTop = fromGround ? Math.min(max[1], min[1] + Number(like.split(':')[0]) * 0.2) : lowest;
      rects.push(steps ? [...rect, toCm(stepTop)] : rect);
      if (covered) {
        let under = Infinity;
        for (let row = cell.row; row <= bottom; row++)
          for (let column = cell.column; column <= right; column++)
            under = Math.min(under, cells[row * columns + column].low);
        lows.push(toCm(under));
      }
    }
    // The picture most of its squares' tops wear, and its walls'.
    const topWorn = new Map();
    for (const cell of members) if (cell.worn) topWorn.set(cell.worn, (topWorn.get(cell.worn) ?? 0) + 1);
    return {
      ...(members[0].kind === 2 ? { low: toCm(Math.min(...members.map((cell) => cell.low))) } : {}),
      ...(lows.some((low) => low !== lows[0]) ? { lows } : {}),
      ...(members[0].kind === 3 ? { platform: true } : {}),
      ...(steps ? { steps } : {}),
      eaves: toCm(Math.min(...tops)),
      ridge: toCm(Math.max(...tops)),
      rects,
      ...(wallWorn.has(wing) ? { wall: wallAt(look(wallWorn.get(wing))) } : {}),
      ...(topWorn.size ? { top: roofAt(most(topWorn, 1)[0]) } : {}),
    };
  });
  // A rectangle whose walls wear another picture than its wing's, most of them and a door's breadth or more (a gate's
  // leaf standing open against its passage), keeps its own.
  const rectOf = new Array(cells.length).fill(-1),
    rectIds = [];
  plan.forEach((wing, at) =>
    wing.rects.forEach(([column0, row0, column1, row1], k) => {
      for (let row = row0; row < row1; row++)
        for (let column = column0; column < column1; column++) rectOf[row * columns + column] = rectIds.length;
      rectIds.push([at, k]);
    }),
  );
  const rectWorn = wallsWorn(
    faces,
    (x, z) => {
      const [column, row] = [Math.floor((x - min[0]) / stepX), Math.floor((z - min[2]) / stepZ)];
      return column < 0 || row < 0 || column >= columns || row >= rows ? -1 : rectOf[row * columns + column];
    },
    notWall,
  );
  for (const [id, worn] of [...rectWorn].sort((a, b) => a[0] - b[0])) {
    const [at, k] = rectIds[id];
    const [key, area] = worn[0];
    const total = worn.reduce((sum, [, share]) => sum + share, 0);
    if (key === wallWorn.get(at) || area < RECT_WALL[0] || area < total * RECT_WALL[1]) continue;
    (plan[at].rectWalls ??= []).push([k, wallAt(look(key))]);
  }
  // A flat wing's side in the open that the classic rims - an upright face rising a hand to a storey over its top
  // within the edge's square, along half that side or more - keeps a parapet there; the rest stand bare.
  const upright = faces.filter(({ points }) => {
    const [edgeB, edgeC] = [1, 2].map((k) => points[k].map((value, axis) => value - points[0][axis]));
    const rise = edgeB[2] * edgeC[0] - edgeB[0] * edgeC[2];
    const length = Math.hypot(
      edgeB[1] * edgeC[2] - edgeB[2] * edgeC[1],
      rise,
      edgeB[0] * edgeC[1] - edgeB[1] * edgeC[0],
    );
    return length > 1e-9 && Math.abs(rise) < 0.3 * length;
  });
  const rimmed = (cell, top) => {
    const [x0, z0] = [min[0] + cell.column * stepX, min[2] + cell.row * stepZ];
    return upright.some(({ points }) => {
      const ys = points.map((point) => point[1]);
      if (Math.max(...ys) < top + RIM_M[0] || Math.max(...ys) > top + RIM_M[1] || Math.min(...ys) > top + 0.1)
        return false;
      const xs = points.map((point) => point[0]),
        zs = points.map((point) => point[2]);
      return (
        Math.max(...xs) >= x0 && Math.min(...xs) <= x0 + stepX && Math.max(...zs) >= z0 && Math.min(...zs) <= z0 + stepZ
      );
    });
  };
  plan.forEach((wing, index) => {
    if (wing.ridge - wing.eaves > PITCHED_M || wing.steps || wing.platform) return;
    // Each side by itself, -z, +z, -x, +x: rimmed where half its squares in the open or more are.
    let mask = 0;
    [
      [0, -1],
      [0, 1],
      [-1, 0],
      [1, 0],
    ].forEach(([stepColumn, stepRow], side) => {
      const edge = wings[index].filter((cell) => {
        const next = at(cell.column + stepColumn, cell.row + stepRow);
        return !next || !next.kind || next.top < cell.top - 0.05;
      });
      if (edge.length && edge.filter((cell) => rimmed(cell, wing.eaves)).length * 2 >= edge.length) mask |= 1 << side;
    });
    if (mask) wing.rim = mask;
  });
  // A rectangle of a pitched wing whose squares all stand level at its eaves is a flat top the wing's slopes do not
  // reach (a court between two roofs): named, so it is not roofed by guess.
  plan.forEach((wing, at) => {
    if (wing.ridge - wing.eaves <= PITCHED_M || wing.steps || wing.low !== undefined) return;
    wing.rects.forEach(([column0, row0, column1, row1], k) => {
      let high = -Infinity;
      for (let row = row0; row < row1; row++)
        for (let column = column0; column < column1; column++) high = Math.max(high, cells[row * columns + column].top);
      if (high - wing.eaves <= PITCHED_M) (plan[at].level ??= []).push(k);
    });
  });
  // The vaults' ceilings: their squares gathered into rectangles of one ceiling, within a step, each at its lowest.
  const vaults = [],
    vaulted = new Set(),
    underWorn = new Map();
  const ofVault = (column, row, ceiling) => {
    const cell = at(column, row);
    return (
      cell?.vault &&
      cell.ceiling !== undefined &&
      !vaulted.has(row * columns + column) &&
      Math.abs(cell.ceiling - ceiling) <= VAULT_STEP_M
    );
  };
  for (const cell of cells) {
    if (!ofVault(cell.column, cell.row, cell.ceiling ?? 0) || cell.ceiling === undefined) continue;
    let right = cell.column;
    while (ofVault(right + 1, cell.row, cell.ceiling)) right++;
    let bottom = cell.row;
    const rowFree = (row) => {
      for (let column = cell.column; column <= right; column++) if (!ofVault(column, row, cell.ceiling)) return false;
      return true;
    };
    while (rowFree(bottom + 1)) bottom++;
    let lowest = Infinity;
    for (let row = cell.row; row <= bottom; row++)
      for (let column = cell.column; column <= right; column++) {
        const own = cells[row * columns + column];
        vaulted.add(row * columns + column);
        lowest = Math.min(lowest, own.ceiling);
        underWorn.set(own.under, (underWorn.get(own.under) ?? 0) + 1);
      }
    vaults.push([cell.column, cell.row, right + 1, bottom + 1, toCm(lowest)]);
  }
  const { doors, doorLook } = measureDoors(mesh, model, look);
  const glass = [...worn].filter(([key]) => isGlass(key)).sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0];
  const panes = glass ? measurePanes(faces, (key) => key === glass[0]) : [];
  const soffit = pieces.length ? most(under, 1)[0] : undefined;
  const roofPlan = pieces.map(({ outline, planes, key }) => ({ outline, planes, look: roofAt(look(key)) }));
  const sheetPlan = sheets.map(({ rim, belly, key }) => ({
    rim: rim.flat(),
    ...(belly ? { belly } : {}),
    look: wallAt(look(key)),
  }));
  return {
    min: min.map(toMm),
    max: max.map(toMm),
    grid: [columns, rows],
    walls,
    ...(glass ? { glass: look(glass[0]) } : {}),
    ...(panes.length ? { panes } : {}),
    roofs,
    ...(soffit ? { soffit: roofAt(soffit) } : {}),
    looks: most(worn, 3),
    ...(doors.length ? { doors, doorLook } : {}),
    plan,
    ...(roofPlan.length ? { roofPlan } : {}),
    ...(vaults.length ? { vaults, vaultLook: wallAt(most(underWorn, 1)[0]) } : {}),
    ...(sheetPlan.length ? { sheets: sheetPlan } : {}),
  };
}

/** The ids of every model under 1000 a town block (RMB) places, outside or in. */
export function buildingIds(arena2) {
  const blocks = new BlocksFile();
  blocks.load(new Uint8Array(readFileSync(join(arena2, 'BLOCKS.BSA'))));
  const ids = new Set();
  for (let index = 0; index < blocks.count; index++) {
    const rmb = blocks.getBlock(index)?.rmbBlock;
    if (!rmb) continue;
    for (const placed of rmb.misc3dObjectRecords ?? []) if (placed.modelIdNum < 1000) ids.add(placed.modelIdNum);
    for (const record of rmb.subRecords ?? [])
      for (const placed of [
        ...(record.exterior?.block3dObjectRecords ?? []),
        ...(record.interior?.block3dObjectRecords ?? []),
      ])
        if (placed.modelIdNum < 1000) ids.add(placed.modelIdNum);
  }
  return [...ids].sort((a, b) => a - b);
}

/** Every building's measure, by id. */
export function measureBuildingTable(arena2, ids = buildingIds(arena2)) {
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(arena2, 'ARCH3D.BSA'))));
  const textures = new Map();
  const sizeOf = (archive, record) => {
    if (!textures.has(archive)) {
      const file = new TextureFile();
      file.load(new Uint8Array(readFileSync(join(arena2, texName(archive)))), texName(archive));
      textures.set(archive, file);
    }
    const size = textures.get(archive).getSize(record);
    return [size.width, size.height];
  };
  const table = {};
  for (const id of ids) {
    const measured = measureBuilding(arch, sizeOf, id);
    if (measured) table[id] = measured;
  }
  return table;
}

/** The module's text, its table replaced by `table`'s. */
export function buildingTableModule(source, table) {
  const at = /(export const BUILDING_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no BUILDING_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table).replace(/"(\w+)":/g, '$1: ')}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = buildingTableModule(readFileSync(MODULE, 'utf8'), measureBuildingTable(arena2));
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}
