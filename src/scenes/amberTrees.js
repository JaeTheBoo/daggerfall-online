// @ts-check
// Amber Trees in the streaming world: ordinary trees of a square's forest with drops of amber on their trunks, felled by
// Logging as every other tree is (treeHost.js). The law says how many stand and how rich each one is (net/gemNodes.js).
// A richer tree carries more drops, all round its trunk, and each drop sits on the bark of the tree the player sees.
import { AMBER_TREE, amberTrees } from '../net/gemNodes.js';
import { nodeKey } from '../net/nodeLaw.js';
import { TERRAIN_SIZE } from '../world/terrain/terrainSampler.js';
import { LPT_SCALE_MAX, lptVariety } from '../world/lowPolyTrees.js';
import { JUNGLE_MEASURES } from '../world/jungle/jungleModels.js';
import { turnedAsTree } from '../world/treeBark.js';
import { AMBER_DROP_RECORDS, GEM_NODE_ARCHIVE } from '../world/gemNodeArt.js';

/** How many drops a tree of each quality carries. About half of them show from any one side. */
export const AMBER_DROPS = Object.freeze({ sparse: 8, plentiful: 14, bountiful: 24 });
const MOST_DROPS = Math.max(...Object.values(AMBER_DROPS));

/** The steps that spread the drops over the bark: each new one falls in the widest gap the ones before it leave. */
const SPREAD = Object.freeze({ round: 0.7548776662, up: 0.569840291 });
/** The least and the most height of a drop on each sort of tree, in metres before the tree's own scale. */
const HEIGHTS = Object.freeze({
  model: Object.freeze([0.5, 2.1]),
  flat: Object.freeze([0.3, 1.35]),
});
/** Daggerfall's own tree pictures have a trunk about this far to each side of their root, in metres. */
const FLAT_TRUNK_M = 0.2;
/** How far off the bark a drop hangs, in metres, so the trunk never cuts it. */
const CLEAR_OF_BARK_M = 0.03;
/** A drop grows with its trunk, from its own size on one this wide (metres) to at most this many times it, in steps, so
 *  the trees of a square share their pictures' batches. */
const DROP_GROWTH = Object.freeze({ trunk: 0.4, most: 2.25, step: 0.25 });

/** The spots of a sort of tree, the first ones a poorer tree's. @param {readonly number[]} heights */
const spotsUp = ([least, most]) =>
  Object.freeze(
    Array.from({ length: MOST_DROPS }, (_, drop) =>
      Object.freeze({
        height: least + (most - least) * (((drop + 1) * SPREAD.up) % 1),
        angle: 2 * Math.PI * (((drop + 1) * SPREAD.round) % 1),
      }),
    ),
  );
const MODEL_SPOTS = spotsUp(HEIGHTS.model);
const FLAT_SPOTS = spotsUp(HEIGHTS.flat);

/** The spots on a plain round trunk. @param {readonly { height: number, angle: number }[]} spots @param {number} radius */
const roundTrunk = (spots, radius) =>
  spots.map(({ angle }) => /** @type {[number, number]} */ ([Math.cos(angle) * radius, Math.sin(angle) * radius]));

/** The bark of each 3D tree at MODEL_SPOTS, by the handle that stands it: found once, for every tree of it is one mesh.
 *  @type {WeakMap<object, ([number, number] | null)[]>} */
const barks = new WeakMap();
/** @param {{ bark?: (spots: typeof MODEL_SPOTS) => ([number, number] | null)[] }} model */
function barkOf(model) {
  const found = barks.get(model) ?? model.bark?.(MODEL_SPOTS) ?? null;
  if (found) barks.set(model, found);
  return found;
}

/**
 * The trunk a forest's tree draws, `{ spots, bark, scale, turn, radius }`: `bark` where each spot is across the ground
 * from the root, before the tree's `scale` and `turn`; `radius` about how wide it stands.
 * @param {any} forest a pixel's forest @param {any} flat one of its trees @param {number} px @param {number} py
 */
function trunkOf(forest, flat, px, py) {
  if (flat.jungle != null) {
    const { trunk } = JUNGLE_MEASURES[flat.jungle];
    return { spots: MODEL_SPOTS, bark: roundTrunk(MODEL_SPOTS, trunk), scale: flat.js, turn: 0, radius: trunk };
  }
  const group = forest?.groups?.get(flat.group);
  const model = group?.batch?.lptProto;
  const found = model ? barkOf(model) : null;
  if (!found)
    return { spots: FLAT_SPOTS, bark: roundTrunk(FLAT_SPOTS, FLAT_TRUNK_M), scale: 1, turn: 0, radius: FLAT_TRUNK_M };
  const reaches = found.flatMap((place) => (place ? [Math.hypot(...place)] : []));
  const radius = reaches.length ? reaches.reduce((sum, r) => sum + r, 0) / reaches.length : FLAT_TRUNK_M;
  const round = roundTrunk(MODEL_SPOTS, radius);
  return {
    spots: MODEL_SPOTS,
    bark: found.map((place, spot) => place ?? round[spot]),
    scale: (group.scales?.[flat.i] ?? 1) * LPT_SCALE_MAX,
    turn: lptVariety(px, py, flat.x, flat.z, false).yaw,
    radius,
  };
}

/** How many times its own size a drop is drawn on a trunk `radius` metres wide to each side. @param {number} radius */
function dropScale(radius) {
  const { trunk, most, step } = DROP_GROWTH;
  return Math.max(1, Math.min(most, Math.round(radius / trunk / step) * step));
}

/**
 * An Amber Tree's drops, as the gathering host stands a node's pictures: each of the four sizes in turn round the trunk.
 * @param {{ forest: any, flat: any, quality: { id: string }, px: number, py: number }} tree
 * @returns {{ archive: number, record: number, scale: number, centers: number[][] }[]}
 */
export function amberDrops({ forest, flat, quality, px, py }) {
  const { spots, bark, scale, turn, radius } = trunkOf(forest, flat, px, py);
  const count = AMBER_DROPS[/** @type {keyof typeof AMBER_DROPS} */ (quality.id)];
  const places = spots.slice(0, count).map(({ height }, spot) => {
    const [x, z] = turnedAsTree(bark[spot], turn);
    const reach = Math.hypot(x, z) || 1;
    const out = scale + CLEAR_OF_BARK_M / reach;
    return [flat.x + x * out, flat.y + height * scale, flat.z + z * out];
  });
  return AMBER_DROP_RECORDS.map((record, size) => ({
    archive: GEM_NODE_ARCHIVE,
    record,
    scale: dropScale(radius * scale),
    centers: places.filter((_, place) => place % AMBER_DROP_RECORDS.length === size),
  }));
}

/**
 * A pixel's Amber Trees as the client stands them: each at the forest's tree nearest its law point that no other node
 * holds, with its drops. A pixel whose forest has no tree left stands fewer.
 * @param {{ px: number, py: number, w?: number, forest: any, lift: number,
 *   claim: (x: number, z: number) => any } & Omit<import('../net/gemNodes.js').GemGround, 'x' | 'y'>} place
 *   `claim` takes a tree of the forest (treeHost.js treeClaims), `lift` how high up its trunk a tree is struck
 */
export function standAmberTrees({ px, py, w, forest, lift, claim, ...ground }) {
  const out = [];
  for (const { slot, u, v, gem, quality, material } of amberTrees({ x: px, y: py, ...ground })) {
    const flat = claim(u * TERRAIN_SIZE, v * TERRAIN_SIZE);
    if (!flat) break;
    out.push({
      key: nodeKey({ kind: AMBER_TREE, x: px, y: py, day: ground.day, slot, w }),
      what: AMBER_TREE,
      slot,
      tier: quality.actTier,
      material,
      gem,
      quality,
      flat,
      local: [flat.x, flat.y, flat.z],
      lift,
      drops: amberDrops({ forest, flat, quality, px, py }),
    });
  }
  return out;
}
