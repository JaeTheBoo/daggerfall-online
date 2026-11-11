// @ts-check
// ═══════════════════════════════════════════════════════════════════
// PROF4 (2026-09-28, Mac: "Continue") - LOGGING IN THE STREAMING WORLD
// (bible/06-Systems/Professions-Arc.md 4.2, 5.2, 6, 25): Logging's KIND
// in the one gathering host (scenes/gatherHost.js).
//
//   THE TREES ARE THE FOREST'S. A built pixel keeps its tree flats -
//   Daggerfall's own nature flats (world/terrain/terrainNature.js, one seeded
//   layout every client stands the same) whose record World of
//   Daggerfall names a Tree (TREE_RECORDS, its LocationHelper table by
//   the climate's summer archive; a winter archive is its summer
//   archive's records under snow). The day's trees (net/nodeLaw.js - the
//   clock's) each stand AT the tree flat nearest their law point, one
//   node a flat: the player chops a tree of the forest.
//   FELLED, for the rest of the character's UTC day: the tree's own flat
//   is sunk below the ground in its batch (the batch rewritten in place,
//   render/renderer.js moveBillboardBatch) and its STUMP stands - the
//   archive's Tree Trunk (STUMP_RECORD) where World of Daggerfall names
//   one. As its last chop lands it FALLS: the tree itself - its 3D tree
//   near the eye, its picture farther off - turned about its root away
//   from the player (scenes/treeFall.js), and where it strikes the ground
//   it breaks into logs, branches, leaves and dust. The logs lie until
//   walked over - a sight: they were the Stores' the moment the service
//   answered.
//   THE ACT. Foraging's checks with the Wood-Axe's lines; the machine is
//   systems/chopAct.js. Each chop lands where the look meets the trunk
//   (scenes/gatherContact.js), and the cut it opens is drawn on the
//   trunk and deepens as it is worked.
// ═══════════════════════════════════════════════════════════════════
import { trees, nodeKey, WOOD_TABLES } from '../net/nodeLaw.js';
import { FELLED } from '../ai/cover.js';   // AUDIT TACT B1: a felled tree is no cover
import { drawnCentre } from './floraSeat.js';   // FLORA-GROUND, THE RINGS: a tree drawn on its pixel's ring
import { createTreeShake } from './treeShake.js';   // a struck tree shudders
import { createTreeFalls, FALL } from './treeFall.js';   // a felled tree comes down and breaks apart
import { trunkContact } from './gatherContact.js';   // where the axe meets the trunk
import { GATHER_ART_ARCHIVE, GATHER_ART, GATHER_ART_SIZE } from '../systems/gatherDebrisArt.js';
import { groundAt } from '../world/terrain/terrainNature.js';
import { tierOpen, TIER_RANKS, woodAxeBand, chopsFor, storesFullIn, goneIn, fullWordsIn, GROUND_WHERE, GROUND_WHERE_WORDS, CHOP_ACT } from '../net/professionLaw.js';
import { createChopAct } from '../systems/chopAct.js';
import { FT } from '../systems/foraging/foragingLaw.js';
import { foragingActRefusal, foragingToolIn, actChecksRefusal } from '../systems/foraging/foragingInstall.js';
import { materialLabel } from '../systems/professions/profItems.js';
import { liveStat } from '../systems/statMods.js';
import { getPref } from '../systems/uiPrefs.js';
import { TERRAIN_SIZE } from '../world/terrain/terrainSampler.js';
import { JUNGLE_MEASURES, FOOT_TOP } from '../world/jungle/jungleModels.js';   // AUDIT BANTHA1 TREE-3: a jungle tree's mark
import { insideRocks, TREE_RECORDS, isTreeRecord, FOREST } from '../world/terrain/terrainNature.js';   // NODE-CLEAR: the rock check's one home; FOREST1: and the Tree records', and what the woods are
import { noteAct } from '../systems/questlines/qlActs.js';   // QL11: the features' acts, heard by the running quests

/** World of Daggerfall's Tree records (FOREST1: their home is world/terrain/terrainNature.js, where the forests read them). */
export { TREE_RECORDS, isTreeRecord };
/** The stump a felled tree leaves: the archive's Tree Trunk (record 19) where the table names one; the logs at its foot
 *  the archive's Logs (record 31) where it has them. */
export const STUMP_RECORD = 19;
export const STUMP_ARCHIVES = Object.freeze([504, 506, 508, 510]);
/** How long a felled tree takes to strike the ground (s): the felling's sound is cut to it (tools/gatherSfx.mjs). */
export const FALL_S = FALL.s;
/** How near the felled tree's logs are taken by the feet (m) - scenes/treeFall.js DEBRIS's. */
export const LOGS_TAKE_M = 1.3;
/** Where a tree is struck: the trunk, this high above its root. */
export const TRUNK_LIFT = 1.2;
/** NODE-MARKS: a tree's glow about its root (m) - up its trunk, not its crown. */
export const TREE_MARK = Object.freeze({ w: 2.6, h: 3.4 });
/** AUDIT BANTHA1 TREE-3: A JUNGLE TREE'S MARK stands outside what the tree draws about its root - its trunk at its scale,
 *  and where its crown hangs to the ground (the banyan's roots, the flame tree's curtains) its foot - and this much more
 *  (m): the mark's 0.6 m (render/nodeGlow.js NODE_GLOW_PULL) stood it inside a jungle trunk, 90-100% of it hidden. */
export const JUNGLE_MARK_CLEAR = 0.6;
const _jungleMarks = new Map();
/** A jungle tree's mark (made once a species and scale). @param {{ jungle: number, js: number }} flat */
export function jungleTreeMark(flat) {
  const key = flat.jungle * 1000 + Math.round(flat.js * 100);
  let m = _jungleMarks.get(key);
  if (!m) {
    const t = JUNGLE_MEASURES[flat.jungle], hung = t.crownFrom <= FOOT_TOP;
    m = Object.freeze({ w: TREE_MARK.w, h: TREE_MARK.h, pull: (hung ? t.foot : t.trunk) * flat.js + JUNGLE_MARK_CLEAR });
    _jungleMarks.set(key, m);
  }
  return m;
}
/** The Wood-Axe in the hand (FORAGE0 14.1): DFU's own War Axe, its chop StrikeDownRight's frames. */
export const AXE_HAND = Object.freeze({ group: 'Weapons', templateIndex: 128, material: 0, tool: 'woodaxe' });   // the war axe's, till the Wood-Axe's own frames are in
const CHOP_FRAMES = 5;
/** A trunk's half-width, metres: a share of its tree's height, within these bounds - the Wood-Axe's edge stops at its
 *  side, so a thick trunk takes the blow earlier in the swing than a thin one. */
export const TRUNK_R = Object.freeze({ share: 0.035, min: 0.12, max: 0.9 });
/** A tree's trunk half-width (`entry` its pixel's, for its forest's flat): a jungle tree's measured, else its height's. */
export function treeTrunkRadius(n, entry = null) {
  const flat = n?.flat;
  const clamp = (radius) => Math.max(TRUNK_R.min, Math.min(TRUNK_R.max, radius));
  if (flat?.jungle != null && JUNGLE_MEASURES[flat.jungle]) return clamp(JUNGLE_MEASURES[flat.jungle].trunk * (flat.js ?? 1));
  const group = entry?.forest?.groups?.get(flat?.group);
  const height = group?.size?.h ? group.size.h * (group.scales?.[flat.i] ?? 1) : 0;
  return height > 0 ? clamp(height * TRUNK_R.share) : 0.25;
}
/** The chips a landed chop throws: fresh wood, the gathering's own picture (systems/gatherDebrisArt.js). */
export const CHIPS = Object.freeze({ archive: GATHER_ART_ARCHIVE, record: GATHER_ART.chip, size: GATHER_ART_SIZE.chip });
/** The cut on the trunk: as wide as a chop's bite when it opens, this much wider and taller when the tree is felled. */
export const NOTCH_GROW = Object.freeze({ w: 1.4, h: 1.2 });
/** The cut's place on the trunk, its pixel's frame: on the wood's face at the cut's bearing and height. Pure. */
export function notchPlace(root, notch, radius) {
  const out = radius + 0.03;
  return [root[0] + Math.sin(notch.a) * out, root[1] + notch.h, root[2] + Math.cos(notch.a) * out];
}
/** The hand's frame for a swing's phase (1 just struck, 0 none) - Idle between chops. */
export const axeHandFrame = (swing) => (swing > 0 ? { state: 'StrikeDownRight', frame: Math.min(CHOP_FRAMES - 1, Math.floor((1 - swing) * CHOP_FRAMES)) } : { state: 'Idle', frame: 0 });

/**
 * A PIXEL'S TREES AS THE CLIENT STANDS THEM: the law's trees of the day, each at the unclaimed forest tree flat nearest
 * its law point - `{ key, what: 'tree', slot, tier, material, rare, flat, local, lift }`, `local` pixel-local metres,
 * `flat` the forest flat it is (`{ id, group, i, x, y, z }`). A pixel whose forest holds no tree flat stands none.
 * NODE-CLEAR (AUDIT 2026-10-01 part four): never a flat inside a rock piece (`rocks`, the pixel's) - the next outside.
 * FOREST1 (AUDIT FOREST1 F3): under Real forests a flat carries how wooded its tile is (`wood`), and the day's trees
 * stand at the woods' own (FOREST.woods and over) wherever the pixel has any - the plains' lone trees stand only where
 * a pixel has no wood at all. DFU's scatter carries no `wood`, and every flat of it is the nearest's to take.
 * WW-C1: `region` - the pixel's, a forest province's richness on confirmed ground (net/nodeLaw.js nodeSlots). AUDIT TESA II
 * J5: `jungle` - a jungle zone's pixel past the Bay (gatherHost.js withJungleWord), the jungle's trees on confirmed ground.
 * @param {{ px: number, py: number, day: number, climate: number, region?: number|null, confirmed?: boolean, jungle?: boolean,
 *   forest?: { trees: Array<{ id: number, group: string, i: number, x: number, y: number, z: number, wood?: number }> }|null,
 *   rocks?: number[][] }} p
 */
export function standTrees({ px, py, day, climate, region = null, confirmed = false, jungle = false, forest = null, rocks = [] }) {
  const out = [];
  const all = forest?.trees ?? [];
  if (!WOOD_TABLES[climate] || !all.length) return out;
  const woods = all.filter((f) => (f.wood ?? 0) >= FOREST.woods);   // FOREST1 (F3)
  // NODE-CLEAR (AUDIT 2026-10-01 part four): never a tree inside a rock piece, where no look reaches it - asked once a
  // flat, not once a flat a tree (JUNGLE-WOODS: the jungle's 48 trees a day over its ~5,400 tree flats)
  const flats = (woods.length ? woods : all).filter((f) => !insideRocks(rocks, f.x, f.z));
  const claimed = new Set();
  for (const t of trees({ x: px, y: py, day, climate, region, confirmed, jungle })) {   // AUDIT TESA II J5: the jungle's past the Bay, on its confirmed word
    const lx = t.u * TERRAIN_SIZE, lz = t.v * TERRAIN_SIZE;
    let best = null, bestD = Infinity;
    for (const f of flats) {
      if (claimed.has(f.id)) continue;
      const d = (f.x - lx) ** 2 + (f.z - lz) ** 2;
      if (d < bestD) { bestD = d; best = f; }
    }
    if (!best) break;
    claimed.add(best.id);
    out.push({
      key: nodeKey({ kind: 'tree', x: px, y: py, day, slot: t.slot }), what: 'tree', slot: t.slot, tier: t.tier, material: t.material,
      rare: t.rare, flat: best, local: [best.x, best.y, best.z], lift: TRUNK_LIFT,
    });
  }
  return out;
}

/** LPT1 (bible/07-Rendering/Low-Poly-Trees.md): counts every sinking and standing of a wood's flats, so the near set of
 *  3D trees (systems/lowPolyTreesAssets.js `frame`'s `stamp`) is gathered again the frame a tree goes or comes back. */
export const FOREST_STAMP = { n: 0 };

/**
 * THE FELLED TREES SUNK: each forest group's flats rewritten in place, the felled ones' below the ground by their height
 * and a metre, the rest where they grew - so a day's turn stands yesterday's felled trees again. FLORA-GROUND, THE
 * RINGS: each drawn on the ground its pixel draws (`g.lift`, scenes/floraSeat.js drawnCentre - the one law the ring's
 * seat draws by), its place the walk ground's.
 * @param {{ groups: Map<string, { batch: any, centers: number[][], size: { w: number, h: number }, sunkN?: number }> }} forest
 * @param {Set<string>} sunk `${group}#${i}` of every flat felled
 * @param {{ moveBillboardBatch: (b: any, c: number[][]) => boolean }} renderer
 */
export function sinkFelled(forest, sunk, renderer) {
  for (const [gk, g] of forest.groups) {
    if (!g.batch) continue;
    const had = g.sunkN ?? 0;
    let n = 0;
    const centers = g.centers.map((c, i) => {
      const felled = sunk.has(`${gk}#${i}`);
      if (felled) FELLED.add(c); else FELLED.delete(c);   // AUDIT TACT B1: the tree's cover (ai/cover.js) - a felled one is no cover, a regrown one is
      if (felled) n++;
      return drawnCentre(g, c, i, felled);   // FLORA-GROUND, THE RINGS: on the ground its pixel draws, a felled one under it (scenes/floraSeat.js)
    });
    if (n === 0 && had === 0) continue;   // nothing felled here, then or now: the batch as it was built
    renderer.moveBillboardBatch(g.batch, centers);
    g.sunkN = n;
    FOREST_STAMP.n++;   // LPT1: a tree felled or stood again - the near 3D trees are gathered anew
  }
}

/** A tree's plan: what E does at it, or what it needs (a rank short: the rank, `needsRank` - VEIN-NEED). CAP-OFF: no day's
 *  cap - a tree is felled once a character a day, and that is the whole of the day's bound. */
export function treePlan({ node, taken, counting, rank, axe, storesFull, lumberjack = false, fullWords = 'Stores full' }) {   // BAG1: `fullWords` the book's
  const name = materialLabel(node.material).replace(/ Log$/, '');
  const verb = `Chop ${name}`;
  const rankWord = `Logging ${rank} - ${chopsFor(node.tier, lumberjack)} chops`;   // AUDIT 30 A8: a Lumberjack's two fewer, as the act counts them
  if (taken || counting) return { harvest: 'logs', verb, rest: 'felled today', ready: false };
  if (!tierOpen(rank, node.tier)) return { harvest: 'logs', verb, rest: `needs Logging ${TIER_RANKS[node.tier - 1]}`, ready: false, needsRank: TIER_RANKS[node.tier - 1] };
  if (!axe) return { harvest: 'logs', verb, rest: 'needs a Wood-Axe', ready: false };
  if (storesFull(node.material)) return { harvest: 'logs', verb, rest: `${fullWords} - ${materialLabel(node.material)}`, ready: false };
  return { harvest: 'logs', verb, rest: rankWord, ready: true };
}

/**
 * LOGGING'S KIND in the gathering host: the trees, their stumps, the plan, the act, the fall.
 * @param {{ book: any, renderer?: any, flatBatchAabb?: (c: number[][], s: any) => number[],
 *   getTexture?: (a: number) => Promise<any>, billboardSize?: (t: any, r: number) => { w: number, h: number },
 *   uploadRecord?: (a: number, r: number) => void }} deps
 * @returns {import('./gatherHost.js').GatherKind}
 */
export function treeKind({ book, renderer = null, getTexture = null, uploadRecord = null }) {
  /** the trees coming down and the pieces they broke into (scenes/treeFall.js) */
  const fallen = createTreeFalls({ renderer, getTexture, uploadRecord });
  /** each pixel's felled trees as last sunk (its `group#i` keys), so a tree that lands is sunk with them */
  const sunkOf = new WeakMap();
  /** the trees whose fall is still in the air: they stand until they land */
  const inFall = new Set();
  /** the pixels torn down - a cut's picture whose texture came after its pixel went is never stood */
  const torn = new WeakSet();
  /** NODE-OUTLINE: each tree's pictures, made once a batch it stands in (none made a frame) */
  const pictured = new WeakMap();
  const shake = createTreeShake(renderer);
  /** An act's cut taken off the trunk. */
  function dropCut(a) {
    const m = a?.cutMark;
    if (!m) return;
    m.gone = true;
    a.cutMark = null;
    if (!m.batch) return;
    const i = m.entry.batches.indexOf(m.batch);
    if (i >= 0) m.entry.batches.splice(i, 1);
    renderer?.destroyBatch(m.batch);
  }
  /** The cut of the act whose tree is falling, taken off as it comes down. */
  let felledCut = null;
  return {
    id: 'tree',
    professions: Object.freeze(['logging']),
    nodesOf({ px, py, day, info, confirmed, entry, near }) {
      return standTrees({ px, py, day, climate: info.climate, region: info.region, confirmed, jungle: info.jungle === true, forest: entry.forest ?? null, rocks: [...(entry.rocks ?? []), ...(near ?? [])] });   // NODE-CLEAR; ROCK-NEAR; AUDIT TESA II J5
    },
    /** A standing tree is the forest's own flat: the node adds none. */
    flatsOf: () => [],
    /** A felled tree's stump, where the archive has one. */
    goneFlatsOf(n, entry) {
      const f = entry?.forest;
      if (!f) return [];
      const base = n.flat?.base ?? f.base, archive = n.flat?.archive ?? f.archive;   // ECOTONE1: a border tree's own climate's stump
      if (!STUMP_ARCHIVES.includes(base)) return [];
      return [{ archive, record: STUMP_RECORD, scale: 1, centers: [n.local] }];
    },
    /** The pixel's felled trees sunk in their batches (and yesterday's stood again). */
    /** @param {any} entry @param {any[]} nodes @param {(key: string) => boolean} [landing] */
    stood(entry, nodes, landing = () => false) {
      const f = entry?.forest;
      if (!f?.groups || !renderer) return;
      // taken or being counted - never a tree whose felling chop is still in the air (the gathering host's `landing`),
      // nor one still coming down: it stands until it strikes the ground, whatever stands its pixel again meanwhile
      const sunk = new Set(nodes.filter((n) => goneIn(book, n.key, 'logs') && !landing(n.key) && !inFall.has(n.key)).map((n) => `${n.flat.group}#${n.flat.i}`));
      sunkOf.set(entry, sunk);
      sinkFelled(f, sunk, renderer);
    },
    gone: (n) => goneIn(book, n.key, 'logs'),
    goneSound: 'fall',   // the tree heard coming down, its ground struck as it lands (scenes/treeFall.js FALL)
    mark: (n) => (goneIn(book, n.key, 'logs') ? null : n.flat?.jungle != null ? jungleTreeMark(n.flat) : TREE_MARK),   // NODE-MARKS: a standing tree; a felled one's stump none; AUDIT BANTHA1 TREE-3: a jungle tree's outside its trunk
    /** NODE-OUTLINE (render/nodeGlint.js): a standing tree's picture is its forest's own flat - and near the eye the 3D
     *  tree that stands for it, found by the flat's centre (the very array its pixel's tree set holds). */
    picturesOf(n, entry) {
      const g = entry?.forest?.groups?.get(n.flat?.group);
      const c = g?.centers?.[n.flat.i];
      if (!g?.batch || !c) return null;
      let p = pictured.get(n);
      if (!p || p[0].batch !== g.batch || p[0].center !== c) pictured.set(n, (p = [{ batch: g.batch, first: n.flat.i, count: 1, centers: [c], center: c, entry }]));
      return p;
    },
    tools: Object.freeze([FT.WoodAxe]),   // TOOL-USE: the Wood-Axe's Use at a tree is E there
    /** A chop landed: the tree shudders away from the one who struck it, and throws chips from the cut. */
    struck(a, eye) {
      if (a?.world && eye) shake.start([a.world[0], a.world[1] - (a.node.lift ?? TRUNK_LIFT), a.world[2]], eye);
    },
    chips: true,
    chunkOf: (n, entry = null) => ({ ...CHIPS, floor: n.local[1], ground: entry?.samples ? (x, z) => groundAt(entry.samples, x, z) : null }),
    /** Where the axe meets the trunk now: the look against the trunk's cylinder from its root, within the swing's reach. */
    contact(a, eye, dir) {
      const root = [a.world[0], a.world[1] - (a.node.lift ?? TRUNK_LIFT), a.world[2]];
      return trunkContact(eye, dir, root, { radius: (a.trunk ?? 0.25) + 0.06, low: CHOP_ACT.low, high: CHOP_ACT.high, reach: 4.5 });
    },
    /** The cut on the trunk, stood once it opens and grown as it deepens - its pixel's own batch while the act plays. */
    actFrame(a, _dt, { entry }) {
      const st = a.act?.state;
      if (!st?.notch || !entry || !renderer || torn.has(entry)) return;
      const root = a.node.local;
      const size = { w: GATHER_ART_SIZE.notch.w * (1 + (NOTCH_GROW.w - 1) * st.depth), h: GATHER_ART_SIZE.notch.h * (1 + (NOTCH_GROW.h - 1) * st.depth) };
      const at = notchPlace(root, st.notch, a.trunk ?? 0.25);
      at[1] -= size.h / 2;   // the picture stands on its foot: its middle at the cut
      if (!a.cutMark) {
        a.cutMark = { entry, batch: null, at };
        if (!getTexture) return;
        getTexture(GATHER_ART_ARCHIVE).then((t) => {
          const m = a.cutMark;
          if (!m || m.gone || !t || GATHER_ART.notch >= t.recordCount || torn.has(entry)) return;
          uploadRecord?.(GATHER_ART_ARCHIVE, GATHER_ART.notch);
          const b = renderer.createBillboardBatch(GATHER_ART_ARCHIVE, GATHER_ART.notch, { ...size }, [m.at], { dynamic: true });
          b._box = [root[0] - 2, root[1] - 1, root[2] - 2, root[0] + 2, root[1] + 4, root[2] + 2];
          b.noShadow = true;
          entry.batches.push(b);
          m.batch = b;
        }, () => {});
        return;
      }
      a.cutMark.at = at;
      const b = a.cutMark.batch;
      if (!b) return;
      b.size = size;
      renderer.moveBillboardBatch?.(b, [at]);
    },
    /** The act let go: its cut closes over (the tree stands whole, as for every other player). A felled tree's cut goes
     *  as it falls. */
    actEnded(a, done) {
      if (!done) return dropCut(a);
      if (felledCut && felledCut !== a) dropCut(felledCut);
      felledCut = a;
    },
    where: () => actChecksRefusal(GROUND_WHERE, GROUND_WHERE_WORDS),   // SETTLE-SAID
    /** PROF-MENU: the menu's title - the tree its wood is. */
    nodeName: (n) => `${materialLabel(n.material).replace(/ Log$/, '')} Tree`,
    plan(n, { entity, rank, specs }) {
      const plan = treePlan({
        node: n, taken: book.taken(n.key, 'logs'), counting: book.counting(n.key, 'logs'), rank: rank('logging'),
        lumberjack: specs?.('logging')?.[50] === 'lumberjack',
        axe: !!foragingToolIn(entity, FT.WoodAxe), storesFull: (key) => storesFullIn(book, key), fullWords: fullWordsIn(book),   // STORES-ROOM: every origin, as the service counts
      });
      return { ...plan, profession: 'logging' };
    },
    start(n, plan, ctx) {
      const { entity, rank, specs } = ctx;
      const refusal = foragingActRefusal(FT.WoodAxe);
      if (refusal) return { refused: refusal };
      return {
        act: createChopAct({
          tier: n.tier, rank: rank('logging'), lumberjack: specs('logging')[50] === 'lumberjack',
          band: woodAxeBand({ intelligence: liveStat(entity, 'intelligence'), strength: liveStat(entity, 'strength') }),
          gentle: getPref('gentleActs') === true,
        }),
        harvest: plan.harvest, tool: foragingToolIn(entity, FT.WoodAxe), profession: 'logging', label: '',
        material: n.material,   // AUDIT BAG1 B4: the logs the tree is, for the held count
        trunk: treeTrunkRadius(n, ctx.entry),   // the edge stops at its side
        // its edge onto the place it was aimed while a chop is in the air; at rest the axe stands where it rests
        hand: (a) => (a.tool ? { ...AXE_HAND, ...axeHandFrame(a.act.swing), ...(a.act.swing > 0 ? { swing: a.act.swing, target: a.act.state?.at ? { at: a.act.state.at, r: 0 } : { at: a.world, r: a.trunk } } : {}) } : null),
      };
    },
    /** THE FALL, as the last chop lands (scenes/gatherHost.js fallNow): the tree comes down away from the player (`from`,
     *  the world's; `tr` its pixel's translation) and breaks apart where it strikes; it stands until then. */
    felled(n, { entry, from, tr }) {
      const f = entry?.forest;
      const g = f?.groups?.get(n.flat.group);
      if (!renderer || !g?.batch || !entry || torn.has(entry)) return;
      const c = g.centers[n.flat.i];
      if (!c) return;   // a flat its wood no longer has (the pixel stood again under the ask)
      const height = (g.size?.h ?? 6) * (g.scales?.[n.flat.i] ?? 1);
      const flatKey = `${n.flat.group}#${n.flat.i}`;
      if (felledCut?.node?.key === n.key) {
        dropCut(felledCut);
        felledCut = null;
      }
      inFall.add(n.key);
      // the standing tree stays up until its fall strikes the ground (the pixel stood again under the ask stood it)
      const sunk = new Set(sunkOf.get(entry) ?? []);
      sunk.delete(flatKey);
      sunkOf.set(entry, sunk);
      sinkFelled(f, sunk, renderer);
      fallen.fall({
        key: n.key, entry, height, root: [c[0] + tr[0], c[1] + tr[1], c[2] + tr[2]], local: [...c], from,
        ground: entry.samples ? (x, z) => groundAt(entry.samples, x, z) : null,
        onLanded: () => {
          inFall.delete(n.key);
          if (torn.has(entry)) return;
          const now = new Set(sunkOf.get(entry) ?? []);
          now.add(flatKey);
          sunkOf.set(entry, now);
          sinkFelled(f, now, renderer);
        },
      });
    },
    /** Every frame: the falls come down and the pieces fly, lie and sink; a log is taken when walked over, heard gathered
     *  up (`say`, the host's ear). */
    frame(dt, { feet, translation, say = null }) {
      shake.frame(dt);
      fallen.frame(dt, { feet, translation, say });
    },
    /** A FELL REFUSED - the fall is the act's end's (scenes/gatherHost.js fallNow), so a harvest the service refuses, or
     *  a kept one let go, stands its tree again: its fall and its pieces go with it, never a tree over its own fall. */
    refused(key) {
      if (typeof key !== 'string') return;
      inFall.delete(key);
      fallen.refused(key);
      if (felledCut?.node?.key === key) {
        dropCut(felledCut);
        felledCut = null;
      }
    },
    /** A pixel torn down: its falls, its pieces and any cut on it went with its batches. */
    dropped(entry) {
      torn.add(entry);
      fallen.dropped(entry);
    },
    cleanNote: () => ' (every chop a Clean Cut)',
    /** QL11: a tree's logs the service answered (the host's one answer to a harvest: the act's own, or a kept one's). */
    answered() { noteAct('wood-chopped'); },   // QL11: wood chopped
    title: () => 'Woodcutter',
  };
}
