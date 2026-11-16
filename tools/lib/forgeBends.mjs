// THE FORGES' BENDS, MEASURED: a thin wall that bends as it runs (a ruin's curved wall, a broken round tower) as the
// stations along it. Its upright faces' feet pair across the wall, a face and the one looking back at it within a
// wall's thickness; the pairs chain end to end, and where two meet is a station: the point on each side and how high
// the wall stands there. Numbers only: where the wall runs and how high, never a face of it.

/** A face stands upright where its normal's rise is under this; its foot lies within this of the floor (m). */
const UPRIGHT = 0.3;
const FOOT_M = 0.01;
/** Two feet pair across the wall where they look back at each other within this thickness (m). */
const THICK_M = 1.5;
/** The most a bend turns at a station (radians): an eighth of a turn and a little. */
const BEND_TURN = 0.9;
/** A foot shorter than this joining a bend's two ends (m) is its end's cap. */
const CAP_M = 1.5;

const mm = (value) => Math.round(value * 1000) / 1000 || 0;
const key2 = (point) => point.map((value) => value.toFixed(3)).join();

/**
 * The bend of `tris` ({ points, n, area, pic }) standing on the floor `min[1]`: `{ stations, wear, closed? }`, each
 * station `[sideX, sideZ, sideTop, otherX, otherZ, otherTop]` in order along it, and `wear` the looks (indices into
 * `keys`, each added where it is not) its sides, its top and its ends wear. Null where its feet are not one bend.
 */
export function measureBend(tris, min, keys) {
  const floor = min[1];
  const feet = [];
  for (const tri of tris) {
    if (Math.abs(tri.n[1]) >= UPRIGHT) continue;
    for (let k = 0; k < 3; k++) {
      const [p, q] = [tri.points[k], tri.points[(k + 1) % 3]];
      if (Math.abs(p[1] - floor) > FOOT_M || Math.abs(q[1] - floor) > FOOT_M) continue;
      const length = Math.hypot(q[0] - p[0], q[2] - p[2]);
      if (length < 0.05) continue;
      const flat = Math.hypot(tri.n[0], tri.n[2]) || 1;
      feet.push({ a: [p[0], p[2]], b: [q[0], q[2]], n: [tri.n[0] / flat, tri.n[2] / flat], length, tri });
    }
  }
  const dot = (u, v) => u[0] * v[0] + u[1] * v[1];
  const minus = (u, v) => [u[0] - v[0], u[1] - v[1]];
  // A foot's partner: the one looking back at it across the wall, beside it along its run.
  const partnerOf = (foot) => {
    const along = [-foot.n[1], foot.n[0]];
    const [s0, s1] = [dot(foot.a, along), dot(foot.b, along)].sort((x, y) => x - y);
    return feet.find((other) => {
      if (other === foot || dot(other.n, foot.n) > -0.95) return false;
      const gap = -dot(minus(other.a, foot.a), foot.n);
      if (gap < 0.05 || gap > THICK_M) return false;
      const [o0, o1] = [dot(other.a, along), dot(other.b, along)].sort((x, y) => x - y);
      return Math.min(s1, o1) - Math.max(s0, o0) > 0.3 * Math.min(s1 - s0, o1 - o0);
    });
  };
  const pairs = [];
  const paired = new Set();
  for (const foot of feet) {
    if (paired.has(foot)) continue;
    const other = partnerOf(foot);
    if (!other || paired.has(other) || partnerOf(other) !== foot) continue;
    paired.add(foot).add(other);
    pairs.push([foot, other]);
  }
  if (pairs.length < 2) return null;
  // The pairs chained end to end: each side's foot meets the next pair's on that side.
  const ends = (foot) => [key2(foot.a), key2(foot.b)];
  const meets = (foot, other) => ends(foot).some((end) => ends(other).includes(end));
  const neighbours = (pair) => pairs.filter((other) => other !== pair && other.some((foot) => meets(pair[0], foot)));
  if (pairs.some((pair) => neighbours(pair).length > 2)) return null;
  const start = pairs.find((pair) => neighbours(pair).length < 2) ?? pairs[0];
  const closed = neighbours(start).length === 2;
  const chain = [start];
  for (let next = neighbours(start)[0]; next && !chain.includes(next);) {
    chain.push(next);
    next = neighbours(next).find((pair) => !chain.includes(pair));
  }
  if (chain.length !== pairs.length) return null;
  // Each pair's feet named by side: the one meeting the side's foot before it.
  const sides = [start.slice()];
  for (let k = 1; k < chain.length; k++) {
    const [side] = sides[k - 1];
    const pair = chain[k];
    const first = pair.find((foot) => meets(side, foot));
    const second = pair.find((foot) => foot !== first);
    if (!first || !meets(sides[k - 1][1], second)) return null;
    sides.push([first, second]);
  }
  const shared = (foot, other) => {
    const at = ends(foot).findIndex((end) => ends(other).includes(end));
    return at === 0 ? foot.a : foot.b;
  };
  const free = (foot, other) => (shared(foot, other) === foot.a ? foot.b : foot.a);
  const topAt = ([x, z]) =>
    mm(
      Math.max(
        floor,
        ...tris.flatMap((tri) =>
          tri.points.filter((p) => Math.abs(p[0] - x) < 0.01 && Math.abs(p[2] - z) < 0.01).map((p) => p[1]),
        ),
      ),
    );
  const station = (one, two) => [mm(one[0]), mm(one[1]), topAt(one), mm(two[0]), mm(two[1]), topAt(two)];
  const stations = [];
  const last = sides.length - 1;
  if (!closed) {
    const [one, two] = sides[0];
    const near = (foot, point) =>
      Math.hypot(...minus(foot.a, point)) < Math.hypot(...minus(foot.b, point)) ? foot.a : foot.b;
    const head = free(one, sides[1][0]);
    stations.push(station(head, near(two, head)));
  }
  for (let k = 0; k < (closed ? sides.length : last); k++) {
    const [here, there] = [sides[k], sides[(k + 1) % sides.length]];
    stations.push(station(shared(here[0], there[0]), shared(here[1], there[1])));
  }
  if (!closed) {
    const [one, two] = sides[last];
    const tail = free(one, sides[last - 1][0]);
    const other = free(two, sides[last - 1][1]);
    stations.push(station(tail, other));
  }
  // A bend turns gently and more than once; a wall turning one corner stays its parts.
  const turns = stations.slice(1, -1).map((here, k) => {
    const [before, after] = [stations[k], stations[k + 2]];
    const [u, v] = [minus([here[0], here[1]], [before[0], before[1]]), minus([after[0], after[1]], [here[0], here[1]])];
    return Math.acos(Math.max(-1, Math.min(1, dot(u, v) / (Math.hypot(...u) * Math.hypot(...v) || 1))));
  });
  if (turns.length < 2 || turns.some((turn) => turn > BEND_TURN)) return null;
  // What it wears: its sides the paired faces' most-worn, its top the faces looking up, its ends their caps'.
  const endPoints = closed
    ? []
    : [stations[0], stations[stations.length - 1]].flatMap((s) => [key2([s[0], s[1]]), key2([s[3], s[4]])]);
  const caps = feet.filter(
    (foot) => !paired.has(foot) && foot.length < CAP_M && ends(foot).every((end) => endPoints.includes(end)),
  );
  if (feet.some((foot) => !paired.has(foot) && !caps.includes(foot))) return null;
  const best = (list) => {
    const area = new Map();
    for (const tri of list) area.set(tri.pic, (area.get(tri.pic) ?? 0) + tri.area);
    const top = [...area].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0];
    if (!top) return -1;
    if (!keys.includes(top[0])) keys.push(top[0]);
    return keys.indexOf(top[0]);
  };
  const capTris = new Set(caps.map((foot) => foot.tri));
  const side = best(tris.filter((tri) => Math.abs(tri.n[1]) < UPRIGHT && !capTris.has(tri)));
  const top = best(tris.filter((tri) => tri.n[1] >= UPRIGHT));
  const cap = best([...capTris]);
  return {
    stations,
    wear: [side, top >= 0 ? top : side, cap >= 0 ? cap : top >= 0 ? top : side],
    ...(closed ? { closed } : {}),
  };
}
