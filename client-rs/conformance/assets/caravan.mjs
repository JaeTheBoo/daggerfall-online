// The caravan's room as caravanRoomModel.js builds it (its buffers' hashes and sub-meshes, built and under a paint's
// records), its measures and its ceiling's arc. Procedural: no ARENA2 bytes.
import './_worldpins.mjs';
import { model, f64s } from './_mesh.mjs';

const C = await import('../../../src/world/caravanRoomModel.js');

export default async function () {
  const R = C.CARAVAN_ROOM;
  const a = C.ceilingArc();
  const records = { roomFloor: 40, roomSide: 41, roomCeiling: 42, roomRear: 43, roomFront: 44 };
  return {
    room: f64s([R.halfX, R.floorY, R.eavesY, R.peakY, R.rearZ, R.frontZ]),
    arc: f64s([a.cy, a.r, a.half]),
    marks: f64s([...C.CARAVAN_ENTER, ...C.CARAVAN_LANTERN]),
    built: model(C.caravanRoomModel()),
    painted: model(C.caravanRoomModel({ records })),
  };
}
