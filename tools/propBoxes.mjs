// THE PROP FORGE'S TABLE, MEASURED: for each piece the Prop Forge stands (src/world/props/propRoles.js), the box its
// classic ARCH3D model fills (metres, to the millimetre, in the model's own frame), the three pictures it wears most by
// area with their sizes in pixels (and any other its outline names), its doors and their pictures, its top's cover,
// and a monument's outline or a built piece's parts - its section's span level by level - read once off the freeware's
// ARCH3D and TEXTURE files, so the game never reads a classic model for a piece the Prop Forge stands. Numbers only.
//
//   ARENA2_PATH=... node tools/propBoxes.mjs            prints the module
//   ARENA2_PATH=... node tools/propBoxes.mjs --write    writes src/world/props/propTable.js (format it after)
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { Arch3dFile } from '../src/formats/arch3dFile.js';
import { TextureFile, texName } from '../src/formats/textureFile.js';
import { dfMeshToModel } from '../src/world/meshReader.js';
import { PROP_ROLES } from '../src/world/props/propRoles.js';
import { measureDoors } from './lib/forgeDoors.mjs';
import { measureBend } from './lib/forgeBends.mjs';
import { measureRadial } from './lib/forgeRadial.mjs';
import { CHAIR_SEAT_DEFAULT, CHAIR_SEAT_MIN, CHAIR_SEAT_MAX } from '../src/world/chairSeat.js';

const MODULE = 'src/world/props/propTable.js';
// A plain zero for a negative one rounded away, as the written table reads it back.
const mm = (value) => Math.round(value * 1000) / 1000 || 0;
/** A rock taller than this (m) can stand across a walker's way, so its relief is measured. */
const RELIEF_TALL_M = 1.2;
/** A relief's nodes, about a metre apart, and at most this many a side. */
const RELIEF_NODES = 17;

/** The classic's top over a rock's box: its nodes a side ([x, z]), the classic's top at each (centimetres over the
 *  box's floor, row by row from the box's -z, -x corner), and its peak, its highest corner's [x, z]. */
function reliefOf(tris, min, max) {
  const count = (axis) => Math.min(RELIEF_NODES, Math.max(2, Math.round(max[axis] - min[axis]) + 1));
  const grid = [count(0), count(2)];
  const topAt = (x, z) => {
    let top = min[1];
    for (const { points } of tris) {
      const [a, b, c] = points;
      const area = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
      if (Math.abs(area) < 1e-9) continue;
      const u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / area,
        v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / area;
      if (u < -1e-9 || v < -1e-9 || u + v > 1 + 1e-9) continue;
      top = Math.max(top, a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]));
    }
    return top;
  };
  const tops = [];
  for (let row = 0; row < grid[1]; row++)
    for (let column = 0; column < grid[0]; column++)
      tops.push(
        Math.round(
          (topAt(
            min[0] + ((max[0] - min[0]) * column) / (grid[0] - 1),
            min[2] + ((max[2] - min[2]) * row) / (grid[1] - 1),
          ) -
            min[1]) *
            100,
        ),
      );
  const peak = tris.flatMap((tri) => tri.points).reduce((best, point) => (point[1] > best[1] ? point : best));
  return { grid, peak: [mm(peak[0]), mm(peak[2])], tops };
}

/** The families stacked from the floor up, whose outline is measured: the yard's stones and monuments. */
const OUTLINED = new Set([
  'headstone',
  'obelisk',
  'tomb',
  'statue',
  'column',
  'sarcophagus',
  'mausoleum',
  'signPole',
  'pillar',
  'rock',
]);
/** At most this many levels an outline keeps, and a part's. */
const OUTLINE_RINGS = 16;
const PART_RINGS = 10;
/** A board's least thickness (m): a part that is a face alone stands this thick. */
const BOARD_M = 0.02;
/** How far within a run's skin a face may stand and still be what the run wears there (m). */
const SKIN_M = 0.03;
/** A section whose area is under this share of its span's is a thin wall that turns or bends. */
const SPARSE = 0.6;
/** The families whose thin walls turn or bend (a ruin's corner, a chair's arms round its seat), and how thick such a
 *  wall stands at most (m): two faces of one way this near are its two sides. */
const WALLED = { ruin: 0.9, chair: 0.15, greatTree: 0.6 };
/** The families built in their box whose faces' looks are measured: the front, sides, top and back each wear theirs. */
const BOXED = new Set(['wardrobe', 'cabinet', 'dresser', 'crate']);
/** About how many triangles a part stands in: four faces a run where its corners are square, else eight, a hollow's
 *  inside as many again, and its caps. */
function facesOf({ rings, inner }) {
  const edges = rings.every((ring) => ring.slice(5, 9).every((cut) => cut < 0.03)) ? 4 : 8;
  return (rings.length - 1) * edges * 2 * (inner === undefined ? 1 : 2) + (edges - 2) * 2;
}
/** The most triangles a piece of parts is laid out to stand in (the test's ceiling is 400). */
const PART_FACES = 300;
/** About how many a door's frame and the cut round it add. */
const DOOR_FACES = 50;
/** A part of a piece over its faces' budget under this share of its box's volume (times how coarse) is left out. */
const SPECK = 0.0002;
/** The families made of parts, whose parts' outlines are measured. */
const PARTED = new Set([
  'chair',
  'stepShelf',
  'ankh',
  'panel',
  'grave',
  'greatTree',
  'boat',
  'tent',
  'temple',
  'caveMouth',
  'hut',
  'ramp',
  'anvil',
  'spinningWheel',
  'organ',
  'pillory',
  'noticeBoard',
  'crypt',
  'signpost',
  'signFrame',
  'table',
  'gateFrame',
  'rack',
  'siege',
  'parkBench',
  'graveSlab',
  'railFence',
  'ladder',
  'bench',
  'counter',
  'armchair',
  'throne',
  'lectern',
  'pedestal',
  'gateArch',
  'arcade',
  'ruinArch',
  'shrineFront',
  'gazebo',
  'wellHouse',
  'canopy',
  'cart',
  'trough',
  'fountain',
  'wallPanel',
  'hearth',
  'beam',
  'cupboard',
  'ruin',
  'bed',
  'archway',
]);

/** The classic's section at height y - the x and z its faces span there, and how far its four corners are cut back
 *  (front left, front right, back right, back left: the span along its diagonals) - or null where none crosses it. */
function sectionAt(tris, y) {
  let [x0, x1, z0, z1, s0, s1, d0, d1] = [
    Infinity,
    -Infinity,
    Infinity,
    -Infinity,
    Infinity,
    -Infinity,
    Infinity,
    -Infinity,
  ];
  for (const { points } of tris)
    for (let k = 0; k < 3; k++) {
      const p = points[k],
        q = points[(k + 1) % 3];
      if ((p[1] - y) * (q[1] - y) >= 0) continue;
      const t = (y - p[1]) / (q[1] - p[1]);
      const x = p[0] + (q[0] - p[0]) * t,
        z = p[2] + (q[2] - p[2]) * t;
      [x0, x1, z0, z1] = [Math.min(x0, x), Math.max(x1, x), Math.min(z0, z), Math.max(z1, z)];
      [s0, s1, d0, d1] = [Math.min(s0, x + z), Math.max(s1, x + z), Math.min(d0, x - z), Math.max(d1, x - z)];
    }
  if (!(x0 <= x1)) return null;
  const most = Math.min(x1 - x0, z1 - z0);
  const cut = (value) => Math.min(most, Math.max(0, value));
  return [x0, x1, z0, z1, cut(d0 + z1 - x0), cut(x1 + z1 - s1), cut(x1 - z0 - d1), cut(s0 - x0 - z0)];
}

/** Douglas-Peucker over levels [y, x0, x1, z0, z1]: the fewest that keep every other within `tol` of the lines
 *  between them, read along the outline's own length (so a step, two levels at one height, keeps its two). */
function simplified(levels, tol) {
  const along = [0];
  for (let k = 1; k < levels.length; k++)
    along.push(along[k - 1] + Math.hypot(...levels[k].map((v, i) => v - levels[k - 1][i])));
  const keep = new Set([0, levels.length - 1]);
  const split = (from, to) => {
    let worst = -1,
      far = tol;
    for (let k = from + 1; k < to; k++) {
      const share = (along[k] - along[from]) / (along[to] - along[from] || 1);
      const off = Math.max(
        ...levels[k].map((v, i) => Math.abs(v - (levels[from][i] + (levels[to][i] - levels[from][i]) * share))),
      );
      if (off > far) [worst, far] = [k, off];
    }
    if (worst < 0) return;
    keep.add(worst);
    split(from, worst);
    split(worst, to);
  };
  split(0, levels.length - 1);
  return [...keep].sort((a, b) => a - b).map((k) => levels[k]);
}

/** Levels [y, ...section] - each its sections at the foot and head of each slab between two heights its faces turn
 *  at, and its middle where that bends - for the slabs `slabs` ([low, high, faces crossing it]). */
function levelsOf(slabs) {
  const levels = [];
  const push = (y, span) => {
    const level = [y, ...span];
    const last = levels[levels.length - 1];
    if (!last || level.some((v, i) => Math.abs(v - last[i]) > 0.002)) levels.push(level);
  };
  for (const [low, high, tris, inner = []] of slabs) {
    const near = Math.min(0.001, (high - low) / 4);
    // A hollow slab's section goes on with its hollow's span.
    const at = (y) => {
      const outer = sectionAt(tris, y),
        hollow = inner.length ? sectionAt(inner, y) : null;
      return outer && (!inner.length || hollow) ? [...outer, ...(hollow ? hollow.slice(0, 4) : [])] : null;
    };
    const bottom = at(low + near),
      middle = at((low + high) / 2),
      top = at(high - near);
    if (!bottom || !top || !middle) continue;
    push(low, bottom);
    if (middle.some((v, i) => Math.abs(v - (bottom[i] + top[i]) / 2) > 0.01)) push((low + high) / 2, middle);
    push(high, top);
  }
  return levels;
}

/** The slabs of `tris` between each two heights a corner stands at: [low, high, the faces crossing it]. */
function slabsOf(tris) {
  const heights = [...new Set(tris.flatMap((tri) => tri.points.map((p) => mm(p[1]))))].sort((a, b) => a - b);
  const slabs = [];
  for (let k = 0; k + 1 < heights.length; k++) {
    const [low, high] = [heights[k], heights[k + 1]];
    if (high - low < 0.002) continue;
    const middle = (low + high) / 2;
    const crossing = tris.filter(
      (tri) => Math.min(...tri.points.map((p) => p[1])) < middle && Math.max(...tri.points.map((p) => p[1])) > middle,
    );
    if (crossing.length) slabs.push([low, high, crossing]);
  }
  return slabs;
}

/** An outline from its levels: the fewest within `least` (or a share of `size`) of them, at most `most`, each a board
 *  thick at least within the piece's `box`, and each run's looks - the most-worn on its standing and sloping faces,
 *  front and side, and on its flat tops (`within` its head), among `tris` - each added to `keys` where it is not. */
function outlineFrom(levels, tris, keys, { box, size, least, most, within = () => true }) {
  let rings = levels;
  for (let tol = Math.max(least, size * 0.015); ; tol *= 1.4) {
    rings = simplified(levels, tol);
    if (rings.length <= most) break;
  }
  // A face with no thickness (a board's picture alone) stands a board's thickness, within the piece's box.
  rings = rings.map(([y, x0, x1, z0, z1, ...rest]) => {
    const [a, b] = thick(x0, x1, box.min[0], box.max[0]),
      [c, d] = thick(z0, z1, box.min[2], box.max[2]);
    return [y, a, b, c, d, ...rest].map(mm);
  });
  const best = (pick) => {
    const area = new Map();
    for (const tri of tris) if (pick(tri)) area.set(tri.pic, (area.get(tri.pic) ?? 0) + tri.area);
    const top = [...area].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0];
    if (!top) return -1;
    if (!keys.includes(top[0])) keys.push(top[0]);
    return keys.indexOf(top[0]);
  };
  const middleY = (tri) => (tri.points[0][1] + tri.points[1][1] + tri.points[2][1]) / 3;
  const wear = [];
  for (let k = 0; k + 1 < rings.length; k++) {
    const [low, high] = [rings[k][0], rings[k + 1][0]];
    const upright = (tri) => Math.abs(tri.n[1]) < 0.95 && middleY(tri) >= low - 0.005 && middleY(tri) <= high + 0.005;
    // A face counts where it stands at the run's skin, not within it (a door's picture laid over a cupboard's front).
    const skin = (tri, i) => {
      const middle = [0, 1, 2].map((axis) => (tri.points[0][axis] + tri.points[1][axis] + tri.points[2][axis]) / 3);
      const share = high > low ? Math.min(1, Math.max(0, (middle[1] - low) / (high - low))) : 0;
      const edge = rings[k][i] + (rings[k + 1][i] - rings[k][i]) * share;
      return Math.abs(middle[i < 3 ? 0 : 2] - edge) <= SKIN_M;
    };
    const facing = (tri) => upright(tri) && Math.abs(tri.n[2]) >= Math.abs(tri.n[0]);
    const ahead = best((tri) => facing(tri) && tri.n[2] > 0 && skin(tri, 4)),
      behind = best((tri) => facing(tri) && tri.n[2] < 0 && skin(tri, 3)),
      side = best((tri) => upright(tri) && Math.abs(tri.n[2]) < Math.abs(tri.n[0]) && skin(tri, tri.n[0] > 0 ? 2 : 1));
    const front = ahead >= 0 ? ahead : behind;
    const top = best(
      (tri) =>
        tri.n[1] >= 0.95 &&
        Math.abs(middleY(tri) - high) <= Math.max(0.02, (high - low) * 0.25) &&
        within(tri, rings[k + 1]),
    );
    // A run more lying than standing is a gentle top (a ledger's), its slopes in the look of the flat faces within it.
    const amid = (tri) => middleY(tri) > low + 0.01 && middleY(tri) < high - 0.01;
    const areaOf = (pick) => tris.reduce((sum, tri) => sum + (pick(tri) ? tri.area : 0), 0);
    const flat = (tri) => tri.n[1] >= 0.95 && amid(tri) && within(tri, rings[k]);
    const lying = areaOf(flat) > areaOf(upright) ? best(flat) : -1;
    const before = wear[k - 1] ?? [0, 0, 0];
    const f = lying >= 0 ? lying : front >= 0 ? front : side >= 0 ? side : before[0],
      s = lying >= 0 ? lying : side >= 0 ? side : f;
    // Its back where it wears another than its front (a notice board's).
    const back = lying < 0 && behind >= 0 && behind !== f ? [behind] : [];
    wear.push([f, s, top >= 0 ? top : s, ...back]);
  }
  return { rings, wear };
}

/** A monument's outline: its levels [y, x0, x1, z0, z1, and its four corners' cuts] from its floor up - each a height
 *  its section turns at, two at one height where it steps - and for each run between two levels the looks (indices
 *  into `keys`) its front (its z faces), its sides (its x faces) and its top wear. Measures only: the section's span. */
function outlineOf(tris, min, max, keys) {
  const size = Math.max(...max.map((v, i) => v - min[i]));
  const box = { min, max };
  return outlineFrom(levelsOf(slabsOf(tris)), tris, keys, { box, size, least: 0.012, most: OUTLINE_RINGS });
}

/** A span at least a board thick, widened about its middle and kept within lo..hi. */
function thick(from, to, lo, hi) {
  if (to - from >= BOARD_M) return [from, to];
  const middle = Math.min(hi - BOARD_M / 2, Math.max(lo + BOARD_M / 2, (from + to) / 2));
  return [middle - BOARD_M / 2, middle + BOARD_M / 2];
}

/** The faces `tris` grouped where they meet: by a corner they share, or (with `at`) by a point where they cross the
 *  height `at` - there a group whose section is a thin wall turning a corner or a bend split by the way its faces
 *  look, and a closed section within another's its hollow (`inner`). A group lying within another's span across x and
 *  z otherwise joins it. Each with its span, [x0, x1, z0, z1]. */
function groupsOf(tris, at = null, wall = 0) {
  const key = (p) => p.map((v) => Math.round(v * 1000)).join();
  const pointsOf = (tri) => {
    if (at === null) return tri.points;
    const out = [];
    for (let k = 0; k < 3; k++) {
      const [p, q] = [tri.points[k], tri.points[(k + 1) % 3]];
      if ((p[1] - at) * (q[1] - at) >= 0) continue;
      const t = (at - p[1]) / (q[1] - p[1]);
      out.push([p[0] + (q[0] - p[0]) * t, at, p[2] + (q[2] - p[2]) * t]);
    }
    // Wound so its face looks to its right, so a closed section's area adds up.
    if (out.length === 2 && -(out[1][2] - out[0][2]) * tri.n[0] + (out[1][0] - out[0][0]) * tri.n[2] < 0) out.reverse();
    return out;
  };
  const parent = new Map();
  const find = (k) => {
    while (parent.get(k) !== k) k = parent.get(k);
    return k;
  };
  const listed = tris.map(pointsOf);
  for (const points of listed) for (const p of points) if (!parent.has(key(p))) parent.set(key(p), key(p));
  for (const points of listed)
    for (const p of points.slice(1)) {
      const [a, b] = [find(key(points[0])), find(key(p))];
      if (a !== b) parent.set(a, b);
    }
  const groups = new Map();
  tris.forEach((tri, k) => {
    if (!listed[k].length) return;
    const root = find(key(listed[k][0]));
    if (!groups.has(root)) groups.set(root, { tris: [], points: [], area: 0 });
    const group = groups.get(root);
    group.tris.push(tri);
    group.points.push(...listed[k]);
    if (listed[k].length === 2) {
      const [p, q] = listed[k];
      group.area += (p[0] * q[2] - q[0] * p[2]) / 2;
    }
  });
  const spanOf = (points) => [
    Math.min(...points.map((p) => p[0])),
    Math.max(...points.map((p) => p[0])),
    Math.min(...points.map((p) => p[2])),
    Math.max(...points.map((p) => p[2])),
  ];
  const inside = (a, b, by) => a[0] >= b[0] - by && a[1] <= b[1] + by && a[2] >= b[2] - by && a[3] <= b[3] + by;
  const roomy = (span) => span[1] - span[0] >= 0.05 && span[3] - span[2] >= 0.05;
  /** Each group within another's span joined to it: as its hollow where it is a closed section well within it. */
  const joined = (list) => {
    for (let merged = true; merged;) {
      merged = false;
      outer: for (let i = 0; i < list.length; i++)
        for (let j = 0; j < list.length; j++)
          if (i !== j && inside(list[i].span, list[j].span, 0.01)) {
            const [held, around] = [list[i], list[j]];
            const hollow =
              at !== null && roomy(held.span) && Math.abs(held.area) > 0.002 && inside(held.span, around.span, -0.01);
            list[j] = {
              tris: [...around.tris, ...(hollow ? [] : held.tris)],
              points: [...around.points, ...(hollow ? [] : held.points)],
              area: around.area,
              span: around.span,
              inner: [...around.inner, ...(hollow ? held.tris : held.inner)],
            };
            list.splice(i, 1);
            merged = true;
            break outer;
          }
    }
    return list;
  };
  // A closed section's area (its points each an end of two of its pieces); an open one's none.
  const closed = (group) => {
    const ends = new Map();
    for (const p of group.points) ends.set(key(p), (ends.get(key(p)) ?? 0) + 1);
    return [...ends.values()].every((count) => count % 2 === 0) ? group.area : 0;
  };
  const list = joined(
    [...groups.values()].map((group) => ({ ...group, area: closed(group), span: spanOf(group.points), inner: [] })),
  );
  if (at === null || !wall) return list;
  // A thin wall turning a corner or bending (its section's area a small share of its span's): its faces by the
  // quarter-turn they look along, each way's as they meet, a short end within a longer wall's span joined to it.
  return list.flatMap((group) => {
    const [x0, x1, z0, z1] = group.span;
    if (group.inner.length || Math.abs(group.area) > SPARSE * (x1 - x0) * (z1 - z0)) return [group];
    const ways = new Map();
    // Its sloping tops leave its walls' spans to its walls' own faces, which cross them as they fall.
    group.tris.forEach((tri) => {
      if (Math.abs(tri.n[1]) > 0.3) return;
      const turn = Math.round(((Math.atan2(tri.n[2], tri.n[0]) / Math.PI) * 4 + 8) % 4) % 4;
      if (!ways.has(turn)) ways.set(turn, []);
      ways.get(turn).push(tri);
    });
    if (ways.size < 2) return [group];
    // A wall's two faces, looking the same way and standing within a wall's thickness of each other, are one wall.
    const walls = (list) => {
      const near = (a, b) => a[0] <= b[1] + wall && b[0] <= a[1] + wall && a[2] <= b[3] + wall && b[2] <= a[3] + wall;
      for (let merged = true; merged;) {
        merged = false;
        outer: for (let i = 0; i < list.length; i++)
          for (let j = i + 1; j < list.length; j++)
            if (near(list[i].span, list[j].span)) {
              const points = [...list[i].points, ...list[j].points];
              list[i] = { tris: [...list[i].tris, ...list[j].tris], points, area: 0, span: spanOf(points), inner: [] };
              list.splice(j, 1);
              merged = true;
              break outer;
            }
      }
      return list;
    };
    return joined([...ways.values()].flatMap((own) => walls(groupsOf(own, at, 0))));
  });
}

/** A piece made of parts: its slabs split where its section falls apart (a frame's two posts under its lintel), each
 *  run of one section from slab to slab - the one most alike above - a part with its own outline, as a monument's, a
 *  hollow part's inside its own skin; a face lying flat apart from them a slab a board thick under it. */
function partsOf(tris, min, max, keys, wall = 0, doors = 0) {
  const box = { min, max };
  const slabs = slabsOf(tris).map(([low, high, crossing]) => ({
    low,
    high,
    groups: groupsOf(crossing, (low + high) / 2, wall),
  }));
  const shared = (a, b) => {
    const wide = Math.min(a[1], b[1]) - Math.max(a[0], b[0]) + 0.01,
      deep = Math.min(a[3], b[3]) - Math.max(a[2], b[2]) + 0.01;
    if (wide <= 0 || deep <= 0) return 0;
    const area = (s) => (s[1] - s[0] + 0.01) * (s[3] - s[2] + 0.01);
    return (wide * deep) / (area(a) + area(b) - wide * deep);
  };
  // How much of `a` lies within `b` (a fin's section held within the one below it as it falls).
  const held = (a, b) => {
    const wide = Math.min(a[1], b[1]) - Math.max(a[0], b[0]) + 0.01,
      deep = Math.min(a[3], b[3]) - Math.max(a[2], b[2]) + 0.01;
    return wide <= 0 || deep <= 0 ? 0 : (wide * deep) / ((a[1] - a[0] + 0.01) * (a[3] - a[2] + 0.01));
  };
  const chains = [];
  let open = [];
  for (let k = 0; k < slabs.length; k++) {
    const slab = slabs[k],
      before = slabs[k - 1];
    const joined = before && Math.abs(before.high - slab.low) < 1e-6;
    const next = [];
    // Each group goes on with the chain below most like it, where that chain is most like it in turn.
    const likest = (group, among) =>
      among.reduce((best, other) =>
        shared(other.last?.span ?? other.span, group.span) > shared(best.last?.span ?? best.span, group.span)
          ? other
          : best,
      );
    for (const group of slab.groups) {
      const chainBelow = joined && open.length ? likest(group, open) : null;
      const alike =
        chainBelow &&
        (shared(chainBelow.last.span, group.span) > 0.3 || held(group.span, chainBelow.last.span) > 0.8) &&
        likest(chainBelow.last, slab.groups) === group &&
        !chainBelow.last.inner.length === !group.inner.length;
      const chain = alike ? chainBelow : { slabs: [] };
      if (!alike) chains.push(chain);
      chain.slabs.push([slab.low, slab.high, group.tris, group.inner]);
      chain.last = group;
      next.push(chain);
    }
    open = next;
  }
  const flats = tris.filter((tri) => tri.n[1] >= 0.95);
  // A flat top over the part, within its span at that level, is its top.
  const within = (tri, ring) =>
    tri.points.every(
      (p) => p[0] >= ring[1] - 0.02 && p[0] <= ring[2] + 0.02 && p[2] >= ring[3] - 0.02 && p[2] <= ring[4] + 0.02,
    );
  // Each chain's outline - all of them coarser where the piece would stand in more faces than a piece may.
  const known = keys.length;
  let parts = [];
  // Coarser still, a part too small to see at the piece's size is left out.
  const volumeOf = ({ rings }) =>
    rings.slice(1).reduce((sum, ring, k) => {
      const low = rings[k];
      return (
        sum +
        (ring[0] - low[0]) * Math.max(ring[2] - ring[1], low[2] - low[1]) * Math.max(ring[4] - ring[3], low[4] - low[3])
      );
    }, 0);
  const whole = (max[0] - min[0]) * (max[1] - min[1]) * (max[2] - min[2]);
  for (let coarse = 1; coarse < 20; coarse *= 1.5) {
    keys.length = known;
    parts = chains.map((chain) => partOf(chain, coarse));
    if (coarse > 2) parts = parts.filter((part) => part.rings.length < 2 || volumeOf(part) >= whole * SPECK * coarse);
    if (parts.reduce((sum, part) => sum + facesOf(part), 0) <= PART_FACES - DOOR_FACES * doors) break;
  }
  function partOf(chain, coarse) {
    const levels = levelsOf(chain.slabs);
    if (!levels.length) return { rings: [], wear: [] };
    const spans = [1, 2, 3, 4].map((i) => levels.map((level) => level[i]));
    const size = Math.max(
      Math.max(...spans[1]) - Math.min(...spans[0]),
      Math.max(...spans[3]) - Math.min(...spans[2]),
      levels[levels.length - 1][0] - levels[0][0],
    );
    const own = chain.slabs.flatMap(([, , list]) => list);
    const least = 0.01 * coarse;
    // Past the first pass a part's corners go square, four faces a run where they were eight.
    const squared = coarse > 1 ? levels.map((level) => [...level.slice(0, 5), 0, 0, 0, 0, ...level.slice(9)]) : levels;
    const part = outlineFrom(squared, [...own, ...flats], keys, {
      box,
      size: size * coarse,
      least,
      most: PART_RINGS,
      within,
    });
    const hollow = chain.slabs.flatMap(([, , , inner]) => inner);
    if (!hollow.length) return part;
    const area = new Map();
    for (const tri of hollow) area.set(tri.pic, (area.get(tri.pic) ?? 0) + tri.area);
    const pic = [...area].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0][0];
    if (!keys.includes(pic)) keys.push(pic);
    return { ...part, inner: keys.indexOf(pic) };
  }
  // Faces lying flat that no part stands under: a board under each group of them.
  const middleOf = (tri) => [0, 1, 2].map((i) => (tri.points[0][i] + tri.points[1][i] + tri.points[2][i]) / 3);
  const covered = (tri) => {
    const [x, y, z] = middleOf(tri);
    return parts.some(({ rings }) =>
      rings.some(
        (ring) =>
          Math.abs(ring[0] - y) < 0.01 &&
          x >= ring[1] - 0.01 &&
          x <= ring[2] + 0.01 &&
          z >= ring[3] - 0.01 &&
          z <= ring[4] + 0.01 &&
          !(ring.length > 9 && x > ring[9] && x < ring[10] && z > ring[11] && z < ring[12]),
      ),
    );
  };
  const loose = tris.filter(
    (tri) => tri.points.every((p) => Math.abs(p[1] - tri.points[0][1]) < 0.002) && !covered(tri),
  );
  for (const group of groupsOf(loose)) {
    const area = new Map();
    for (const tri of group.tris) area.set(tri.pic, (area.get(tri.pic) ?? 0) + tri.area);
    const pic = [...area].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0][0];
    if (!keys.includes(pic)) keys.push(pic);
    const y = group.points[0][1];
    const low = Math.max(min[1], y - BOARD_M);
    const [x0, x1] = thick(group.span[0], group.span[1], min[0], max[0]),
      [z0, z1] = thick(group.span[2], group.span[3], min[2], max[2]);
    const look = keys.indexOf(pic);
    parts.push({
      rings: [low, Math.max(y, low + BOARD_M)].map((h) => [h, x0, x1, z0, z1, 0, 0, 0, 0].map(mm)),
      wear: [[look, look, look]],
    });
  }
  const kept = parts.filter((part) => part.rings.length >= 2);
  // The piece still reaches each face of its box: where the faces its parts leave out (a ruin's sloping tops) held its
  // edge, the level nearest it is drawn out to it.
  const rings = kept.flatMap((part) => part.rings);
  for (const [i, toward] of [
    [1, min[0]],
    [2, max[0]],
    [3, min[2]],
    [4, max[2]],
    [0, max[1]],
  ]) {
    const nearest = rings.reduce((best, ring) =>
      Math.abs(ring[i] - toward) < Math.abs(best[i] - toward) ? ring : best,
    );
    nearest[i] = mm(toward);
  }
  return kept;
}

/** A box-built piece's faces: the looks (indices into `keys`, each added where it is not among them) its front, its
 *  sides, its top and its back wear most, and how many times across its front the classic lays its front's picture. */
function wearsOf(tris, keys, widthOf) {
  const best = (pick) => {
    const area = new Map();
    for (const tri of tris) if (pick(tri.n)) area.set(tri.pic, (area.get(tri.pic) ?? 0) + tri.area);
    const top = [...area].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0];
    if (!top) return -1;
    if (!keys.includes(top[0])) keys.push(top[0]);
    return keys.indexOf(top[0]);
  };
  const front = best((n) => n[2] > 0.9),
    side = best((n) => Math.abs(n[0]) > 0.9),
    top = best((n) => n[1] > 0.9),
    back = best((n) => n[2] < -0.9);
  const across = Math.max(
    1,
    ...tris
      .filter((tri) => tri.n[2] > 0.9 && keys.indexOf(tri.pic) === front)
      .map((tri) => (Math.max(...tri.across) - Math.min(...tri.across)) / widthOf(tri.pic)),
  );
  const or = (look, ...others) => [look, ...others].find((k) => k >= 0) ?? 0;
  return [or(front, side), or(side, front), or(top, side, front), or(back, front), Math.round(across)];
}

/** A chair's seat: the highest flat top over its box's middle within the seat law's reach of its floor (m, the
 *  classic's own frame). */
function seatOf(tris, min, max) {
  const [x, z] = [(min[0] + max[0]) / 2, (min[2] + max[2]) / 2];
  let seat = min[1] + CHAIR_SEAT_DEFAULT;
  let best = -Infinity;
  for (const { points, n } of tris) {
    const y = points[0][1];
    if (n[1] < 0.9 || y - min[1] < CHAIR_SEAT_MIN || y - min[1] > CHAIR_SEAT_MAX || y <= best) continue;
    const xs = points.map((p) => p[0]),
      zs = points.map((p) => p[2]);
    if (x < Math.min(...xs) || x > Math.max(...xs) || z < Math.min(...zs) || z > Math.max(...zs)) continue;
    [best, seat] = [y, y];
  }
  return mm(seat);
}

/** One model's measure: its box, its three most-worn pictures [archive, record, width, height], its doors (dfMeshToModel's,
 *  to the millimetre) and the picture each door's face wears; for a board, its top's cover - which of its four
 *  quarters, x by z, an upward face stands over (a bar's L-shaped top); for a canopy bed, its bedding; for a rock
 *  taller than a walker, its relief. */
export function measureProp(arch, sizeOf, id) {
  const index = arch.getRecordIndex(id);
  if (index < 0) return null;
  const mesh = arch.getMesh(index);
  const model = dfMeshToModel(mesh, () => ({ width: 1, height: 1 }));
  const min = [Infinity, Infinity, Infinity],
    max = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < model.positions.length; i += 3)
    for (let axis = 0; axis < 3; axis++) {
      min[axis] = Math.min(min[axis], model.positions[i + axis]);
      max[axis] = Math.max(max[axis], model.positions[i + axis]);
    }
  const corner = (k) => [model.positions[k * 3], model.positions[k * 3 + 1], model.positions[k * 3 + 2]];
  const tris = [];
  for (const sub of model.subMeshes)
    for (let t = 0; t < sub.primitiveCount; t++) {
      const points = [0, 1, 2].map((k) => corner(model.indices[sub.startIndex + t * 3 + k]));
      const u = points[1].map((v, axis) => v - points[0][axis]),
        v = points[2].map((x, axis) => x - points[0][axis]);
      const cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
      const twice = Math.hypot(...cross);
      tris.push({
        points,
        area: twice / 2,
        n: cross.map((c) => c / (twice || 1)),
        pic: `${sub.textureArchive}.${sub.textureRecord}`,
        across: [0, 1, 2].map((k) => model.uvs[model.indices[sub.startIndex + t * 3 + k] * 2]),
      });
    }
  const area = new Map();
  for (const tri of tris) area.set(tri.pic, (area.get(tri.pic) ?? 0) + tri.area);
  const look = (key) => {
    const [archive, record] = key.split('.').map(Number);
    return [archive, record, ...sizeOf(archive, record)];
  };
  const worn = [...area]
    .sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))
    .slice(0, 3)
    .map(([key]) => key);
  const outline = OUTLINED.has(PROP_ROLES[id]) ? outlineOf(tris, min, max, worn) : null;
  const wears = BOXED.has(PROP_ROLES[id]) ? wearsOf(tris, worn, (key) => look(key)[2]) : null;
  // A ruin's wall that bends as it runs stands as its bend, not as parts.
  const bend = PROP_ROLES[id] === 'ruin' ? measureBend(tris, min, worn) : null;
  // A great tree spreads round its trunk: its roots slope out as its reach along each bearing. A boat's hull spreads
  // round its middle as well, drawn in to its bow and down to its keel.
  const radial = RADIAL.has(PROP_ROLES[id])
    ? radialWear(measureRadial(tris, min, max, PROP_ROLES[id] === 'boat'), tris, worn)
    : null;
  const parts =
    !bend && !radial && PARTED.has(PROP_ROLES[id])
      ? partsOf(tris, min, max, worn, WALLED[PROP_ROLES[id]] ?? 0, model.doors?.length ?? 0)
      : null;
  const looks = worn.map(look);
  // A bed's bedding: the most-worn of the bedclothes the town's coloured beds recolour (TEXTURE.090's sheets).
  const bedding = [...area].filter(([key]) => /^90\.[567]$/.test(key)).sort((a, b) => b[1] - a[1])[0];
  const { doors, doorLook } = measureDoors(mesh, model, look);
  const inside = (p, [a, b, c]) => {
    const side = (q, r, s) => (r[0] - q[0]) * (s[2] - q[2]) - (r[2] - q[2]) * (s[0] - q[0]);
    const flat = (q) => [q[0], 0, q[2]];
    const [pa, pb, pc, pp] = [a, b, c, p].map(flat);
    const d1 = side(pa, pb, pp),
      d2 = side(pb, pc, pp),
      d3 = side(pc, pa, pp);
    return !((d1 < 0 || d2 < 0 || d3 < 0) && (d1 > 0 || d2 > 0 || d3 > 0));
  };
  let cover = 0;
  [0.25, 0.75].forEach((fx, i) =>
    [0.25, 0.75].forEach((fz, k) => {
      const p = [min[0] + (max[0] - min[0]) * fx, 0, min[2] + (max[2] - min[2]) * fz];
      if (tris.some((tri) => tri.n[1] > 0.9 && inside(p, tri.points))) cover |= 1 << (i * 2 + k);
    }),
  );
  return {
    min: min.map(mm),
    max: max.map(mm),
    looks,
    ...(doors.length ? { doors, doorLook } : {}),
    ...(PROP_ROLES[id] === 'board' && cover !== 15 ? { cover } : {}),
    ...(PROP_ROLES[id] === 'canopy' && bedding ? { bedding: look(bedding[0]) } : {}),
    ...(PROP_ROLES[id] === 'rock' && max[1] - min[1] > RELIEF_TALL_M ? { relief: reliefOf(tris, min, max) } : {}),
    ...(outline ? { outline } : {}),
    ...(wears ? { wears } : {}),
    ...(parts ? { parts } : {}),
    ...(bend ? { bend } : {}),
    ...(radial ? { radial } : {}),
    ...(PROP_ROLES[id] === 'chair' ? { seat: seatOf(tris, min, max) } : {}),
  };
}

/** Radii with what they wear (indices into `keys`, each added where it is not): the sides the faces standing more
 *  than lying, the top those lying flat. */
function radialWear(radial, tris, keys) {
  if (!radial) return null;
  const best = (pick) => {
    const area = new Map();
    for (const tri of tris) if (pick(tri)) area.set(tri.pic, (area.get(tri.pic) ?? 0) + tri.area);
    const [top] = [...area].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0];
    if (!keys.includes(top)) keys.push(top);
    return keys.indexOf(top);
  };
  // A hull wears the faces its outline met round its sides, and its top the faces lying flat highest over it, its
  // deck's cover whichever way it looks.
  if (radial.stretch) {
    const outer = new Set(radial.outer);
    const flat = (tri) => Math.abs(tri.n[1]) >= 0.9;
    const highest = Math.max(...tris.filter(flat).map((tri) => tri.points[0][1]));
    return {
      ...radial,
      wear: [
        best((tri) => outer.has(tri) && !flat(tri)),
        best((tri) => flat(tri) && tri.points[0][1] >= highest - TOP_M),
      ],
    };
  }
  return { ...radial, wear: [best((tri) => tri.n[1] < 0.9), best((tri) => tri.n[1] >= 0.9)] };
}

/** The families measured as their radii round their middle. */
const RADIAL = new Set(['greatTree', 'boat']);
/** A hull's top is the faces lying flat within this (m) of its highest. */
const TOP_M = 0.3;

/** Every piece's measure, by id. */
export function measurePropTable(arena2) {
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(arena2, 'ARCH3D.BSA'))));
  const textures = new Map();
  const sizeOf = (archive, record) => {
    if (!textures.has(archive)) {
      const file = new TextureFile();
      file.load(new Uint8Array(readFileSync(join(arena2, texName(archive)))), texName(archive));
      textures.set(archive, file);
    }
    const size = textures.get(archive).getSize(record);
    return [size.width, size.height];
  };
  const table = {};
  for (const id of Object.keys(PROP_ROLES)
    .map(Number)
    .sort((a, b) => a - b)) {
    const measured = measureProp(arch, sizeOf, id);
    if (measured) table[id] = measured;
  }
  return table;
}

/** The module's text, its table replaced by `table`'s. */
export function propTableModule(source, table) {
  const at = /(export const PROP_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no PROP_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table).replace(/"(\w+)":/g, '$1: ')}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = propTableModule(readFileSync(MODULE, 'utf8'), measurePropTable(arena2));
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}
