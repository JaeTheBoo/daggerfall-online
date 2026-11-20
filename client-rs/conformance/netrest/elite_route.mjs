// THE ROUTE of the Elite Breach's halls held to the JS: client-rs/crates/dfo-netrest/tests/elite_route.rs reads
// fixtures/netrest/elite_route.json. Run: node client-rs/conformance/netrest/elite_route.mjs
import { netCases } from './cases.mjs';
import * as R from '../../../src/net/eliteGates/egRoute.js';
import { egHallOf } from '../../../src/net/eliteGates/egLaw.js';

const { add, write } = netCases();
let s0 = 0x7a11;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const plain = (v) => JSON.parse(JSON.stringify(v ?? null));

add('tables', [], plain({ kinds: R.EG_ROUTE_KINDS, roads: R.EG_ROUTE_ROADS, w: R.EG_ROUTE_Y_WEIGHT, u: R.EG_ROUTE_UNDER_X, bound: R.EG_ROUTE_BOUND, half: R.EG_LINE_HALF_X }));

// law 9 halls the generator lays (their route, x0 and fork only), law 8 halls (their line), and odd specs
const specs = [];
for (const [seed, h] of [[12345, 3], [7, 1], [99, 11], [0xdeadbeef, 19], [42, 7]]) {
  const s = egHallOf(seed, h, 0, 9);
  specs.push({ route: plain(s.route), x0: s.x0, len: s.len });
}
for (const [seed, h] of [[12345, 4], [5, 9]]) {
  const s = egHallOf(seed, h, 0, 8);
  specs.push({ x0: s.x0, len: s.len, fork: plain(s.fork) });
}
// a hand route: a side way that ends, a fork road, a drop, a climb with no plan, a link with no len, a road the main
// lacks (the cheapest path), and a node no way joins
specs.push({
  x0: 3,
  route: {
    nodes: [[0, 0, 0], [0, 0, 10], [5, 0, 15], [0, 4, 20], [0, 4, 30], [-5, 0, 15], [9, 9, 9], [3, 0, 12]],
    links: [
      { a: 0, b: 1, kind: 'walk', road: 0, len: 10 },
      { a: 1, b: 2, kind: 'stair', road: 0 },
      { a: 2, b: 3, kind: 'climb', road: 0, len: 6 },
      { a: 3, b: 4, kind: 'walk' },
      { a: 1, b: 5, kind: 'walk', road: 1 },
      { a: 5, b: 3, kind: 'drop', road: 1 },
      { a: 1, b: 7, kind: 'walk', road: 2 },
      { a: 4, b: 4, kind: 'walk', road: 7 },
    ],
    main: [0, 1, 2, 3, 4],
  },
});
specs.push({ x0: 0, route: { nodes: [[0, 0, 0], [0, 0, 10], [0, 0, 20]], links: [{ a: 0, b: 1 }, { a: 2, b: 1, kind: 'drop', road: 0 }], main: [0, 1, 2] } });
specs.push({ x0: 0, route: { nodes: [[0, 0, 0], [0, 5, 0]], links: [{ a: 0, b: 1, kind: 'climb' }], main: [0, 1] } });
specs.push({ x0: 1, len: 50, route: { nodes: [[0, 0, 0]], links: [], main: [0] } }); // not readable: its line
specs.push({ x0: 1, len: -5 });
specs.push({ x0: 1, len: 'x', fork: { z: 3, lowX: -10, x: 10 } });
specs.push({});
specs.push(null);
specs.push([1, 2]);

// each spec is said once ('spec', its number) and every reader's case names it by number
specs.forEach((spec, si) => {
  add('spec', [si, spec], si);
  const r = R.egRouteOf(spec);
  add('of', [si], plain({ paths: r.paths, ways: r.ways, len: r.len, line: r.line }));
  for (const road of [0, 1, 2]) add('len', [si, road], R.egRouteLen(spec, road));
  const L = Math.max(10, r.len[0]);
  const pts = [];
  for (let i = 0; i < 60; i++) {
    const n = r.nodes[Math.floor(rnd() * r.nodes.length)];
    pts.push(i % 4 === 0 ? [rr(-160, 160), rr(-20, 40), rr(-20, 180)] : [n[0] + rr(-6, 6), i % 5 === 1 ? NaN : n[1] + rr(-8, 8), n[2] + rr(-6, 6)]);
  }
  pts.push([0, undefined, 0], [NaN, 0, 0]);
  for (const p of pts) {
    const q = p.map((v) => (v === undefined ? null : v));
    add('along', [si, q, 0], R.egRouteAlongAt(spec, p[0], p[1], p[2], 0));
    add('along', [si, q, 1], R.egRouteAlongAt(spec, p[0], p[1], p[2], 1));
    add('near', [si, q], plain(R.egRouteNear(spec, p)));
    add('road', [si, q], R.egRouteRoadAt(spec, p[0], p[1], p[2]));
    add('ahead', [si, q, 2.5, -1.5], [...R.egRouteAhead(spec, p, 2.5, -1.5)]);
    if (spec) add('inhall', [si, p[0], p[2], si % 2 ? 0 : 40], R.egRouteInHall(spec, p[0], p[2], si % 2 ? 0 : 40));
  }
  for (const s of [-5, 0, L / 3, L / 2, L, L + 7]) for (const road of [0, 1]) {
    let a;
    try {
      a = [...R.egRouteAt(spec, s, road)];
    } catch {
      a = null;
    }
    add('at', [si, s, road], a);
  }
});
console.log(`netrest elite_route: ${write('elite_route.json')} cases`);
