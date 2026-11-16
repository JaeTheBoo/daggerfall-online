// THE FORGES' SHEETS, MEASURED: a classic model's thin upright sheets - a ship's sails, a flag - as their rims and the
// point they belly out to. A sheet is faces of one picture joined at their corners, each looking within a turn of the
// rest's way or its back, both sides worn, thin beside its span and standing more than lying. The plan cannot read one
// (from the ground it is a wall to its top), so its faces are left out of the plan and stood as a sheet. Numbers only:
// where a sheet stands, never a face of it.

/** A sheet's face looks within this of its way (the cosine). */
const ALONG = 0.6;
/** A sheet stands more than lies: its way's rise is under this. */
const STANDS = 0.5;
/** A sheet spans at least this both ways (m), and is no thicker than this share of its narrower span. */
const LEAST_SPAN_M = 2;
const THIN = 0.25;

const cm = (value) => Math.round(value * 100) / 100 || 0;
const keyOf = (point) => point.map((value) => value.toFixed(3)).join();
const minus = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (v) => {
  const length = Math.hypot(...v) || 1;
  return v.map((value) => value / length);
};

/** The way most of a group's faces look along or against: the leading axis of their normals, area-weighted. */
function wayOf(group) {
  const m = [0, 0, 0, 0, 0, 0, 0, 0, 0];
  for (const { normal, area } of group)
    for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) m[i * 3 + j] += area * normal[i] * normal[j];
  let way = unit([1, 0.7, 0.4]);
  for (let k = 0; k < 64; k++)
    way = unit([0, 1, 2].map((i) => m[i * 3] * way[0] + m[i * 3 + 1] * way[1] + m[i * 3 + 2] * way[2]));
  return way;
}

/**
 * The sheets of a model's `faces` ({ points: [[x, y, z] x 3], key }): each `{ rim: [[x, y, z], ...], belly?: [x, y, z],
 * key, faces }`, its rim the corners both its sides share, round its edge, and its belly the middle of its other
 * corners, where it has any; `faces` the faces it holds, to leave out of the plan.
 */
export function measureSheets(faces) {
  const byKey = new Map();
  for (const face of faces) {
    const n = cross(minus(face.points[1], face.points[0]), minus(face.points[2], face.points[0]));
    const length = Math.hypot(...n);
    if (length < 1e-9) continue;
    const entry = { face, normal: n.map((value) => value / length), area: length / 2 };
    if (!byKey.has(face.key)) byKey.set(face.key, []);
    byKey.get(face.key).push(entry);
  }
  const sheets = [];
  for (const [key, list] of [...byKey].sort((a, b) => (a[0] < b[0] ? -1 : 1))) {
    // Faces joined at a corner.
    const parent = list.map((_, k) => k);
    const find = (k) => (parent[k] === k ? k : (parent[k] = find(parent[k])));
    const owner = new Map();
    list.forEach((entry, k) =>
      entry.face.points.forEach((point) => {
        const at = keyOf(point);
        if (owner.has(at)) parent[find(k)] = find(owner.get(at));
        else owner.set(at, k);
      }),
    );
    const groups = new Map();
    list.forEach((entry, k) => {
      const root = find(k);
      if (!groups.has(root)) groups.set(root, []);
      groups.get(root).push(entry);
    });
    for (const group of groups.values()) {
      const way = wayOf(group);
      if (Math.abs(way[1]) >= STANDS) continue;
      if (!group.every(({ normal }) => Math.abs(dot(normal, way)) >= ALONG)) continue;
      const front = group.filter(({ normal }) => dot(normal, way) > 0),
        back = group.filter(({ normal }) => dot(normal, way) < 0);
      const areaOf = (side) => side.reduce((sum, { area }) => sum + area, 0);
      if (!front.length || !back.length || Math.abs(areaOf(front) - areaOf(back)) > 0.3 * areaOf(group)) continue;
      // Its spans: level across its way, and up it.
      const across = unit(cross([0, 1, 0], way)),
        up = cross(way, across);
      const points = [...new Map(group.flatMap(({ face }) => face.points).map((p) => [keyOf(p), p])).values()];
      const span = (axis) =>
        Math.max(...points.map((p) => dot(p, axis))) - Math.min(...points.map((p) => dot(p, axis)));
      const narrow = Math.min(span(across), span(up));
      if (narrow < LEAST_SPAN_M || span(way) > THIN * narrow) continue;
      // The rim: the corners both sides share; the belly: the middle of the rest.
      const used = (side) => new Set(side.flatMap(({ face }) => face.points.map(keyOf)));
      const [fronts, backs] = [used(front), used(back)];
      const rimPoints = points.filter((p) => fronts.has(keyOf(p)) && backs.has(keyOf(p)));
      if (rimPoints.length < 3) continue;
      const others = points.filter((p) => !(fronts.has(keyOf(p)) && backs.has(keyOf(p))));
      const middle = rimPoints.reduce(
        (sum, p) => sum.map((value, axis) => value + p[axis] / rimPoints.length),
        [0, 0, 0],
      );
      const angle = (p) => Math.atan2(dot(minus(p, middle), up), dot(minus(p, middle), across));
      const rim = rimPoints.sort((a, b) => angle(a) - angle(b)).map((p) => p.map(cm));
      const belly = others.length
        ? others.reduce((sum, p) => sum.map((value, axis) => value + p[axis] / others.length), [0, 0, 0]).map(cm)
        : null;
      sheets.push({ rim, ...(belly ? { belly } : {}), key, faces: group.map(({ face }) => face) });
    }
  }
  return sheets;
}
