// THE PROP FORGE'S TABLE, MEASURED: for each piece the Prop Forge stands (src/world/props/propForge.js PROP_ROLES), the
// box its classic ARCH3D model fills (metres, to the millimetre, in the model's own frame) and the two pictures it wears
// most by area, each with its size in pixels - read once off the freeware's ARCH3D and TEXTURE files, so the game never
// reads a classic model for a piece the Prop Forge stands. Numbers only: no shape of a classic model is kept.
//
//   ARENA2_PATH=... node tools/propBoxes.mjs            prints the module
//   ARENA2_PATH=... node tools/propBoxes.mjs --write    writes src/world/props/propTable.js (format it after)
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { Arch3dFile } from '../src/formats/arch3dFile.js';
import { TextureFile, texName } from '../src/formats/textureFile.js';
import { dfMeshToModel } from '../src/world/meshReader.js';
import { PROP_ROLES } from '../src/world/props/propForge.js';

const MODULE = 'src/world/props/propTable.js';
const mm = (value) => Math.round(value * 1000) / 1000;

/** One model's box and its two most-worn pictures [archive, record, width, height]. */
export function measureProp(arch, sizeOf, id) {
  const index = arch.getRecordIndex(id);
  if (index < 0) return null;
  const model = dfMeshToModel(arch.getMesh(index), () => ({ width: 1, height: 1 }));
  const min = [Infinity, Infinity, Infinity],
    max = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < model.positions.length; i += 3)
    for (let axis = 0; axis < 3; axis++) {
      min[axis] = Math.min(min[axis], model.positions[i + axis]);
      max[axis] = Math.max(max[axis], model.positions[i + axis]);
    }
  const area = new Map();
  const corner = (k) => [model.positions[k * 3], model.positions[k * 3 + 1], model.positions[k * 3 + 2]];
  for (const sub of model.subMeshes) {
    let sum = 0;
    for (let t = 0; t < sub.primitiveCount; t++) {
      const [a, b, c] = [0, 1, 2].map((k) => corner(model.indices[sub.startIndex + t * 3 + k]));
      const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
        v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
      sum += Math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]) / 2;
    }
    const key = `${sub.textureArchive}.${sub.textureRecord}`;
    area.set(key, (area.get(key) ?? 0) + sum);
  }
  const looks = [...area]
    .sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))
    .slice(0, 2)
    .map(([key]) => {
      const [archive, record] = key.split('.').map(Number);
      return [archive, record, ...sizeOf(archive, record)];
    });
  return { min: min.map(mm), max: max.map(mm), looks };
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
