// @ts-check
// THE BUILDING FORGE'S SHEETS: a building's thin upright sheets - a ship's sails - built from its sheet plan
// (buildingTable.js `sheets`): each its rim drawn a little in and fanned to its belly, its two sides laid back to back
// a hair apart, its picture laid large across it as Daggerfall lays a sail's.

/** Texels a metre a sheet's picture is laid at: a picture every three metres or so, as a classic sail wears its own. */
export const SHEET_TEXELS_M = 10;
/** How far a sheet's rim is drawn in toward its middle (m), and half its thickness (m). */
const SHEET_IN_M = 0.04;
const SHEET_HALF_M = 0.02;

const minus = (/** @type {number[]} */ a, /** @type {number[]} */ b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (/** @type {number[]} */ a, /** @type {number[]} */ b) => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
];
const dot = (/** @type {number[]} */ a, /** @type {number[]} */ b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (/** @type {number[]} */ vector) => {
  const length = Math.hypot(vector[0], vector[1], vector[2]) || 1;
  return [vector[0] / length, vector[1] / length, vector[2] / length];
};

/** Each of the measure's sheets laid with `add` (propParts' builder), in its picture from the measure's walls. */
export function buildSheets(add, measure) {
  for (const sheet of measure.sheets ?? []) {
    const look = measure.walls[sheet.look];
    const rim = [];
    for (let k = 0; k < sheet.rim.length; k += 3) rim.push(sheet.rim.slice(k, k + 3));
    const middle = [0, 1, 2].map((axis) => rim.reduce((sum, point) => sum + point[axis], 0) / rim.length);
    const drawn = rim.map((point) => {
      const toward = unit(minus(middle, point));
      return point.map((value, axis) => value + toward[axis] * SHEET_IN_M);
    });
    const centre = sheet.belly ?? middle;
    const way = unit(cross(minus(drawn[1], drawn[0]), minus(drawn[2], drawn[0])));
    const across = unit(cross(way, [0, 1, 0])),
      up = cross(across, way);
    for (const side of [1, -1]) {
      // Each side's u runs as Daggerfall lays it, its normal crossed with up: back to front on the far side.
      const uv = (/** @type {number[]} */ point) => [
        (dot(point, across) * side * SHEET_TEXELS_M) / look[2],
        (dot(point, up) * SHEET_TEXELS_M) / look[3],
      ];
      const off = (/** @type {number[]} */ point) =>
        point.map((value, axis) => value + way[axis] * side * SHEET_HALF_M);
      drawn.forEach((point, k) => {
        let corners = [centre, point, drawn[(k + 1) % drawn.length]];
        const facing = dot(cross(minus(corners[1], corners[0]), minus(corners[2], corners[0])), way) * side;
        if (facing < 0) corners = [corners[0], corners[2], corners[1]];
        add.triUv(look, corners.map(off), corners.map(uv));
      });
    }
  }
}
