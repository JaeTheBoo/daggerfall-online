// @ts-check
// Daggerfall's wall pieces, and the gate drawn without its floor. The gate model - open by day, shut by night (city/
// cityGate.js) - floors its opening with a face of the wall's own picture at the ground (record 2 of the x17 set: dark
// slabs, snow in winter, sand in the desert), over the road the terrain lays through every gate (road/gateRoads.js): a
// street ran to the gate, met a slab and went on past it. The pipeline builds the gate from a copy with that face left
// out, so the road shows under the arch. Pure.

/** Daggerfall's wall pieces (ARCH3D): a tower, a length of wall (25.6 m, 9.6 m thick, its inside its local -z), a gate,
 *  and the gate shut. */
export const WALL_MODELS = Object.freeze({ tower: 444, wall: 445, gate: 446, shut: 447 });

/** Whether a face of an ARCH3D mesh lies wholly on the model's ground (its every point at y 0). */
const onGround = (/** @type {any} */ plane) => plane.points.length >= 3 && plane.points.every((/** @type {any} */ point) => point.y === 0);

/**
 * `dfMesh` (Arch3dFile.getMesh's, which the archive caches and others read) as the pipeline builds model `modelId`: the
 * gate's, open or shut, a copy with its faces on the ground left out and its counts made to match, any other the very
 * mesh.
 * @param {number} modelId @param {any} dfMesh
 */
export function gateFloorless(modelId, dfMesh) {
  if ((modelId !== WALL_MODELS.gate && modelId !== WALL_MODELS.shut) || !dfMesh?.subMeshes?.some((/** @type {any} */ sub) => sub.planes.some(onGround))) return dfMesh;
  let points = 0,
    triangles = 0;
  const subMeshes = [];
  for (const sub of dfMesh.subMeshes) {
    const planes = sub.planes.filter((/** @type {any} */ plane) => !onGround(plane));
    if (!planes.length) continue;
    const kept = planes.reduce((sum, /** @type {any} */ plane) => sum + plane.points.length - 2, 0);
    for (const plane of planes) points += plane.points.length;
    triangles += kept;
    subMeshes.push({ ...sub, planes, totalTriangles: kept });
  }
  return { ...dfMesh, subMeshes, totalVertices: points, totalTriangles: triangles };
}
