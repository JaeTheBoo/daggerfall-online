// @ts-check
// THE PROP FORGE'S OUTDOOR FAMILIES: the yard's walls and fences, fountains, the road's signs, gates, arches and
// arcades, rocks and caves, ruins and fallen columns, posts, the great tree, gazebos, well houses, park benches, ramps
// and statues - each built in its piece's box (`fit`) out of the parts (propParts.js), dressed in its pictures. A rock's,
// a ruin's and a column's break are its id's own seed's, so every client stands the same stone.
import { laneRandom } from '../dungeon/plan/seedLanes.js';
import { clampTo, lengthwise, doorAxes, behindDoor, room } from './propParts.js';
import { faceLook, woodLook } from './propFamiliesIndoor.js';

/** Each family: (its builder, its box's frame, its pictures, its measure, its id) -> its parts, added to the builder. */
export const OUTDOOR_FAMILIES = {
  wallPanel(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const cap = Math.min(0.1, long.H * 0.08),
      post = Math.min(0.35, long.L * 0.12);
    a.box(looks[0], [long.x0, long.x1], [long.y0, long.y1 - cap], [long.z0 + long.D * 0.15, long.z1 - long.D * 0.15]);
    a.box(looks[1] ?? looks[0], [long.x0, long.x1], [long.y1 - cap, long.y1], [long.z0, long.z1]);
    if (long.L > 2) a.box(looks[0], [long.x1 - post, long.x1], [long.y0, long.y1], [long.z0, long.z1]);
  },
  railFence(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      post = clampTo(long.D * 0.8, 0.08, 0.16);
    const spans = Math.max(1, Math.round(long.L / 2.4));
    for (let k = 0; k <= spans; k++) {
      const x = clampTo(long.x0 + (long.L * k) / spans - post / 2, long.x0, long.x1 - post);
      a.box(wood, [x, x + post], [long.y0, long.y1], [long.z0, long.z1]);
    }
    for (const y of [long.y0 + long.H * 0.4, long.y0 + long.H * 0.78])
      a.box(wood, [long.x0, long.x1], [y - 0.05, y + 0.05], [long.z0, long.z0 + Math.min(0.06, long.D)]);
  },
  fountain(add, fit, looks) {
    const radiusX = fit.L / 2,
      radiusZ = fit.D / 2,
      stone = looks[0],
      water = looks[1] ?? looks[0];
    const rim = fit.y0 + Math.min(0.6, fit.H * 0.3);
    add.prism(stone, fit.cx, fit.cz, radiusX, radiusZ, fit.y0, rim, 8, { turn: Math.PI / 8, fill: true });
    add.prism(water, fit.cx, fit.cz, radiusX * 0.86, radiusZ * 0.86, rim, rim + 0.01, 8, {
      turn: Math.PI / 8,
      fill: true,
    });
    add.prism(stone, fit.cx, fit.cz, radiusX * 0.12, radiusZ * 0.12, rim, fit.y0 + fit.H * 0.7, 8);
    add.prism(stone, fit.cx, fit.cz, radiusX * 0.35, radiusZ * 0.35, fit.y0 + fit.H * 0.7, fit.y0 + fit.H * 0.8, 8, {
      taper: 1.2,
    });
    add.prism(stone, fit.cx, fit.cz, radiusX * 0.06, radiusZ * 0.06, fit.y0 + fit.H * 0.8, fit.y1, 6, { taper: 0.3 });
  },
  signboard(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      post = clampTo(long.L * 0.06, 0.06, 0.12);
    for (const x of [long.x0, long.x1 - post]) a.box(wood, [x, x + post], [long.y0, long.y1], [long.z0, long.z1]);
    a.box(
      faceLook(looks),
      [long.x0 + post, long.x1 - post],
      [long.y0 + long.H * 0.5, long.y1 - 0.05],
      [long.cz - 0.03, long.cz + 0.03],
      [],
    );
  },
  gateFrame(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const look = looks[0],
      post = clampTo(Math.min(long.L * 0.1, long.D), 0.12, 0.6),
      lintel = Math.min(0.4, long.H * 0.1);
    for (const x of [long.x0, long.x1 - post])
      a.box(look, [x, x + post], [long.y0, long.y1 - lintel], [long.cz - post / 2, long.cz + post / 2]);
    if (long.D > post * 1.6)
      a.gable(looks[1] ?? look, [long.x0, long.x1], [long.y1 - lintel, long.y1], [long.z0, long.z1]);
    else a.box(look, [long.x0, long.x1], [long.y1 - lintel, long.y1], [long.z0, long.z1]);
  },
  gateArch(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const stone = looks[0],
      pier = Math.min(long.L * 0.2, long.D),
      cap = Math.min(0.3, long.H * 0.08);
    for (const x of [long.x0, long.x1 - pier]) {
      a.box(stone, [x, x + pier], [long.y0, long.y1 - cap], [long.z0, long.z1]);
      a.pyramid(looks[1] ?? stone, [x, x + pier], [long.y1 - cap, long.y1], [long.z0, long.z1]);
    }
    a.box(
      stone,
      [long.x0 + pier, long.x1 - pier],
      [long.y0 + long.H * 0.68, long.y0 + long.H * 0.82],
      [long.z0 + long.D * 0.15, long.z1 - long.D * 0.15],
    );
  },
  arcade(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const stone = looks[0],
      piers = 3,
      pier = Math.min(long.L * 0.12, long.D);
    for (let k = 0; k < piers; k++) {
      const x = long.x0 + ((long.L - pier) * k) / (piers - 1);
      a.box(stone, [x, x + pier], [long.y0, long.y1], [long.z0, long.z1]);
    }
    a.box(
      stone,
      [long.x0, long.x1],
      [long.y0 + long.H * 0.72, long.y1],
      [long.z0 + long.D * 0.1, long.z1 - long.D * 0.1],
    );
  },
  archway(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const stone = looks[0],
      leg = Math.min(long.L * 0.16, 1),
      spring = long.y0 + long.H * 0.6;
    for (const x of [long.x0, long.x1 - leg]) a.box(stone, [x, x + leg], [long.y0, spring], [long.z0, long.z1]);
    const steps = 4,
      span = long.x1 - long.x0;
    for (let k = 0; k < steps; k++) {
      const y = spring + ((long.y1 - spring) * k) / steps,
        inset = (span / 2 - leg) * (1 - Math.cos(((k + 1) / steps) * (Math.PI / 2)));
      a.box(stone, [long.x0 + inset, long.x0 + inset + leg], [y, y + (long.y1 - spring) / steps], [long.z0, long.z1]);
      a.box(stone, [long.x1 - inset - leg, long.x1 - inset], [y, y + (long.y1 - spring) / steps], [long.z0, long.z1]);
    }
    a.box(stone, [long.cx - leg, long.cx + leg], [long.y1 - (long.y1 - spring) / steps, long.y1], [long.z0, long.z1]);
  },
  rock(add, fit, looks, measure, id) {
    add.rock(looks[0], [fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, fit.z1], id * 2654435761, measure.relief);
  },
  caveMouth(add, fit, looks, measure, id) {
    const seed = id * 2654435761,
      door = measure.doors?.[0],
      stone = looks[1] ?? looks[0];
    const axes = door && doorAxes(door);
    if (!axes || room(axes.centre, axes.n, fit) < 0.3) {
      add.rock(looks[0], [fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, fit.z1], seed);
      // A door on the rock's face: a dressed stone face round it, set square to it, back into the rock.
      if (door) behindDoor(add, stone, door, fit, { margin: 0.6, above: 0.6, deep: 1.5 });
      return;
    }
    // A door deep in its box: the rock stands behind it, two boulders flank the way down to it, a stone face round it.
    const spanX = axes.corners.map((point) => point[0]),
      back = Math.min(...axes.corners.map((point) => point[2]));
    add.rock(looks[0], [fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, back], seed);
    const flank = fit.y0 + fit.H * 0.6,
      left = Math.min(...spanX) - 0.4,
      right = Math.max(...spanX) + 0.4;
    if (left - fit.x0 > 0.3) add.rock(looks[0], [fit.x0, left], [fit.y0, flank], [back - 0.5, fit.z1], seed + 1);
    if (fit.x1 - right > 0.3) add.rock(looks[0], [right, fit.x1], [fit.y0, flank], [back - 0.5, fit.z1], seed + 2);
    behindDoor(add, stone, door, fit, { margin: 0.4, above: 0.15, deep: 0.8 });
  },
  ruin(add, fit, looks, measure, id) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const random = laneRandom((id * 40503) >>> 0),
      stone = looks[0];
    a.box(looks[1] ?? stone, [long.x0, long.x1], [long.y0, long.y0 + Math.min(0.3, long.H * 0.12)], [long.z0, long.z1]);
    // A broken wall along x, its ends standing whole; a deep piece is a room's corner, a second wall along z.
    const wall = (along, x0, x1, z0, z1, whole) => {
      const pieces = Math.max(2, Math.round((x1 - x0) / 1.2));
      for (let k = 0; k < pieces; k++) {
        const from = x0 + ((x1 - x0) * k) / pieces,
          to = x0 + ((x1 - x0) * (k + 1)) / pieces;
        const top =
          whole.includes(k) || whole.includes(k - pieces) ? long.y1 : long.y0 + long.H * (0.45 + random.next() * 0.55);
        along.box(stone, [from, to], [long.y0, top], [z0, z1]);
      }
    };
    const deep = long.D > Math.max(1.2, long.L * 0.35);
    const thick = deep ? Math.min(0.6, long.D * 0.2) : long.D * 0.8;
    if (!deep) return wall(a, long.x0, long.x1, long.z0 + long.D * 0.1, long.z1 - long.D * 0.1, [0, -1]);
    wall(a, long.x0, long.x1, long.z0, long.z0 + thick, [0]);
    wall(a.crosswise(), long.z0 + thick, long.z1, long.x0, long.x0 + thick, [-1]);
  },
  ruinArch(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const stone = looks[0],
      pier = long.L * 0.25,
      thick = [long.z0 + long.D * 0.1, long.z1 - long.D * 0.1];
    a.box(stone, [long.x0, long.x0 + pier], [long.y0, long.y1], [long.z0, long.z1]);
    a.box(stone, [long.x1 - pier, long.x1], [long.y0, long.y0 + long.H * 0.8], thick);
    a.box(stone, [long.x0 + pier, long.x1 - pier], [long.y0 + long.H * 0.62, long.y0 + long.H * 0.8], thick);
  },
  log(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    a.lying(looks[0], long.x0, long.x1, (long.y0 + long.y1) / 2, long.cz, long.H / 2, long.D / 2, 8);
  },
  column(add, fit, looks, measure, id) {
    const random = laneRandom((id * 9781) >>> 0),
      stone = looks[0],
      base = Math.min(0.25, fit.H * 0.08);
    add.box(stone, [fit.x0, fit.x1], [fit.y0, fit.y0 + base], [fit.z0, fit.z1]);
    const broken = fit.y1 - fit.H * random.next() * 0.12;
    add.prism(stone, fit.cx, fit.cz, fit.L * 0.38, fit.D * 0.38, fit.y0 + base, broken, 8, { taper: 0.92 });
    add.prism(looks[1] ?? stone, fit.cx, fit.cz, fit.L * 0.2, fit.D * 0.2, broken, fit.y1, 5, { taper: 0.4 });
  },
  signpost(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      post = clampTo(long.L * 0.08, 0.06, 0.14),
      arm = long.y1 - 0.08;
    a.box(wood, [long.x0, long.x0 + post], [long.y0, long.y1], [long.z0, long.z1]);
    a.box(wood, [long.x0 + post, long.x1], [arm, long.y1], [long.cz - 0.03, long.cz + 0.03]);
    a.box(
      wood,
      [long.x0 + post, long.x0 + post + (long.x1 - long.x0) * 0.3],
      [arm - (long.y1 - long.y0) * 0.12, arm],
      [long.cz - 0.02, long.cz + 0.02],
    );
    a.box(
      faceLook(looks),
      [long.x0 + post + 0.1, long.x1 - 0.02],
      [arm - Math.min(0.9, long.H * 0.3), arm - 0.08],
      [long.cz - 0.03, long.cz + 0.03],
      [],
    );
  },
  signFrame(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      post = clampTo(long.L * 0.08, 0.06, 0.14),
      bar = 0.1;
    for (const x of [long.x0, long.x1 - post]) a.box(wood, [x, x + post], [long.y0, long.y1 - bar], [long.z0, long.z1]);
    a.box(wood, [long.x0, long.x1], [long.y1 - bar, long.y1], [long.cz - post / 2, long.cz + post / 2]);
    a.box(
      faceLook(looks),
      [long.x0 + post + 0.06, long.x1 - post - 0.06],
      [long.y1 - bar - Math.min(0.9, long.H * 0.3), long.y1 - bar - 0.08],
      [long.cz - 0.03, long.cz + 0.03],
      [],
    );
  },
  signPole(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      board = Math.min(0.9, long.H * 0.25);
    a.pyramid(
      looks[1] ?? wood,
      [long.cx - 0.3, long.cx + 0.3],
      [long.y0, long.y0 + 0.4],
      [long.cz - Math.min(0.3, long.D / 2), long.cz + Math.min(0.3, long.D / 2)],
    );
    a.box(wood, [long.cx - 0.04, long.cx + 0.04], [long.y0 + 0.3, long.y1 - board], [long.cz - 0.04, long.cz + 0.04]);
    a.box(faceLook(looks), [long.x0, long.x1], [long.y1 - board, long.y1], [long.cz - 0.03, long.cz + 0.03], []);
  },
  mound(add, fit, looks) {
    const earth = looks[0],
      ring = fit.y0 + Math.min(1.2, fit.H * 0.18),
      bands = 4,
      sides = 12;
    add.prism(looks[1] ?? earth, fit.cx, fit.cz, fit.L / 2, fit.D / 2, fit.y0, ring, sides, {
      top: false,
      turn: Math.PI / sides,
      fill: true,
    });
    for (let k = 0; k < bands; k++) {
      const from = (k / bands) * Math.PI * 0.42,
        to = ((k + 1) / bands) * Math.PI * 0.42;
      const rise = (angle) => ring + ((fit.y1 - ring) * Math.sin(angle)) / Math.sin(Math.PI * 0.42);
      add.prism(
        earth,
        fit.cx,
        fit.cz,
        (fit.L / 2) * Math.cos(from),
        (fit.D / 2) * Math.cos(from),
        rise(from),
        rise(to),
        sides,
        {
          taper: Math.cos(to) / Math.cos(from),
          top: k === bands - 1,
          turn: Math.PI / sides,
          fill: true,
        },
      );
    }
  },
  post(add, fit, looks) {
    add.box(looks[0], [fit.x0, fit.x1], [fit.y0, fit.y1 - Math.min(0.1, fit.H * 0.05)], [fit.z0, fit.z1]);
    add.pyramid(looks[0], [fit.x0, fit.x1], [fit.y1 - Math.min(0.1, fit.H * 0.05), fit.y1], [fit.z0, fit.z1]);
  },
  greatTree(add, fit, looks, measure) {
    const bark = looks[0],
      leaves = looks[1] ?? looks[0];
    const crown = fit.y0 + fit.H * 0.45,
      door = measure.doors?.[0];
    if (door) {
      // A dwelling's trunk stands square behind its door, its face the door's plane.
      const { centre, n, width } = doorAxes(door);
      const sides = 10,
        apothem = Math.max(Math.min(fit.L, fit.D) * 0.16, width * 1.4);
      const trunkX = centre[0] - n[0] * apothem,
        trunkZ = centre[2] - n[2] * apothem,
        radius = apothem / Math.cos(Math.PI / sides);
      const turn = Math.atan2(n[2], n[0]) - Math.PI / sides;
      add.prism(bark, trunkX, trunkZ, radius, radius, fit.y0, crown + fit.H * 0.15, sides, { taper: 0.8, turn });
    } else {
      const trunk = Math.min(fit.L, fit.D) * 0.16;
      add.prism(bark, fit.cx, fit.cz, trunk * 1.8, trunk * 1.8, fit.y0, fit.y0 + fit.H * 0.08, 8, { taper: 0.6 });
      add.prism(bark, fit.cx, fit.cz, trunk, trunk, fit.y0 + fit.H * 0.08, crown + fit.H * 0.15, 8, { taper: 0.75 });
    }
    add.prism(leaves, fit.cx, fit.cz, fit.L / 2, fit.D / 2, crown, fit.y0 + fit.H * 0.78, 8, {
      taper: 0.75,
      turn: Math.PI / 8,
      fill: true,
    });
    add.prism(leaves, fit.cx, fit.cz, fit.L * 0.36, fit.D * 0.36, fit.y0 + fit.H * 0.78, fit.y1, 8, {
      taper: 0.25,
      turn: Math.PI / 8,
      fill: true,
    });
  },
  gazebo(add, fit, looks) {
    const stone = looks[0],
      roof = looks[1] ?? looks[0];
    const radiusX = fit.L / 2,
      radiusZ = fit.D / 2,
      deck = fit.y0 + Math.min(0.4, fit.H * 0.1),
      eaves = fit.y0 + fit.H * 0.7;
    add.prism(stone, fit.cx, fit.cz, radiusX, radiusZ, fit.y0, deck, 6, { fill: true });
    for (let k = 0; k < 6; k++) {
      const turn = (k / 6) * Math.PI * 2,
        x = fit.cx + Math.cos(turn) * radiusX * 0.8,
        z = fit.cz + Math.sin(turn) * radiusZ * 0.8;
      add.box(stone, [x - 0.12, x + 0.12], [deck, eaves], [z - 0.12, z + 0.12]);
    }
    add.prism(roof, fit.cx, fit.cz, radiusX * 0.95, radiusZ * 0.95, eaves, eaves + 0.15, 6, { fill: true });
    add.prism(roof, fit.cx, fit.cz, radiusX * 0.95, radiusZ * 0.95, eaves + 0.15, fit.y1, 6, { taper: 0, fill: true });
  },
  wellHouse(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const stone = looks[0],
      wood = woodLook(looks),
      curb = long.y0 + Math.min(0.8, long.H * 0.25),
      eaves = long.y0 + long.H * 0.78;
    const radius = Math.min(long.L, long.D) * 0.32;
    a.prism(stone, long.cx, long.cz, radius, radius, long.y0, curb, 8);
    for (const x of [long.cx - radius - 0.1, long.cx + radius])
      a.box(wood, [x, x + 0.1], [long.y0, eaves], [long.cz - 0.06, long.cz + 0.06]);
    a.box(
      wood,
      [long.cx - radius - 0.1, long.cx + radius + 0.1],
      [eaves - 0.5, eaves - 0.4],
      [long.cz - 0.05, long.cz + 0.05],
    );
    a.gable(looks[1] ?? wood, [long.x0, long.x1], [eaves, long.y1], [long.z0, long.z1]);
  },
  parkBench(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    const wood = woodLook(looks),
      seat = long.y0 + clampTo(0.45, long.H * 0.35, long.H * 0.6);
    for (const x of [long.x0 + 0.1, long.x1 - 0.16])
      a.box(looks[0], [x, x + 0.06], [long.y0, long.y1], [long.z0, long.z0 + 0.06]);
    for (const x of [long.x0 + 0.1, long.x1 - 0.16])
      a.box(looks[0], [x, x + 0.06], [long.y0, seat], [long.z1 - 0.06, long.z1]);
    for (let k = 0; k < 3; k++) {
      const z = long.z0 + 0.06 + ((long.D - 0.1) * k) / 3;
      a.box(wood, [long.x0, long.x1], [seat - 0.04, seat], [z, z + (long.D - 0.1) / 3 - 0.02]);
    }
    for (const y of [seat + (long.y1 - seat) * 0.35, long.y1 - 0.08])
      a.box(wood, [long.x0, long.x1], [y, y + 0.08], [long.z0, long.z0 + 0.04]);
  },
  ramp(add, fit, looks, measure) {
    const { add: a, fit: long } = measure.doors?.length ? { add, fit } : lengthwise(add, fit);
    a.wedge(looks[0], [long.x0, long.x1], [long.y0, long.y1], [long.z0, long.z1]);
  },
  statue(add, fit, looks) {
    const stone = looks[0],
      plinth = fit.y0 + fit.H * 0.12;
    add.box(stone, [fit.x0, fit.x1], [fit.y0, plinth], [fit.z0, fit.z1]);
    const seated = fit.H < Math.max(fit.L, fit.D) * 1.6;
    const hips = plinth + fit.H * (seated ? 0.32 : 0.42),
      shoulders = fit.y0 + fit.H * 0.84,
      head = fit.y1;
    const wide = Math.min(fit.L, fit.D) * 0.42;
    if (seated) add.box(stone, [fit.cx - wide, fit.cx + wide], [plinth, hips - 0.1], [fit.z0 + 0.05, fit.z1 - 0.05]);
    add.prism(stone, fit.cx, fit.cz, wide * 0.9, wide * 0.7, plinth, hips, 8, { taper: 0.8 });
    add.prism(stone, fit.cx, fit.cz, wide * 0.72, wide * 0.55, hips, shoulders, 8, { taper: 1.1 });
    for (const side of [-1, 1])
      add.box(
        stone,
        [fit.cx + side * wide * 0.75 - wide * 0.14, fit.cx + side * wide * 0.75 + wide * 0.14],
        [hips + (shoulders - hips) * 0.15, shoulders],
        [fit.cz - wide * 0.2, fit.cz + wide * 0.2],
      );
    add.prism(stone, fit.cx, fit.cz, wide * 0.34, wide * 0.36, shoulders, head, 8, { taper: 0.8 });
  },
};
