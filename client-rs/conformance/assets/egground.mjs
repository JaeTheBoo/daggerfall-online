// The Elite Gates' ground (src/world/eliteGates/egGround.js): every disc's floor, passage, chamber deco, door and
// vignette of the halls of a few circles (one or more a band, chosen so every kit, role and deco kind is laid), each
// laid into its own gateModel.js faces() and recorded as its records' Float32 hashes, with the law's numbers the
// builder read (the spec is the law's, net/eliteGates/egLaw.js egCircleSpecs: dfo_scene::elite::ground takes it as
// data). Procedural: no ARENA2 bytes are read. Matched by crates/dfo-scene/tests/egground.rs.
import './_worldpins.mjs';
import { egCircleSpecs, egBandOfCircle } from '../../../src/net/eliteGates/egLaw.js';
import { faces } from '../../../src/world/gate/gateModel.js';
import {
  egDiscFloor,
  egPassage,
  egRingArcade,
  egTierBenches,
  egLongWalls,
  egChokeArch,
  egDoorway,
  egVignette,
  egKitInto,
} from '../../../src/world/eliteGates/egGround.js';
import { egIsleDisc, egWallFoot, EG_DOOR } from '../../../src/world/eliteGates/egHall.js';
import {
  SD_REALM_ARENA_RECORD,
  SD_REALM_FLOOR_RECORD,
  SD_REALM_ROOT_RECORD,
  SD_REALM_PILLAR_RECORD,
  SD_REALM_BRASS_RECORD,
} from '../../../src/world/superDungeon/sdRealm.js';
import { egRoomsOf, egRoomModelInto, egRoomColliderInto } from '../../../src/world/eliteGates/egRoomModel.js';
import { fnv } from './_util.mjs';

/** The circles laid: seed, circle, geo. */
export const EG_GROUND_CIRCLES = [
  [1, 1, 0],
  [1, 1, 1],
  [1, 2, 0],
  [1, 3, 0],
  [1, 4, 0],
  [1, 6, 0],
  [1, 7, 0],
  [1, 11, 0],
  [1, 16, 0],
  [2, 19, 0],
];
// egHall.js's own (unexported): a niche's width and height, and wallRuns / wallCuts.
const NICHE = { w: 2.0, h: 2.6 };
const near = (spec, q, side) =>
  (spec.alcoves ?? []).filter(
    (a) => Math.sign(a.x - q.x) === side && Math.abs(Math.abs(a.x - q.x) - q.halfW) < 3 && a.z > q.z0 && a.z < q.z1,
  );
function wallRuns(spec, q, side) {
  const cuts = near(spec, q, side)
    .map((a) => [a.z - NICHE.w / 2, a.z + NICHE.w / 2])
    .sort((a, b) => a[0] - b[0]);
  const out = [];
  let z = q.z0;
  for (const [a, b] of cuts) {
    if (a > z) out.push([z, a]);
    z = Math.max(z, b);
  }
  if (z < q.z1) out.push([z, q.z1]);
  return out;
}
const wallCuts = (spec, q, side) =>
  near(spec, q, side)
    .map((a) => [Math.max(q.z0, a.z - NICHE.w / 2), Math.min(q.z1, a.z + NICHE.w / 2), a.y, a.y + NICHE.h])
    .sort((a, b) => a[0] - b[0]);

/** A faces() builder's records, lowest first: each record's buffers as Float32 hashes (the pack's own conversion). */
function hashed(f) {
  return [...f.byRec.keys()]
    .sort((a, b) => a - b)
    .map((rec) => {
      const g = f.byRec.get(rec);
      return [rec, g.p.length / 3, fnv(new Float32Array(g.p)), fnv(new Float32Array(g.n)), fnv(new Float32Array(g.uv))];
    });
}
/** A build laid piece by piece: the records and the pieces' count. */
function laid(run) {
  const f = faces();
  let pieces = 0;
  run(f, (build) => {
    pieces++;
    egKitInto(f, build);
  });
  return { recs: hashed(f), pieces };
}
const specOf = (s) => ({
  x0: s.x0,
  seed: s.seed,
  h: s.h,
  law: s.law,
  v: s.v,
  alcoves: (s.alcoves ?? []).map((a) => ({ x: a.x, y: a.y, z: a.z })),
  frags: s.frags ? s.frags.map((f) => ({ cls: f.cls, x: f.x, z0: f.z0, z1: f.z1 })) : undefined,
});

export default async function () {
  const out = [];
  for (const [seed, c, geo] of EG_GROUND_CIRCLES) {
    const band = egBandOfCircle(c);
    for (const s of egCircleSpecs(seed, c, geo)) {
      const spec = specOf(s),
        items = [];
      for (const d of s.discs) {
        if (egIsleDisc(s, d)) continue;
        const rec =
          d.role === 'court' || d.role === 'isle' || d.role === 'balcony' ? SD_REALM_ARENA_RECORD : SD_REALM_FLOOR_RECORD;
        const disc = { x: d.x, z: d.z, y: d.y, r: d.r, role: d.role };
        items.push({ k: 'floor', disc, rec, ...laid((f) => egDiscFloor(f, s, d, rec, band)) });
        if (d.role === 'end') items.push({ k: 'door', disc, ...laid((f, piece) => egDoorway(s, d, EG_DOOR, band, piece)) });
      }
      for (const q of s.caves) {
        const runs = [wallRuns(s, q, -1), wallRuns(s, q, 1)],
          cuts = [wallCuts(s, q, -1), wallCuts(s, q, 1)],
          foot = egWallFoot(q);
        const cave = {
          x: q.x,
          z0: q.z0,
          z1: q.z1,
          y: q.y,
          yB: q.yB,
          height: q.height,
          halfW: q.halfW,
          kit: q.kit,
          open: !!q.open,
          tube: !!q.tube,
          zA: q.zA,
          zB: q.zB,
        };
        items.push({
          k: 'cave',
          cave,
          runs,
          cuts,
          foot,
          ...laid((f, piece) => egPassage(s, q, { runs, cuts, foot, band, piece })),
        });
      }
      for (const d of s.deco ?? []) {
        const deco = { t: d.t, x: d.x, z: d.z, y: d.y, r: d.r, h: d.h, hw: d.hw, z0: d.z0, z1: d.z1, w: d.w };
        const run =
          d.t === 'wall'
            ? (f, piece) => egRingArcade(s, d, band, piece)
            : d.t === 'tiers'
              ? (f, piece) => egTierBenches(s, d, piece)
              : d.t === 'hall'
                ? (f, piece) => egLongWalls(s, d, band, piece)
                : d.t === 'arch'
                  ? (f, piece) => egChokeArch(s, d, band, [], piece)
                  : null;
        if (run) items.push({ k: 'deco', deco, ...laid(run) });
      }
      for (const v of s.vignettes ?? [])
        items.push({ k: 'vignette', vig: { t: v.t, x: v.x, y: v.y, z: v.z }, ...laid((f) => egKitInto(f, (kit) => egVignette(kit, s, v))) });
      // THE ASCENT's rooms (egRoomsOf: the law's rooms turned, the data the Rust takes), drawn and collided
      const rooms = egRoomsOf(s).map(({ q, walls }) => ({
        floors: q.floors.map((g) => ({ y: g.y, poly: g.poly })),
        ceil: (q.ceil ?? []).map((g) => ({ y: g.y, poly: g.poly })),
        walls,
      }));
      if (rooms.length) {
        const recs = { floor: SD_REALM_FLOOR_RECORD, root: SD_REALM_ROOT_RECORD, wall: SD_REALM_PILLAR_RECORD, rail: SD_REALM_BRASS_RECORD };
        items.push({
          k: 'rooms',
          rooms,
          roomRecs: recs,
          collider: fnv(new Float32Array(egRoomColliderInto(s, []))),
          ...laid((f, piece) => egRoomModelInto(f, s, recs, (fn) => piece(() => fn()))),
        });
      }
      out.push({ seed, c, geo, band, spec, items });
    }
  }
  // No circle of these lays a pit's tiers (the law draws them rarely): one made up, on the first hall's spec.
  const s0 = egCircleSpecs(1, 1, 0)[0],
    tiers = { t: 'tiers', x: 3, z: 40, y: 0.5, r: 9, h: 3.6 };
  out.push({
    seed: 1,
    c: 1,
    geo: 0,
    band: 0,
    spec: specOf(s0),
    items: [{ k: 'deco', deco: tiers, ...laid((f, piece) => egTierBenches(s0, tiers, piece)) }],
  });
  return out;
}
