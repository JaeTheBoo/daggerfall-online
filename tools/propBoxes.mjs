// THE PROP FORGE'S TABLE, MEASURED: for each piece the Prop Forge stands (src/world/props/propRoles.js), the box its
// classic ARCH3D model fills (metres, to the millimetre, in the model's own frame), the three pictures it wears most by
// area with their sizes in pixels, its doors and their pictures, and its top's cover - read once off the freeware's
// ARCH3D and TEXTURE files, so the game never reads a classic model for a piece the Prop Forge stands. Numbers only.
//
//   ARENA2_PATH=... node tools/propBoxes.mjs            prints the module
//   ARENA2_PATH=... node tools/propBoxes.mjs --write    writes src/world/props/propTable.js (format it after)
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { Arch3dFile } from '../src/formats/arch3dFile.js';
import { TextureFile, texName } from '../src/formats/textureFile.js';
import { dfMeshToModel } from '../src/world/meshReader.js';
import { PROP_ROLES } from '../src/world/props/propRoles.js';
import { measureDoors } from './lib/forgeDoors.mjs';

const MODULE = 'src/world/props/propTable.js';
// A plain zero for a negative one rounded away, as the written table reads it back.
const mm = (value) => Math.round(value * 1000) / 1000 || 0;
/** A rock taller than this (m) can stand across a walker's way, so its relief is measured. */
const RELIEF_TALL_M = 1.2;
/** A relief's nodes, about a metre apart, and at most this many a side. */
const RELIEF_NODES = 17;

/** The classic's top over a rock's box: its nodes a side ([x, z]), the classic's top at each (centimetres over the
 *  box's floor, row by row from the box's -z, -x corner), and its peak, its highest corner's [x, z]. */
function reliefOf(tris, min, max) {
  const count = (axis) => Math.min(RELIEF_NODES, Math.max(2, Math.round(max[axis] - min[axis]) + 1));
  const grid = [count(0), count(2)];
  const topAt = (x, z) => {
    let top = min[1];
    for (const { points } of tris) {
      const [a, b, c] = points;
      const area = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
      if (Math.abs(area) < 1e-9) continue;
      const u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / area,
        v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / area;
      if (u < -1e-9 || v < -1e-9 || u + v > 1 + 1e-9) continue;
      top = Math.max(top, a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]));
    }
    return top;
  };
  const tops = [];
  for (let row = 0; row < grid[1]; row++)
    for (let column = 0; column < grid[0]; column++)
      tops.push(
        Math.round(
          (topAt(
            min[0] + ((max[0] - min[0]) * column) / (grid[0] - 1),
            min[2] + ((max[2] - min[2]) * row) / (grid[1] - 1),
          ) -
            min[1]) *
            100,
        ),
      );
  const peak = tris.flatMap((tri) => tri.points).reduce((best, point) => (point[1] > best[1] ? point : best));
  return { grid, peak: [mm(peak[0]), mm(peak[2])], tops };
}

/** One model's measure: its box, its three most-worn pictures [archive, record, width, height], its doors (dfMeshToModel's,
 *  to the millimetre) and the picture each door's face wears; for a board, its top's cover - which of its four
 *  quarters, x by z, an upward face stands over (a bar's L-shaped top); for a canopy bed, its bedding; for a rock
 *  taller than a walker, its relief. */
export function measureProp(arch, sizeOf, id) {
  const index = arch.getRecordIndex(id);
  if (index < 0) return null;
  const mesh = arch.getMesh(index);
  const model = dfMeshToModel(mesh, () => ({ width: 1, height: 1 }));
  const min = [Infinity, Infinity, Infinity],
    max = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < model.positions.length; i += 3)
    for (let axis = 0; axis < 3; axis++) {
      min[axis] = Math.min(min[axis], model.positions[i + axis]);
      max[axis] = Math.max(max[axis], model.positions[i + axis]);
    }
  const corner = (k) => [model.positions[k * 3], model.positions[k * 3 + 1], model.positions[k * 3 + 2]];
  const tris = [];
  for (const sub of model.subMeshes)
    for (let t = 0; t < sub.primitiveCount; t++) {
      const points = [0, 1, 2].map((k) => corner(model.indices[sub.startIndex + t * 3 + k]));
      const u = points[1].map((v, axis) => v - points[0][axis]),
        v = points[2].map((x, axis) => x - points[0][axis]);
      const cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
      const twice = Math.hypot(...cross);
      tris.push({
        points,
        area: twice / 2,
        n: cross.map((c) => c / (twice || 1)),
        pic: `${sub.textureArchive}.${sub.textureRecord}`,
      });
    }
  const area = new Map();
  for (const tri of tris) area.set(tri.pic, (area.get(tri.pic) ?? 0) + tri.area);
  const look = (key) => {
    const [archive, record] = key.split('.').map(Number);
    return [archive, record, ...sizeOf(archive, record)];
  };
  const looks = [...area]
    .sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))
    .slice(0, 3)
    .map(([key]) => look(key));
  // A bed's bedding: the most-worn of the bedclothes the town's coloured beds recolour (TEXTURE.090's sheets).
  const bedding = [...area].filter(([key]) => /^90\.[567]$/.test(key)).sort((a, b) => b[1] - a[1])[0];
  const { doors, doorLook } = measureDoors(mesh, model, look);
  const inside = (p, [a, b, c]) => {
    const side = (q, r, s) => (r[0] - q[0]) * (s[2] - q[2]) - (r[2] - q[2]) * (s[0] - q[0]);
    const flat = (q) => [q[0], 0, q[2]];
    const [pa, pb, pc, pp] = [a, b, c, p].map(flat);
    const d1 = side(pa, pb, pp),
      d2 = side(pb, pc, pp),
      d3 = side(pc, pa, pp);
    return !((d1 < 0 || d2 < 0 || d3 < 0) && (d1 > 0 || d2 > 0 || d3 > 0));
  };
  let cover = 0;
  [0.25, 0.75].forEach((fx, i) =>
    [0.25, 0.75].forEach((fz, k) => {
      const p = [min[0] + (max[0] - min[0]) * fx, 0, min[2] + (max[2] - min[2]) * fz];
      if (tris.some((tri) => tri.n[1] > 0.9 && inside(p, tri.points))) cover |= 1 << (i * 2 + k);
    }),
  );
  return {
    min: min.map(mm),
    max: max.map(mm),
    looks,
    ...(doors.length ? { doors, doorLook } : {}),
    ...(PROP_ROLES[id] === 'board' && cover !== 15 ? { cover } : {}),
    ...(PROP_ROLES[id] === 'canopy' && bedding ? { bedding: look(bedding[0]) } : {}),
    ...(PROP_ROLES[id] === 'rock' && max[1] - min[1] > RELIEF_TALL_M ? { relief: reliefOf(tris, min, max) } : {}),
  };
}

/** Every piece's measure, by id. */
export function measurePropTable(arena2) {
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
  for (const id of Object.keys(PROP_ROLES)
    .map(Number)
    .sort((a, b) => a - b)) {
    const measured = measureProp(arch, sizeOf, id);
    if (measured) table[id] = measured;
  }
  return table;
}

/** The module's text, its table replaced by `table`'s. */
export function propTableModule(source, table) {
  const at = /(export const PROP_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no PROP_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table).replace(/"(\w+)":/g, '$1: ')}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = propTableModule(readFileSync(MODULE, 'utf8'), measurePropTable(arena2));
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}
