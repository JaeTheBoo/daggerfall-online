// THE FORGES' DOORS, MEASURED: a classic model's doors as dfMeshToModel reads them, to the millimetre, and the picture
// they wear. The picture is the door submesh's own (its texture a door archive), never a wall's that shares the door's
// corners. Each door keeps the classic's index where it is not the door's place in the list: Daggerfall Unity counts
// each door submesh's doors from 0, and saves and anchors match a door on that index.
import { subMeshDoorType, DOOR_TYPE } from '../../src/world/meshReader.js';

/** A door's corner or normal, to the millimetre and the ten-thousandth; a negative zero read back as zero. */
const mm = (value) => Math.round(value * 1000) / 1000 || 0;
const unit = (value) => Math.round(value * 1e4) / 1e4 || 0;

/**
 * The doors of `model` (dfMeshToModel's of `mesh`) and the picture most of them wear, `look(key)` turning an
 * `archive.record` key into the table's [archive, record, width, height]; doorLook is null where it has no door.
 * @param {any} mesh @param {any} model @param {(key: string) => number[]} look
 */
export function measureDoors(mesh, model, look) {
  // dfMeshToModel reads a door from each plane of each door submesh, in order: the submesh each door came from.
  const pictures = mesh.subMeshes.flatMap((sub) =>
    subMeshDoorType(sub.textureArchive, sub.textureRecord) === DOOR_TYPE.NONE
      ? []
      : sub.planes.map(() => `${sub.textureArchive}.${sub.textureRecord}`),
  );
  const doors = (model.doors ?? []).map((door, place) => ({
    type: door.type,
    ...(door.index !== place ? { index: door.index } : {}),
    a: [door.vert0.x, door.vert0.y, door.vert0.z].map(mm),
    b: [door.vert1.x, door.vert1.y, door.vert1.z].map(mm),
    c: [door.vert2.x, door.vert2.y, door.vert2.z].map(mm),
    n: [door.normal.x, door.normal.y, door.normal.z].map(unit),
  }));
  const worn = new Map();
  for (const key of pictures) worn.set(key, (worn.get(key) ?? 0) + 1);
  const most = [...worn].sort((a, b) => b[1] - a[1])[0];
  return { doors, doorLook: most ? look(most[0]) : null };
}
