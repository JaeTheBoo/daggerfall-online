// THE FORGES' ROOFS, MEASURED: a classic model's roofs as convex pieces, each its outline in plan and the planes of its
// slopes. A piece's top is the lowest of its planes over its outline, so a gable is two planes over its rectangle, a hip
// four, a swept or hooded end the planes it adds. Faces looking up join a piece where they meet on a ridge or a hip; a
// valley parts them, and a piece the lowest of its planes cannot stand is parted into its single slopes, each over its
// own convex share. Numbers only: where a roof stands and how it falls, never a face of it.

/** A face looks up when its normal's rise passes this; a slope is one short of LEVEL. */
const UP = 0.3;
const LEVEL = 0.9995;
/** Two faces are one plane within these: slope and height at the origin (m). */
const SAME_SLOPE = 0.02;
const SAME_HEIGHT = 0.03;
/** A piece smaller than this in plan (m²) is a sill or a step's bevel, left to the plan. */
const LEAST_AREA = 0.2;

const round = (value, places) => Math.round(value * 10 ** places) / 10 ** places || 0;
const heightAt = (plane, x, z) => plane.c - plane.a * x - plane.b * z;

/** The signed area of a polygon in plan ([x, z] points). */
export function areaOf(points) {
  let sum = 0;
  for (let k = 0; k < points.length; k++) {
    const [x0, z0] = points[k],
      [x1, z1] = points[(k + 1) % points.length];
    sum += x0 * z1 - x1 * z0;
  }
  return sum / 2;
}

/** The convex hull of plan points, round its edge, with no point on a straight run. */
export function hullOf(points) {
  const unique = [...new Map(points.map((point) => [point.map((value) => value.toFixed(3)).join(), point])).values()];
  const sorted = unique.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  if (sorted.length < 3) return sorted;
  const turn = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const half = (list) => {
    const out = [];
    for (const point of list) {
      while (out.length >= 2 && turn(out[out.length - 2], out[out.length - 1], point) <= 1e-6) out.pop();
      out.push(point);
    }
    return out.slice(0, -1);
  };
  return [...half(sorted), ...half(sorted.slice().reverse())];
}

/** How far a stretch of one edge runs along a stretch of another (m), or 0 where they do not lie on one line. */
function overlap([a0, a1], [b0, b1]) {
  const dir = a1.map((value, axis) => value - a0[axis]);
  const length = Math.hypot(...dir);
  if (length < 1e-6) return 0;
  const unit = dir.map((value) => value / length);
  const place = (point) => {
    const from = point.map((value, axis) => value - a0[axis]);
    const along = from[0] * unit[0] + from[1] * unit[1] + from[2] * unit[2];
    const off = Math.hypot(...from.map((value, axis) => value - along * unit[axis]));
    return [along, off];
  };
  const [s0, off0] = place(b0),
    [s1, off1] = place(b1);
  if (off0 > 0.01 || off1 > 0.01) return 0;
  return Math.min(length, Math.max(s0, s1)) - Math.max(0, Math.min(s0, s1));
}

/** Parts `faces` (one plane's) into convex shares: each grows from a face by its neighbours while its hull stays its
 *  own area. */
function convexShares(faces, touching) {
  const left = new Set(faces);
  const shares = [];
  while (left.size) {
    const first = left.values().next().value;
    left.delete(first);
    const share = [first];
    let area = first.flatArea;
    for (let grew = true; grew;) {
      grew = false;
      for (const face of [...left]) {
        if (!share.some((member) => touching(member, face))) continue;
        const hull = hullOf([...share, face].flatMap((member) => member.flat));
        if (Math.abs(areaOf(hull)) > (area + face.flatArea) * 1.01 + 0.01) continue;
        share.push(face);
        area += face.flatArea;
        left.delete(face);
        grew = true;
      }
    }
    shares.push(share);
  }
  return shares;
}

/**
 * The roof pieces of a model's `faces` ({ points: [[x, y, z] x 3], key }, its triangles and their pictures): each
 * `{ outline: [x, z, ...], planes: [[a, b, c], ...], key }`, a plane's height y = c - a x - b z, the outline convex
 * and round its edge, `key` the picture most of its faces wear. Pieces wholly level are left out: the plan stands them.
 */
export function measureRoofs(faces) {
  const tris = [];
  for (const { points, key } of faces) {
    const edgeB = points[1].map((value, axis) => value - points[0][axis]),
      edgeC = points[2].map((value, axis) => value - points[0][axis]);
    const normal = [
      edgeB[1] * edgeC[2] - edgeB[2] * edgeC[1],
      edgeB[2] * edgeC[0] - edgeB[0] * edgeC[2],
      edgeB[0] * edgeC[1] - edgeB[1] * edgeC[0],
    ];
    const length = Math.hypot(...normal);
    if (length < 1e-6 || normal[1] / length < UP) continue;
    const [nx, ny, nz] = normal.map((value) => value / length);
    const flat = points.map((point) => [point[0], point[2]]);
    tris.push({
      points,
      key,
      flat,
      flatArea: Math.abs(areaOf(flat)),
      area: length / 2,
      level: ny > LEVEL,
      a: nx / ny,
      b: nz / ny,
      c: (nx * points[0][0] + ny * points[0][1] + nz * points[0][2]) / ny,
    });
  }
  const samePlane = (s, t) =>
    Math.abs(s.a - t.a) < SAME_SLOPE && Math.abs(s.b - t.b) < SAME_SLOPE && Math.abs(s.c - t.c) < SAME_HEIGHT;
  const edgesOf = (tri) => [
    [tri.points[0], tri.points[1]],
    [tri.points[1], tri.points[2]],
    [tri.points[2], tri.points[0]],
  ];
  const touchMemo = new Map();
  const touching = (s, t) => {
    const key = s.index < t.index ? `${s.index}:${t.index}` : `${t.index}:${s.index}`;
    if (!touchMemo.has(key)) {
      let shared = 0;
      for (const edge of edgesOf(s)) for (const other of edgesOf(t)) shared = Math.max(shared, overlap(edge, other));
      touchMemo.set(key, shared >= 0.05);
    }
    return touchMemo.get(key);
  };
  tris.forEach((tri, index) => (tri.index = index));
  const middle = (tri) => [0, 2].map((axis) => (tri.points[0][axis] + tri.points[1][axis] + tri.points[2][axis]) / 3);
  // A ridge or a hip: each face stands under the other's plane carried over it.
  const ridged = (s, t) => {
    const [sx, sz] = middle(s),
      [tx, tz] = middle(t);
    return heightAt(s, sx, sz) <= heightAt(t, sx, sz) + 0.02 && heightAt(t, tx, tz) <= heightAt(s, tx, tz) + 0.02;
  };
  const parent = tris.map((_, index) => index);
  const find = (index) => (parent[index] === index ? index : (parent[index] = find(parent[index])));
  for (let i = 0; i < tris.length; i++)
    for (let j = i + 1; j < tris.length; j++)
      if (touching(tris[i], tris[j]) && (samePlane(tris[i], tris[j]) || ridged(tris[i], tris[j])))
        parent[find(i)] = find(j);
  const groups = new Map();
  for (const tri of tris) {
    const root = find(tri.index);
    if (!groups.has(root)) groups.set(root, []);
    groups.get(root).push(tri);
  }
  const planesOf = (members) => {
    const planes = [];
    for (const tri of members) if (!planes.some((plane) => samePlane(plane, tri))) planes.push(tri);
    return planes;
  };
  // A piece stands where its hull is its own area and each face lies on the lowest of its planes.
  const stands = (members, planes) => {
    const hull = hullOf(members.flatMap((tri) => tri.flat));
    const area = members.reduce((sum, tri) => sum + tri.flatArea, 0);
    if (Math.abs(areaOf(hull)) > area * 1.02 + 0.05) return false;
    return members.every((tri) => {
      const [x, z] = middle(tri);
      const y = (tri.points[0][1] + tri.points[1][1] + tri.points[2][1]) / 3;
      return Math.abs(Math.min(...planes.map((plane) => heightAt(plane, x, z))) - y) < 0.03;
    });
  };
  const pieces = [];
  for (const members of groups.values()) {
    if (members.every((tri) => tri.level)) continue;
    const planes = planesOf(members);
    const parts = stands(members, planes)
      ? [members]
      : planes.flatMap((plane) =>
          convexShares(
            members.filter((tri) => samePlane(tri, plane)),
            touching,
          ),
        );
    for (const part of parts) {
      const hull = hullOf(part.flatMap((tri) => tri.flat));
      if (Math.abs(areaOf(hull)) < LEAST_AREA) continue;
      const worn = new Map();
      for (const tri of part) worn.set(tri.key, (worn.get(tri.key) ?? 0) + tri.area);
      const key = [...worn].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0][0];
      const outline = hullOf(hull.map(([x, z]) => [round(x, 2), round(z, 2)]));
      pieces.push({
        outline: outline.flat(),
        planes: planesOf(part)
          .map((plane) => [round(plane.a, 4), round(plane.b, 4), round(plane.c, 3)])
          .sort((p, q) => p[0] - q[0] || p[1] - q[1] || p[2] - q[2]),
        key,
      });
    }
  }
  return pieces.sort(
    (p, q) =>
      Math.min(...p.planes.map((plane) => plane[2])) - Math.min(...q.planes.map((plane) => plane[2])) ||
      p.outline[0] - q.outline[0] ||
      p.outline[1] - q.outline[1],
  );
}
