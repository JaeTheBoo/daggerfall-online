// @ts-check
// THE PROP FORGE'S RADIAL SOLIDS: a piece that spreads round its middle - a great tree's trunk and the roots sloping
// out from it - built from its radii (propTable.js `radial`): each level a ring of points at its reach along each
// bearing, each ring joined to the next, its top closed over, its sides and top each in the picture the classic's wore.

/** A triangle laid where it has an area. */
function face(add, look, corners) {
  const [first, second, third] = corners;
  const edge = [second[0] - first[0], second[1] - first[1], second[2] - first[2]],
    other = [third[0] - first[0], third[1] - first[1], third[2] - first[2]];
  const area = Math.hypot(
    edge[1] * other[2] - edge[2] * other[1],
    edge[2] * other[0] - edge[0] * other[2],
    edge[0] * other[1] - edge[1] * other[0],
  );
  if (area > 1e-6) add.tri(look, corners);
}

/** A radial solid built with `add` (propParts' builder), in `looks` by its `wear` [sides, top]. */
export function radialSolid(add, looks, { centre, levels, wear }) {
  const [side, top] = wear.map((k) => looks[k]);
  const bearings = levels[0].length - 1;
  const ring = (level) =>
    level.slice(1).map((radius, k) => {
      const turn = (k / bearings) * Math.PI * 2;
      return [centre[0] + Math.cos(turn) * radius, level[0], centre[1] + Math.sin(turn) * radius];
    });
  const rings = levels.map(ring);
  for (let j = 0; j + 1 < rings.length; j++)
    for (let k = 0; k < bearings; k++) {
      const next = (k + 1) % bearings;
      const [low, lowNext, high, highNext] = [rings[j][k], rings[j][next], rings[j + 1][k], rings[j + 1][next]];
      face(add, side, [low, high, highNext]);
      face(add, side, [low, highNext, lowNext]);
    }
  const head = rings[rings.length - 1];
  const middle = [centre[0], levels[levels.length - 1][0], centre[1]];
  for (let k = 0; k < bearings; k++) face(add, top, [middle, head[(k + 1) % bearings], head[k]]);
}
