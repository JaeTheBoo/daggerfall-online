// THE HALL'S CLAMP AND ITS ROOMS held to the JS: client-rs/crates/dfo-netrest/tests/elite_hall.rs reads
// fixtures/netrest/elite_hall.json. Run: node client-rs/conformance/netrest/elite_hall.mjs
import { netCases } from './cases.mjs';
import * as H from '../../../src/world/eliteGates/egHall.js';
import { egRoomsOf, egClimbZones } from '../../../src/world/eliteGates/egRoomModel.js';
import { egHallOf } from '../../../src/net/eliteGates/egLaw.js';
import { realmToDungeon } from '../../../src/net/superDungeon/sdBrain.js';

let s0 = 0x4a11;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const clone = (v) => structuredClone(v);

const specs = [];
for (const [seed, h, law] of [[12345, 3, 9], [7, 1, 9], [5, 9, 9], [320, 4, 9], [11, 13, 9], [42, 7, 9], [42, 7, 7], [5, 9, 7], [0xdeadbeef, 19, 10], [42, 7, 10], [7, 1, 10]]) specs.push(egHallOf(seed, h, 0, law));
// a shaft cave, an open cave, alcoves at a passage's walls; a hero shaft; a law 10 court with an alcove at its rim
{
  const s = clone(specs[5]);
  s.caves[0].shaft = 1; s.caves[0].zB = s.caves[0].z0 + 10; s.caves[0].yB = s.caves[0].y - 6;
  if (s.caves[1]) s.caves[1].open = 1;
  const q = s.caves[0];
  s.alcoves = [...(s.alcoves ?? []), { x: q.x + q.halfW + 1, z: (q.z0 + q.z1) / 2, y: q.y }, { x: q.x - q.halfW - 1, z: q.z0 + 3, y: q.y, side: -1 }];
  specs.push(s);
}
{
  const s = clone(specs[6]);
  s.heroes[0].cls = 'shaft';
  s.law = 10;
  s.deco = [{ t: 'wall', kit: 'stacks', x: 10, z: 20, r: 8, h: 6, y: 1 }, { t: 'wall', kit: 'x', x: 40, z: 80, r: 5, h: 4 }, { t: 'wall', x: 0, z: 0, r: 5, h: 4 }];
  s.alcoves = [...(s.alcoves ?? []), { x: 18, z: 20, y: 1 }, { x: 40, z: 85.5, y: 0.3 }];
  specs.push(s);
}
{
  const s = clone(specs[0]);
  s.climbs = [...(s.climbs ?? []), { x0: 1, z0: 2, x1: 1, z1: 2, y0: 0, y1: 4, d: 0.6, face: [0, -1], ledges: [] }, { x0: 5, z0: 9, x1: 8, z1: 5, y0: -2, y1: 6, d: 1, face: [0.8, 0.6], ledges: [2, 4] }];
  s.x0 = -0;
  specs.push(s);
}

const zoneOut = (spec, q) => {
  const o = { ...q };
  if (q.c) o.c = spec.climbs.indexOf(q.c);
  if (q.h) o.h = spec.heroes.indexOf(q.h);
  if (q.box) delete o.box, (o.bx = q.box);
  return o;
};
const groups = [[0, 1, 2, 3], [4, 5, 6, 7, 8], [9, 10, 11, 12, 13]];
for (const [gi, group] of groups.entries()) {
const { add, write } = netCases();
for (const si of group) {
  const spec = specs[si];
  add('spec', [si, spec], si);
  const zones = H.egFragZones(spec);
  add('zones', [si], zones.map((q) => zoneOut(spec, q)));
  add('climbZones', [si], egClimbZones(spec).map((q) => zoneOut(spec, q)));
  add('rooms', [si], egRoomsOf(spec).map(({ q, walls }) => ({ q: spec.heroes.indexOf(q), walls: walls.map((w) => [w.a, w.b, w.y0, w.y1, w.k]) })));
  add('niches', [si], H.egNicheBoxes(spec).map((n) => ({ ...n, a: spec.alcoves.indexOf(n.a) })));
  for (const a of spec.alcoves ?? []) add('door', [si, a], H.egHeroDoor(spec, a));
  add('centre', [si], H.egHallCentre(spec));
  for (const b of spec.bands ?? []) add('bands', [si, b], [H.egTubeBand(b), H.egWallBand(spec, b)]);
  for (const d of spec.discs ?? []) add('isle', [si, d], H.egIsleDisc(spec, d));
  // probe points: random over the zones' reach, and on and about every hero floor's corners
  const P = [];
  for (const q of zones) {
    const [x0, x1, z0, z1] =
      q.t === 'hero' ? [q.box[0], q.box[3], q.box[2], q.box[5]] : q.t === 'climb' ? [q.x0, q.x1, q.z0, q.z1] : q.t === 'passage' ? [q.x - q.halfW, q.x + q.halfW, q.z0, q.z1] : [q.x - q.r, q.x + q.r, q.z - q.r, q.z + q.r];
    for (let k = 0; k < 6; k++) P.push([rr(x0 - 3, x1 + 3), rr(q.y - 4, q.ceil + 4), rr(z0 - 3, z1 + 3)]);
    if (q.t === 'hero')
      for (const f of q.h.floors) {
        const cx = f.poly.reduce((s, p) => s + p[0], 0) / f.poly.length, cz = f.poly.reduce((s, p) => s + p[1], 0) / f.poly.length;
        for (const p of f.poly) for (const t of [-0.3, 0.2]) P.push([p[0] + (cx - p[0]) * t * 0.1, f.y + rr(-0.2, 0.4), p[1] + (cz - p[1]) * t * 0.1]);
        for (let e = 0; e < f.poly.length; e++) {
          const a = f.poly[e], b = f.poly[(e + 1) % f.poly.length];
          for (const t of [0.5]) P.push([a[0] + (b[0] - a[0]) * t + (cx - a[0]) * 0.02, f.y, a[1] + (b[1] - a[1]) * t + (cz - a[1]) * 0.02]);
        }
      }
  }
  P.push([NaN, 0, 0], [0, NaN, 0], [Infinity, 0, 0]);
  for (const [x, y, z] of P) {
    const q = H.egFragZoneAt(zones, x, y, z);
    add('at', [si, x, y, z], zones.indexOf(q));
    for (const [qi, z2] of zones.entries()) {
      const d = Math.hypot(x - (z2.x ?? z2.box?.[0] ?? z2.x0), z - (z2.z ?? z2.z0 ?? z2.box?.[2]));
      if (q !== z2 && !(d < 12)) continue;
      for (const r of q === z2 ? [0.4, 0.75] : [0.4]) add('keep', [si, qi, x, z, r, y], H.egFragKeep(z2, x, z, r, spec, y));
      if (z2.t !== 'hero') add('keep', [si, qi, x, z, 0.4, '#nan'], H.egFragKeep(z2, x, z, 0.4, spec));
    }
    for (const h of spec.heroes ?? []) {
      if (!(x >= h.box[0] - 2 && x <= h.box[3] + 2 && z >= h.box[2] - 2 && z <= h.box[5] + 2)) continue;
      add('floorAt', [si, spec.heroes.indexOf(h), x, y, z], H.egHeroFloorAt(h, x, y, z));
      add('ceilAt', [si, spec.heroes.indexOf(h), x, z, y], H.egHeroCeilAt(h, x, z, y));
    }
    const pos = realmToDungeon(spec.x0 + x, y, z);
    const A = H.egFragArena(spec, pos);
    add('arena', [si, pos], A && { centre: A.centre, radius: A.radius, ceilAbove: A.ceilAbove, zone: zones.findIndex((q) => JSON.stringify(zoneOut(spec, q)) === JSON.stringify(zoneOut(spec, A.zone))),
      clamp: [[0, 0, 0], [0.3, 0.1, -0.2], [1.5, 0, 1.5], [-4, 0.5, 2]].map(([a, b, c]) => A.clamp([pos[0] + a, pos[1] + b, pos[2] + c], 0.5)) });
    add('ledge', [si, pos], H.egShaftLedgeAt(spec, pos));
    add('from', [si, pos], H.egFromDungeon(spec, pos));
  }
}
if (gi === 0) add('consts', [], [H.EG_CLAMP_SLACK_M, H.EG_HERO_GROUND_HAND_M, H.EG_HERO_DOOR_LOOK_M, H.EG_HERO_DOOR_UNDER_M, H.EG_SHAFT_LEDGE_M, H.EG_SHAFT_WAY]);
write(`elite_hall_${gi + 1}.json`);
}
