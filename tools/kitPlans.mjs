// THE ROOM KIT'S PLANS, MEASURED: for each piece of the rooms' kit (ARCH3D's floors, walls, ceilings, posts, stairs and
// room cells a town block's interior places, the Prop and Building Forges' pieces aside), its box, its pictures, its
// doors, and its plan: where each of its faces stands. A face square to an axis is a rectangle on its plane
// ([side, plane, acrossFrom, alongFrom, acrossTo, alongTo, picture]: side 0..5 for -x, +x, -y, +y, -z, +z; across and
// along the plane's other two axes in order); a sloped face, or one no union of rectangles, is its triangles
// ([picture, x, y, z, x, y, z, x, y, z]). Read once off the freeware's ARCH3D and TEXTURE files. A room's kit is flat
// faces whose places are the room: the plan keeps those places, never a picture's mapping or any other part of it.
//
//   ARENA2_PATH=... node tools/kitPlans.mjs            prints the module
//   ARENA2_PATH=... node tools/kitPlans.mjs --write    writes src/world/kit/kitTable.js (kept compact)
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { Arch3dFile } from '../src/formats/arch3dFile.js';
import { TextureFile, texName } from '../src/formats/textureFile.js';
import { BlocksFile } from '../src/formats/blocksFile.js';
import { dfMeshToModel } from '../src/world/meshReader.js';
import { PROP_ROLES } from '../src/world/props/propRoles.js';
import { BUILDING_TABLE } from '../src/world/buildings/buildingTable.js';

const MODULE = 'src/world/kit/kitTable.js';
/** The chest's own model stands its three ids (world/chestModel.js). */
const CHESTS = new Set([41811, 41812, 41813]);
const toMm = (value) => Math.round(value * 1000) / 1000 || 0;

/** Whether (pointU, pointV) lies in the triangle's shadow on the plane (acrossAxis, alongAxis the plane's axes). */
function within(tri, acrossAxis, alongAxis, pointU, pointV) {
  const side = (from, to) =>
    (to[acrossAxis] - from[acrossAxis]) * (pointV - from[alongAxis]) -
    (to[alongAxis] - from[alongAxis]) * (pointU - from[acrossAxis]);
  const sideA = side(tri[0], tri[1]),
    sideB = side(tri[1], tri[2]),
    sideC = side(tri[2], tri[0]);
  return !((sideA < -1e-9 || sideB < -1e-9 || sideC < -1e-9) && (sideA > 1e-9 || sideB > 1e-9 || sideC > 1e-9));
}

/** A plane's triangles as rectangles: the plane cut on the corners' own lines, each cell its triangles cover kept, the
 *  kept cells joined row by row. */
function rectangles(tris, acrossAxis, alongAxis) {
  const lines = (axis) =>
    [...new Set(tris.flatMap((tri) => tri.map((point) => toMm(point[axis]))))].sort((a, b) => a - b);
  const acrossLines = lines(acrossAxis),
    alongLines = lines(alongAxis);
  const covered = alongLines.slice(0, -1).map((alongFrom, row) =>
    acrossLines.slice(0, -1).map((acrossFrom, column) => {
      const middleU = (acrossFrom + acrossLines[column + 1]) / 2,
        middleV = (alongFrom + alongLines[row + 1]) / 2;
      return tris.some((tri) => within(tri, acrossAxis, alongAxis, middleU, middleV));
    }),
  );
  const out = [];
  for (let row = 0; row < covered.length; row++)
    for (let column = 0; column < covered[row].length; column++) {
      if (!covered[row][column]) continue;
      let right = column;
      while (right + 1 < covered[row].length && covered[row][right + 1]) right++;
      let bottom = row;
      const free = (next) => next < covered.length && covered[next].slice(column, right + 1).every(Boolean);
      while (free(bottom + 1)) bottom++;
      for (let rowAt = row; rowAt <= bottom; rowAt++)
        for (let columnAt = column; columnAt <= right; columnAt++) covered[rowAt][columnAt] = false;
      out.push([acrossLines[column], alongLines[row], acrossLines[right + 1], alongLines[bottom + 1]]);
    }
  return out;
}

/** One piece's measure, or null for an id ARCH3D lacks. */
export function measureKitPiece(arch, sizeOf, id) {
  const index = arch.getRecordIndex(id);
  if (index < 0) return null;
  const model = dfMeshToModel(arch.getMesh(index), () => ({ width: 1, height: 1 }));
  const corner = (k) => [model.positions[k * 3], model.positions[k * 3 + 1], model.positions[k * 3 + 2]];
  const min = [Infinity, Infinity, Infinity],
    max = [-Infinity, -Infinity, -Infinity];
  for (let k = 0; k < model.positions.length / 3; k++)
    corner(k).forEach(
      (value, axis) => ([min[axis], max[axis]] = [Math.min(min[axis], value), Math.max(max[axis], value)]),
    );
  const pictures = [],
    pictureOf = new Map();
  const picture = (archive, record) => {
    const key = `${archive}.${record}`;
    if (!pictureOf.has(key)) {
      pictureOf.set(key, pictures.length);
      pictures.push([archive, record, ...sizeOf(archive, record)]);
    }
    return pictureOf.get(key);
  };
  const planes = new Map(),
    sloped = [];
  for (const sub of model.subMeshes)
    for (let tri = 0; tri < sub.primitiveCount; tri++) {
      const points = [0, 1, 2].map((k) => corner(model.indices[sub.startIndex + tri * 3 + k]));
      const edgeB = points[1].map((value, axis) => value - points[0][axis]),
        edgeC = points[2].map((value, axis) => value - points[0][axis]);
      const normal = [
        edgeB[1] * edgeC[2] - edgeB[2] * edgeC[1],
        edgeB[2] * edgeC[0] - edgeB[0] * edgeC[2],
        edgeB[0] * edgeC[1] - edgeB[1] * edgeC[0],
      ];
      const length = Math.hypot(...normal);
      if (length < 1e-9) continue;
      const pic = picture(sub.textureArchive, sub.textureRecord);
      const axis = [0, 1, 2].reduce((best, k) => (Math.abs(normal[k]) > Math.abs(normal[best]) ? k : best), 0);
      if (Math.abs(normal[axis]) / length < 0.999) {
        sloped.push([pic, ...points.flat().map(toMm)]);
        continue;
      }
      const side = axis * 2 + (normal[axis] > 0 ? 1 : 0);
      const key = `${side}:${toMm(points[0][axis])}:${pic}`;
      if (!planes.has(key)) planes.set(key, { side, plane: toMm(points[0][axis]), pic, tris: [] });
      planes.get(key).tris.push(points);
    }
  const faces = [];
  const areaOf = (tri) => {
    const edgeB = tri[1].map((value, axis) => value - tri[0][axis]),
      edgeC = tri[2].map((value, axis) => value - tri[0][axis]);
    return (
      Math.hypot(
        edgeB[1] * edgeC[2] - edgeB[2] * edgeC[1],
        edgeB[2] * edgeC[0] - edgeB[0] * edgeC[2],
        edgeB[0] * edgeC[1] - edgeB[1] * edgeC[0],
      ) / 2
    );
  };
  for (const { side, plane, pic, tris } of [...planes.values()].sort(
    (a, b) => a.side - b.side || a.plane - b.plane || a.pic - b.pic,
  )) {
    const axis = side >> 1;
    const [acrossAxis, alongAxis] = [0, 1, 2].filter((other) => other !== axis);
    const rects = rectangles(tris, acrossAxis, alongAxis);
    // A face that is no union of rectangles (a triangle of a square) is kept as its triangles, as a sloped face is.
    const area = tris.reduce((sum, tri) => sum + areaOf(tri), 0),
      laid = rects.reduce(
        (sum, [acrossFrom, alongFrom, acrossTo, alongTo]) => sum + (acrossTo - acrossFrom) * (alongTo - alongFrom),
        0,
      );
    if (Math.abs(area - laid) > Math.max(1e-4, area * 0.001))
      for (const tri of tris) sloped.push([pic, ...tri.flat().map(toMm)]);
    else for (const rect of rects) faces.push([side, plane, ...rect, pic]);
  }
  const round = (point) => [point.x, point.y, point.z].map(toMm);
  const doors = (model.doors ?? []).map((door) => ({
    type: door.type,
    a: round(door.vert0),
    b: round(door.vert1),
    c: round(door.vert2),
    n: [door.normal.x, door.normal.y, door.normal.z].map((x) => Math.round(x * 1e4) / 1e4 || 0),
  }));
  return {
    min: min.map(toMm),
    max: max.map(toMm),
    pictures,
    faces,
    ...(sloped.length ? { sloped } : {}),
    ...(doors.length ? { doors } : {}),
  };
}

/** The ids of every model of 1000 or more a town block's interior (RMB) places that no other forge stands. */
export function kitIds(arena2) {
  const blocks = new BlocksFile();
  blocks.load(new Uint8Array(readFileSync(join(arena2, 'BLOCKS.BSA'))));
  const ids = new Set();
  for (let index = 0; index < blocks.count; index++) {
    const rmb = blocks.getBlock(index)?.rmbBlock;
    for (const record of rmb?.subRecords ?? [])
      for (const placed of record.interior?.block3dObjectRecords ?? []) {
        const id = placed.modelIdNum;
        if (id >= 1000 && !PROP_ROLES[id] && !BUILDING_TABLE[id] && !CHESTS.has(id)) ids.add(id);
      }
  }
  return [...ids].sort((a, b) => a - b);
}

/** Every piece's measure, by id. */
export function measureKitTable(arena2, ids = kitIds(arena2)) {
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
    const measured = measureKitPiece(arch, sizeOf, id);
    if (measured) table[id] = measured;
  }
  return table;
}

/** The module's text, its table replaced by `table`'s. */
export function kitTableModule(source, table) {
  const at = /(export const KIT_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no KIT_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table).replace(/"(\w+)":/g, '$1: ')}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = kitTableModule(readFileSync(MODULE, 'utf8'), measureKitTable(arena2));
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}
