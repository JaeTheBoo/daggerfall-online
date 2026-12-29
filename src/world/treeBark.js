// @ts-check
// Where the bark of a 3D tree is: a trunk is seldom round, and seldom stands on its tree's root, so a thing set on it (an
// Amber Tree's drops, scenes/amberTrees.js) asks the tree's own mesh. Reads a set of trees as lowPolyTrees.js
// readLowPolyTrees and jungle/jungleModels.js readJungleTrees answer one. Pure.

/** The floats a mesh's vertex holds: its place, its normal and its texture's corner. */
const VERTEX_FLOATS = 8;

/**
 * @typedef {{ height: number, angle: number }} BarkSpot a height over the root in metres and a way round the trunk in
 *   radians, both in the tree's own frame before its scale and turn
 * @typedef {[number, number]} Point across the ground from the root, `[x, z]` in metres
 */

/** The nearest to a trunk's middle its bark may be, in metres: a tree of crossed cards has faces at its very middle. */
const LEAST_RADIUS_M = 0.1;

/**
 * A tree's faces cut level at `height`, as the segments the cut leaves: its solid parts' alone where it has any, for its
 * other faces are leaves.
 * @param {any} trees the set @param {any} tree one of its prototypes @param {number} height
 * @returns {[Point, Point][]}
 */
function levelCut(trees, tree, height) {
  const { treesBin, json } = trees;
  const corners = new Float32Array(treesBin.buffer, treesBin.byteOffset, json.vertexBytes / 4);
  const indices = new Uint16Array(
    treesBin.buffer,
    treesBin.byteOffset + json.vertexBytes,
    (treesBin.byteLength - json.vertexBytes) >> 1,
  );
  const mesh = trees.meshes[tree.mesh];
  const [scaleX, scaleY, scaleZ] = tree.scale;
  const cornerAt = (/** @type {number} */ index) => {
    const at = (mesh.vertex + indices[mesh.index + index]) * VERTEX_FLOATS;
    return [corners[at] * scaleX, corners[at + 1] * scaleY, corners[at + 2] * scaleZ];
  };
  const hasSolid = tree.subs.some((/** @type {any} */ part) => part.opaque);
  /** @type {[Point, Point][]} */
  const cut = [];
  mesh.subs.forEach((/** @type {number[]} */ [first, count], /** @type {number} */ part) => {
    if (hasSolid && !tree.subs[part].opaque) return;
    for (let face = first; face < first + count; face += 3) {
      const points = [0, 1, 2].map((corner) => cornerAt(face + corner));
      /** @type {Point[]} */
      const crossings = [];
      points.forEach((a, corner) => {
        const b = points[(corner + 1) % 3];
        if ((a[1] - height) * (b[1] - height) >= 0) return;
        const share = (height - a[1]) / (b[1] - a[1]);
        crossings.push([a[0] + (b[0] - a[0]) * share, a[2] + (b[2] - a[2]) * share]);
      });
      if (crossings.length === 2) cut.push([crossings[0], crossings[1]]);
    }
  });
  return cut;
}

/** The middle of a cut: its segments' own middles, each by its length. @param {[Point, Point][]} cut @returns {Point} */
function middleOf(cut) {
  let length = 0,
    x = 0,
    z = 0;
  for (const [a, b] of cut) {
    const own = Math.hypot(a[0] - b[0], a[1] - b[1]);
    length += own;
    x += (own * (a[0] + b[0])) / 2;
    z += (own * (a[1] + b[1])) / 2;
  }
  return length > 0 ? [x / length, z / length] : [0, 0];
}

/**
 * The bark of a tree at each of `spots`: the first face met from the trunk's middle, or null where none is met.
 * @param {any} trees the set @param {any} tree one of its prototypes @param {readonly BarkSpot[]} spots
 * @returns {(Point | null)[]}
 */
export function barkAt(trees, tree, spots) {
  return spots.map(({ height, angle }) => {
    const cut = levelCut(trees, tree, height);
    const middle = middleOf(cut);
    const way = [Math.cos(angle), Math.sin(angle)];
    let nearest = Infinity;
    for (const [a, b] of cut) {
      const [ax, az, bx, bz] = [a[0] - middle[0], a[1] - middle[1], b[0] - middle[0], b[1] - middle[1]];
      // how far each end lies to the side of the way: a segment meets it where its ends lie to either side
      const [sideA, sideB] = [way[0] * az - way[1] * ax, way[0] * bz - way[1] * bx];
      if (sideA < 0 === sideB < 0) continue;
      const share = sideA / (sideA - sideB);
      const distance = (ax + (bx - ax) * share) * way[0] + (az + (bz - az) * share) * way[1];
      if (distance >= LEAST_RADIUS_M) nearest = Math.min(nearest, distance);
    }
    return Number.isFinite(nearest) ? [middle[0] + way[0] * nearest, middle[1] + way[1] * nearest] : null;
  });
}

/** A place in a tree's own frame, turned as the renderer turns the tree about its root.
 *  @param {Point} place @param {number} turn radians @returns {Point} */
export function turnedAsTree([x, z], turn) {
  const [across, along] = [Math.cos(turn), Math.sin(turn)];
  return [across * x + along * z, across * z - along * x];
}
