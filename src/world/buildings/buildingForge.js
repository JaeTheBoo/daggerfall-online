// @ts-check
// THE BUILDING FORGE: Daggerfall Online's own town buildings, made in code, standing where each of Daggerfall's stood - under
// its model id, so a block, a door, a sign and a quest read it as they read the classic one. A building keeps its plan
// (buildingTable.js: where it stands on a 0.4 m grid, how high each wing rises), its roof plan and its doors; its
// masses, roofs, parapets and steps are built here from them, dressed in the pictures the classic building's walls and
// roofs wore.
import { registerCustomModel, hasCustomModel } from '../customModels.js';
import { BUILDING_TABLE } from './buildingTable.js';
import { propParts, boxFrame } from '../props/propParts.js';
import { withDoors } from '../props/propDoors.js';
import { laneRandom } from '../dungeon/plan/seedLanes.js';
import { roofPiecesOf, roofOver, bendsAlong, buildRoofPiece } from './buildingRoofs.js';

/** How far a roof's eave runs past its wall (m), where the box leaves room. */
export const EAVE_M = 0.3;
/** A chimney on a long pitched roof, by the building's own seed: a stack beside the ridge, a third of the way along,
 *  from the eaves to a little over the ridge, kept in the box. Answers whether it stood one. */
function chimney(add, look, block, rise, fit, random) {
  const along = block.x1 - block.x0 >= block.z1 - block.z0;
  const long = along ? block.x1 - block.x0 : block.z1 - block.z0;
  if (long < CHIMNEY_M[0] || random.next() > CHIMNEY_M[1]) return false;
  const side = CHIMNEY_M[2],
    top = Math.min(fit.y1, block.top + rise + 0.6);
  const at = (along ? block.x0 : block.z0) + long * (random.next() < 0.5 ? 0.3 : 0.7);
  const across = (along ? (block.z0 + block.z1) / 2 : (block.x0 + block.x1) / 2) + side;
  const [spanX, spanZ] = along
    ? [
        [at - side / 2, at + side / 2],
        [across - side / 2, across + side / 2],
      ]
    : [
        [across - side / 2, across + side / 2],
        [at - side / 2, at + side / 2],
      ];
  add.box(look, spanX, [block.top, top], spanZ);
  return true;
}

/** The most a measured roof's soffit may stand over a wing's top at its lowest and still be the wing's roof (m). */
const ROOF_SEAT_M = 0.6;
/** A flat roof's parapet: its height and its thickness (m). */
export const PARAPET_M = [0.35, 0.2];
/** The steepest a roof rises over its half-span. */
const ROOF_PITCH = 0.9;
/** A window: its side, a storey's height, its sill over the storey's floor and the clearance at a run's ends (m). */
const WINDOW_M = [1.6, 3.2, 0.9, 0.5];
/** A chimney: the shortest roof that carries one (m), the share of those that do, its stack's side (m), and the most a
 *  building stands. */
const CHIMNEY_M = [6, 0.6, 0.6, 2];

/** The plan's squares in metres, and each square's mass ([base, top], or null where the building leaves the ground open). */
function planOf(measure) {
  const [columns, rows] = measure.grid;
  const stepX = (measure.max[0] - measure.min[0]) / columns,
    stepZ = (measure.max[2] - measure.min[2]) / rows;
  const xAt = (column) => measure.min[0] + column * stepX,
    zAt = (row) => measure.min[2] + row * stepZ;
  const mass = new Array(columns * rows).fill(null);
  const masses = [];
  measure.plan.forEach((wing, index) => {
    const base = wing.low ?? measure.min[1];
    for (const rect of wing.rects) {
      const [column0, row0, column1, row1, stepTop] = rect;
      const top = stepTop ?? wing.eaves;
      const block = {
        wing,
        index,
        column0,
        row0,
        column1,
        row1,
        base,
        top,
        x0: xAt(column0),
        x1: xAt(column1),
        z0: zAt(row0),
        z1: zAt(row1),
      };
      masses.push(block);
      for (let row = row0; row < row1; row++)
        for (let column = column0; column < column1; column++) mass[row * columns + column] = block;
    }
  });
  const at = (column, row) =>
    column < 0 || row < 0 || column >= columns || row >= rows ? null : mass[row * columns + column];
  return { masses, at, xAt, zAt };
}

/** Where [low, high] stands clear of a neighbour's mass [base, top]: zero, one or two spans. */
function exposed(low, high, other) {
  if (!other || other.top <= low || other.base >= high) return [[low, high]];
  const spans = [];
  if (other.base > low + 1e-4) spans.push([low, other.base]);
  if (other.top < high - 1e-4) spans.push([other.top, high]);
  return spans;
}

/** Each side of a mass that stands in the open, as quads: run along the side's squares, joining those exposed alike.
 *  Under a covered mass beside it that starts above its top (a tower's crown) a side rises to meet that mass's
 *  underside, as the classic's wall does. Answers the runs laid, each { normal, fixed, from, to, low, high }, for the
 *  windows. */
function sides(add, look, block, at, xAt, zAt, lid = null) {
  const laid = [];
  const open = (other) =>
    exposed(block.base, other?.wing.low !== undefined && other.base > block.top ? other.base : block.top, other);
  const runs = [
    {
      normal: [-1, 0, 0],
      fixed: block.x0,
      from: block.row0,
      to: block.row1,
      neighbour: (k) => at(block.column0 - 1, k),
      along: zAt,
    },
    {
      normal: [1, 0, 0],
      fixed: block.x1,
      from: block.row0,
      to: block.row1,
      neighbour: (k) => at(block.column1, k),
      along: zAt,
    },
    {
      normal: [0, 0, -1],
      fixed: block.z0,
      from: block.column0,
      to: block.column1,
      neighbour: (k) => at(k, block.row0 - 1),
      along: xAt,
    },
    {
      normal: [0, 0, 1],
      fixed: block.z1,
      from: block.column0,
      to: block.column1,
      neighbour: (k) => at(k, block.row1),
      along: xAt,
    },
  ];
  for (const run of runs) {
    let start = run.from,
      spans = open(run.neighbour(run.from));
    for (let k = run.from + 1; k <= run.to; k++) {
      const next = k < run.to ? open(run.neighbour(k)) : null;
      if (next && JSON.stringify(next) === JSON.stringify(spans)) continue;
      for (const [low, high] of spans) {
        const [from, to] = [run.along(start), run.along(k)];
        if (lid && Math.abs(high - block.top) < 1e-6) {
          const top = underLid(add, look, run, from, to, low, lid);
          if (top > low) laid.push({ normal: run.normal, fixed: run.fixed, from, to, low, high: top });
          continue;
        }
        const corners = run.normal[0]
          ? [
              [run.fixed, low, from],
              [run.fixed, low, to],
              [run.fixed, high, to],
              [run.fixed, high, from],
            ]
          : [
              [from, low, run.fixed],
              [to, low, run.fixed],
              [to, high, run.fixed],
              [from, high, run.fixed],
            ];
        add.quad(look, corners, run.normal);
        laid.push({ normal: run.normal, fixed: run.fixed, from, to, low, high });
      }
      start = k;
      if (next) spans = next;
    }
  }
  return laid;
}

/** A wall's top span under a roof (`lid`: the pieces over it and the height it rises to at a point in plan): laid
 *  between each bend of the roofs over its line, from `low` up to the roof's soffit, a stretch the roof dips under
 *  `low` left out. Answers the lowest the wall's top stands, for the windows. */
function underLid(add, look, run, from, to, low, lid) {
  const point = (along) => (run.normal[0] ? [run.fixed, along] : [along, run.fixed]);
  const corner = (along, y) => (run.normal[0] ? [run.fixed, y, along] : [along, y, run.fixed]);
  const bends = bendsAlong(lid.pieces, point, from, to);
  // The roof runs straight between two bends: read it a hair in from each; a stretch carrying on the one before it
  // in line joins it.
  const stretches = [];
  for (let k = 0; k + 1 < bends.length; k++) {
    const [start, end] = [bends[k], bends[k + 1]];
    if (end - start < 1e-3) continue;
    const [high0, high1] = [lid.height(...point(start + 1e-4)), lid.height(...point(end - 1e-4))];
    const slope = (high1 - high0) / (end - start);
    const stretch = { start, end, high0, high1, slope };
    const last = stretches[stretches.length - 1];
    if (
      last &&
      Math.abs(last.end - start) < 1e-3 &&
      Math.abs(last.high1 - stretch.high0) < 1e-3 &&
      Math.abs(last.slope - slope) < 1e-4
    )
      Object.assign(last, { end, high1: stretch.high1 });
    else stretches.push(stretch);
  }
  let least = Infinity;
  for (const { start, end, high0, high1 } of stretches) {
    least = Math.min(least, high0, high1);
    if (high0 <= low + 0.01 && high1 <= low + 0.01) continue;
    if (high0 > low + 0.01 && high1 > low + 0.01)
      add.quad(look, [corner(start, low), corner(end, low), corner(end, high1), corner(start, high0)], run.normal);
    else {
      const cross = start + ((low - high0) / (high1 - high0)) * (end - start);
      if (high0 > low) add.tri(look, [corner(start, low), corner(cross, low), corner(start, high0)], run.normal);
      else add.tri(look, [corner(cross, low), corner(end, low), corner(end, high1)], run.normal);
    }
  }
  return least === Infinity ? low : least;
}

/** Windows along a wall's run, a storey apart, each its glass's whole picture laid once (WINDOW_M square) just off the
 *  wall, clear of the run's ends and of every door. */
function windows(add, glass, run, base, doors) {
  const [side, storey, sill, clear] = WINDOW_M;
  const length = run.to - run.from;
  const count = Math.floor((length - clear * 2 + storey - side) / storey);
  if (count < 1) return;
  const first = run.from + (length - (count - 1) * storey) / 2;
  const off = run.fixed + (run.normal[0] + run.normal[2]) * 0.003;
  for (let level = base + sill; level + side <= run.high - 0.3; level += storey) {
    if (level < run.low) continue;
    for (let k = 0; k < count; k++) {
      const middle = first + k * storey;
      const [left, right] = [middle - side / 2, middle + side / 2];
      const point = (along, y) => (run.normal[0] ? [off, y, along] : [along, y, off]);
      const corners = [point(left, level), point(right, level), point(right, level + side), point(left, level + side)];
      if (doors.some((door) => near(door, corners))) continue;
      // Upright and unmirrored as one faces the wall: its left is the run's start on a wall facing -x or +z.
      const flip = run.normal[2] < 0 || run.normal[0] > 0;
      add.quadUv(
        glass,
        corners,
        run.normal,
        flip
          ? [
              [1, 1],
              [0, 1],
              [0, 0],
              [1, 0],
            ]
          : [
              [0, 1],
              [1, 1],
              [1, 0],
              [0, 0],
            ],
      );
    }
  }
}

/** Whether a window's corners come within a hand of a door's square. */
function near(door, corners) {
  const doorX = [door.a[0], door.b[0], door.c[0]],
    doorY = [door.a[1], door.b[1], door.c[1]],
    doorZ = [door.a[2], door.b[2], door.c[2]];
  const span = (values, pick) => [
    Math.min(...values) - 0.3,
    Math.max(...values) + 0.3,
    Math.min(...corners.map(pick)),
    Math.max(...corners.map(pick)),
  ];
  return [span(doorX, (point) => point[0]), span(doorY, (point) => point[1]), span(doorZ, (point) => point[2])].every(
    ([lo, hi, from, to]) => from <= hi && to >= lo,
  );
}

/** A hipped roof over x0..x1 by z0..z1 from `eaves` up `rise`: its ridge along the longer side, its four slopes; over a
 *  square, a pyramid. */
function hip(add, look, [x0, x1], [z0, z1], eaves, rise) {
  const long = x1 - x0 >= z1 - z0;
  const half = (long ? z1 - z0 : x1 - x0) / 2,
    centre = long ? (z0 + z1) / 2 : (x0 + x1) / 2;
  const top = eaves + rise;
  const ridge = long
    ? [
        [x0 + half, top, centre],
        [x1 - half, top, centre],
      ]
    : [
        [centre, top, z0 + half],
        [centre, top, z1 - half],
      ];
  const inside = [(x0 + x1) / 2, eaves, (z0 + z1) / 2];
  if (Math.abs(x1 - x0 - (z1 - z0)) < 1e-3) return add.pyramid(look, [x0, x1], [eaves, top], [z0, z1]);
  const c00 = [x0, eaves, z0],
    c10 = [x1, eaves, z0],
    c11 = [x1, eaves, z1],
    c01 = [x0, eaves, z1];
  if (long) {
    add.facing(look, [c00, c10, ridge[1], ridge[0]], inside);
    add.facing(look, [c11, c01, ridge[0], ridge[1]], inside);
    add.facing(look, [c01, c00, ridge[0]], inside);
    add.facing(look, [c10, c11, ridge[1]], inside);
  } else {
    add.facing(look, [c01, c00, ridge[0], ridge[1]], inside);
    add.facing(look, [c10, c11, ridge[1], ridge[0]], inside);
    add.facing(look, [c00, c10, ridge[0]], inside);
    add.facing(look, [c11, c01, ridge[1]], inside);
  }
}

/** The masses the measured roofs cover whole and sit on: over each square's middle and corners a roof stands, and over its wing
 *  the roof's soffit comes within ROOF_SEAT_M of the wing's top somewhere - an overhang high over a terrace is not the
 *  terrace's roof. */
function roofedBy(masses, pieces, xAt, zAt) {
  const lowest = new Map(),
    covered = new Set();
  for (const block of masses) {
    let whole = true;
    for (let row = block.row0; row < block.row1; row++)
      for (let column = block.column0; column < block.column1; column++)
        for (const [x, z] of [
          [0.5, 0.5],
          [0.2, 0.2],
          [0.8, 0.2],
          [0.2, 0.8],
          [0.8, 0.8],
        ]) {
          const soffit = roofOver(
            pieces,
            xAt(column) + (xAt(column + 1) - xAt(column)) * x,
            zAt(row) + (zAt(row + 1) - zAt(row)) * z,
            block.top,
          );
          if (soffit === null) whole = false;
          else lowest.set(block.index, Math.min(lowest.get(block.index) ?? Infinity, soffit - block.top));
        }
    if (whole) covered.add(block);
  }
  return new Set([...covered].filter((block) => lowest.get(block.index) <= ROOF_SEAT_M));
}

/** Each model buildingModel built with its doors, to its id: withoutDoors builds it again with none. */
const BUILT = new WeakMap();

/**
 * THE BUILDING'S MODEL (renderer.createMesh's shape, and the collider's): its plan's masses, each side that stands in
 * the open walled, its roof plan's pieces built and the masses under them risen to meet them; a pitched wing no piece
 * covers roofed by its own seed, a flat one walled with a parapet; its doors kept (or, with `doors` false, none: its
 * faces whole, no door's picture or frame laid). Null for an id the Building Forge does not stand. Pure.
 * @param {number} id @param {{ doors?: boolean }} [options]
 */
export function buildingModel(id, { doors = true } = {}) {
  const measure = BUILDING_TABLE[id];
  if (!measure) return null;
  const fit = boxFrame(measure);
  const parts = propParts();
  const wall = measure.walls[0] ?? measure.looks[0],
    trim = measure.walls[1] ?? wall,
    roof = measure.roofs[0] ?? trim;
  const { masses, at, xAt, zAt } = planOf(measure);
  const random = laneRandom((id * 2246822519) >>> 0);
  const gabled = random.next() < 0.5;
  const pieces = roofPiecesOf(measure);
  const under = measure.soffit === undefined ? trim : measure.roofs[measure.soffit];
  const roofedMasses = roofedBy(masses, pieces, xAt, zAt);
  let stacks = 0;
  for (const block of masses) {
    const { wing } = block;
    const span = Math.min(block.x1 - block.x0, block.z1 - block.z0);
    // A wing a measured roof covers whole rises to it: its walls meet the roof's soffit and the roof is its top.
    const roofed = roofedMasses.has(block);
    const lid = roofed
      ? { pieces, height: (x, z) => Math.min(fit.y1, roofOver(pieces, x, z, block.top) ?? block.top) }
      : null;
    const pitched =
      !wing.steps &&
      !wing.platform &&
      wing.ridge - wing.eaves > 0.5 &&
      span >= 1.2 &&
      fit.y1 - block.top > 0.3 &&
      !terrace(block, measure.doors ?? []);
    const runs = sides(parts, block.top - block.base < 1.2 ? trim : wall, block, at, xAt, zAt, lid);
    if (measure.glass && !wing.steps && !wing.platform && wing.low === undefined && block.top - block.base >= 2.6)
      for (const run of runs) windows(parts, measure.glass, run, block.base, measure.doors ?? []);
    if (wing.low !== undefined)
      parts.box(
        trim,
        [block.x0, block.x1],
        [block.base, block.base + 0.001],
        [block.z0, block.z1],
        ['top', '-x', '+x', '-z', '+z'],
      );
    if (roofed) continue;
    if (!pitched) {
      parts.box(
        wing.steps || wing.platform ? trim : roof,
        [block.x0, block.x1],
        [block.top - 0.001, block.top],
        [block.z0, block.z1],
        ['bottom', '-x', '+x', '-z', '+z'],
      );
      if (!wing.steps && !wing.platform && block.top - fit.y0 > 2.5 && span >= 1.2)
        parapet(parts, trim, block, at, fit);
      continue;
    }
    // The eaves run out over open ground, a soffit under them, as far as the box allows.
    const out = (side) => {
      const open = side.every((cell) => !cell || cell.top < block.top - 0.05);
      return open ? EAVE_M : 0;
    };
    const cellsAlong = (fixed, from, to, horizontal) =>
      Array.from({ length: to - from }, (_, k) => (horizontal ? at(from + k, fixed) : at(fixed, from + k)));
    const x0 = Math.max(fit.x0, block.x0 - out(cellsAlong(block.column0 - 1, block.row0, block.row1, false))),
      x1 = Math.min(fit.x1, block.x1 + out(cellsAlong(block.column1, block.row0, block.row1, false))),
      z0 = Math.max(fit.z0, block.z0 - out(cellsAlong(block.row0 - 1, block.column0, block.column1, true))),
      z1 = Math.min(fit.z1, block.z1 + out(cellsAlong(block.row1, block.column0, block.column1, true)));
    const rise = Math.min(wing.ridge - wing.eaves, ROOF_PITCH * (Math.min(x1 - x0, z1 - z0) / 2), fit.y1 - block.top);
    if (gabled)
      parts.gable(roof, [x0, x1], [block.top, block.top + rise], [z0, z1], x1 - x0 >= z1 - z0 ? 'x' : 'z', wall);
    else hip(parts, roof, [x0, x1], [z0, z1], block.top, rise);
    if (stacks < CHIMNEY_M[3] && chimney(parts, trim, block, rise, fit, random)) stacks++;
    for (const [from, to, normal] of /** @type {[number[], number[], number[]][]} */ ([
      [
        [x0, z0],
        [block.x0, z1],
        [0, -1, 0],
      ],
      [
        [block.x1, z0],
        [x1, z1],
        [0, -1, 0],
      ],
      [
        [block.x0, z0],
        [block.x1, block.z0],
        [0, -1, 0],
      ],
      [
        [block.x0, block.z1],
        [block.x1, z1],
        [0, -1, 0],
      ],
    ]))
      if (to[0] - from[0] > 1e-3 && to[1] - from[1] > 1e-3)
        parts.quad(
          trim,
          [
            [from[0], block.top, from[1]],
            [from[0], block.top, to[1]],
            [to[0], block.top, to[1]],
            [to[0], block.top, from[1]],
          ],
          normal,
        );
  }
  for (const piece of pieces) buildRoofPiece(parts, piece, under);
  if (!doors) return { ...parts.model(), doors: [] };
  const model = withDoors(parts.model(), measure, fit, trim);
  BUILT.set(model, id);
  return model;
}

/** A model buildingModel built, built again with no door - a town wall's length or gate on a city's own outline opens
 *  into no interior - or null for a model it did not build. @param {any} model */
export function withoutDoors(model) {
  return BUILT.has(model) ? buildingModel(BUILT.get(model), { doors: false }) : null;
}

/** Whether a door opens onto this mass's top at its eaves: a door whose sill stands at the top, the mass within two
 *  metres before it - a terrace, built flat. */
function terrace(block, doors) {
  return doors.some((door) => {
    const sill = Math.min(door.a[1], door.b[1], door.c[1]);
    if (Math.abs(sill - block.top) > 0.5) return false;
    const doorX = [door.a[0], door.b[0], door.c[0]],
      doorZ = [door.a[2], door.b[2], door.c[2]];
    const ahead = (low, high, normal) =>
      normal > 0.5 ? [high, high + 2] : normal < -0.5 ? [low - 2, low] : [low - 0.3, high + 0.3];
    const [x0, x1] = ahead(Math.min(...doorX), Math.max(...doorX), door.n[0]),
      [z0, z1] = ahead(Math.min(...doorZ), Math.max(...doorZ), door.n[2]);
    return x0 < block.x1 && x1 > block.x0 && z0 < block.z1 && z1 > block.z0;
  });
}

/** A flat roof's parapet: a low wall inside each edge that stands over open ground or a lower roof. */
function parapet(add, look, block, at, fit) {
  const [high, thick] = PARAPET_M;
  const top = Math.min(block.top + high, fit.y1);
  if (top - block.top < 0.05) return;
  const edge = (cells) => cells.every((cell) => !cell || cell.top < block.top - 0.05);
  const columns = Array.from({ length: block.column1 - block.column0 }, (_, k) => block.column0 + k),
    rows = Array.from({ length: block.row1 - block.row0 }, (_, k) => block.row0 + k);
  if (edge(columns.map((column) => at(column, block.row0 - 1))))
    add.box(look, [block.x0, block.x1], [block.top, top], [block.z0, block.z0 + thick]);
  if (edge(columns.map((column) => at(column, block.row1))))
    add.box(look, [block.x0, block.x1], [block.top, top], [block.z1 - thick, block.z1]);
  if (edge(rows.map((row) => at(block.column0 - 1, row))))
    add.box(look, [block.x0, block.x0 + thick], [block.top, top], [block.z0, block.z1]);
  if (edge(rows.map((row) => at(block.column1, row))))
    add.box(look, [block.x1 - thick, block.x1], [block.top, top], [block.z0, block.z1]);
}

/** Every building the Building Forge stands, on the custom-model door the pipeline asks before ARCH3D, each registered
 *  where the door holds none (once, and again after the door is cleared); its pictures swapped by the climate as the
 *  classic building's were. */
export function registerBuildingModels() {
  for (const id of Object.keys(BUILDING_TABLE).map(Number))
    if (!hasCustomModel(id)) registerCustomModel(id, () => buildingModel(id));
}
