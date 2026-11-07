// @ts-check
// A PORT PLACE'S PLATFORM ON THE SHORE (world/portShore.js places it): the stone the shipyard or the lighthouse stands
// on where the land under it falls away - its floor level at the highest ground under it, walled on every side down into
// the land below that (a sea wall on a beach), a coping along a wall's head where it stands high; and the shipyard's
// WAYS run on from its back down into the sea - two tarred timbers on sleepers, each sleeper on piles to the bed - so the
// hull on the stocks goes down into the water. Built in the place's own frame (y up from its floor, its front along +z,
// its back - the sea's - along -z) from its edges' ground, read at the build. Pure.
import { YARD_MESH_KIT } from './merchantYards/merchantYardModels.js';
import { PORT_ARCHIVE, PORT_REC } from './portArt.js';
import { PORT_FOOT, siteToLocation } from './portSites.js';
import { PORT_SHORE } from './portShore.js';
import { HARBOUR_FOOT } from './harbourModels.js';

const { faces, box, hexa, assemble, uvOf } = YARD_MESH_KIT;

/** In metres: how far a wall's foot runs under the land, the span its edge is read at, how high a wall must stand to
 *  carry a coping and the coping's height and reach, the ways' gauge and their timbers, the sleepers' step, the most
 *  and the least a slipway runs on past the platform, and how deep under the sea's top its foot ends. */
export const PORT_PLATFORM = Object.freeze({
  foot: 0.6,
  span: 1.6,
  copingAt: 0.7,
  coping: Object.freeze({ h: 0.22, out: 0.12, in: 0.3, up: 0.06 }),
  gauge: 1.8,
  rail: Object.freeze({ w: 0.28, h: 0.3 }),
  sleeper: Object.freeze({ step: 1.4, w: 0.24, h: 0.16, len: 2.6 }),
  pile: 0.13,
  slipMost: 16,
  slipLeast: 6,
  slipFoot: 0.9,
  step: Object.freeze({ rise: 0.2, run: 0.32, least: 0.2 }),
  ladder: Object.freeze({ gauge: 0.42, rung: 0.3, over: 0.6, least: 1 }),
  ring: Object.freeze({ step: 3.5, y: -0.45, least: 0.9 }),
});
/** Each place's gate, in its frame - the middle of its way in (x) and its width: the stair down from a platform stands
 *  there, and the lane to the town leaves it (scenes/portShoreStand.js). Its ladder down the sea wall (x) and the
 *  stretch of its back the ways take (none on the lighthouse's). */
export const PORT_GATES = Object.freeze({
  shipyard: Object.freeze({ x: 1.2, width: 3.6, ladder: 6, ways: Object.freeze([-7.2, -3.2]) }),
  lighthouse: Object.freeze({ x: 0, width: 2, ladder: 2.4, ways: null }),
});
/** A harbour building's gate: its front's middle, a stair a door wide, no ladder and no ways. */
const HARBOUR_GATE = Object.freeze({ x: 0, width: 1.6, ladder: null, ways: null });
/** A place's footprint's half extents - a port place's (PORT_FOOT) or a harbour building's (HARBOUR_FOOT, a cottage's
 *  variants its own) - or undefined. @param {string} kind @returns {{ hx: number, hz: number }|undefined} */
export const placeFoot = (kind) => /** @type {any} */ (PORT_FOOT)[kind] ?? /** @type {any} */ (HARBOUR_FOOT)[kind.replace(/\d+$/, '')];
/** A place's gate (PORT_GATES), a harbour building's its front's middle. @param {string} kind */
export const gateOf = (kind) => /** @type {any} */ (PORT_GATES)[kind] ?? HARBOUR_GATE;
/** How far a platform's stair runs out past its front for a drop at the gate `under` (0 or less): none under the least. */
export const stairRun = (/** @type {number} */ under) =>
  -under < PORT_PLATFORM.step.least ? 0 : Math.ceil(-under / PORT_PLATFORM.step.rise - 1e-9) * PORT_PLATFORM.step.run;

/** The four edges of a footprint of half extents hx, hz in the place's frame - each its two ends and its outward
 *  normal, laid so its run along the edge goes from a to b. */
const edgesOf = (/** @type {number} */ halfX, /** @type {number} */ halfZ) => [
  { a: [-halfX, -halfZ], b: [halfX, -halfZ], n: [0, 0, -1] },
  { a: [halfX, -halfZ], b: [halfX, halfZ], n: [1, 0, 0] },
  { a: [halfX, halfZ], b: [-halfX, halfZ], n: [0, 0, 1] },
  { a: [-halfX, halfZ], b: [-halfX, -halfZ], n: [-1, 0, 0] },
];

/**
 * What a platform is built from, read at the build: each edge's ground under its floor (metres under it, 0 or less) at
 * every PORT_PLATFORM.span along it, and for a shipyard its slipway's ground along its line (`slip`: under the floor, every
 * sleeper's step out from its back) and the sea's top under its floor (`sea`). `height(x, z)` the ground's y at a point of
 * the location frame, `level` the floor's y, `seaY` the sea's.
 * @param {any} site @param {(x: number, z: number) => number} height @param {number} level @param {number} seaY
 */
export function platformGround(site, height, level, seaY) {
  const foot = /** @type {{ hx: number, hz: number }} */ (placeFoot(site.kind)),
    edges = edgesOf(foot.hx, foot.hz).map(({ a, b }) => {
      const len = Math.sqrt((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])),
        n = Math.max(1, Math.ceil(len / PORT_PLATFORM.span)),
        under = [];
      for (let k = 0; k <= n; k++) {
        const [x, z] = siteToLocation(site, a[0] + ((b[0] - a[0]) * k) / n, a[1] + ((b[1] - a[1]) * k) / n);
        const groundY = height(x, z);
        under.push(Number.isFinite(groundY) ? Math.min(0, groundY - level) : 0);
      }
      return under;
    });
  const below = (/** @type {number} */ alongX, /** @type {number} */ alongZ) => {
    const [x, z] = siteToLocation(site, alongX, alongZ),
      groundY = height(x, z);
    return Number.isFinite(groundY) ? Math.min(0, groundY - level) : 0;
  };
  const gate = gateOf(site.kind);
  const out = { edges, sea: seaY - level, slip: /** @type {number[]} */ ([]), gate: below(gate.x, foot.hz + 0.6), back: gate.ladder === null ? 0 : below(gate.ladder, -foot.hz - 0.3) };
  if (site.kind === 'shipyard')
    for (let reach = PORT_PLATFORM.sleeper.step; reach <= PORT_PLATFORM.slipMost; reach += PORT_PLATFORM.sleeper.step) {
      const [x, z] = siteToLocation(site, PORT_SHORE.slip.x, -foot.hz - reach);
      const groundY = height(x, z);
      out.slip.push(Number.isFinite(groundY) ? groundY - level : out.sea - 2);
    }
  return out;
}

/** A wall's run along one edge: its face from the floor down to each sample's ground less the foot, and its coping
 *  where it stands high. */
function wallRun(/** @type {any} */ mesh, /** @type {any} */ edge, /** @type {number[]} */ under) {
  const n = under.length - 1,
    { a, b } = edge,
    out = edge.n,
    coping = PORT_PLATFORM.coping;
  const along = (/** @type {number} */ k) => [a[0] + ((b[0] - a[0]) * k) / n, a[1] + ((b[1] - a[1]) * k) / n];
  for (let k = 0; k < n; k++) {
    if (under[k] > -0.08 && under[k + 1] > -0.08) continue; // flush with the land: no wall shows
    const [x0, z0] = along(k),
      [x1, z1] = along(k + 1),
      y0 = under[k] - PORT_PLATFORM.foot,
      y1 = under[k + 1] - PORT_PLATFORM.foot;
    const corners = [
      [x0, y0, z0],
      [x1, y1, z1],
      [x1, 0, z1],
      [x0, 0, z0],
    ];
    mesh.quad(PORT_REC.seaStone, corners[0], corners[1], corners[2], corners[3], uvOf(corners[0], out), uvOf(corners[1], out), uvOf(corners[2], out), uvOf(corners[3], out), out);
    if (Math.min(under[k], under[k + 1]) > -PORT_PLATFORM.copingAt) continue;
    // the coping: a course of dressed stone along the wall's head, from a hand inside the edge to proud of its face
    const copingXs = [x0, x1, x0 + out[0] * coping.out, x0 - out[0] * coping.in],
      copingZs = [z0, z1, z0 + out[2] * coping.out, z0 - out[2] * coping.in];
    box(mesh, PORT_REC.stone, Math.min(...copingXs), -coping.h, Math.min(...copingZs), Math.max(...copingXs), coping.up, Math.max(...copingZs));
  }
}

/** The shipyard's ways down into the sea: two timbers falling from its back to under the water, sleepers under them,
 *  piles under each sleeper to the ground where it lies below. */
function slipway(/** @type {any} */ mesh, /** @type {number} */ halfZ, /** @type {{ slip: number[], sea: number }} */ below) {
  const plat = PORT_PLATFORM,
    sleeper = plat.sleeper,
    x = PORT_SHORE.slip.x,
    footY = below.sea - plat.slipFoot;
  // the run: out to the first sleeper whose ground lies under its foot, never under the least nor past the most
  let steps = below.slip.findIndex((groundY) => groundY < footY - 0.3);
  steps = steps < 0 ? below.slip.length : steps + 1;
  const len = Math.min(plat.slipMost, Math.max(plat.slipLeast, steps * sleeper.step));
  const yAt = (/** @type {number} */ out) => (footY * out) / len; // the ways' top at d out from the back
  const z0 = -halfZ;
  for (const side of [-1, 1]) {
    const railX = x + (side * plat.gauge) / 2,
      w = plat.rail.w / 2;
    const top0 = yAt(0),
      top1 = yAt(len);
    hexa(
      mesh,
      PORT_REC.tar,
      [
        [railX - w, top0 - plat.rail.h, z0],
        [railX + w, top0 - plat.rail.h, z0],
        [railX + w, top1 - plat.rail.h, z0 - len],
        [railX - w, top1 - plat.rail.h, z0 - len],
        [railX - w, top0, z0],
        [railX + w, top0, z0],
        [railX + w, top1, z0 - len],
        [railX - w, top1, z0 - len],
      ],
      { under: true },
    );
  }
  for (let k = 0; k * sleeper.step <= len; k++) {
    const out = k * sleeper.step,
      y = yAt(out) - plat.rail.h,
      z = z0 - out;
    box(mesh, PORT_REC.wood, x - sleeper.len / 2, y - sleeper.h, z - sleeper.w / 2, x + sleeper.len / 2, y, z + sleeper.w / 2, { under: true });
    const ground = k === 0 ? 0 : (below.slip[k - 1] ?? footY - 2);
    if (ground >= y - sleeper.h - 0.15) continue; // the sleeper lies on the ground
    for (const side of [-1, 1]) {
      const px = x + side * (sleeper.len / 2 - 0.2),
        pileR = plat.pile;
      box(mesh, PORT_REC.tar, px - pileR, ground - plat.foot, z - pileR, px + pileR, y - sleeper.h, z + pileR);
    }
  }
}

/** A STAIR down from the gate where the floor stands over the ground before it: steps of PORT_PLATFORM.step.rise out from the
 *  front, each a stone block down into the land. */
function stair(/** @type {any} */ mesh, /** @type {{ x: number, width: number }} */ gate, /** @type {number} */ halfZ, /** @type {number} */ under) {
  const run = stairRun(under);
  if (!run) return;
  const steps = Math.round(run / PORT_PLATFORM.step.run),
    rise = -under / steps;
  for (let k = 0; k < steps; k++)
    box(mesh, PORT_REC.stone, gate.x - gate.width / 2, under - PORT_PLATFORM.foot, halfZ + k * PORT_PLATFORM.step.run, gate.x + gate.width / 2, -(k + 1) * rise, halfZ + (k + 1) * PORT_PLATFORM.step.run, { top: PORT_REC.stone });
}
/** THE SEA FACE where the back wall stands high: an iron ladder down it to the ground and mooring rings along it, clear
 *  of the ladder and the ways. */
function seaFace(/** @type {any} */ mesh, /** @type {any} */ gate, /** @type {{ hx: number, hz: number }} */ foot, /** @type {any} */ ground) {
  const ladder = PORT_PLATFORM.ladder,
    face = -foot.hz - 0.07;
  if ((ground.back ?? 0) <= -ladder.least) {
    const bottom = ground.back - 0.1;
    for (const side of [-1, 1]) {
      const x = gate.ladder + (side * ladder.gauge) / 2;
      box(mesh, PORT_REC.iron, x - 0.025, bottom, face - 0.025, x + 0.025, ladder.over, face + 0.025, { under: true });
    }
    for (let y = -ladder.rung; y > bottom + 0.1; y -= ladder.rung)
      box(mesh, PORT_REC.iron, gate.ladder - ladder.gauge / 2, y - 0.015, face - 0.015, gate.ladder + ladder.gauge / 2, y + 0.015, face + 0.015, { under: true });
  }
  const back = ground.edges[0],
    n = back.length - 1,
    ring = PORT_PLATFORM.ring;
  for (let x = -foot.hx + ring.step / 2; x < foot.hx; x += ring.step) {
    if (Math.abs(x - gate.ladder) < 0.8 || (gate.ways && x > gate.ways[0] && x < gate.ways[1])) continue;
    const under = back[Math.max(0, Math.min(n, Math.round(((x + foot.hx) / (2 * foot.hx)) * n)))];
    if (under > -ring.least) continue;
    box(mesh, PORT_REC.iron, x - 0.04, ring.y - 0.06, -foot.hz - 0.06, x + 0.04, ring.y + 0.06, -foot.hz - 0.01, { under: true }); // its eye
    box(mesh, PORT_REC.iron, x - 0.13, ring.y - 0.24, -foot.hz - 0.11, x + 0.13, ring.y - 0.2, -foot.hz - 0.07, { under: true }); // the ring hung from it
    for (const side of [-1, 1]) box(mesh, PORT_REC.iron, x + side * 0.11 - 0.02, ring.y - 0.22, -foot.hz - 0.11, x + side * 0.11 + 0.02, ring.y - 0.04, -foot.hz - 0.07, { under: true });
  }
}

/**
 * THE PLATFORM, in the place's own frame: renderer.createMesh's model shape (and the collider's). `ground` platformGround's.
 * @param {string} kind @param {{ edges: number[][], slip: number[], sea: number, gate?: number, back?: number }} ground
 */
export function buildPortPlatform(kind, ground) {
  const foot = /** @type {{ hx: number, hz: number }} */ (placeFoot(kind)),
    mesh = faces();
  // its floor, a hair under the place's own (the stone shows where the place lays none)
  const y = -0.01,
    up = [0, 1, 0];
  const corners = [
    [-foot.hx, y, -foot.hz],
    [foot.hx, y, -foot.hz],
    [foot.hx, y, foot.hz],
    [-foot.hx, y, foot.hz],
  ];
  mesh.quad(PORT_REC.stone, corners[0], corners[1], corners[2], corners[3], uvOf(corners[0], up), uvOf(corners[1], up), uvOf(corners[2], up), uvOf(corners[3], up), up);
  edgesOf(foot.hx, foot.hz).forEach((edge, i) => wallRun(mesh, edge, ground.edges[i]));
  if (kind === 'shipyard') slipway(mesh, foot.hz, ground);
  const gate = gateOf(kind);
  stair(mesh, gate, foot.hz, ground.gate ?? 0);
  if (gate.ladder !== null) seaFace(mesh, gate, foot, ground);
  return assemble(mesh, PORT_ARCHIVE);
}

/** How far the quarter's cobbles lie over the ground (m), a path's half width, the cells they are laid in, and the
 *  plaza's slices round its heart. */
export const HARBOUR_PAVING = Object.freeze({ up: 0.05, half: 0.8, cell: 1, slices: 32 });
/** The plaza's slices' ways out, [x, z] a unit each, first to last and round. */
const PLAZA_WAYS = Object.freeze(Array.from({ length: HARBOUR_PAVING.slices + 1 }, (_, k) => {
  const turn = (2 * Math.PI * k) / HARBOUR_PAVING.slices;
  return Object.freeze([Math.cos(turn), Math.sin(turn)]);
}));
/**
 * A HARBOUR QUARTER'S PAVING (world/harbourQuarter.js planHarbour's plaza and paths): cobbles laid on the ground's own
 * heights in the frame of the quarter's heart (`plan.focus`) - x, z the location frame's less the heart's, y over `base`
 * (the ground there). The plaza in rings a cell apart, each cut in HARBOUR_PAVING.slices; a path in cells a metre long.
 * `height(x, z)` the ground's y at a point of the location frame.
 * @param {{ plaza: ?{ at: number[], r: number }, focus: number[], paths: number[][] }} plan @param {(x: number, z: number) => number} height @param {number} base
 */
export function buildHarbourPaving(plan, height, base) {
  const mesh = faces(),
    up = [0, 1, 0],
    [midX, midZ] = plan.focus;
  const corner = (/** @type {number} */ x, /** @type {number} */ z) => {
    const groundY = height(x, z);
    return [x - midX, (Number.isFinite(groundY) ? groundY : base) - base + HARBOUR_PAVING.up, z - midZ];
  };
  const lay = (/** @type {number[][]} */ points) =>
    mesh.quad(PORT_REC.cobble, points[0], points[1], points[2], points[3], uvOf(points[0], up), uvOf(points[1], up), uvOf(points[2], up), uvOf(points[3], up), up);
  if (plan.plaza) {
    const [atX, atZ] = plan.plaza.at,
      rings = Math.max(1, Math.ceil(plan.plaza.r / HARBOUR_PAVING.cell));
    for (let ring = 0; ring < rings; ring++) {
      const inner = (plan.plaza.r * ring) / rings,
        outer = (plan.plaza.r * (ring + 1)) / rings;
      for (let k = 0; k < HARBOUR_PAVING.slices; k++) {
        const [fromX, fromZ] = PLAZA_WAYS[k],
          [toX, toZ] = PLAZA_WAYS[k + 1];
        // out, then round: the same turn as a path's cells (along, then across)
        lay([corner(atX + fromX * inner, atZ + fromZ * inner), corner(atX + fromX * outer, atZ + fromZ * outer), corner(atX + toX * outer, atZ + toZ * outer), corner(atX + toX * inner, atZ + toZ * inner)]);
      }
    }
  }
  for (const [startX, startZ, endX, endZ] of plan.paths) {
    const len = Math.sqrt((endX - startX) ** 2 + (endZ - startZ) ** 2);
    if (len < 1e-6) continue;
    const steps = Math.max(1, Math.ceil(len / HARBOUR_PAVING.cell)),
      across = [(-(endZ - startZ) / len) * HARBOUR_PAVING.half, ((endX - startX) / len) * HARBOUR_PAVING.half];
    for (let k = 0; k < steps; k++) {
      const from = [startX + ((endX - startX) * k) / steps, startZ + ((endZ - startZ) * k) / steps],
        to = [startX + ((endX - startX) * (k + 1)) / steps, startZ + ((endZ - startZ) * (k + 1)) / steps];
      lay([corner(from[0] - across[0], from[1] - across[1]), corner(to[0] - across[0], to[1] - across[1]), corner(to[0] + across[0], to[1] + across[1]), corner(from[0] + across[0], from[1] + across[1])]);
    }
  }
  return assemble(mesh, PORT_ARCHIVE);
}
