// @ts-check
// THE PROP FORGE'S BENDS: a thin wall that bends as it runs - a ruin's curved wall, a broken round tower - built from
// its stations (propTable.js `bend`), its corners rounded so it follows its curve: each side from the floor up to its
// broken top, the top across it and a cap at each open end, each in the picture the classic's wore there.

/** How many times a bend's corners are rounded in plan: each pass cuts every corner a quarter along the runs either
 *  side. */
const ROUNDS = 2;

/** The stations with their corners rounded ROUNDS times; an open bend keeps its two ends. */
function rounded(stations, closed) {
  let list = stations;
  for (let pass = 0; pass < ROUNDS; pass++) {
    const out = closed ? [] : [list[0]];
    const runs = closed ? list.length : list.length - 1;
    for (let k = 0; k < runs; k++) {
      const [from, to] = [list[k], list[(k + 1) % list.length]];
      const at = (/** @type {number} */ share) => from.map((value, i) => value + (to[i] - value) * share);
      if (closed || k > 0) out.push(at(0.25));
      if (closed || k < runs - 1) out.push(at(0.75));
    }
    if (!closed) out.push(list[list.length - 1]);
    list = out;
  }
  return list;
}

/** The top of a side (its stations' points [x, z] and tops, `closed` round) at the point of it nearest `point`: the
 *  broken top keeps its peaks where the rounding has moved its corners. */
function topNear(points, tops, closed, point) {
  let best = Infinity,
    top = tops[0];
  const runs = closed ? points.length : points.length - 1;
  for (let k = 0; k < runs; k++) {
    const [from, to] = [points[k], points[(k + 1) % points.length]];
    const run = [to[0] - from[0], to[1] - from[1]];
    const length = run[0] * run[0] + run[1] * run[1] || 1;
    const share = Math.max(0, Math.min(1, ((point[0] - from[0]) * run[0] + (point[1] - from[1]) * run[1]) / length));
    const off = Math.hypot(from[0] + run[0] * share - point[0], from[1] + run[1] * share - point[1]);
    if (off < best) [best, top] = [off, tops[k] + (tops[(k + 1) % tops.length] - tops[k]) * share];
  }
  return top;
}

/** A face laid from `low` up to each corner's top: a quad, a triangle where one top is at the floor, or nothing,
 *  wound to look along `out`. @param {any} add @param {any} look @param {number[][]} run @param {number[]} tops
 *  @param {number} low @param {number[]} out */
function upright(add, look, [a, b], [topA, topB], low, out) {
  const up = (point, top) => [point[0], top, point[1]];
  const foot = (point) => [point[0], low, point[1]];
  const corners =
    topA > low + 0.01 && topB > low + 0.01
      ? [foot(a), foot(b), up(b, topB), up(a, topA)]
      : topA > low + 0.01
        ? [foot(a), foot(b), up(a, topA)]
        : topB > low + 0.01
          ? [foot(a), foot(b), up(b, topB)]
          : null;
  if (!corners) return;
  const across = [b[0] - a[0], b[1] - a[1]];
  // In this order the face looks a quarter turn round from the run; turned round where `out` is the other way.
  const ordered = across[1] * out[0] - across[0] * out[1] < 0 ? corners : corners.slice().reverse();
  (ordered.length === 4 ? add.quad : add.tri)(look, ordered);
}

/** A triangle of the top, wound to look up. */
function lid(add, look, corners) {
  const [first, second, third] = corners;
  const turn = (second[0] - first[0]) * (third[2] - first[2]) - (second[2] - first[2]) * (third[0] - first[0]);
  if (Math.abs(turn) < 1e-9) return;
  add.tri(look, turn < 0 ? corners : [first, third, second]);
}

/** A bend built in `fit` (its box) with `add` (propParts' builder), in `looks` by its `wear` [sides, top, ends]. */
export function bendWall(add, fit, looks, { stations, wear, closed = false }) {
  const list = rounded(stations, closed).map((station) => station.slice());
  for (const [x, z, y] of [
    [0, 1, 2],
    [3, 4, 5],
  ]) {
    const points = stations.map((station) => [station[x], station[z]]),
      tops = stations.map((station) => station[y]);
    for (const station of list) station[y] = topNear(points, tops, closed, [station[x], station[z]]);
  }
  // The rounding cuts the corners the box's faces stood on: the point nearest each face is drawn out to it.
  for (const [i, j, to] of [
    [0, 3, fit.x0],
    [0, 3, fit.x1],
    [1, 4, fit.z0],
    [1, 4, fit.z1],
    [2, 5, fit.y1],
  ]) {
    const near = (station, k) => Math.abs(station[k] - to);
    const best = list.reduce((found, station) => {
      const k = near(station, i) <= near(station, j) ? i : j;
      return !found || near(station, k) < near(found[0], found[1]) ? [station, k] : found;
    }, null);
    if (best) best[0][best[1]] = to;
  }
  const [side, top, end] = wear.map((k) => looks[k]);
  const low = fit.y0;
  const runs = closed ? list.length : list.length - 1;
  for (let k = 0; k < runs; k++) {
    const [here, next] = [list[k], list[(k + 1) % list.length]];
    const one = [here[0], here[1]],
      two = [here[3], here[4]];
    // Each side looks away from the other.
    for (const [from, to, tops, other] of [
      [one, [next[0], next[1]], [here[2], next[2]], two],
      [two, [next[3], next[4]], [here[5], next[5]], one],
    ])
      upright(add, side, [from, to], tops, low, [from[0] - other[0], from[1] - other[1]]);
    const corners = [
      [here[0], here[2], here[1]],
      [next[0], next[2], next[1]],
      [next[3], next[5], next[4]],
      [here[3], here[5], here[4]],
    ];
    lid(add, top, [corners[0], corners[1], corners[2]]);
    lid(add, top, [corners[0], corners[2], corners[3]]);
  }
  if (closed) return;
  for (const [at, beyond] of [
    [list[0], list[1]],
    [list[list.length - 1], list[list.length - 2]],
  ]) {
    const middle = [(at[0] + at[3]) / 2, (at[1] + at[4]) / 2];
    const onward = [(beyond[0] + beyond[3]) / 2, (beyond[1] + beyond[4]) / 2];
    upright(
      add,
      end,
      [
        [at[0], at[1]],
        [at[3], at[4]],
      ],
      [at[2], at[5]],
      low,
      [middle[0] - onward[0], middle[1] - onward[1]],
    );
  }
}
