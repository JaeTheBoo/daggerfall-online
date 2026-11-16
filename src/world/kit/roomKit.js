// @ts-check
// THE ROOM KIT: Daggerfall Online's own pieces of the rooms' kit - the floors, walls, ceilings, posts, stairs and room cells a
// town's interiors are put together from - standing where each of Daggerfall's stood, under its model id, so a room's
// block, its doors, its people and its quests read it as they read the classic one. A room's kit is flat faces whose
// places are the room (kitTable.js, each piece's plan); the faces are laid here, each picture anchored at its own
// face's corner, with the kit's own skirting where a wall meets a floor, a cornice where it meets a ceiling, and a
// frame round each door.
import { registerCustomModel, hasCustomModel } from '../customModels.js';
import { KIT_TABLE } from './kitTable.js';
import { propParts, boxFrame, PROP_TEXELS_M } from '../props/propParts.js';
import { withDoors } from '../props/propDoors.js';

/** The skirting's height and how far it stands off its wall (m). */
export const SKIRTING_M = [0.12, 0.02];
/** The cornice's height and how far it stands off its wall (m). */
export const CORNICE_M = [0.1, 0.03];
/** A wall short of this (m) is a step's riser or a sill, and takes no skirting or cornice. */
const TRIM_WALL_M = 1.5;
/** How near a wall's foot or head must come to a floor's or a ceiling's height to meet it (m). */
const MEET_M = 0.05;

const NORMALS = [
  [-1, 0, 0],
  [1, 0, 0],
  [0, -1, 0],
  [0, 1, 0],
  [0, 0, -1],
  [0, 0, 1],
];

/** A face's four corners round its edge: on `side`'s plane at `plane`, spanning acrossFrom..u1 by alongFrom..v1 of its other axes. */
function cornersOf(side, plane, acrossFrom, alongFrom, acrossTo, alongTo) {
  const axis = side >> 1;
  const [acrossAxis, alongAxis] = [0, 1, 2].filter((other) => other !== axis);
  const at = (a, b) => {
    const point = [0, 0, 0];
    point[axis] = plane;
    point[acrossAxis] = a;
    point[alongAxis] = b;
    return point;
  };
  return [at(acrossFrom, alongFrom), at(acrossTo, alongFrom), at(acrossTo, alongTo), at(acrossFrom, alongTo)];
}

/** The picture's place at each corner: a wall's laid from its top left as one faces it, a floor's or a ceiling's from
 *  its corner along x and z, at PROP_TEXELS_M texels a metre - or once over a door's face. */
function mappingOf(side, corners, picture, once) {
  const [, , wide, tall] = picture;
  const normal = NORMALS[side];
  const level = side >> 1 === 1;
  // As Daggerfall lays its own: u along the normal crossed with up (-x on a floor or a ceiling), v up a wall to 0 at
  // its top, and on a floor or a ceiling the way that keeps the picture the right way round from its side.
  const across = level ? [-1, 0, 0] : [-normal[2], 0, normal[0]];
  const rise = level ? [0, 0, -normal[1]] : [0, 1, 0];
  const dot = (point, axis) => point[0] * axis[0] + point[1] * axis[1] + point[2] * axis[2];
  const acrossAt = corners.map((point) => dot(point, across)),
    riseAt = corners.map((point) => dot(point, rise));
  const [acrossLow, acrossHigh, riseLow, riseHigh] = [
    Math.min(...acrossAt),
    Math.max(...acrossAt),
    Math.min(...riseAt),
    Math.max(...riseAt),
  ];
  return corners.map((point, k) =>
    once
      ? [(acrossAt[k] - acrossLow) / (acrossHigh - acrossLow || 1), (riseAt[k] - riseLow) / (riseHigh - riseLow || 1)]
      : [
          ((acrossAt[k] - acrossLow) * PROP_TEXELS_M) / wide,
          ((riseAt[k] - (level ? riseLow : riseHigh)) * PROP_TEXELS_M) / tall,
        ],
  );
}

/** Whether a wall's face lies on one of the piece's doors: in its plane and within its square. */
function onDoor(corners, doors) {
  return doors.some((door) => {
    const points = [door.a, door.b, door.c];
    return [0, 1, 2].every((axis) => {
      const lo = Math.min(...points.map((point) => point[axis])) - 0.02,
        hi = Math.max(...points.map((point) => point[axis])) + 0.02;
      return corners.every((point) => point[axis] >= lo && point[axis] <= hi);
    });
  });
}

/**
 * THE PIECE'S MODEL (renderer.createMesh's shape, and the collider's): its plan's faces in their pictures, a skirting
 * and a cornice along each wall that meets a floor or a ceiling, a frame round each door, its doors kept. Null for an
 * id the Room Kit does not stand. Pure.
 * @param {number} id
 */
export function roomKitModel(id) {
  const measure = KIT_TABLE[id];
  if (!measure) return null;
  const fit = boxFrame(measure);
  const parts = propParts();
  const doors = measure.doors ?? [];
  const floors = measure.faces.filter((face) => face[0] === 3).map((face) => face[1]),
    ceilings = measure.faces.filter((face) => face[0] === 2).map((face) => face[1]);
  const most = (side) => {
    const area = new Map();
    for (const [face, , acrossFrom, alongFrom, acrossTo, alongTo, pic] of measure.faces)
      if (face === side) area.set(pic, (area.get(pic) ?? 0) + (acrossTo - acrossFrom) * (alongTo - alongFrom));
    const best = [...area].sort((a, b) => b[1] - a[1])[0];
    return best ? measure.pictures[best[0]] : null;
  };
  const floorLook = most(3),
    ceilingLook = most(2);
  for (const [side, plane, acrossFrom, alongFrom, acrossTo, alongTo, pic] of measure.faces) {
    const corners = cornersOf(side, plane, acrossFrom, alongFrom, acrossTo, alongTo);
    const picture = measure.pictures[pic];
    const door = side >> 1 !== 1 && onDoor(corners, doors);
    parts.quadUv(picture, corners, NORMALS[side], mappingOf(side, corners, picture, door));
    if (side >> 1 === 1 || door) continue;
    // A wall's foot on a floor takes a skirting; its head under a ceiling, a cornice: each a strip off the wall, kept in
    // the box.
    const normal = NORMALS[side];
    const heights = corners.map((point) => point[1]);
    const [foot, head] = [Math.min(...heights), Math.max(...heights)];
    if (head - foot < TRIM_WALL_M) continue;
    // A strip is its face off the wall and its lip (a skirting's top, a cornice's underside): the two a room sees.
    const strip = (look, low, high, out, lip) => {
      const moved = corners.map((point) => point.map((value, axis) => value + normal[axis] * out));
      const spanX = [...corners, ...moved].map((point) => point[0]),
        spanZ = [...corners, ...moved].map((point) => point[2]);
      const inBox =
        Math.min(...spanX) >= fit.x0 - 0.011 &&
        Math.max(...spanX) <= fit.x1 + 0.011 &&
        Math.min(...spanZ) >= fit.z0 - 0.011 &&
        Math.max(...spanZ) <= fit.z1 + 0.011;
      if (!inBox) return;
      const ends = moved.filter((point) => Math.abs(point[1] - foot) < 1e-6);
      const along = (point, y) => [point[0], y, point[2]];
      parts.quad(look, [along(ends[0], low), along(ends[1], low), along(ends[1], high), along(ends[0], high)], normal);
      const back = ends.map((point) => point.map((value, axis) => value - normal[axis] * out));
      parts.quad(
        look,
        [along(ends[0], lip), along(ends[1], lip), along(back[1], lip), along(back[0], lip)],
        [0, lip === high ? 1 : -1, 0],
      );
    };
    const meets = (levels, y) => levels.some((level) => Math.abs(level - y) < MEET_M);
    if (floorLook && meets(floors, foot))
      strip(floorLook, foot, foot + SKIRTING_M[0], SKIRTING_M[1], foot + SKIRTING_M[0]);
    if (ceilingLook && meets(ceilings, head))
      strip(ceilingLook, head - CORNICE_M[0], head, CORNICE_M[1], head - CORNICE_M[0]);
  }
  for (const [pic, ...flat] of measure.sloped ?? [])
    parts.tri(measure.pictures[pic], [flat.slice(0, 3), flat.slice(3, 6), flat.slice(6, 9)]);
  const wall = most(0) ?? most(1) ?? most(4) ?? most(5) ?? measure.pictures[0];
  return withDoors(parts.model(), { ...measure, looks: [wall] }, fit, wall, { cut: false, picture: false });
}

/** Every piece the Room Kit stands, on the custom-model door the pipeline asks before ARCH3D, each registered where the
 *  door holds none (once, and again after the door is cleared); its pictures swapped by the climate as the classic's
 *  were. */
export function registerKitModels() {
  for (const id of Object.keys(KIT_TABLE).map(Number))
    if (!hasCustomModel(id)) registerCustomModel(id, () => roomKitModel(id));
}
