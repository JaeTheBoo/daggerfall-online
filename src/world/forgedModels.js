// @ts-check
// THE FORGES' MODELS: the model Daggerfall Online stands for a classic id - the Prop Forge's, the Building Forge's or the Room
// Kit's - so a model a host builds from a classic piece (a town's wall from its towers and gate, a street's fence) is
// built from Daggerfall Online's own, as the world shows it, and never reads the piece out of ARCH3D.
import { customModelFor } from './customModels.js';
import { PROP_TABLE } from './props/propTable.js';
import { BUILDING_TABLE } from './buildings/buildingTable.js';
import { KIT_TABLE } from './kit/kitTable.js';
import { GLOBAL_SCALE } from './meshReader.js';

/** Whether a forge stands this id. @param {number} id */
export const isForgedId = (id) => !!(PROP_TABLE[id] || BUILDING_TABLE[id] || KIT_TABLE[id]);

/** The forged model for `id` (the custom-model door's, built once), or null where no forge stands it or none is
 *  registered yet. @param {number} id */
export const forgedModel = (id) => (isForgedId(id) ? customModelFor(id) : null);

const MEASURES = new Map();
/**
 * DFMesh.Size and DFMesh.Radius for `id` (ARCH3D's units: GLOBAL_SCALE of a metre each) as the world stands it: the
 * forge's model's extent and its farthest point from its origin where a forge stands the id, else the record of `arch`
 * (ARCH3D), else null. A forged model may stand short of its classic's box, and a HasHit box, a house's price and
 * footprint and a decor's reach read what stands.
 * @param {any} arch @param {number} id @returns {{ size: { x: number, y: number, z: number }, radius: number } | null}
 */
export function modelMeasure(arch, id) {
  if (MEASURES.has(id)) return MEASURES.get(id);
  const forged = forgedModel(id);
  if (!forged) {
    const index = arch?.getRecordIndex?.(id) ?? -1;
    const mesh = index < 0 ? null : arch.getMesh(index);
    return mesh ? { size: mesh.size, radius: mesh.radius } : null;
  }
  const points = forged.positions,
    low = [Infinity, Infinity, Infinity],
    high = [-Infinity, -Infinity, -Infinity];
  let far = 0;
  for (let k = 0; k + 2 < points.length; k += 3) {
    for (let axis = 0; axis < 3; axis++) {
      low[axis] = Math.min(low[axis], points[k + axis]);
      high[axis] = Math.max(high[axis], points[k + axis]);
    }
    far = Math.max(far, Math.hypot(points[k], points[k + 1], points[k + 2]));
  }
  const [x, y, z] = high.map((value, axis) => (value - low[axis]) / GLOBAL_SCALE);
  const measure = Number.isFinite(x) ? { size: { x, y, z }, radius: far / GLOBAL_SCALE } : null;
  MEASURES.set(id, measure);
  return measure;
}
