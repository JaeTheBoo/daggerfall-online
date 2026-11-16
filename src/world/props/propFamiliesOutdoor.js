// @ts-check
// THE PROP FORGE'S OUTDOOR FAMILIES: the yard's walls and fences, fountains, the road's signs, gates, arches and
// arcades, rocks and caves, ruins and columns, posts, the great tree, gazebos, well houses, park benches, ramps and
// statues - most built of their measured parts or outline (propTable.js), the rest in their box, dressed in their
// pictures. A rock's lumps are its id's own seed's, so every client stands the same stone.
import { lengthwise, loft, assemble, spanAt } from './propParts.js';
import { bendWall } from './propBends.js';
import { radialSolid } from './propRadial.js';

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
  caveMouth(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  ruin(add, fit, looks, measure) {
    if (measure.bend) bendWall(add, fit, looks, measure.bend);
    else assemble(add, looks, measure.parts);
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
    if (measure.radial) radialSolid(add, looks, measure.radial);
    else assemble(add, looks, measure.parts);
  },
  gazebo(add, fit, looks, measure) {
    // Its floor, columns and roof six-sided, as Daggerfall's are.
    assemble(add, looks, measure.parts, 6);
  },
  wellHouse(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  parkBench(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  ramp(add, fit, looks, measure) {
    assemble(add, looks, measure.parts);
  },
  statue(add, fit, looks, measure) {
    loft(add, looks, measure.outline);
  },
};
