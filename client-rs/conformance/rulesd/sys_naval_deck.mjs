// navalDeck.js against crates/dfo-rulesd systems::naval::deck: little hulls made of their faces (the suites' own
// sloop, flights, a plank's underside, a wall cut two ways, a door, a hatch's cover, thwarts, a rowboat), each baked
// ("bake": the grid it answers) and then asked every question at points spread over her and past her edges.
import { buildDeck, intoDeck, outOfDeck, mainLevel, DECK_FLAT } from '../../../src/systems/naval/navalDeck.js';
import { boxColliderTriangles } from '../../../src/world/prefabColliders.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const quads = (list) => {
  const positions = [], indices = [];
  for (const q of list) { const b = positions.length / 3; for (const p of q) positions.push(...p); indices.push(b, b + 1, b + 2, b, b + 2, b + 3); }
  return { positions, indices };
};
const box = (x0, y0, z0, x1, y1, z1) => boxColliderTriangles({ m_Center: { x: (x0 + x1) / 2, y: (y0 + y1) / 2, z: (z0 + z1) / 2 }, m_Size: { x: x1 - x0, y: y1 - y0, z: z1 - z0 } });
const wall = (x0, z0, x1, z1, y0, y1) => quads([[[x0, y0, z0], [x1, y0, z1], [x1, y1, z1], [x0, y1, z0]]]);
const flatQ = (x0, x1, z0, z1, y) => [[x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0]];

const SLOOP = [
  quads([
    [[-3, 2, -8], [3, 2, -8], [3, 2, 8], [-3, 2, 8]],
    [[3, 2, -8], [4, 3, -8], [4, 3, 8], [3, 2, 8]], [[-3, 2, 8], [-4, 3, 8], [-4, 3, -8], [-3, 2, -8]],
    [[4, 3, -8], [4.3, 3, -8], [4.3, 3, 8], [4, 3, 8]], [[-4.3, 3, -8], [-4, 3, -8], [-4, 3, 8], [-4.3, 3, 8]],
    [[-3, 2.3, 4], [3, 2.3, 4], [3, 2.3, 4.5], [-3, 2.3, 4.5]], [[-3, 2.6, 4.5], [3, 2.6, 4.5], [3, 2.6, 5], [-3, 2.6, 5]],
    [[-3, 2.9, 5], [3, 2.9, 5], [3, 2.9, 8], [-3, 2.9, 8]],
  ]),
  wall(-3, 4, 3, 4, 2, 2.3), wall(-3, 4.5, 3, 4.5, 2.3, 2.6), wall(-3, 5, 3, 5, 2.6, 2.9),
  wall(-2, -8, -2, -5, 2, 4.2), wall(2, -8, 2, -5, 2, 4.2), wall(-2, -5, 2, -5, 2, 4.2),
  box(-1, 3.2, -3.2, 1, 3.4, -2.8), box(1, 2, -1, 2, 3, 0), box(-0.2, 2, 1.8, 0.2, 12, 2.2),
];

function stairDeck(dogleg) {
  const P = [], I = [];
  const quad = (a, b, c, d) => { const n = P.length / 3; P.push(...a, ...b, ...c, ...d); I.push(n, n + 1, n + 2, n, n + 2, n + 3); };
  const flat = (x0, x1, z0, z1, y) => quad([x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0]);
  const wallX = (x, z0, z1, y0 = 0, y1 = 4) => quad([x, y0, z0], [x, y1, z0], [x, y1, z1], [x, y0, z1]);
  const wallZ = (z, x0, x1, y0 = 0, y1 = 4) => quad([x0, y0, z], [x0, y1, z], [x1, y1, z], [x1, y0, z]);
  flat(-6, 8, -6, 8, 0);
  flat(3, 6, -1, 6, 2.0);
  if (dogleg) {
    for (let k = 0; k < 4; k++) flat(-0.1, 0.6, k * 0.5, k * 0.5 + 0.5, 0.25 * (k + 1));
    wallX(-0.1, 0, 3.1); wallX(0.6, 0, 1.95);
    flat(-0.1, 1.0, 2, 3, 1.0);
    wallZ(3.1, -0.1, 3.0);
    for (let i = 0; i < 4; i++) flat(1 + i * 0.5, 1.5 + i * 0.5, 2.4, 3.1, 1.0 + 0.25 * (i + 1));
    wallZ(2.4, 1.05, 3.0);
  } else {
    for (let i = 0; i < 8; i++) flat(-1 + i * 0.5, -0.5 + i * 0.5, 2.4, 3.1, 0.25 * (i + 1));
    wallZ(2.4, -1, 3.0); wallZ(3.1, -1, 3.0);
  }
  return [{ positions: P, indices: I }];
}

function plankDeck(top) {
  const P = [], I = [];
  const tri = (a, b, c) => { const n = P.length / 3; P.push(...a, ...b, ...c); I.push(n, n + 1, n + 2); };
  const flat = (x0, x1, z0, z1, y) => { tri([x0, y, z0], [x0, y, z1], [x1, y, z1]); tri([x0, y, z0], [x1, y, z1], [x1, y, z0]); };
  flat(-6, 0, -3, 3, 0);
  flat(0, 3, -3, 3, 0.8);
  tri([0, 0, -3], [0, 0.8, -3], [0, 0.8, 3]); tri([0, 0, -3], [0, 0.8, 3], [0, 0, 3]);
  tri([-0.1, 0.4, -3], [0.1, 0.4, 3], [-0.1, 0.4, 3]); tri([-0.1, 0.4, -3], [0.1, 0.4, -3], [0.1, 0.4, 3]);
  if (top) { const n0 = P.length / 3; P.push(-0.1, 0.4, -3, -0.1, 0.4, 3, 0.1, 0.4, 3, 0.1, 0.4, -3); I.push(n0, n0 + 1, n0 + 2, n0, n0 + 2, n0 + 3); }
  return [{ positions: P, indices: I }];
}

function shelfDeck(from) {
  const P = [], I = [];
  const quad = (a, b, c, d) => { const n = P.length / 3; P.push(...a, ...b, ...c, ...d); I.push(n, n + 1, n + 2, n, n + 2, n + 3); };
  quad([-4, 0, -4], [-4, 0, 4], [4, 0, 4], [4, 0, -4]);
  quad([-1, 1.5, -0.3], [-1, 1.5, 0.7], [1, 1.5, 0.7], [1, 1.5, -0.3]);
  const A = [0, 0, 0.2], B = [4, 0, 0.2], C = [4, 2.6, 0.2], E = [2, 1.5, 0.2], D = [0, 0.2, 0.2];
  const ring = from === 'A' ? [A, B, C, E, D] : [E, D, A, B, C];
  const n = P.length / 3;
  for (const p of ring) P.push(...p);
  for (let q = 1; q + 1 < ring.length; q++) I.push(n, n + q, n + q + 1);
  return [{ positions: P, indices: I }];
}

/** A cabin ship: a main deck at 1, a poop at 3.2 over a cabin (its door a leaf that opens), a hatch's cover (opens)
 *  over a hatchway, a hold at -1.5 under the deck, a stair up to the poop. */
function cabinShip() {
  const deck = quads([
    flatQ(-3, 3, -6, -1, 1), flatQ(-3, 3, 1, 8, 1), flatQ(-3, -1, -1, 1, 1), flatQ(1, 3, -1, 1, 1),   // a hatchway x -1..1, z -1..1
    flatQ(-3, 3, -9, -6, 3.2),   // the poop
    flatQ(-3, 3, -9, -6, 1),     // the cabin's floor under it
    flatQ(-3, 3, -1, 3, -1.5),   // the hold
  ]);
  const hatch = { ...quads([flatQ(-1, 1, -1, 1, 1.05)]), moves: true };
  const door = { ...wall(0.5, -6, 1.5, -6, 1, 3), moves: true };
  const parts = [
    deck, hatch, door,
    wall(-3, -6, 0.5, -6, 1, 3.2), wall(1.5, -6, 3, -6, 1, 3.2),   // the cabin's front, a doorway at x 0.5..1.5
    wall(-3, -9, -3, 8, 1, 4), wall(3, -9, 3, 8, 1, 4), wall(-3, -9, 3, -9, 1, 4), wall(-3, 8, 3, 8, 1, 4),   // her sides
    quads([flatQ(-2.9, -2.2, -5.5, -5.0, 1.35), flatQ(-2.9, -2.2, -5.0, -4.5, 1.7), flatQ(-2.9, -2.2, -4.5, -4.0, 2.05)]),
  ];
  return parts;
}

/** A rowboat: 1.5 m wide, two thwarts 0.65 m over her floor. */
function rowboat() {
  return [quads([flatQ(-0.75, 0.75, -2, 2, 0), flatQ(-0.75, 0.75, -0.6, -0.3, 0.65), flatQ(-0.75, 0.75, 0.8, 1.1, 0.65)]),
    wall(-0.75, -2, -0.75, 2, 0, 0.9), wall(0.75, -2, 0.75, 2, 0, 0.9), wall(-0.75, -2, 0.75, -2, 0, 0.9), wall(-0.75, 2, 0.75, 2, 0, 0.9),
    box(-0.75, 0.6, -0.6, 0.75, 0.65, -0.3)];
}

/** A wide boat with thwarts and nothing walling her sides (benches the inset must not take). */
function thwartBoat() {
  return [quads([flatQ(-2, 2, -5, 5, 0), flatQ(-2, 2, -1, -0.5, 0.65), flatQ(-2, 2, 2, 2.5, 0.7)])];
}

const DECKS = [
  ['sloop', SLOOP, { minX: -5, maxX: 5, minZ: -9, maxZ: 9 }, undefined],
  ['stair', stairDeck(false), { minX: -6, maxX: 8, minZ: -6, maxZ: 8 }, undefined],
  ['dogleg', stairDeck(true), { minX: -6, maxX: 8, minZ: -6, maxZ: 8 }, undefined],
  ['plank', plankDeck(false), { minX: -6, maxX: 3, minZ: -3, maxZ: 3 }, { inset: 0 }],
  ['tread', plankDeck(true), { minX: -6, maxX: 3, minZ: -3, maxZ: 3 }, { inset: 0 }],
  ['shelfA', shelfDeck('A'), { minX: -4, maxX: 4, minZ: -4, maxZ: 4 }, undefined],
  ['shelfE', shelfDeck('E'), { minX: -4, maxX: 4, minZ: -4, maxZ: 4 }, undefined],
  ['cabin', cabinShip(), { minX: -4, maxX: 4, minZ: -10, maxZ: 9 }, undefined],
  ['cabin2', cabinShip(), { minX: -4, maxX: 4, minZ: -10, maxZ: 9 }, { inset: 2, cell: 0.4 }],
  ['rowboat', rowboat(), { minX: -1.75, maxX: 1.75, minZ: -3, maxZ: 3 }, undefined],
  ['thwart', thwartBoat(), { minX: -3, maxX: 3, minZ: -6, maxZ: 6 }, undefined],
  ['nothing', [quads([[[0, 0, 0], [0, 1, 0], [0, 1, 1], [0, 0, 1]]])], { minX: -2, maxX: 2, minZ: -2, maxZ: 2 }, undefined],
];

const arr = (a) => (a ? Array.from(a) : null);
const bakeOf = (d) => ({
  nx: d.nx, nz: d.nz, count: d.count, y: arr(d.y), main: mainLevel(d),
  more: d.more ? { at: arr(d.more.at), y: arr(d.more.y), piece: arr(d.more.piece) } : null,
  floors: d.floors ? { at: arr(d.floors.at), y: arr(d.floors.y) } : null,
  flights: arr(d.flights),
  ajar: d.ajar ? { at: arr(d.ajar.at), y: arr(d.ajar.y) } : null,
});
const pt = (p) => (p ? Array.from(p) : null);

const c = rulesdCases();
c.add('flat', [], DECK_FLAT);
const rng = mulberry32(77);
for (let n = 0; n < 12; n++) {
  const m = Array.from({ length: 16 }, () => rng() * 4 - 2);
  m[3] = m[7] = m[11] = 0; m[15] = 1;
  const p = [rng() * 20 - 10, rng() * 5, rng() * 20 - 10];
  c.add('into', [m, p], Array.from(intoDeck(m, p)));
  c.add('out', [m, p], Array.from(outOfDeck(m, p)));
}
c.add('into', [[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 1], [4, 5, 6]], Array.from(intoDeck([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 1], [4, 5, 6])));

let c2 = c;
for (const [di, [name, meshes, ext, opts]] of DECKS.entries()) {
  if (di === 6) { console.log(`sys_naval_deck: ${c2.write('sys_naval_deck.json')} cases`); c2 = rulesdCases(); }
  const c = c2;
  const d = buildDeck(meshes, ext, opts);
  c.add('bake', [name, meshes.map((q) => ({ positions: q.positions, indices: q.indices, moves: !!q.moves })), ext, opts ?? null], bakeOf(d));
  const main = mainLevel(d);
  const levels = [main, main - 1, main + 2, main + 0.3, -1.5, 3.2, NaN];
  const r = mulberry32(name.length * 131 + 7);
  const px = () => ext.minX - 1.2 + r() * (ext.maxX - ext.minX + 2.4);
  const pz = () => ext.minZ - 1.2 + r() * (ext.maxZ - ext.minZ + 2.4);
  for (let q = 0; q < 70; q++) {
    const x = q === 0 ? NaN : px(), z = pz(), h = levels[q % levels.length] + (r() - 0.5) * 0.6;
    const piece = [undefined, 0, 1, 2, -1][q % 5];
    c.add('walkable', [x, z], d.walkable(x, z));
    c.add('heightAt', [x, z, '#undef', '#undef'], d.heightAt(x, z));
    c.add('heightAt', [x, z, h, piece ?? '#undef'], d.heightAt(x, z, h, piece));
    c.add('pieceAt', [x, z, h, '#undef'], d.pieceAt(x, z, h));
    c.add('pieceAt', [x, z, h, 0.5], d.pieceAt(x, z, h, 0.5));
    c.add('ajarAt', [x, z, h], d.ajarAt(x, z, h));
    c.add('keep', [x, z, h, piece ?? 0], pt(d.keep(x, z, h, piece ?? 0)));
    c.add('under', [x, z, h, (q % 3) * 0.4], d.under(x, z, h, (q % 3) * 0.4));
    c.add('nearest', [x, z, '#undef'], pt(d.nearest(x, z)));
    c.add('nearest', [x, z, levels[q % levels.length]], pt(d.nearest(x, z, levels[q % levels.length])));
    c.add('clamp', [x, z, piece ?? 0, q % 2 ? main : '#undef'], pt(d.clamp(x, z, [0, 0, 0], piece ?? 0, q % 2 ? main : undefined)));
    c.add('land', [x, z, h], pt(d.land(x, z, h)));
    c.add('rail', [q % 2 ? 1 : -1, z, q % 3 ? main : '#undef'], pt(d.rail(q % 2 ? 1 : -1, z, [0, 0, 0], q % 3 ? main : undefined)));
  }
  c.add('rail', [1, NaN, '#undef'], pt(d.rail(1, NaN)));
  for (const n of [1, 2, 5, 8, 24, 2.5, 0, NaN, 400]) {
    c.add('spots', [n, '#undef'], d.spots(n).map(pt));
    for (const l of [main, main + 2, NaN]) c.add('spots', [n, l], d.spots(n, l).map(pt));
  }
  for (let q = 0; q < 25; q++) {
    const a = [px(), pz()], b = [px(), pz()];
    c.add('path', [a, b], d.path(a, b)?.map(pt) ?? null);
  }
}
console.log(`sys_naval_deck: ${c2.write('sys_naval_deck2.json')} cases`);
