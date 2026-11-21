// A dungeon's dressing (dfo_scene::dungeon_dress::{fires, flora}): dungeonFires.js's candidates, landing, choice and
// whole plan, and dungeonFlora.js's doors, bearings and seabed plan, over made-up layouts with made-up collider
// answers, and both laws' collider probes over a made-up collider. Procedural. Matched by
// crates/dfo-scene/tests/dungeon_dress.rs.
import './_worldpins.mjs';
import * as F from '../../../src/world/dungeon/dungeonFires.js';
import * as G from '../../../src/world/dungeon/dungeonFlora.js';
import * as R from '../../../src/world/superDungeon/sdDungeon.js';
import { DOOR_TYPE } from '../../../src/world/meshReader.js';
import { f64s } from './_mesh.mjs';

const S = 51.2;
const T = (x, y, z) => Float32Array.from([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1]);
const M = (record, x, y, z, archive) => (archive == null ? { record, x, y, z } : { archive, record, x, y, z });
const lay = (o) => ({ markers: [], startMarkers: [], castleBlock: false, waterLevel: 10000, flats: [], actionDoors: [], exitDoors: [], placements: [], ...o });
const EXIT = DOOR_TYPE.DUNGEON_EXIT;
// Made-up layouts, written the same in the Rust test.
export function small() {
  return [
    { name: 'N1', originX: 0, originZ: 0, isStartingBlock: true, layout: lay({
      markers: [M(10, 10, 0, 10), M(8, 12, 0, 30), M(19, 40, 0, 40), M(15, 25, 0, 20), M(3, 30, 0, 8, 216), M(11, 5, 0, 45), M(5, 33, 6.5, 33, 210)],
      startMarkers: [{ x: 10, y: 0, z: 10 }],
      flats: [{ archive: 210, record: 1, x: 45, y: 1, z: 5 }, { archive: 100, record: 2, x: 20, y: 0.5, z: 20 }, { archive: 210, record: 20, x: 3, y: 0.7, z: 3 }],
      actionDoors: [{ matrix: T(15, 0, 15), modelIdNum: 7 }],
      exitDoors: [{ matrix: T(2, 0, 2), centre: { x: 1, y: 0.5, z: 0 }, doorType: EXIT }, { matrix: T(9, 0, 9), centre: { x: 0, y: 0, z: 1 }, doorType: EXIT + 1 }],
      placements: [{ matrix: T(20, 0, 30) }],
    }) },
    { name: 'N2', originX: S, originZ: 0, isStartingBlock: false, layout: lay({
      markers: [M(19, 20, 0, 20), M(18, 35, 6.5, 35), M(16, 10, 0, 40), M(10, 44, 0, 6)],
      waterLevel: -200,
      flats: [{ archive: 105, record: 3, x: 26, y: 0, z: 26 }],
      actionDoors: [{ matrix: T(30, 0, 12), modelIdNum: 9 }],
      placements: [{ matrix: T(12, 0, 12) }, { matrix: T(40, 0, 30) }],
    }) },
    { name: 'N3', originX: 0, originZ: S, isStartingBlock: false, layout: lay({
      markers: [M(19, 8, 0, 8), M(11, 25, 0, 25), M(15, 40, 0, 10), M(19, 45, 0, 45, null)],
      waterLevel: -160,
      placements: [{ matrix: T(30, 0, 40) }, { matrix: T(5, 0, 30) }],
    }) },
    { name: 'B1', originX: 2 * S, originZ: 0, isStartingBlock: false, layout: lay({ markers: [M(19, 20, 0, 20)] }) },
  ];
}
export function wide() {
  return Array.from({ length: 12 }, (_, k) => ({
    name: k % 5 === 4 ? `B${k}` : `W${k}`,
    originX: (k % 4) * S,
    originZ: Math.floor(k / 4) * S,
    isStartingBlock: k === 1,
    layout: lay({
      markers: [M(19, 10 + k, (k % 3) * 6.5, 12 + 2 * k), M(k % 2 ? 11 : 15, 30 - k, 0, 25 + k), M(10, 22, 0, 22)],
      startMarkers: k === 1 ? [{ x: 22, y: 0, z: 22 }] : [],
      waterLevel: k % 4 === 2 ? -200 : 10000,
      placements: [{ matrix: T(5 + k, 0, 40 - k) }],
    }),
  }));
}
const base = (p) => ((Math.floor(p[0] / 9) + Math.floor(p[2] / 7)) % 5 === 0 ? 0.3 : 0) + (p[1] > 4 ? 6 : 0);
export const floor = (p) => {
  const y = base(p), d = p[1] + 1 - y;
  if (d < 0 || d > 5) return null;
  return { y, ny: Math.floor(p[0] / 13) % 4 === 3 ? 0.95 : 1 };
};
export const fireProbe = { floor, room: (p) => Math.floor(p[0] * 3 + p[2] * 7) % 6 !== 0 };
export const floraProbe = { floor, room: (p, half, h) => Math.floor(p[0] * 5 + p[2] * 3 + half * 10 + h) % 5 !== 1 };
export const sizeOf = (a, r) => (r === 9 ? null : { w: 0.5 + (r % 4) * 0.8, h: 0.6 + (a % 3) * 0.7 + r * 0.1 });
export const positionsOf = (id) => (id === 7 ? Float32Array.from([0, 0, 0, 1, 2, 0.5, -0.4, 1, 0.2]) : null);
export const collider = {
  raycastHit(from, dir, far) {
    if (dir[1] < 0) {
      const dist = from[1] - (Math.floor(from[0] / 4) % 3 === 0 ? 0.5 : 0);
      return dist < 0 || dist > far ? null : { dist, normal: [0, 1, 0], back: from[2] > 20, key: from[0] > 30 ? 'lift' : 'dungeon' };
    }
    if (dir[1] > 0) {
      const dist = 3 + (Math.floor(from[2] / 5) % 2) * 8 - from[1];
      return dist < 0 || dist > far ? null : { dist, normal: [0, -1, 0], back: from[0] < -5, key: 'dungeon' };
    }
    const W = 6 + (Math.floor(from[1]) % 3) * 10;
    const tx = dir[0] !== 0 ? ((dir[0] > 0 ? W : -W) - from[0]) / dir[0] : Infinity;
    const tz = dir[2] !== 0 ? ((dir[2] > 0 ? W : -W) - from[2]) / dir[2] : Infinity;
    const t = Math.min(tx, tz);
    return t > far || t < 0 ? null : { dist: t, normal: [0, 0, 1], back: t === tx && from[2] < -3, key: 'dungeon' };
  },
  raycast(from, dir, far) {
    const h = this.raycastHit(from, dir, far);
    return h ? h.dist : Infinity;
  },
  penetrationAt: (p) => ((p[0] + p[2]) % 1 < 0.5 ? 0 : 0.05),
};
// The Rift's made-up hall: a box, its far wall, ceiling and width by the hall's kind (written the same in Rust).
export function sdProbe(kind) {
  const ray = (from, dir, max) => {
    const x1 = kind === 0 ? 12 + (from[1] > 2 ? 0 : 6) : 4, zw = kind === 0 ? 3.5 : 1.6;
    const ceil = kind === 0 ? 5 + (from[0] > 5 ? 3 : 0) : 2.9;
    let t = Infinity;
    if (dir[0] > 0) t = Math.min(t, (x1 - from[0]) / dir[0]);
    if (dir[0] < 0) t = Math.min(t, (-12 - from[0]) / dir[0]);
    if (dir[2] > 0) t = Math.min(t, (zw - from[2]) / dir[2]);
    if (dir[2] < 0) t = Math.min(t, (-zw - from[2]) / dir[2]);
    if (dir[1] > 0) t = Math.min(t, (ceil - from[1]) / dir[1]);
    if (dir[1] < 0) t = Math.min(t, (-1 - from[1]) / dir[1]);
    return t > max ? null : Math.max(0, t);
  };
  const floor = (p) => (p[0] < -15 ? null : (p[0] > 2 ? 1 : 0) + (Math.floor(p[2] / 3) % 4 === 1 ? 0.4 : 0));
  return { floor, ray, water: kind === 1 ? (x) => (x > 1 ? 0.5 : null) : undefined };
}
function sdPart(blocks) {
  const out = [];
  const feet = [[0, 0, 0], [3, 1, 0.5], [-8, 0, 2], [10, 1, -2], [1.5, 0, 1]];
  for (const kind of [0, 1]) {
    const probe = sdProbe(kind);
    for (const f of feet) {
      const rift = R.sdRiftPlace(f, probe);
      const ret = R.sdReturnPlace(rift, probe);
      const land = R.sdLandingPlace(rift, ret, probe);
      out.push(...rift.at, rift.size, ...rift.face, ...ret, ...land);
      for (const yaw of [0, 1, -2.5, NaN]) {
        const w = R.sdThroughPlace(f, yaw, probe);
        out.push(...(w ? [...w.at, w.size, ...w.face] : [-9, -9, -9, -9, -9, -9, -9]));
      }
    }
    out.push(...R.sdRiftFace([0, 0, 0], 4, probe), R.sdRiftSweep([0, 0, 0], 7, [1, 0, 0], probe), R.sdRiftSweep([0, 0, 0], 7, [0, 0, 1], probe));
  }
  for (const h of [Infinity, 1, 3, 5.5, 9]) for (const c of [Infinity, 0.5, 2, 3.2, 9]) out.push(R.sdRiftFit(h, c));
  const portal = [[0, 0, 0], [1.1, 0, 0.5], [0, -0.7, 0], [0, 2.4, 0], [0.5, 2.2, 0.5]].map((p) => R.inSdPortal(p, [0, 0, 0], 1.2, 2.3));
  const en = [{ x: 60, y: 0, z: 10 }, { x: 10, y: 0, z: 30, eliteCopy: true }, { x: 20, y: -6, z: 70 }, { x: 110, y: 0, z: 10 }, { x: NaN, y: 0, z: 1 }];
  const ends = [
    R.sdEndMarks(en, blocks), R.sdEndMarks(en, blocks, (m) => m.y + 1), R.sdEndMarks(en.slice(3, 4), blocks),
    R.sdEndMarks([], blocks), R.sdEndMarks(null, blocks),
  ].map((l) => f64s(l.flatMap((m) => [m.x, m.y, m.z])));
  const recs = [null, { s: 2, ph: 'found', until: 9e6 }, { s: 1, ph: 'found', until: 9e6 }, { s: 1, ph: 'risen', until: 9e6 }, { s: 1, ph: 'found', until: 9e6, fellAt: 1e6 }, { s: 1, ph: 'gone', until: 9e6 }, { s: 0, ph: 'found', until: 9e6 }];
  const looks = [];
  for (const rec of recs) for (const now of [1e6, 1.1e6, 2e6, 8.9e6, 9.5e6]) for (const [entered, fallen] of [[false, false], [true, false], [false, true]]) {
    const l = R.riftLook(rec, 1, now, { entered, fallen });
    looks.push([l.state, l.aperture, l.tickHz, l.studs, l.ember, l.tone, l.light]);
  }
  return { place: f64s(out), portal, ends, looks };
}
const cands = (cs) => f64s(cs.flatMap((c) => [...c.pos, c.block, c.start ? 1 : 0, c.water, c.marker ? 1 : 0]));
const pts = (ps) => f64s(ps.flat());
const plan = (p) => [pts(p.fires), p.doorFire, p.candidates ?? -1, p.valid ?? -1];

export default async function () {
  const sm = small(), wd = wide();
  const out = {};
  for (const [name, bl] of [['small', sm], ['wide', wd]]) {
    const cs = F.fireCandidates(bl);
    const hearths = F.layoutHearths(bl, (a, r) => sizeOf(a, r));
    const rows = hearths.concat([{ x: 1, y: 2, z: 3, placed: true }, { x: 4, y: 5, z: 6, lawFoot: 4.5, foot: 4.8 }, { x: 7, y: 8, z: 9 }]);
    const { doors, existing } = F.fireLayoutInputs(bl, rows);
    const landed = F.landCandidates(cs, { probe: fireProbe, doors, enemies: F.enemyMarks(bl), items: F.itemMarks(bl) });
    const choices = [[0, [], null, 2], [7, [], null, 5], [7, existing, F.dungeonStart(bl), 3], [99, [[22, 0, 22]], [22, 0, 22], 1], [3, [[200, 0, 200]], null, 4], [5, [], [0, 0, 0], 0]]
      .map(([seed, ex, start, count]) => plan(F.chooseFirePlan(landed, { seed, existing: ex, start, count })));
    const anchors = [{ at: [12, 0, 12] }];
    const plans = [
      F.dungeonFirePlan({ blocks: bl, probe: fireProbe, doors, existing, seed: 11, anchors: [] }),
      F.dungeonFirePlan({ blocks: bl, probe: fireProbe, doors, existing: [], seed: 12, elite: true, anchors }),
      F.dungeonFirePlan({ blocks: bl, probe: fireProbe, doors: [], existing: [], seed: 13, cold: true, anchors: [] }),
    ].map(plan);
    const fd = G.floraDoors(bl, positionsOf);
    const flora = [0, 1, 77].map((seed) => G.dungeonFloraPlan({ blocks: bl, probe: floraProbe, sizeOf, doors: fd, seed }))
      .map((ps) => [ps.length, f64s(ps.flatMap((p) => [...p.pos, p.archive, p.record]))]);
    out[name] = {
      candidates: cands(cs),
      start: F.dungeonStart(bl),
      enemies: pts(F.enemyMarks(bl)),
      items: pts(F.itemMarks(bl)),
      counts: [F.isPalaceLayout(bl), F.layoutFireCount(bl), F.layoutFireCount(bl, true)],
      hearths: f64s(hearths.flatMap((h) => [h.x, h.y, h.z, h.foot ?? -1, h.w ?? -1, h.h ?? -1])),
      doors: pts(doors),
      existing: pts(existing),
      landed: cands(landed),
      choices,
      plans,
      floraDoors: pts(fd),
      flora,
    };
  }
  const palace = small();
  palace[2].layout.castleBlock = true;
  out.palace = [F.isPalaceLayout(palace), F.layoutFireCount(palace), F.fireCandidates(palace).length];
  out.fireCount = Array.from({ length: 26 }, (_, n) => [F.dungeonFireCount(n), F.dungeonFireCount(n, true)]);
  out.ward = [[0, 0, 0], [10, 0, 10], [14.9, 0, 0], [15, 0, 0], [3, 10, 3]].map((p) => F.inFireWard([[0, 0, 0], [50, 0, 50]], { x: p[0], y: p[1], z: p[2] }));
  out.pick = Array.from({ length: 64 }, (_, i) => G.floraPick(Math.imul(i + 1, 0x9e3779b1) >>> 0)).map(([a, r]) => a * 100 + r).join(',');
  out.bearings = [0, 0.1, 0.2, 0.3, 0.5, 0.75, 1.2, 1.6, 3].map((h) => f64s(G.clearanceBearings(h).flat()));
  out.heights = [0, 0.06, 0.1, 0.5, 1.37, 3].map((h) => f64s(G.clearanceHeights(h)));
  const fp = F.colliderFireProbe(collider), gp = G.colliderFloraProbe(collider);
  const probes = [];
  for (let x = -8; x < 40; x += 3.7) for (let z = -6; z < 28; z += 4.3) for (const y of [0, 1.2, 7]) {
    const p = [x, y, z];
    const a = fp.floor(p), b = gp.floor(p);
    probes.push(a ? a.y : -99, a ? a.ny : -99, b ? b.y : -99, fp.room(p) ? 1 : 0, gp.room(p, 0.3, 1) ? 1 : 0, gp.room(p, 1.2, 2.5) ? 1 : 0, gp.room(p, 0.05, 0.1) ? 1 : 0);
  }
  out.probes = f64s(probes);
  out.sd = sdPart(small());
  return out;
}
