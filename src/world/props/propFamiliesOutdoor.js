// @ts-check
// THE PROP FORGE'S OUTDOOR FAMILIES: the yard's walls and fences, fountains, the road's signs, gates, arches and
// arcades, rocks and caves, ruins and fallen columns, posts, the great tree, gazebos, well houses, park benches, ramps
// and statues - each built in its piece's box (`fit`) out of the parts (propParts.js), dressed in its pictures. A rock's,
// a ruin's and a column's break are its id's own seed's, so every client stands the same stone.
import { lengthwise, doorAxes, behindDoor, room, loft, assemble, spanAt } from './propParts.js';

/** Each family: (its builder, its box's frame, its pictures, its measure, its id) -> its parts, added to the builder. */
export const OUTDOOR_FAMILIES = {
  wallPanel(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  railFence(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  fountain(add, fit, looks, measure) {
    // A five-sided basin round its water and the spout standing up out of it, as Daggerfall's fountains are.
    assemble(add, looks, measure.parts, 5);
  },
  gateFrame(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  gateArch(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  arcade(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  archway(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  rock(add, fit, looks, measure, id) {
    const span = (y) => spanAt(measure.outline, y);
    add.rock(looks[0], [fit.x0, fit.x1], [fit.y0, fit.y1], [fit.z0, fit.z1], id * 2654435761, measure.relief, span);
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
  ruin(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  ruinArch(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  log(add, fit, looks) {
    const { add: a, fit: long } = lengthwise(add, fit);
    a.lying(looks[0], long.x0, long.x1, (long.y0 + long.y1) / 2, long.cz, long.H / 2, long.D / 2, 8);
  },
  column(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
  signpost(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  signFrame(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  pillory(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  noticeBoard(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  signPole(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
  pillar(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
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
  gazebo(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  wellHouse(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  parkBench(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  ramp(add, fit, looks, measure) {
    const { add: a, fit: long } = measure.doors?.length ? { add, fit } : lengthwise(add, fit);
    a.wedge(looks[0], [long.x0, long.x1], [long.y0, long.y1], [long.z0, long.z1]);
  },
  statue(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
};
