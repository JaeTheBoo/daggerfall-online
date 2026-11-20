// The skyship ketch's drawing (src/world/ketch): every picture ketchArt.js paints (albedo, emission and palette
// indices), one recoloured from a made-up palette (resolveKetchArt), ketchLook.js's palette, and a sampler of every
// ketchKit.js builder with its options, packed (packKetchFaces) with its collider's soup (packKetchHit). Procedural: no
// ARENA2 bytes are read. Checked by crates/dfo-scene/tests/ketch.rs.
import './_worldpins.mjs';
import { ketchArt, resolveKetchArt, KT_ARCHIVE } from '../../../src/world/ketch/ketchArt.js';
import { KT_PAL, KT_MEANING } from '../../../src/world/ketch/ketchLook.js';
import { ketchKit, packKetchFaces, packKetchHit } from '../../../src/world/ketch/ketchKit.js';
import { ketchHourLight } from '../../../src/world/ketch/ketchAtmos.js';
import { hammerHeadY, hazardState, hazardStrike, sectionPose } from '../../../src/world/ketch/ketchPose.js';
import { KT_HAMMER, KT_STEAM, KT_ARCS, KT_GALLERY, hammerPhase } from '../../../src/net/ketch/ketchDeck.js';
import { dayFraction, daylightScale } from '../../../src/world/worldClock.js';
import { fnv } from './_util.mjs';

const model = (m) => ({
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});

/** A palette of 256 made-up colours: index i is (i * 7, i * 13, i * 29) mod 256. */
export const madePalette = () => Uint8Array.from({ length: 768 }, (_, j) => (Math.floor(j / 3) * [7, 13, 29][j % 3]) % 256);

/** Every builder of the kit with its options, each on its own record. */
export function kitSampler() {
  const k = ketchKit({ hit: [] });
  k.tri(1, [0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0], [1, 0], [0, 1]);
  k.tri(1, [0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0], [1, 0], [0, 1], [0, 0, 1], true);
  k.tri(1, [0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0], [1, 0], [0, 1], [0, 0, -1], true);
  k.tri(null, [2, 0, 0], [3, 0, 0], [2, 1, 0], [0, 0], [1, 0], [0, 1], null, true);
  k.quad(2, [0, 0, 0], [2, 0, 0], [2, 0, 3], [0, 0, 3], [0, 1, 0]);
  k.quad(2, [0, 0, 0], [0, 2, 0], [0, 2, 3], [0, 0, 3], null, null, true);
  k.quad(2, [5, 0, 1], [6, 0, 2], [6, 3, 2], [5, 3, 1], [1, 0, -1], [[0, 0], [1, 0], [1, 1], [0, 1]], true);
  k.quad2(3, [0, 1, 0], [1, 1, 0], [1, 2, 0], [0, 2, 0], [0, 0, 1], null, true);
  k.box(4, -1, 1, 0, 2, -0.5, 0.5);
  k.box(4, 3, 4, -1, 0, 2, 5, { skip: ['top', 'nz'], inside: true, solid: true, recs: { px: 5, bottom: 6 } });
  k.box(4, 7, 8, 0, 1, 0, 1, { skip: ['top'], solid: true, hitSkip: true });
  k.prism(7, [[0, 0], [3, 0.5], [2.5, 2], [-0.5, 1.5]], -1, 2);
  k.prism(7, [[5, 5], [5, 7], [8, 6]], 0, 2, { top: false, bottom: true, solid: true, topRec: 8 });
  k.prism(7, [[9, 9], [10, 9], [10, 10]], 1, 3, { topRec: 8 });
  k.fan(9, [[0, 0], [1, 0], [1.5, 1], [0.5, 2], [-0.5, 1]], 4, [0, -1, 0], true);
  k.cyl(10, 2, 3, 1.5, 0, 4);
  k.cyl(10, -2, 1, 0.7, -1, 1, 9, { top: false, bottom: true, solid: true, capRec: 11, wrap: true, inside: true });
  k.disc(12, 0, 0, 2, 1);
  k.disc(12, 4, 4, 1, -1, 7, { up: false, faceUv: true, solid: true });
  k.sector(13, 0, 0, 1, 3, 0.2, 2.1, 0.5);
  k.sector(13, 1, 2, 0, 2, -1, 1, 0, 5, { rim: 0.4, rimRec: 14, ends: true, solid: true });
  k.sector(13, 0, 0, 2, 4, 1, 4, 2, 6, { rim: 0.3, inner: true, up: false, faceUv: true });
  k.pipe(15, [0, 0, 0], [3, 1, 2], 0.2);
  k.pipe(15, [0, 0, 0], [0, 5, 0], 0.3, 6, { solid: true, caps: true });
  k.cone(16, [1, 0, 1], [1, 3, 1.5], 0.6);
  k.cone(16, [0, 2, 0], [4, 2, 0], 0.4, 5);
  k.rail([[0, 0], [6, 0], [6, 5.5], [2, 8]], 1, { postRec: 17, barRec: 18 });
  k.rail([[10, 0], [13, 4]], 0, { h: 1.4, pitch: 1.3, post: 0.1, solid: false, net: 3.5, netRec: 19, postRec: 17, barRec: 18 });
  k.slabWithHoles(20, -5, 5, -4, 6, 0, [[-1, 1, -1, 2], [2, 6, 0, 3], [-6, -4, 4, 7], [0, 0.5, 1, 1.5]]);
  k.slabWithHoles(20, 0, 2, 0, 2, -3, [], [0, -1, 0], true);
  k.stairs(21, -1, 1, 0, 4, 0, 2, 5);
  k.stairs(21, 2, 3, 4, 0, 1, -1, 3, { riserRec: 22, soffitRec: 23 });
  k.stairs(21, 4, 5, 0, 2, 1, 1, 2, { solid: false, riserRec: 22 });
  return k;
}

/** The light every 7 minutes round the clock, in each zone, with the clock's own answers at those minutes. */
function atmos() {
  const minutes = [...Array.from({ length: 206 }, (_, i) => i * 7), 720, -30, 1500];
  const clock = minutes.map((m) => [m, dayFraction(m), daylightScale(m)]);
  const lights = minutes.flatMap((m) =>
    ['deck', 'below', 'cabin'].map((zone) => {
      const L = ketchHourLight(m, zone);
      return [
        ...L.ambient, ...L.tri.sky, ...L.tri.equator, ...L.tri.ground, ...L.sunColor, L.sunScale, ...L.sunDir,
        L.key.scale, ...L.key.color, L.fog.density, ...L.fog.color, L.lamps,
        ...['adaptKey', 'adaptMax', 'bloom', 'vignette', 'contrast'].map((n) => L.grade[n]), L.classic.light, L.classic.lamps,
      ];
    }),
  );
  return { clock, lights: fnv(Float64Array.from(lights.flat())) };
}

/** The hammers, hazards and a section's drop over a few cycles. */
function pose() {
  const cyc = (h) => ({ cycle: h.cycle, wu: h.wu, sp: h.sp });
  const times = Array.from({ length: 160 }, (_, i) => i * 0.0625 - 1);
  const heads = [];
  for (let ri = 0; ri < KT_HAMMER.rows.length; ri++)
    for (let li = 0; li < KT_HAMMER.lanes.length; li++) for (const t of times) heads.push(hammerHeadY(ri, li, t));
  const hz = [];
  for (const kind of ['steam', 'arc'])
    for (let j = 0; j < 3; j++)
      for (const t of times) {
        const s = hazardState(kind, j, t);
        hz.push(s.live ? 1 : 0, s.warn ? 1 : 0, s.k, hazardStrike(kind, j, t));
      }
  const sec = [[2, 5000, 14000], [4, 9000, 9500]];
  const secs = [];
  for (let now = 0; now <= 16000; now += 125)
    for (const k of [2, 3, 4]) {
      const p = sectionPose(k, sec, now, 2500);
      secs.push(p.solid ? 1 : 0, p.dy, p.shake, p.hidden ? 1 : 0);
    }
  return {
    hammer: cyc(KT_HAMMER),
    steam: cyc(KT_STEAM),
    arcs: cyc(KT_ARCS),
    galleryY: KT_GALLERY.y,
    phases: KT_HAMMER.rows.map((_, ri) => KT_HAMMER.lanes.map((_, li) => hammerPhase(ri, li))),
    times,
    heads: fnv(Float64Array.from(heads)),
    hazards: fnv(Float64Array.from(hz)),
    sec,
    sections: fnv(Float64Array.from(secs)),
  };
}

const ramps = Object.fromEntries(Object.entries(KT_PAL).map(([k, r]) => [k, { idx: [...r.idx], fallback: r.fallback.map((c) => [...c]) }]));

export default async function () {
  const art = ketchArt();
  const pal = madePalette();
  const k = kitSampler();
  return {
    archive: KT_ARCHIVE,
    pal: ramps,
    meaning: KT_MEANING,
    art: art.map(([rec, a]) => [rec, fnv(a.albedo.colors), fnv(a.emission.colors), fnv(a.index), a.albedo.width, a.albedo.height]),
    resolved: art.map(([rec, a]) => {
      const r = resolveKetchArt(a, pal);
      return [rec, fnv(r.albedo.colors), fnv(r.emission.colors)];
    }),
    kit: model(packKetchFaces(k.f)),
    kit38: model(packKetchFaces(k.f, 38)),
    hit: fnv(packKetchHit(k.hit).positions),
    atmos: atmos(),
    pose: pose(),
  };
}
