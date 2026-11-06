// @ts-check
// SHIPYARDS (2026-10-11): WHAT A PORT TOWN'S SHIPYARD IS MADE OF - the port's own geometry in the shipyard's own frame
// (y up from its ground, its FRONT - its gate's side, the street's - along +z, its BACK - the sea's, where its slipway
// runs out - along -z, x across), worn in the port's own art (world/portArt.js, PORT_ARCHIVE) through the yards' face kit
// (world/merchantYards/merchantYardModels.js). Every face is wound outward and the collider is the same triangles; the hull on the
// stocks is open framing, so its planking is laid both ways (a strake is seen from inside the frames too).
//
// THE YARD (world/portSites.js PORT_FOOT.shipyard, 22 m by 16): a post-and-rail fence on its sides and its front, a
// GATE ARCH in the front with the shipmaster's SHIPS board hung from its beam over a walker's head, and along its back a
// low sea wall either side of the slipway's end; its floor sawdust and shavings over sandy earth.
//  - THE SLIPWAY, on the yard's left, running out to the sea: two ground ways under a HULL ON THE STOCKS - a galleon in
//    frame: her keel on keel blocks, her stem curving up at her bow (to the town) and her sternpost raked at her stern
//    (to the sea, where she will go down the ways), her ribs at every station, her lower strakes planked and caulked,
//    her sheer clamp along the frames' heads, shores propping her either side, and on her right a scaffold - posts, a
//    plank walk, a rail and a ladder - where a shipwright works.
//  - THE SHIPMASTER'S OFFICE, front right: plank walls, a shingled gable, its door and window to the yard, two windows
//    to the street, a porch over its door where the shipmaster stands, a lantern on its bracket, a ship's bell on a
//    post, a bench and barrels.
//  - THE CREW HALL, back right: an open-sided shed against the yard's right fence, its roof sloping to the yard - a long
//    table with a bench either side, the crewmaster behind it, the hall's notice board of bills on its back wall and its
//    CREW board hung from its eaves; sailors looking for a berth loiter at its open side.
//  - THE TIMBER YARD, left: logs stacked on bearers, sawn planks, a steam box on trestles with its firebox and stack,
//    pitch barrels and a tar pot on its hearth, rope coils, an anchor leant on the fence; and at the back, by the
//    slipway's end, SHEERLEGS - two spars over the water's edge, a block and its tackle hanging - and a capstan.
// The people are the host's (scenes/portHost.js: `SHIPYARD.points`). AUDIT SHIPYARDS (L5-1, L5-3, L5-6): no prop runs
// through another - the shores stand clear of the steam box and the scaffold's posts, the capstan's bars of the sea
// wall and the posts, the shipwright's box of the firebox - and the office's gables stop under its roof (they were in
// its top's plane, a z-fight); the steam box, the firebox, the scaffold, the capstan and the office lantern are layout
// data (`SHIPYARD`), drawn and read (the host's lantern light) from one place.
//
// Pure: no renderer, no GL, no clock. Not a DFU member. Ledger A (SHIPYARDS).
import { YARD_MESH_KIT, YARD_SINK, YARD_TILE_M, SIGN_BOARD } from './merchantYards/merchantYardModels.js';
import { PORT_ARCHIVE, PORT_REC, BUNTING_FLAGS } from './portArt.js';
import { PORT_FOOT } from './portSites.js';

const { faces, hexa, box, post, fenceRun, floor, drum, signboard, assemble, uvOf } = YARD_MESH_KIT; // the yards' face kit

const F = PORT_FOOT.shipyard;
/** The shipyard's layout, metres in its frame. */
export const SHIPYARD = Object.freeze({
  fence: Object.freeze({
    x0: -F.hx + 0.2,
    x1: F.hx - 0.2,
    z0: -F.hz + 0.2,
    z1: F.hz - 0.2,
    h: 1.3,
    rails: Object.freeze([0.5, 1.05]),
  }),
  gate: Object.freeze({ x0: -1.0, x1: 3.4, postH: 4.3, beamY: 3.95 }),
  /** the hull on the stocks: her centreline, her stern (to the sea) and her bow (to the town), her half-beam, her keel's
   *  top and her sheer's height amidships */
  hull: Object.freeze({
    x: -5.2,
    zStern: -6.9,
    zBow: 4.7,
    half: 2.05,
    keel: 0.95,
    keelH: 0.32,
    sheer: 3.55,
    mid: -1.3,
  }),
  office: Object.freeze({ x0: 3.7, x1: 10.5, z0: 1.7, z1: 7.3, wallH: 2.9, ridge: 4.5, porchX: 2.5 }),
  hall: Object.freeze({ x0: 3.5, x1: 10.5, z0: -7.4, z1: 0.3, backH: 3.3, frontH: 2.7 }),
  /** the sea wall along the back, either side of the slipway's end (x), and its height */
  seaWall: Object.freeze({ gap0: -8.0, gap1: -2.4, h: 0.9 }),
  /** the timber yard's steam box (on its trestles) and its firebox, [x0, y0, z0, x1, y1, z1]: solid - no shore runs through
   *  the one, no shipwright stands in the other */
  steamBox: Object.freeze([-F.hx + 2.85, 0.9, -1.4, -F.hx + 3.85, 1.5, 2.2]),
  firebox: Object.freeze([-F.hx + 2.9, 0, 2.3, -F.hx + 3.8, 0.8, 3.1]),
  /** the scaffold on the hull's right: its distance out from her beam, the z of its posts (a pair at each) */
  scaffold: Object.freeze({ out: 1.05, posts: Object.freeze([-6.0, -3.0, 0.0, 3.0]) }),
  /** the capstan by the slipway's end: its spot, its bars' reach from its axis and their height - clear of the sea wall
   *  and the scaffold's posts whichever way a bar points */
  capstan: Object.freeze({ x: -0.4, z: -6.25, bar: 1.1, y: 0.8 }),
  /** the office lantern's light, beside the door on its bracket - at its glass's middle */
  lantern: Object.freeze([3.25, 1.9, 5.33]),
  /** the yard's work along its front fence and in its corners, [x0, y0, z0, x1, y1, z1] each: the shipwrights' bench and
   *  the rack of tools on the fence behind it, the grindstone in its frame, the two horses with a frame timber on them
   *  being dressed, the spare spars on their trestles between the office and the hall, the caulker's box, the hawser's
   *  coil and the pitch bucket by the capstan - clear of every other prop, the ways and the people */
  bench: Object.freeze([-8.3, 0, 6.72, -6.3, 0.86, 7.36]),
  rack: Object.freeze([-8.3, 0.95, 7.56, -6.3, 1.75, 7.64]),
  grindstone: Object.freeze([-5.55, 0, 6.6, -4.65, 1.05, 7.2]),
  horses: Object.freeze([-4.15, 0, 6.15, -1.75, 0.98, 7.3]),
  spars: Object.freeze([4.25, 0, 0.55, 8.15, 1.0, 1.45]),
  caulker: Object.freeze([-1.42, 0, -4.6, -0.6, 0.62, -3.35]),
  hawser: Object.freeze([1.15, 0, -7.3, 3.0, 1.5, -6.2]),
  /** the pennant's staff out of the office's ridge by its right gable: its foot (x, z) and its head (y) */
  pennant: Object.freeze([10.15, 4.5, 6.9]),
  /** who stands where - [x, z] (and y, standing on the scaffold): the shipmaster on his porch, the crewmaster behind
   *  the hall's table, the sailors at its open side, the shipwrights at the hull and the steam box's fire */
  points: Object.freeze({
    keeper: Object.freeze([3.05, 4.4]),
    crewmaster: Object.freeze([9.2, -3.6]),
    recruits: Object.freeze([Object.freeze([5.3, -1.4]), Object.freeze([4.5, -4.6]), Object.freeze([5.7, -6.4])]),
    workers: Object.freeze([Object.freeze([-2.2, 1.6, 2.25]), Object.freeze([-8.3, 3.55, 0])]), // the second at the firebox's front, clear of it
  }),
});

const R = PORT_REC;
/** @param {number[]} a @param {number[]} b */
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
/** @param {number[]} a @param {number[]} b */
const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
/** @param {number[]} a @param {number} k */
const scale = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
/** @param {number[]} a @param {number[]} b */
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** @param {number[]} a */
const unit = (a) => {
  const l = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};

/**
 * A BEAM from `a` to `b` (any slant): `w` across and `h` deep, its long faces dressed in `rec`, both its ends capped.
 * Exported for the lighthouse's spars (the face kit's own hexahedron, laid along the beam).
 * @param {any} f @param {number} rec @param {number[]} a @param {number[]} b @param {number} w @param {number} [h]
 */
export function beam(f, rec, a, b, w, h = w) {
  const u = unit(sub(b, a));
  const ref = Math.abs(u[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
  const s = scale(unit(cross(u, ref)), w / 2),
    t = scale(unit(cross(s, u)), h / 2);
  const c = (p, i, j) => add(add(p, scale(s, i)), scale(t, j));
  hexa(
    f,
    rec,
    [c(a, -1, -1), c(a, 1, -1), c(a, 1, 1), c(a, -1, 1), c(b, -1, -1), c(b, 1, -1), c(b, 1, 1), c(b, -1, 1)],
    { under: true },
  );
}
/** A LOG lying along z from z0 to z1 at (x, y) of its axis, radius `r`, its bark `rec` and its cut ends `end`.
 *  @param {any} f @param {number} rec @param {number} x @param {number} y @param {number} z0 @param {number} z1 @param {number} r
 *  @param {{ sides?: number, end?: number }} [o] */
export function logZ(f, rec, x, y, z0, z1, r, { sides = 8, end = R.wood } = {}) {
  for (let k = 0; k < sides; k++) {
    const a = (k / sides) * Math.PI * 2,
      b = ((k + 1) / sides) * Math.PI * 2;
    const p = (ang, z) => [x + Math.cos(ang) * r, y + Math.sin(ang) * r, z];
    const out = [Math.cos((a + b) / 2), Math.sin((a + b) / 2), 0];
    const u = (r * Math.PI * 2) / sides / YARD_TILE_M,
      v = (z1 - z0) / YARD_TILE_M;
    f.quad(rec, p(a, z0), p(b, z0), p(b, z1), p(a, z1), [0, 0], [u, 0], [u, v], [0, v], out);
    f.tri(
      end,
      [x, y, z1],
      p(a, z1),
      p(b, z1),
      [0.5, 0.5],
      [0.5 + Math.cos(a) * 0.4, 0.5 + Math.sin(a) * 0.4],
      [0.5 + Math.cos(b) * 0.4, 0.5 + Math.sin(b) * 0.4],
    );
    f.tri(
      end,
      [x, y, z0],
      p(b, z0),
      p(a, z0),
      [0.5, 0.5],
      [0.5 + Math.cos(b) * 0.4, 0.5 + Math.sin(b) * 0.4],
      [0.5 + Math.cos(a) * 0.4, 0.5 + Math.sin(a) * 0.4],
    );
  }
}
/** A double-sided quad (a strake of open framing, a sail): both faces, their normals `n` and its opposite. */
function twoSided(f, rec, a, b, c, d, ua, ub, uc, ud, n) {
  f.quad(rec, a, b, c, d, ua, ub, uc, ud, n);
  f.quad(rec, a, b, c, d, ua, ub, uc, ud, scale(n, -1));
}

// ── THE HULL ON THE STOCKS ──────────────────────────────────────────────────────────────────────────────────────────
const H = SHIPYARD.hull;
/** Her half-breadth at station z (m): full amidships, fined toward her ends. */
export const hullHalf = (z) => {
  const t = (z - H.mid) / ((H.zBow - H.zStern) / 2);
  return H.half * Math.max(0.12, 1 - t * t * t * t * (t > 0 ? 0.95 : 0.7));
};
/** Her sheer (the frames' heads) at station z: rising toward both ends. */
export const hullSheer = (z) => {
  const t = (z - H.mid) / ((H.zBow - H.zStern) / 2);
  return H.sheer + 0.45 * t * t + (t > 0 ? 0.2 * t : 0);
};
/** A point of her section at station z, `t` up the frame from her keel (0) to her sheer (1), on side `s` (+1 her right,
 *  the yard's +x): a round bilge, a little tumblehome near the top. */
export function hullPoint(z, t, s) {
  const bottom = H.keel + H.keelH,
    top = hullSheer(z),
    b = hullHalf(z);
  const out =
    Math.sqrt(Math.max(0, 1 - (1 - Math.min(t, 0.82) / 0.82) ** 2)) - (t > 0.82 ? (0.08 * (t - 0.82)) / 0.18 : 0);
  return [H.x + s * b * out, bottom + (top - bottom) * t, z];
}
/** Her frames' stations, stern to bow. */
export const HULL_STATIONS = Object.freeze(
  Array.from({ length: 14 }, (_, i) => Math.round((H.zStern + 0.55 + i * 0.83) * 100) / 100),
);
/** How far up her frames her strakes are laid (the rest is open framing - she is building). */
export const PLANKED_TO = 0.55;
const T_STEPS = Object.freeze([0, 0.12, 0.25, 0.4, 0.55, 0.7, 0.85, 1]);

function hullOnStocks(f) {
  // keel blocks, then the keel along them
  for (let z = H.zStern + 0.3; z <= H.zBow - 0.2; z += 1.45)
    box(f, R.wood, H.x - 0.32, 0, z - 0.25, H.x + 0.32, H.keel, z + 0.25, { top: R.tar });
  box(f, R.tar, H.x - 0.15, H.keel, H.zStern, H.x + 0.15, H.keel + H.keelH, H.zBow, { under: true });
  // the stem, curving up from the keel's fore end; the sternpost, raked aft
  const stem = [];
  for (let k = 0; k <= 5; k++) {
    const a = (k / 5) * (Math.PI / 2);
    stem.push([
      H.x,
      H.keel + H.keelH * 0.5 + Math.sin(a) * (hullSheer(H.zBow) + 0.6 - H.keel),
      H.zBow - 0.2 + (1 - Math.cos(a)) * 0.95,
    ]);
  }
  for (let k = 0; k < stem.length - 1; k++) beam(f, R.wood, stem[k], stem[k + 1], 0.22, 0.26);
  beam(f, R.wood, [H.x, H.keel + 0.1, H.zStern + 0.1], [H.x, hullSheer(H.zStern) + 0.5, H.zStern - 0.55], 0.22, 0.26);
  // the frames: each a polyline up her section, both sides
  for (const z of HULL_STATIONS) {
    for (const s of [-1, 1]) {
      for (let k = 0; k < T_STEPS.length - 1; k++)
        beam(f, R.wood, hullPoint(z, T_STEPS[k], s), hullPoint(z, T_STEPS[k + 1], s), 0.14, 0.12);
    }
  }
  // the strakes: her lower hull planked, both faces (seen through the open frames too), and her sheer clamp along the heads
  const stations = [H.zStern + 0.1, ...HULL_STATIONS, H.zBow - 0.15];
  for (const s of [-1, 1]) {
    for (let i = 0; i < stations.length - 1; i++) {
      const z0 = stations[i],
        z1 = stations[i + 1];
      for (let k = 0; T_STEPS[k + 1] <= PLANKED_TO + 1e-9; k++) {
        const t0 = T_STEPS[k],
          t1 = T_STEPS[k + 1];
        const a = hullPoint(z0, t0, s),
          b = hullPoint(z1, t0, s),
          c = hullPoint(z1, t1, s),
          d = hullPoint(z0, t1, s);
        const n = unit(cross(sub(b, a), sub(d, a)));
        const outward = n[0] * s >= 0 ? n : scale(n, -1);
        const v0 = t0 * 4,
          v1 = t1 * 4;
        twoSided(
          f,
          R.hull,
          a,
          b,
          c,
          d,
          [z0 / YARD_TILE_M, v0],
          [z1 / YARD_TILE_M, v0],
          [z1 / YARD_TILE_M, v1],
          [z0 / YARD_TILE_M, v1],
          outward,
        );
      }
      beam(f, R.wood, hullPoint(z0, 1, s), hullPoint(z1, 1, s), 0.12, 0.16);
    }
  }
  // shores: props from the ground to her bilge, every other station, either side - save along the steam box on her left
  // and at a scaffold post on her right, where a shore would run through it (AUDIT SHIPYARDS L5-3)
  const S = SHIPYARD.steamBox,
    posts = SHIPYARD.scaffold.posts;
  HULL_STATIONS.forEach((z, i) => {
    if (i % 2) return;
    for (const s of [-1, 1]) {
      if (s < 0 ? z > S[2] - 0.2 && z < S[5] + 0.2 : posts.some((p) => Math.abs(p - z) < 0.2)) continue;
      const at = hullPoint(z, 0.45, s);
      beam(f, R.wood, [at[0] + s * 1.5, -YARD_SINK, z], at, 0.14, 0.14);
    }
  });
  // the ground ways under her
  for (const dx of [-1.15, 1.15])
    box(f, R.tar, H.x + dx - 0.18, -YARD_SINK, H.zStern - 1.0, H.x + dx + 0.18, 0.22, H.zBow + 0.8, { under: true });
  // the scaffold on her right: posts, the plank walk, its rail, the ladder up to it
  const sx = H.x + H.half + SHIPYARD.scaffold.out,
    walkY = SHIPYARD.points.workers[0][2] - 0.05;
  for (const z of posts) post(f, sx + 0.35, z, walkY + 1.0, 0.13, R.wood);
  for (const z of posts) post(f, sx - 0.35, z, walkY - 0.06, 0.13, R.wood); // under the walk (their tops were in its top's plane)
  box(f, R.plank, sx - 0.45, walkY - 0.06, -6.4, sx + 0.45, walkY, 3.4, { under: true });
  box(f, R.wood, sx + 0.3, walkY + 0.95, -6.2, sx + 0.4, walkY + 1.05, 3.2, { under: true });
  for (const x of [sx - 0.2, sx + 0.2]) beam(f, R.wood, [x, 0, 4.4], [x, walkY + 0.6, 3.5], 0.06, 0.06);
  for (let k = 1; k <= 6; k++) {
    const t = k / 7;
    box(
      f,
      R.wood,
      sx - 0.22,
      t * (walkY + 0.6) - 0.025,
      4.4 - t * 0.9 - 0.03,
      sx + 0.22,
      t * (walkY + 0.6) + 0.025,
      4.4 - t * 0.9 + 0.03,
    );
  }
}

// ── THE OFFICE ──────────────────────────────────────────────────────────────────────────────────────────────────────
function office(f) {
  const O = SHIPYARD.office,
    W = 0.16;
  box(f, R.plank, O.x0, -YARD_SINK, O.z0, O.x1, O.wallH, O.z0 + W); // its back (toward the hall)
  box(f, R.plank, O.x0, -YARD_SINK, O.z1 - W, O.x1, O.wallH, O.z1); // its front (the street's)
  box(f, R.plank, O.x1 - W, -YARD_SINK, O.z0, O.x1, O.wallH, O.z1); // its right (the fence's)
  box(f, R.plank, O.x0, -YARD_SINK, O.z0, O.x0 + W, O.wallH, O.z1); // its left (the yard's), the door and window set in it
  // the gable ends over the left and right walls - their apex at the roof's underside, never in its top's plane (AUDIT
  // SHIPYARDS L5-1: a z-fight) - and the roof's two slopes (the ridge along x)
  const zm = (O.z0 + O.z1) / 2,
    o = 0.35,
    t = 0.12,
    slope = (O.ridge - O.wallH) / (zm - O.z0);
  for (const [a, b] of [
    [O.x0, O.x0 + W],
    [O.x1 - W, O.x1],
  ]) {
    hexa(f, R.plank, [
      [a, O.wallH, O.z0],
      [b, O.wallH, O.z0],
      [b, O.wallH, O.z1],
      [a, O.wallH, O.z1],
      [a, O.ridge - t, zm - 0.01],
      [b, O.ridge - t, zm - 0.01],
      [b, O.ridge - t, zm + 0.01],
      [a, O.ridge - t, zm + 0.01],
    ]);
  }
  for (const s of [-1, 1]) {
    const zr = zm,
      ze = s < 0 ? O.z0 - o : O.z1 + o,
      ye = O.wallH - o * slope;
    const roofUv = (p, n) => (n[1] > 0.3 ? [p[0] / YARD_TILE_M, Math.abs(p[2] - zr) / YARD_TILE_M] : uvOf(p, n));
    hexa(
      f,
      R.plank,
      [
        [O.x0 - o - 1.2, O.ridge - t, zr],
        [O.x1 + o, O.ridge - t, zr],
        [O.x1 + o, ye - t, ze],
        [O.x0 - o - 1.2, ye - t, ze],
        [O.x0 - o - 1.2, O.ridge, zr],
        [O.x1 + o, O.ridge, zr],
        [O.x1 + o, ye, ze],
        [O.x0 - o - 1.2, ye, ze],
      ],
      { top: R.shingle, under: true, uv: roofUv },
    );
  }
  // the porch: two posts under the roof's overhang on the yard's side
  for (const z of [O.z0 + 0.4, O.z1 - 0.4]) post(f, O.porchX, z, O.wallH - 0.05, 0.16, R.wood);
  box(f, R.wood, O.porchX - 0.1, O.wallH - 0.2, O.z0 + 0.2, O.porchX + 0.1, O.wallH, O.z1 - 0.2, { under: true });
  // the door (proud of the wall) and the windows - shutters either side
  const door = [3.9, 4.95],
    win = [2.3, 3.3];
  f.quad(
    R.door,
    [O.x0 - 0.02, 0, door[1]],
    [O.x0 - 0.02, 0, door[0]],
    [O.x0 - 0.02, 2.1, door[0]],
    [O.x0 - 0.02, 2.1, door[1]],
    [0, 1],
    [1, 1],
    [1, 0],
    [0, 0],
    [-1, 0, 0],
  );
  f.quad(
    R.window,
    [O.x0 - 0.02, 1.1, win[1]],
    [O.x0 - 0.02, 1.1, win[0]],
    [O.x0 - 0.02, 2.0, win[0]],
    [O.x0 - 0.02, 2.0, win[1]],
    [0, 1],
    [1, 1],
    [1, 0],
    [0, 0],
    [-1, 0, 0],
  );
  for (const z of [win[0] - 0.28, win[1] + 0.02]) box(f, R.tar, O.x0 - 0.06, 1.05, z, O.x0 - 0.02, 2.05, z + 0.26);
  for (const [x0, x1] of [
    [4.6, 5.6],
    [8.2, 9.2],
  ]) {
    f.quad(
      R.window,
      [x0, 1.1, O.z1 + 0.02],
      [x1, 1.1, O.z1 + 0.02],
      [x1, 2.0, O.z1 + 0.02],
      [x0, 2.0, O.z1 + 0.02],
      [1, 1],
      [0, 1],
      [0, 0],
      [1, 0],
      [0, 0, 1],
    );
  }
  // the lantern on its bracket beside the door, a ship's bell on its post, a bench and two barrels
  // the lantern: its bracket from the wall, a cap and a floor of iron, its glass between and a post at each corner
  const [lx, , lz] = SHIPYARD.lantern;
  box(f, R.iron, lx, 2.2, lz - 0.03, O.x0, 2.26, lz + 0.03);
  box(f, R.iron, lx - 0.12, 2.03, lz - 0.13, lx + 0.12, 2.08, lz + 0.13, { under: true });
  box(f, R.iron, lx - 0.12, 1.72, lz - 0.13, lx + 0.12, 1.77, lz + 0.13, { under: true });
  box(f, R.glass, lx - 0.08, 1.77, lz - 0.09, lx + 0.08, 2.03, lz + 0.09);
  for (const [dx, dz] of [
    [-0.11, -0.12],
    [0.09, -0.12],
    [-0.11, 0.1],
    [0.09, 0.1],
  ])
    box(f, R.iron, lx + dx - 0.012, 1.77, lz + dz - 0.012, lx + dx + 0.012, 2.03, lz + dz + 0.012);
  post(f, 2.0, 6.6, 2.4, 0.14, R.wood);
  box(f, R.wood, 1.95, 2.25, 6.6, 2.45, 2.33, 6.7);
  drum(f, R.brass, 2.32, 6.65, 8, 0.2, 0.12, 1.85, 2.25, R.brass);
  box(f, R.plank, O.x0 - 0.85, 0.42, 5.7, O.x0 - 0.45, 0.5, 6.9, { under: true });
  for (const z of [5.8, 6.8]) box(f, R.wood, O.x0 - 0.8, 0, z - 0.04, O.x0 - 0.5, 0.42, z + 0.04);
  drum(f, R.plank, 9.6, O.z0 - 0.55, 10, 0.34, 0.34, 0, 0.9, R.wood);
  drum(f, R.tar, 8.8, O.z0 - 0.6, 10, 0.34, 0.34, 0, 0.9, R.tar);
}

// ── THE CREW HALL ───────────────────────────────────────────────────────────────────────────────────────────────────
/** The hall's CREW board, hung from its eaves facing the yard (-x): its front's picture read from the yard - looking
 *  along +x the viewer's left is +z (the world left-handed: trs's +90 turns +z to +x and +x to -z), so the picture's
 *  left edge is at its +z end; from behind (looking along -x) at its -z end. Its box in the frame for the press. */
export function crewSignBox() {
  const { w, h } = SIGN_BOARD,
    A = SHIPYARD.hall,
    x = A.x0 - 0.15,
    y = A.frontH - 0.25 - h / 2,
    z = (A.z0 + A.z1) / 2;
  return [x - 0.15, y - h / 2 - 0.1, z - w / 2 - 0.1, x + 0.15, y + h / 2 + 0.1, z + w / 2 + 0.1];
}
function crewSign(f) {
  f.hang(true); // FIELD BUGS 2026-10-25i SIGN-PASS: a board hung from the eaves is drawn, never solid, as the gate's (signboard)
  const { w, h, t } = SIGN_BOARD,
    A = SHIPYARD.hall,
    x = A.x0 - 0.15,
    yMid = A.frontH - 0.25 - h / 2,
    zMid = (A.z0 + A.z1) / 2;
  const x0 = x - t / 2,
    x1 = x + t / 2,
    y0 = yMid - h / 2,
    y1 = yMid + h / 2,
    z0 = zMid - w / 2,
    z1 = zMid + w / 2;
  f.quad(
    R.signCrew,
    [x0, y1, z1],
    [x0, y1, z0],
    [x0, y0, z0],
    [x0, y0, z1],
    [0, 0],
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 0, 0],
  );
  f.quad(R.signCrew, [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [0, 0], [1, 0], [1, 1], [0, 1], [1, 0, 0]);
  const e = [0, 0],
    g = [0.1, 1];
  f.quad(R.wood, [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], e, g, g, e, [0, 1, 0]);
  f.quad(R.wood, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], e, g, g, e, [0, -1, 0]);
  f.quad(R.wood, [x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], e, g, g, e, [0, 0, -1]);
  f.quad(R.wood, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], e, g, g, e, [0, 0, 1]);
  for (const rz of [z0 + 0.12, z1 - 0.12]) box(f, R.iron, x - 0.015, y1, rz - 0.015, x + 0.015, A.frontH, rz + 0.015);
  f.hang(false);
}
function crewHall(f) {
  const A = SHIPYARD.hall,
    W = 0.15;
  const slope = (x) => A.frontH + ((A.backH - A.frontH) * (x - A.x0)) / (A.x1 - A.x0);
  box(f, R.plank, A.x1 - W, -YARD_SINK, A.z0, A.x1, A.backH, A.z1); // its back wall, on the fence
  hexa(f, R.plank, [
    // its far side, its top along the roof
    [A.x0, -YARD_SINK, A.z0],
    [A.x1 - W, -YARD_SINK, A.z0],
    [A.x1 - W, -YARD_SINK, A.z0 + W],
    [A.x0, -YARD_SINK, A.z0 + W],
    [A.x0, slope(A.x0), A.z0],
    [A.x1 - W, slope(A.x1 - W), A.z0],
    [A.x1 - W, slope(A.x1 - W), A.z0 + W],
    [A.x0, slope(A.x0), A.z0 + W],
  ]);
  for (const z of [A.z0 + 0.1, (A.z0 + A.z1) / 2 - 1.3, A.z1 - 0.1])
    post(f, A.x0 + 0.1, z, slope(A.x0 + 0.1), 0.18, R.wood);
  box(f, R.wood, A.x0, A.frontH - 0.22, A.z0 + W, A.x0 + 0.2, A.frontH, A.z1, { under: true }); // its eaves beam, butting the far side (flush with its end, a z-fight)
  const o = 0.35,
    t = 0.12,
    xb = A.x1 + 0.25,
    xf = A.x0 - o,
    yb = slope(xb) + 0.12,
    yf = slope(xf) + 0.12;
  hexa(
    f,
    R.plank,
    [
      [xb, yb - t, A.z0 - 0.3],
      [xf, yf - t, A.z0 - 0.3],
      [xf, yf - t, A.z1 + 0.3],
      [xb, yb - t, A.z1 + 0.3],
      [xb, yb, A.z0 - 0.3],
      [xf, yf, A.z0 - 0.3],
      [xf, yf, A.z1 + 0.3],
      [xb, yb, A.z1 + 0.3],
    ],
    {
      top: R.shingle,
      under: true,
      uv: (p, n) => (n[1] > 0.7 ? [p[2] / YARD_TILE_M, (xb - p[0]) / YARD_TILE_M] : uvOf(p, n)),
    },
  );
  // the long table, a bench either side, the crewmaster's ledger and a lamp on it
  const tx0 = 7.25,
    tx1 = 8.15,
    tz0 = -6.3,
    tz1 = -0.9;
  box(f, R.plank, tx0, 0.74, tz0, tx1, 0.82, tz1, { top: R.wood, under: true });
  for (const [x, z] of [
    [tx0 + 0.1, tz0 + 0.1],
    [tx1 - 0.1, tz0 + 0.1],
    [tx0 + 0.1, tz1 - 0.1],
    [tx1 - 0.1, tz1 - 0.1],
  ])
    box(f, R.wood, x - 0.05, 0, z - 0.05, x + 0.05, 0.74, z + 0.05);
  for (const bx of [tx0 - 0.55, tx1 + 0.35]) {
    box(f, R.plank, bx, 0.42, tz0 + 0.2, bx + 0.32, 0.48, tz1 - 0.2, { under: true });
    for (const z of [tz0 + 0.4, tz1 - 0.4]) box(f, R.wood, bx + 0.12, 0, z - 0.04, bx + 0.2, 0.42, z + 0.04);
  }
  box(f, R.canvas, tx0 + 0.2, 0.82, -4.1, tx0 + 0.65, 0.86, -3.5); // the ledger, open
  box(f, R.iron, tx1 - 0.3, 0.82, -2.0, tx1 - 0.1, 1.08, -1.8, { top: R.iron });
  box(f, R.glass, tx1 - 0.27, 0.86, -1.97, tx1 - 0.13, 1.04, -1.83);
  // the notice board on the back wall, its bills, and the hall's board hung from the eaves
  const nx = A.x1 - W - 0.04;
  box(f, R.wood, nx - 0.04, 1.15, -6.1, nx, 2.75, -1.2);
  f.quad(
    R.notices,
    [nx - 0.05, 1.25, -1.3],
    [nx - 0.05, 1.25, -6.0],
    [nx - 0.05, 2.65, -6.0],
    [nx - 0.05, 2.65, -1.3],
    [1, 1],
    [0, 1],
    [0, 0],
    [1, 0],
    [-1, 0, 0],
  );
  crewSign(f);
  // a sea chest and a coil of rope by the open side, a cask a sailor sits on
  box(f, R.tar, 4.0, 0, -2.6, 4.9, 0.55, -2.0, { top: R.wood });
  drum(f, R.rope, 4.3, -5.6, 10, 0.42, 0.42, 0, 0.22, R.rope);
  drum(f, R.plank, 6.2, -6.9, 10, 0.3, 0.3, 0, 0.75, R.wood);
}

// ── THE TIMBER YARD, THE SHEERLEGS AND THE CAPSTAN ──────────────────────────────────────────────────────────────────
function timberYard(f) {
  const x0 = SHIPYARD.fence.x0;
  // logs on bearers: three under two under one
  for (const z of [-4.4, 1.0]) box(f, R.tar, x0 + 0.3, 0, z - 0.15, x0 + 2.3, 0.18, z + 0.15);
  const logs = [
    [x0 + 0.65, 0.42],
    [x0 + 1.2, 0.42],
    [x0 + 1.75, 0.42],
    [x0 + 0.92, 0.88],
    [x0 + 1.48, 0.88],
    [x0 + 1.2, 1.34],
  ];
  for (const [x, y] of logs) logZ(f, R.wood, x, y, -5.2, 1.6, 0.26, { end: R.plank });
  // sawn planks, stacked with stickers between
  for (let k = 0; k < 5; k++)
    box(f, R.plank, x0 + 0.4, k * 0.12, 2.6 + (k % 2) * 0.05, x0 + 2.0, k * 0.12 + 0.07, 6.2 + (k % 2) * 0.05, {
      top: R.plank,
    });
  // the steam box on its trestles, its firebox and stack at one end
  const S = SHIPYARD.steamBox,
    B = SHIPYARD.firebox;
  for (const z of [-0.8, 1.6]) {
    box(f, R.wood, S[0] + 0.05, 0, z - 0.05, S[0] + 0.15, S[1], z + 0.05);
    box(f, R.wood, S[3] - 0.15, 0, z - 0.05, S[3] - 0.05, S[1], z + 0.05);
  }
  box(f, R.plank, ...S, { top: R.plank, under: true });
  box(f, R.stone, ...B, { top: R.stone });
  drum(f, R.iron, (B[0] + B[3]) / 2, (B[2] + B[5]) / 2, 8, 0.14, 0.12, B[4], 2.7, R.iron);
  // pitch barrels and the tar pot on its hearth
  for (const [x, z] of [
    [x0 + 0.6, -6.4],
    [x0 + 1.3, -6.6],
    [x0 + 0.85, -5.8],
  ])
    drum(f, R.tar, x, z, 10, 0.34, 0.34, 0, 0.92, R.tar);
  box(f, R.stone, x0 + 2.5, 0, -6.9, x0 + 3.4, 0.35, -6.0, { top: R.stone });
  drum(f, R.iron, x0 + 2.95, -6.45, 10, 0.32, 0.38, 0.35, 0.85, R.tar);
  // rope coils, and the anchor leant on the side fence
  drum(f, R.rope, x0 + 4.2, -7.0, 10, 0.5, 0.5, 0, 0.24, R.rope);
  drum(f, R.rope, x0 + 4.2, -7.0, 10, 0.36, 0.36, 0.24, 0.42, R.rope);
  const ax = x0 + 0.25,
    az = 4.0;
  beam(f, R.iron, [ax + 0.2, 0.15, az], [ax, 2.2, az], 0.12, 0.12);
  beam(f, R.iron, [ax - 0.05, 1.95, az - 0.75], [ax - 0.05, 1.95, az + 0.75], 0.1, 0.1);
  for (const s of [-1, 1]) beam(f, R.iron, [ax + 0.2, 0.15, az], [ax + 0.25, 0.75, az + s * 0.75], 0.11, 0.11);
}
function sheerlegs(f) {
  const H2 = SHIPYARD.hull,
    top = [H2.x - 2.9, 7.4, -7.75]; // its head over the slipway's end, inside the yard's ground
  beam(f, R.wood, [H2.x - 4.4, -YARD_SINK, -6.4], top, 0.22, 0.22);
  beam(f, R.wood, [H2.x - 1.4, -YARD_SINK, -6.4], top, 0.22, 0.22);
  beam(f, R.rope, top, [H2.x - 3.4, -YARD_SINK, 0.4], 0.04, 0.04); // its backstay to a stake
  post(f, H2.x - 3.4, 0.4, 0.5, 0.14, R.wood);
  box(f, R.wood, top[0] - 0.14, top[1] - 0.5, top[2] - 0.12, top[0] + 0.14, top[1] - 0.2, top[2] + 0.12); // the block at the head
  beam(f, R.rope, [top[0], top[1] - 0.5, top[2]], [top[0], 3.1, top[2]], 0.035, 0.035);
  box(f, R.wood, top[0] - 0.12, 2.75, top[2] - 0.1, top[0] + 0.12, 3.1, top[2] + 0.1); // the lower block
  beam(f, R.iron, [top[0], 2.75, top[2]], [top[0], 2.45, top[2] + 0.12], 0.05, 0.05); // its hook
  // the capstan beside the slipway's end, its bars shipped - clear of the sea wall and the scaffold (AUDIT SHIPYARDS L5-3)
  const { x: cx, z: cz, bar, y: by } = SHIPYARD.capstan;
  drum(f, R.wood, cx, cz, 10, 0.42, 0.34, 0, 0.95, R.wood);
  for (let k = 0; k < 4; k++) {
    const a = (k / 4) * Math.PI;
    beam(
      f,
      R.wood,
      [cx - Math.cos(a) * bar, by, cz - Math.sin(a) * bar],
      [cx + Math.cos(a) * bar, by, cz + Math.sin(a) * bar],
      0.07,
      0.07,
    );
  }
}

// ── THE YARD AT WORK: ITS BENCH, ITS GRINDSTONE, ITS HORSES, ITS SPARS, ITS PENNANT ─────────────────────────────────
/** A mallet lying along x: its head a short log across, its handle back from it. */
function mallet(
  /** @type {any} */ mesh,
  /** @type {number} */ x,
  /** @type {number} */ y,
  /** @type {number} */ z,
  /** @type {number} */ dir,
) {
  logZ(mesh, R.wood, x, y + 0.07, z - 0.11, z + 0.11, 0.07, { sides: 6, end: R.plank });
  beam(mesh, R.wood, [x + dir * 0.06, y + 0.07, z], [x + dir * 0.4, y + 0.035, z], 0.035, 0.035);
}
/** An adze: its iron blade curved down off the handle's head - the handle from `a` to `b`, the blade at `b`. */
function adze(/** @type {any} */ mesh, /** @type {number[]} */ a, /** @type {number[]} */ b) {
  beam(mesh, R.wood, a, b, 0.04, 0.035);
  const dir = unit(sub(b, a)),
    down = [0, -1, 0],
    side = unit(cross(dir, down));
  const tip = add(add(b, scale(dir, 0.06)), scale(cross(side, dir), -0.16));
  beam(mesh, R.iron, b, tip, 0.1, 0.02);
}
/** THE BENCH along the front fence, its vise and its tools, and the rack on the fence behind it. */
function workBench(/** @type {any} */ mesh) {
  const [x0, , z0, x1, top, z1] = SHIPYARD.bench;
  for (const x of [x0 + 0.12, x1 - 0.12])
    for (const z of [z0 + 0.1, z1 - 0.1]) box(mesh, R.wood, x - 0.05, 0, z - 0.05, x + 0.05, top - 0.08, z + 0.05);
  box(mesh, R.wood, x0 + 0.12, 0.2, z1 - 0.13, x1 - 0.12, 0.28, z1 - 0.07); // the stretcher between its back legs
  box(mesh, R.plank, x0, top - 0.08, z0, x1, top, z1, { top: R.wood, under: true });
  // the vise at its right end: its iron jaw proud of the front, its screw and its bar
  box(mesh, R.iron, x1 - 0.42, top - 0.2, z0 - 0.1, x1 - 0.16, top + 0.12, z0 + 0.06);
  beam(mesh, R.iron, [x1 - 0.29, top - 0.06, z0 - 0.1], [x1 - 0.29, top - 0.06, z0 - 0.3], 0.03, 0.03);
  beam(mesh, R.wood, [x1 - 0.5, top - 0.06, z0 - 0.3], [x1 - 0.08, top - 0.06, z0 - 0.3], 0.05, 0.05);
  // on it: a plane and its iron, a mallet, an auger, three chisels, a pot of glue and a coil of line
  box(mesh, R.wood, x0 + 0.3, top, z0 + 0.2, x0 + 0.66, top + 0.08, z0 + 0.3);
  box(mesh, R.iron, x0 + 0.44, top + 0.08, z0 + 0.235, x0 + 0.47, top + 0.12, z0 + 0.265);
  mallet(mesh, x0 + 0.95, top, z0 + 0.36, 1);
  beam(mesh, R.iron, [x0 + 1.5, top + 0.02, z0 + 0.18], [x0 + 1.5, top + 0.02, z0 + 0.62], 0.025, 0.025);
  beam(mesh, R.wood, [x0 + 1.32, top + 0.05, z0 + 0.62], [x0 + 1.68, top + 0.05, z0 + 0.62], 0.035, 0.035);
  for (let k = 0; k < 3; k++) {
    const x = x0 + 0.3 + k * 0.08;
    box(mesh, R.iron, x - 0.01, top, z0 + 0.42, x + 0.01, top + 0.012, z0 + 0.54);
    box(mesh, R.wood, x - 0.015, top, z0 + 0.54, x + 0.015, top + 0.025, z0 + 0.62);
  }
  drum(mesh, R.tar, x1 - 0.7, z1 - 0.18, 8, 0.08, 0.07, top, top + 0.12, R.tar);
  drum(mesh, R.rope, x1 - 1.05, z1 - 0.2, 10, 0.14, 0.14, top, top + 0.06, R.rope);
  // the rack: a board on the fence, pegs along it, a saw, an adze, a maul and a brace of augers hung from them
  const [rx0, ry0, rz0, rx1, ry1, rz1] = SHIPYARD.rack;
  box(mesh, R.plank, rx0, ry0 + 0.45, rz0 + 0.02, rx1, ry1, rz1, { under: true });
  for (let x = rx0 + 0.25; x < rx1; x += 0.45)
    box(mesh, R.wood, x - 0.02, ry1 - 0.12, rz0 - 0.08, x + 0.02, ry1 - 0.08, rz0 + 0.02);
  box(mesh, R.iron, rx0 + 0.12, ry0 + 0.2, rz0 - 0.03, rx0 + 0.66, ry1 - 0.12, rz0 - 0.01); // the saw's blade
  box(mesh, R.wood, rx0 + 0.6, ry1 - 0.34, rz0 - 0.09, rx0 + 0.72, ry1 - 0.1, rz0 + 0.01); // and its handle, round the blade
  adze(mesh, [rx0 + 0.92, ry0 + 0.15, rz0 - 0.05], [rx0 + 0.92, ry1 - 0.1, rz0 - 0.05]);
  beam(mesh, R.wood, [rx0 + 1.4, ry0 + 0.05, rz0 - 0.05], [rx0 + 1.4, ry1 - 0.1, rz0 - 0.05], 0.035, 0.035);
  box(mesh, R.iron, rx0 + 1.32, ry0 + 0.05, rz0 - 0.12, rx0 + 1.48, ry0 + 0.2, rz0 - 0.02); // the maul's head
  for (const x of [rx1 - 0.35, rx1 - 0.2]) {
    beam(mesh, R.iron, [x, ry0 + 0.1, rz0 - 0.04], [x, ry1 - 0.14, rz0 - 0.04], 0.02, 0.02);
    beam(mesh, R.wood, [x - 0.1, ry1 - 0.14, rz0 - 0.04], [x + 0.1, ry1 - 0.14, rz0 - 0.04], 0.05, 0.05);
  }
}
/** THE GRINDSTONE: its wheel on an iron axle in a frame of four legs, its trough of water under it, its crank. */
function grindstone(/** @type {any} */ mesh) {
  const [x0, , z0, x1, y1, z1] = SHIPYARD.grindstone,
    midX = (x0 + x1) / 2,
    midZ = (z0 + z1) / 2,
    wheelR = 0.36,
    axleY = y1 - 0.3 - wheelR + 0.3;
  for (const x of [x0 + 0.06, x1 - 0.06]) {
    for (const z of [z0 + 0.06, z1 - 0.06])
      beam(mesh, R.wood, [x, 0, z], [x + (midX - x) * 0.35, axleY - 0.04, midZ + (z - midZ) * 0.45], 0.07, 0.07);
    box(mesh, R.wood, x - 0.05, axleY - 0.06, z0 + 0.12, x + 0.05, axleY, z1 - 0.12, { under: true });
  }
  logZ(mesh, R.stone, midX, axleY + 0.07, midZ - 0.07, midZ + 0.07, wheelR, { sides: 14, end: R.stone });
  beam(mesh, R.iron, [x0, axleY, midZ], [x1 + 0.05, axleY, midZ], 0.035, 0.035);
  beam(mesh, R.iron, [x1 + 0.05, axleY, midZ], [x1 + 0.05, axleY - 0.22, midZ + 0.05], 0.03, 0.03);
  beam(mesh, R.wood, [x1 + 0.05, axleY - 0.22, midZ + 0.05], [x1 + 0.2, axleY - 0.22, midZ + 0.05], 0.035, 0.035);
  box(mesh, R.wood, midX - 0.3, 0.12, z0 + 0.14, midX + 0.3, 0.3, z1 - 0.14, { top: R.water });
}
/** THE HORSES and the frame timber on them - a futtock, its curve sawn, an adze left in it - and its chips. */
function horses(/** @type {any} */ mesh) {
  const [x0, , z0, x1, , z1] = SHIPYARD.horses,
    y = 0.62;
  for (const x of [x0 + 0.5, x1 - 0.5]) {
    box(mesh, R.wood, x - 0.06, y, z0 + 0.15, x + 0.06, y + 0.1, z1 - 0.15, { under: true });
    for (const z of [z0 + 0.25, z1 - 0.25])
      for (const side of [-1, 1])
        beam(mesh, R.wood, [x, y, z], [x + side * 0.24, -YARD_SINK, z + (z < (z0 + z1) / 2 ? -0.1 : 0.1)], 0.05, 0.05);
  }
  const arc = [];
  for (let k = 0; k <= 4; k++) {
    const along = k / 4;
    arc.push([x0 + 0.1 + along * (x1 - x0 - 0.2), y + 0.19, (z0 + z1) / 2 + 0.38 * Math.sin(along * Math.PI) - 0.19]);
  }
  for (let k = 0; k < 4; k++) beam(mesh, R.plank, arc[k], arc[k + 1], 0.22, 0.18);
  adze(mesh, [arc[2][0] + 0.35, y + 0.7, arc[2][2] + 0.1], [arc[2][0] + 0.05, arc[2][1] + 0.16, arc[2][2]]);
  for (const [dx, dz, a] of [
    [0.3, -0.42, 0.4],
    [0.75, -0.5, 1.2],
    [1.3, -0.38, 2.1],
    [1.7, 0.4, 0.8],
  ])
    box(
      mesh,
      R.plank,
      x0 + dx - 0.03 - 0.05 * Math.abs(Math.cos(a)),
      0,
      z0 + 0.6 + dz - 0.04,
      x0 + dx + 0.03 + 0.05 * Math.abs(Math.cos(a)),
      0.045,
      z0 + 0.6 + dz + 0.04,
    ); // proud of the floor
}
/** THE SPARE SPARS on two trestles in the alley between the office and the hall, and a coil of the yard's line on them. */
function spars(/** @type {any} */ mesh) {
  const [x0, , z0, x1, , z1] = SHIPYARD.spars,
    y = 0.55;
  for (const x of [x0 + 0.45, x1 - 0.45]) {
    box(mesh, R.wood, x - 0.07, y - 0.1, z0, x + 0.07, y, z1, { under: true });
    for (const z of [z0 + 0.08, z1 - 0.08]) box(mesh, R.wood, x - 0.04, 0, z - 0.04, x + 0.04, y - 0.1, z + 0.04);
  }
  for (const [z, up, sparR] of [
    [z0 + 0.22, 0, 0.13],
    [(z0 + z1) / 2, 0, 0.15],
    [z1 - 0.22, 0, 0.13],
    [(z0 + z1) / 2 - 0.14, 0.27, 0.12],
  ])
    beam(mesh, R.wood, [x0, y + up + sparR, z], [x1, y + up + sparR * 0.85, z], 2 * sparR, 2 * sparR);
}
/** THE CAULKER'S BOX by the hull - his irons and his mallet on its lid - and his basket of oakum; the hawser's coil and
 *  the pitch bucket and its mop against the sea wall by the capstan. */
function caulkerAndHawser(/** @type {any} */ mesh) {
  const [cx0, , cz0, cx1] = SHIPYARD.caulker;
  box(mesh, R.wood, cx0, 0, cz0, cx1, 0.32, cz0 + 0.45, { top: R.plank });
  for (const dz of [0.12, 0.22, 0.32])
    box(mesh, R.iron, cx0 + 0.08, 0.32, cz0 + dz - 0.012, cx0 + 0.36, 0.335, cz0 + dz + 0.012);
  mallet(mesh, cx1 - 0.18, 0.32, cz0 + 0.22, -1);
  drum(mesh, R.rope, (cx0 + cx1) / 2, cz0 + 0.95, 9, 0.24, 0.3, 0, 0.42, R.rope);
  const [hx0, , hz0, hx1, , hz1] = SHIPYARD.hawser,
    coilX = hx0 + 0.55,
    coilZ = (hz0 + hz1) / 2;
  drum(mesh, R.rope, coilX, coilZ, 12, 0.52, 0.52, 0, 0.16, R.rope);
  drum(mesh, R.rope, coilX, coilZ, 12, 0.4, 0.4, 0.16, 0.3, R.rope);
  drum(mesh, R.tar, hx1 - 0.35, hz0 + 0.35, 9, 0.17, 0.2, 0, 0.34, R.tar);
  beam(mesh, R.wood, [hx1 - 0.35, 0.3, hz0 + 0.35], [hx1 - 0.25, 1.45, hz0 + 0.1], 0.035, 0.035);
  drum(mesh, R.rope, hx1 - 0.35, hz0 + 0.38, 6, 0.1, 0.06, 0.22, 0.36, R.rope); // the mop's head in the pitch
}
/** THE PENNANT over the office: its staff out of the ridge by the right gable, a ball at its head, the yard's long flag
 *  streaming out over the yard - both its faces. */
function pennant(/** @type {any} */ mesh) {
  const [x, z, top] = SHIPYARD.pennant,
    ridge = SHIPYARD.office.ridge;
  drum(mesh, R.wood, x, z, 8, 0.06, 0.045, ridge - 0.2, top, R.wood);
  drum(mesh, R.brass, x, z, 8, 0.09, 0.09, top, top + 0.14, R.brass);
  const a = [x - 0.05, top - 0.08, z],
    b = [x - 0.05, top - 0.62, z],
    lowMid = [x - 0.8, top - 0.48, z + 0.1],
    highMid = [x - 0.8, top - 0.16, z + 0.1],
    tip = [x - 1.65, top - 0.36, z - 0.04];
  // the blue banded flag's quarter of the bunting (portArt.js BUNTING_FLAGS)
  const [left, upper, right, lower] = BUNTING_FLAGS.band,
    uv = (/** @type {number} */ across, /** @type {number} */ down) => [
      left + (right - left) * across,
      upper + (lower - upper) * down,
    ];
  twoSided(mesh, R.bunting, a, b, lowMid, highMid, uv(0, 0), uv(0, 1), uv(0.5, 0.8), uv(0.5, 0.2), [0, 0, 1]);
  mesh.tri(R.bunting, highMid, lowMid, tip, uv(0.5, 0.2), uv(0.5, 0.8), uv(1, 0.5));
  mesh.tri(R.bunting, highMid, tip, lowMid, uv(0.5, 0.2), uv(1, 0.5), uv(0.5, 0.8));
}
/** The hull's own work: two ribbands sprung round her open frames, and her deck beams across at every other station. */
function hullWork(/** @type {any} */ mesh) {
  const stations = HULL_STATIONS;
  for (const side of [-1, 1])
    for (const up of [0.7, 0.86])
      for (let i = 0; i < stations.length - 1; i++) {
        const a = hullPoint(stations[i], up, side),
          b = hullPoint(stations[i + 1], up, side);
        beam(mesh, R.wood, [a[0] + side * 0.1, a[1], a[2]], [b[0] + side * 0.1, b[1], b[2]], 0.06, 0.09);
      }
  stations.forEach((z, i) => {
    if (i % 2 || i === 0 || i === stations.length - 1) return;
    const a = hullPoint(z, 0.97, -1),
      b = hullPoint(z, 0.97, 1);
    beam(mesh, R.wood, [a[0] + 0.08, a[1] - 0.12, z + 0.1], [b[0] - 0.08, b[1] - 0.12, z + 0.1], 0.12, 0.14);
  });
}

/** The hull's own work besides: a tarred wale along her planking's head, two transom beams across her stern, a fresh
 *  strake being fitted on her scaffold's side in two iron clamps, and boards stacked on the scaffold's walk. */
function hullFinish(/** @type {any} */ mesh) {
  const stations = HULL_STATIONS;
  for (const side of [-1, 1])
    for (let i = 0; i < stations.length - 1; i++) {
      const a = hullPoint(stations[i], PLANKED_TO, side),
        b = hullPoint(stations[i + 1], PLANKED_TO, side);
      beam(mesh, R.tar, [a[0] + side * 0.07, a[1], a[2]], [b[0] + side * 0.07, b[1], b[2]], 0.1, 0.16);
    }
  for (const up of [0.75, 0.92]) {
    const z = H.zStern + 0.25;
    beam(mesh, R.wood, hullPoint(z, up, -1), hullPoint(z, up, 1), 0.16, 0.2);
  }
  const fit = [6, 7, 8, 9].map((i) => hullPoint(stations[i], PLANKED_TO + 0.07, 1));
  for (let k = 0; k < fit.length - 1; k++)
    beam(
      mesh,
      R.plank,
      [fit[k][0] + 0.05, fit[k][1], fit[k][2] + 0.03],
      [fit[k + 1][0] + 0.05, fit[k + 1][1], fit[k + 1][2] + 0.03],
      0.06,
      0.24,
    ); // its butts off the wale's
  for (const at of [fit[1], fit[2]]) {
    box(mesh, R.iron, at[0] - 0.045, at[1] - 0.2, at[2] - 0.04, at[0] + 0.16, at[1] - 0.16, at[2] + 0.04, {
      under: true,
    });
    box(mesh, R.iron, at[0] - 0.045, at[1] + 0.16, at[2] - 0.04, at[0] + 0.16, at[1] + 0.2, at[2] + 0.04, {
      under: true,
    });
    box(mesh, R.iron, at[0] + 0.12, at[1] - 0.16, at[2] - 0.04, at[0] + 0.16, at[1] + 0.16, at[2] + 0.04);
  }
  const scaffoldX = H.x + H.half + SHIPYARD.scaffold.out,
    walkY = SHIPYARD.points.workers[0][2] - 0.05;
  for (let k = 0; k < 3; k++)
    box(
      mesh,
      R.plank,
      scaffoldX - 0.38 + k * 0.03,
      walkY + k * 0.05,
      -6.15 + k * 0.1,
      scaffoldX + 0.02 + k * 0.03,
      walkY + (k + 1) * 0.05 - 0.005,
      -4.2 + k * 0.1,
      { top: R.plank },
    );
}

/** THE OFFICE'S FRAME AND FINISH: a stone footing, corner posts and wall plates proud of its boards, a batten over every
 *  board's joint, its front windows framed and shuttered and its yard window silled, its door framed over a step, rafter
 *  tails under its eaves, bargeboards on its gables, a ridge board and a stone chimney on its back slope. */
function officeFinish(/** @type {any} */ mesh) {
  const office = SHIPYARD.office,
    midZ = (office.z0 + office.z1) / 2,
    slope = (office.ridge - office.wallH) / (midZ - office.z0),
    overhang = 0.35,
    slab = 0.12,
    westEnd = office.x0 - overhang - 1.2,
    eastEnd = office.x1 + overhang;
  box(mesh, R.stone, office.x0 - 0.06, -YARD_SINK, office.z0 - 0.06, office.x1 + 0.06, 0.14, office.z1 + 0.06, {
    top: R.stone,
  });
  for (const [x, dx] of [
    [office.x0, 1],
    [office.x1, -1],
  ])
    for (const [z, dz] of [
      [office.z0, 1],
      [office.z1, -1],
    ]) {
      const spanX = [x - dx * 0.04, x + dx * 0.18],
        spanZ = [z - dz * 0.04, z + dz * 0.18];
      box(
        mesh,
        R.wood,
        Math.min(...spanX),
        0.14,
        Math.min(...spanZ),
        Math.max(...spanX),
        office.wallH - 0.02,
        Math.max(...spanZ),
      );
    }
  box(
    mesh,
    R.wood,
    office.x0 - 0.05,
    office.wallH - 0.2,
    office.z0 - 0.05,
    office.x1 + 0.05,
    office.wallH - 0.02,
    office.z0 + 0.02,
  );
  box(
    mesh,
    R.wood,
    office.x0 - 0.05,
    office.wallH - 0.2,
    office.z1 - 0.02,
    office.x1 + 0.05,
    office.wallH - 0.02,
    office.z1 + 0.05,
  );
  // the battens: over the joints of each wall's boards, clear of its windows, its door, its shutters and its lantern
  const windows = [
    [4.6, 5.6],
    [8.2, 9.2],
  ];
  const clear = (/** @type {number} */ at, /** @type {number[][]} */ gaps) => gaps.every(([a, b]) => at < a || at > b);
  for (let x = office.x0 + 0.35; x < office.x1 - 0.3; x += 0.5) {
    box(mesh, R.wood, x - 0.03, 0.14, office.z0 - 0.03, x + 0.03, office.wallH - 0.2, office.z0);
    if (
      clear(
        x,
        windows.map(([a, b]) => [a - 0.6, b + 0.6]),
      )
    )
      box(mesh, R.wood, x - 0.03, 0.14, office.z1, x + 0.03, office.wallH - 0.2, office.z1 + 0.03);
  }
  for (let z = office.z0 + 0.35; z < office.z1 - 0.3; z += 0.5) {
    box(mesh, R.wood, office.x1, 0.14, z - 0.03, office.x1 + 0.03, office.wallH - 0.2, z + 0.03);
    if (
      clear(z, [
        [1.95, 3.65],
        [3.75, 5.1],
        [5.2, 5.45],
      ])
    )
      box(mesh, R.wood, office.x0 - 0.03, 0.14, z - 0.03, office.x0, office.wallH - 0.2, z + 0.03);
  }
  // the front windows: sill, head and jambs, and a shutter either side with its two ledges
  for (const [wx0, wx1] of windows) {
    box(mesh, R.wood, wx0 - 0.1, 1.0, office.z1, wx1 + 0.1, 1.1, office.z1 + 0.12, { under: true });
    box(mesh, R.wood, wx0 - 0.08, 2.0, office.z1, wx1 + 0.08, 2.1, office.z1 + 0.07, { under: true });
    box(mesh, R.wood, wx0 - 0.07, 1.1, office.z1, wx0, 2.0, office.z1 + 0.06);
    box(mesh, R.wood, wx1, 1.1, office.z1, wx1 + 0.07, 2.0, office.z1 + 0.06);
    for (const [sx0, sx1] of [
      [wx0 - 0.52, wx0 - 0.08],
      [wx1 + 0.08, wx1 + 0.52],
    ]) {
      box(mesh, R.plank, sx0, 1.08, office.z1 + 0.01, sx1, 2.02, office.z1 + 0.05);
      for (const y of [1.25, 1.85])
        box(mesh, R.wood, sx0 + 0.03, y - 0.04, office.z1 + 0.05, sx1 - 0.03, y + 0.04, office.z1 + 0.075);
    }
  }
  // the yard window's sill and head between its shutters, the door's frame and its step
  box(mesh, R.wood, office.x0 - 0.12, 1.0, 2.28, office.x0, 1.1, 3.32, { under: true });
  box(mesh, R.wood, office.x0 - 0.08, 2.0, 2.28, office.x0, 2.1, 3.32, { under: true });
  for (const [z0, z1] of [
    [3.82, 3.9],
    [4.95, 5.03],
  ])
    box(mesh, R.wood, office.x0 - 0.07, 0.14, z0, office.x0, 2.1, z1);
  box(mesh, R.wood, office.x0 - 0.08, 2.1, 3.82, office.x0, 2.2, 5.03, { under: true });
  box(mesh, R.stone, office.x0 - 0.3, 0, 3.85, office.x0 - 0.06, 0.14, 5.0, { top: R.stone });
  // rafter tails under both eaves, just under the roof's slab
  const underside = (/** @type {number} */ z) => office.ridge - slab - Math.abs(z - midZ) * slope;
  for (let x = westEnd + 0.3; x < eastEnd - 0.2; x += 0.6)
    for (const [z0, z1] of [
      [office.z1, office.z1 + overhang - 0.04],
      [office.z0, office.z0 - overhang + 0.04],
    ])
      beam(mesh, R.wood, [x, underside(z0) - 0.07, z0], [x, underside(z1) - 0.07, z1], 0.08, 0.1);
  // the bargeboards on both gable ends, a finial at each, the ridge board between
  const eaveY = office.wallH - overhang * slope - slab - 0.05;
  for (const [x, dx] of [
    [westEnd, -1],
    [eastEnd, 1],
  ]) {
    for (const z of [office.z0 - overhang, office.z1 + overhang])
      beam(mesh, R.wood, [x + dx * 0.04, eaveY, z], [x + dx * 0.04, office.ridge + 0.03, midZ], 0.05, 0.26);
    drum(mesh, R.wood, x + dx * 0.04, midZ, 6, 0.06, 0.04, office.ridge, office.ridge + 0.45, R.wood);
  }
  box(mesh, R.wood, westEnd - 0.02, office.ridge - 0.03, midZ - 0.09, eastEnd + 0.02, office.ridge + 0.07, midZ + 0.09);
  // the chimney on the back slope by the fence's gable: its stack, its cap and its pot
  box(mesh, R.stone, 9.0, office.wallH - 0.1, 2.4, 9.5, office.ridge + 0.6, 2.9, { top: R.stone });
  box(mesh, R.stone, 8.95, office.ridge + 0.6, 2.35, 9.55, office.ridge + 0.72, 2.95, { top: R.tar, under: true });
  drum(mesh, R.tar, 9.25, 2.65, 8, 0.1, 0.08, office.ridge + 0.72, office.ridge + 1.0, R.tar);
}

/** THE CREW HALL'S TIMBERS AND GEAR: its rafters under the roof, knee braces from its posts to its eaves beam, a lantern
 *  hung from the beam, two coils of rope on its far wall and a stack of crates in its back corner. */
function hallFinish(/** @type {any} */ mesh) {
  const hall = SHIPYARD.hall,
    roofAt = (/** @type {number} */ x) =>
      hall.frontH + ((hall.backH - hall.frontH) * (x - hall.x0)) / (hall.x1 - hall.x0);
  for (let z = hall.z0 + 0.6; z < hall.z1 - 0.4; z += 1.0)
    beam(
      mesh,
      R.wood,
      [hall.x1 - 0.2, roofAt(hall.x1 - 0.2) - 0.1, z],
      [hall.x0 + 0.3, roofAt(hall.x0 + 0.3) - 0.1, z],
      0.1,
      0.12,
    );
  const posts = [hall.z0 + 0.1, (hall.z0 + hall.z1) / 2 - 1.3, hall.z1 - 0.1];
  for (const z of posts)
    for (const dz of [-0.6, 0.6]) {
      if (z + dz < hall.z0 + 0.2 || z + dz > hall.z1 - 0.2) continue;
      beam(
        mesh,
        R.wood,
        [hall.x0 + 0.1, hall.frontH - 0.85, z],
        [hall.x0 + 0.1, hall.frontH - 0.24, z + dz],
        0.08,
        0.08,
      );
    }
  // the lantern on its chain from the eaves beam
  const lanternX = hall.x0 + 0.1,
    lanternZ = -1.7;
  beam(mesh, R.iron, [lanternX, hall.frontH - 0.22, lanternZ], [lanternX, 2.1, lanternZ], 0.025, 0.025);
  box(mesh, R.iron, lanternX - 0.12, 2.04, lanternZ - 0.12, lanternX + 0.12, 2.1, lanternZ + 0.12, { under: true });
  box(mesh, R.glass, lanternX - 0.08, 1.8, lanternZ - 0.08, lanternX + 0.08, 2.04, lanternZ + 0.08);
  box(mesh, R.iron, lanternX - 0.12, 1.74, lanternZ - 0.12, lanternX + 0.12, 1.8, lanternZ + 0.12, { under: true });
  // rope coils on the far wall, crates in the back corner
  for (const x of [4.95, 5.85])
    logZ(mesh, R.rope, x, 1.6, hall.z0 + 0.155, hall.z0 + 0.27, 0.32, { sides: 12, end: R.rope });
  box(mesh, R.plank, 9.55, 0, -7.2, 10.25, 0.65, -6.5, { top: R.wood });
  box(mesh, R.plank, 9.65, 0.65, -7.1, 10.15, 1.12, -6.6, { top: R.wood });
}

/** THE SHIPYARD, in its own frame: renderer.createMesh's model shape (and the collider's), under PORT_ARCHIVE. Pure. */
export function buildShipyardModel() {
  const f = faces(),
    Fe = SHIPYARD.fence,
    G = SHIPYARD.gate,
    Wl = SHIPYARD.seaWall;
  floor(f, R.sawdust, Fe.x0 + 0.05, Fe.z0 + 0.05, Fe.x1 - 0.05, Fe.z1 - 0.05);
  const fence = { h: Fe.h, rails: Fe.rails, step: 2.4 };
  fenceRun(f, Fe.x0, Fe.z0 + 0.9, Fe.x0, Fe.z1, fence); // its left
  fenceRun(f, Fe.x1, Fe.z0 + 0.9, Fe.x1, Fe.z1, fence); // its right
  fenceRun(f, Fe.x0, Fe.z1, G.x0, Fe.z1, { ...fence, ends: false }); // its front, either side of the gate
  fenceRun(f, G.x1, Fe.z1, Fe.x1, Fe.z1, { ...fence, ends: false });
  // the gate arch: its two posts, the beam over the way in, the SHIPS board hung from it
  for (const x of [G.x0, G.x1]) post(f, x, Fe.z1, G.postH, 0.26, R.wood);
  box(f, R.wood, G.x0 - 0.4, G.beamY, Fe.z1 - 0.13, G.x1 + 0.4, G.beamY + 0.24, Fe.z1 + 0.13, { under: true });
  signboard(f, R.signShips, (G.x0 + G.x1) / 2, G.beamY - 0.2 - SIGN_BOARD.h / 2, Fe.z1, G.beamY);
  // the sea wall along the back, either side of the slipway's end - stone, capped in tarred timber
  box(f, R.stone, Fe.x0, -YARD_SINK, Fe.z0 - 0.15, Wl.gap0, Wl.h, Fe.z0 + 0.35, { top: R.tar });
  box(f, R.stone, Wl.gap1, -YARD_SINK, Fe.z0 - 0.15, Fe.x1, Wl.h, Fe.z0 + 0.35, { top: R.tar });
  hullOnStocks(f);
  office(f);
  crewHall(f);
  timberYard(f);
  sheerlegs(f);
  hullWork(f);
  hullFinish(f);
  officeFinish(f);
  hallFinish(f);
  workBench(f);
  grindstone(f);
  horses(f);
  spars(f);
  caulkerAndHawser(f);
  pennant(f);
  return assemble(f, PORT_ARCHIVE);
}

/** Where the shipyard's SHIPS board hangs - its box in the yard's frame [x0, y0, z0, x1, y1, z1], grown a little (the
 *  eye's box: a press on the board reads it). */
export function shipsSignBox() {
  const { w, h } = SIGN_BOARD,
    G = SHIPYARD.gate,
    z = SHIPYARD.fence.z1,
    x = (G.x0 + G.x1) / 2,
    y = G.beamY - 0.2 - h / 2;
  return [x - w / 2 - 0.1, y - h / 2 - 0.1, z - 0.15, x + w / 2 + 0.1, y + h / 2 + 0.1, z + 0.15];
}
/** The hull on the stocks' box in the yard's frame (her keel to her stem's head, beam to beam) - a press on her opens
 *  the ships for sale. */
export function hullBox() {
  return [H.x - H.half - 0.2, H.keel, H.zStern - 0.6, H.x + H.half + 0.2, hullSheer(H.zBow) + 0.6, H.zBow + 1.0];
}
/** The crew hall's notice board's box. */
export function noticesBox() {
  const x = SHIPYARD.hall.x1 - 0.2;
  return [x - 0.2, 1.15, -6.1, x + 0.1, 2.75, -1.2];
}
