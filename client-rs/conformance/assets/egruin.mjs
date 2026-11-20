// The Elite Gates' ruin (src/world/eliteGates/egRuin.js buildEgRuinParts and egRuinBudget): each hall of a few circles
// (every band, the three Brink circles, both tiers), recorded as its model's Float32 hashes, its sub-meshes, its
// occluders and its sphere, with the law's numbers the builder read (the spec, egCircleSpecs; its niche boxes,
// egNicheBoxes; a Brink hall's route progress, egRouteAlongAt, logged call by call as the ruin asked it) -
// dfo_scene::elite::ruin takes those as data. Procedural: no ARENA2 bytes are read. Matched by
// crates/dfo-scene/tests/egruin.rs.
import './_worldpins.mjs';
import { register } from 'node:module';
import { egCircleSpecs } from '../../../src/net/eliteGates/egLaw.js';
import { egRouteLen } from '../../../src/net/eliteGates/egRoute.js';
import { egNicheBoxes } from '../../../src/world/eliteGates/egHall.js';
import { fnv } from './_util.mjs';

// A second egRuin.js (its URL's `?log`) whose egRoute.js is _egroutelog.mjs: the route's answers logged as asked.
register(
  'data:text/javascript,' +
    encodeURIComponent(
      `export async function resolve(s, c, next) {
        if (c.parentURL && c.parentURL.endsWith('egRuin.js?log') && s.endsWith('/egRoute.js'))
          return { url: ${JSON.stringify(new URL('./_egroutelog.mjs', import.meta.url).href)}, shortCircuit: true };
        return next(s, c);
      }`,
    ),
);
const ruin = await import(new URL('../../../src/world/eliteGates/egRuin.js', import.meta.url).href + '?log');
const { LOG } = await import('./_egroutelog.mjs');

/** The circles built: seed, circle, geo, lite. */
const CIRCLES = [
  [1, 1, 0, false],
  [1, 1, 0, true],
  [1, 6, 0, false],
  [1, 7, 0, false],
  [1, 11, 0, false],
  [1, 13, 0, false],
  [1, 16, 0, true],
  [2, 19, 0, false],
];

const f32 = (a) => fnv(new Float32Array(a));

export default async function () {
  const out = [];
  for (const [seed, c, geo, lite] of CIRCLES) {
    const specs = egCircleSpecs(seed, c, geo);
    LOG.length = 0;
    const parts = ruin.buildEgRuinParts(seed, c, geo, { lite });
    const log = LOG.slice();
    const budget = ruin.egRuinBudget(seed, c, geo, { lite });
    out.push({
      seed,
      c,
      geo,
      lite,
      log,
      halls: specs.map((spec, i) => {
        const m = parts[i].model;
        return {
          spec,
          niches: egNicheBoxes(spec).map((n) => n.b),
          routeLen: spec.route ? egRouteLen(spec) : null,
          verts: m.positions.length / 3,
          draws: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
          pos: f32(m.positions),
          nrm: f32(m.normals),
          uv: f32(m.uvs),
          occ: m.occluders.length,
          occB: fnv(new Float64Array(m.occluders.flatMap((o) => o.b))),
          occR: fnv(new Uint32Array(m.occluders.flatMap((o) => o.r.flat()))),
          sphere: parts[i].sphere,
          budget: { tris: budget[i].tris, draws: budget[i].draws, kinds: budget[i].kinds },
        };
      }),
    });
  }
  return out;
}
