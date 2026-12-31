// @ts-check
// The gem veins in the streaming world and in dungeons: a kind of the gathering host (gatherHost.js) worked with the
// Pick-Axe under Mining, as ore is. Which stand and how rich each is comes from the law (net/gemNodes.js, net/gemVeins.js).
// Each is a rock in 3D with its stones in its gem's colour (world/gemNodeArt.js), a richer one a larger rock. It stands
// among its square's own models, or among its dungeon's moving ones, so the hosts draw it with no arm of their own.
import { DEEP_GEM_VEIN, GEM_VEIN, dungeonGemVein, gemVeins } from '../net/gemNodes.js';
import { gemMaterial } from '../net/gemVeins.js';
import { dungeonNodeKey, nodeKey } from '../net/nodeLaw.js';
import { spawnShareFor } from '../net/toolGifts.js';
import { hashKey } from '../net/wire.js';
import {
  GROUND_WHERE,
  GROUND_WHERE_WORDS,
  PROF_RANK_MAX,
  TIER_RANKS,
  fullWordsIn,
  goneIn,
  pickAxeBand,
  storesFullIn,
  tierOpen,
} from '../net/professionLaw.js';
import { createMineAct } from '../systems/mineAct.js';
import { actHelp } from '../systems/gatheringGear.js';
import { FT } from '../systems/foraging/foragingLaw.js';
import { actChecksRefusal, foragingActRefusal, foragingToolIn } from '../systems/foraging/foragingInstall.js';
import { gemNodeName, gemNodeVerb } from '../systems/professions/gemNodeWords.js';
import { GEM_PICTURE_ARCHIVE, gemPictureRecord } from '../systems/loot/gemPicture.js';
import { GEM_GRADES, gemId } from '../systems/loot/gemGrades.js';
import { noteAct } from '../systems/questlines/qlActs.js';
import { liveStat } from '../systems/statMods.js';
import { getPref } from '../systems/uiPrefs.js';
import { t } from '../systems/textManager.js';
import { noteFirstUse } from '../systems/tutorials.js';
import { GEM_MARK } from '../ui/nodeMarks.js';
import { transformedAabb } from '../render/frustum.js';
import { GEM_ROCK_BOX, gemRockModel } from '../world/gemNodeArt.js';
import { hash32 } from '../world/blockHash.js';
import { trs } from '../world/mat4.js';
import { groundAt } from '../world/terrain/terrainNature.js';
import {
  DEEP_DELVER_M,
  DUNGEON_SKIP,
  PICK_HAND,
  PROSPECT_DEEP_M,
  PROSPECT_M,
  nodePlacer,
  pickHandFrame,
} from './mineHost.js';

/** A vein's rock against the model's own two metres across, by its quality. */
export const GEM_ROCK_SCALE = Object.freeze({ sparse: 0.7, plentiful: 1, bountiful: 1.35 });
/** How deep a rock sits in its ground, as a share of its height, so none stands on a slope with air under it. */
const ROCK_SUNK = 0.08;
/** Where a rock is struck and looked at: this share of its height. */
const ROCK_LIFT = 0.55;
/** Degrees a step of a 32-bit mix is worth, so the whole mix is one full turn. */
const DEGREES_A_STEP = 360 / 2 ** 32;
/** How near a dungeon's vein is worked from, in metres. */
const DEEP_REACH_M = 2.5;
const [LEAST_X, LEAST_Y, , MOST_X, MOST_Y] = GEM_ROCK_BOX;
const ROCK_WIDTH = MOST_X - LEAST_X;
const ROCK_HEIGHT = MOST_Y - LEAST_Y;

/** @typedef {{ key: string, what: string, slot: number, tier: number, gem: string, quality: import('../net/gemVeins.js').GemQuality, local: number[], lift: number, reach?: number }} StoodVein */

const scaleOf = (/** @type {{ quality: { id: string } }} */ node) =>
  GEM_ROCK_SCALE[/** @type {keyof typeof GEM_ROCK_SCALE} */ (node.quality.id)];

/** What every gem vein says of itself wherever it stands. @param {{ slot: number, gem: string, quality: import('../net/gemVeins.js').GemQuality }} vein */
const veinFacts = ({ slot, gem, quality }) => ({
  slot,
  gem,
  quality,
  tier: quality.actTier,
  lift: ROCK_LIFT * ROCK_HEIGHT * scaleOf({ quality }),
});

/**
 * A pixel's gem veins as the client stands them, each beside a rock piece or on the stone nearest its law point, clear of
 * the nodes already `stood`. One with no such place stands nowhere.
 * @param {{ px: number, py: number, w?: number } & Omit<import('../net/gemNodes.js').GemGround, 'x' | 'y'>} place
 * @param {Parameters<typeof nodePlacer>[0]} ground the pixel's, for the placer
 * @returns {StoodVein[]}
 */
export function standGemVeins({ px, py, w, ...law }, ground) {
  const placer = nodePlacer(ground);
  return gemVeins({ x: px, y: py, ...law }).flatMap((vein) => {
    const at = placer.veinAt(vein, (ROCK_WIDTH * scaleOf(vein)) / 2, true);
    if (!at) return [];
    const key = nodeKey({ kind: GEM_VEIN, x: px, y: py, day: law.day, slot: vein.slot, w });
    return [{ ...veinFacts(vein), key, what: GEM_VEIN, local: at.local }];
  });
}

/**
 * A dungeon's gem vein as the client stands it, on the wall its ray finds, or none.
 * @param {{ dungeon: number, day: number, confirmed: boolean, prospector?: boolean, tables: any,
 *   wall: (marker: number, bearing: number) => number[] | null }} place
 * @returns {StoodVein[]}
 */
export function standDungeonGemVein({ dungeon, day, confirmed, prospector, tables, wall }) {
  const vein = dungeonGemVein({ dungeon, day, confirmed, prospector, tables });
  const local = vein && wall(vein.marker, vein.bearing);
  if (!vein || !local) return [];
  const key = dungeonNodeKey(DEEP_GEM_VEIN, { dungeon, day, slot: vein.slot });
  return [{ ...veinFacts(vein), key, what: DEEP_GEM_VEIN, local, reach: DEEP_REACH_M }];
}

/** Where a vein's rock stands, as a matrix: on its place, sunk a little, turned by its key so no two look alike. The key
 *  is mixed twice, for the veins of a square differ in one digit alone.
 *  @param {StoodVein} node */
export function gemRockMatrix(node) {
  const scale = scaleOf(node);
  const [x, y, z] = node.local;
  const turn = hash32(hashKey(node.key)) * DEGREES_A_STEP;
  return trs(x, y - ROCK_SUNK * ROCK_HEIGHT * scale, z, 0, turn, 0, scale, scale, scale);
}

/** What E does at a vein, or what it needs: a richer one asks a higher rank, as an ore of its tier does.
 *  @param {{ node: StoodVein, taken: boolean, counting: boolean, rank: number, pick: boolean, full: string | null }} asked
 *    `full` the words for no room left for the gem, or null while there is some */
export function gemVeinPlan({ node, taken, counting, rank, pick, full }) {
  const plan = { harvest: 'ore', profession: 'mining', verb: gemNodeVerb(node), ready: false };
  if (taken) return { ...plan, rest: t('gather.gem.worked', 'worked today') };
  if (counting) return { ...plan, rest: 'being counted' };
  if (!tierOpen(rank, node.tier)) {
    const needsRank = TIER_RANKS[node.tier - 1];
    return { ...plan, rest: t('gather.gem.needsRank', 'needs Mining {rank}', { rank: needsRank }), needsRank };
  }
  if (!pick) return { ...plan, rest: t('gather.gem.needsPick', 'needs a Pick-Axe') };
  if (full) return { ...plan, rest: full };
  return { ...plan, rest: t('gather.gem.rank', 'Mining {rank}', { rank }), ready: true };
}

/** Whether the player chose Prospector, by the host's reader of a profession's choices.
 *  @param {((profession: string) => Record<number, string | null>) | undefined} specs */
const isProspector = (specs) => specs?.('mining')?.[50] === 'prospector';

/**
 * The gem veins' kind in the gathering host.
 * @param {{ book: any, rockMesh?: (model: number) => Promise<any> }} deps `rockMesh` the pipeline's door to a model's mesh
 * @returns {import('./gatherHost.js').GatherKind}
 */
export function gemVeinKind({ book, rockMesh = async () => null }) {
  const isOpen = () => book.regional?.gemVeinsOpen?.() === true;
  const gone = (/** @type {StoodVein} */ node) => goneIn(book, node.key, 'ore');
  /** Whether no grade of a vein's gem has room: the service rolls which one a vein gives. @param {StoodVein} node */
  const isFull = (node) => GEM_GRADES.every((grade) => storesFullIn(book, gemMaterial(node.gem, grade)));
  /** The rocks each place stands, and the newest stand asked of it: a mesh that comes late stands in no older one.
   *  @type {WeakMap<object, { asked: number, rocks: any[] }>} */
  const places = new WeakMap();

  /**
   * One place's rocks set to its standing veins': the old ones off its list of models at once, the new ones on it as
   * their meshes come.
   * @param {object} place what the rocks belong to @param {any[]} models its list of models @param {StoodVein[]} nodes
   * @param {(node: StoodVein, gpu: any) => any} entryOf a rock as that list holds one
   */
  async function setRocks(place, models, nodes, entryOf) {
    const had = places.get(place) ?? { asked: 0, rocks: [] };
    places.set(place, had);
    const asked = ++had.asked;
    const meshes = await Promise.all(nodes.map((node) => rockMesh(gemRockModel(node.gem)).catch(() => null)));
    if (had.asked !== asked) return;
    for (const rock of had.rocks) {
      const at = models.indexOf(rock);
      if (at >= 0) models.splice(at, 1);
    }
    had.rocks = nodes.flatMap((node, i) => (meshes[i] ? [entryOf(node, meshes[i])] : []));
    models.push(...had.rocks);
  }
  const standing = (/** @type {StoodVein[]} */ nodes, /** @type {(key: string) => boolean} */ landing) =>
    nodes.filter((node) => !gone(node) || landing(node.key));

  return {
    id: 'gem',
    professions: Object.freeze(['mining']),
    nodesOf({ px, py, day, seed, w, tables, shares, info, confirmed, specs, entry, near, stood }) {
      if (seed === null || !isOpen()) return [];
      const { climate, region } = info;
      const rareShare = spawnShareFor(shares, GEM_VEIN);
      const law = {
        px,
        py,
        day,
        seed,
        w,
        tables,
        climate,
        region,
        confirmed,
        prospector: isProspector(specs),
        rareShare,
      };
      return standGemVeins(law, {
        samples: entry.samples,
        tilemap: entry.tilemap,
        locationRect: entry.locationRect ?? entry.wodSite ?? null,
        rocks: entry.rocks ?? [],
        near: near ?? [],
        beach: entry.beach ?? null,
        verge: entry.verge ?? null,
        stood,
      });
    },
    dungeonNodesOf({ dungeon, day, confirmed, specs, tables, wall }) {
      return isOpen()
        ? standDungeonGemVein({ dungeon, day, confirmed, prospector: isProspector(specs), tables, wall })
        : [];
    },
    /** Its rock is a model, so it stands no flats. */
    flatsOf: () => [],
    stood(entry, nodes, landing = () => false) {
      if (!entry?.models) return;
      setRocks(entry, entry.models, standing(nodes, landing), (node, gpu) => {
        const local = gemRockMatrix(node);
        return { gpu, local, _box: transformedAabb(GEM_ROCK_BOX, local) };
      });
    },
    stoodDungeon(dungeon, nodes, landing) {
      if (!dungeon.draws) return;
      setRocks(dungeon, dungeon.draws, standing(nodes, landing), (node, gpu) => ({
        gpu,
        object: { matrix: gemRockMatrix(node) },
      }));
    },
    gone,
    mark(node, { specs }) {
      if (gone(node)) return null;
      const size = { w: ROCK_WIDTH * scaleOf(node), h: ROCK_HEIGHT * scaleOf(node) };
      const specialisation = specs('mining')[50];
      const isDeep = node.what === DEEP_GEM_VEIN;
      if (isDeep && specialisation === 'deep-delver') return { ...size, reach: DEEP_DELVER_M };
      return isProspector(specs) ? { ...size, reach: isDeep ? PROSPECT_DEEP_M : PROSPECT_M } : size;
    },
    overworldOne: gemNodeName,
    overworldMark: () => GEM_MARK,
    nodeName: gemNodeName,
    tools: Object.freeze([FT.PickAxe]),
    goneSound: 'rubble',
    cracks: true,
    /** What a blow sheds: small rough stones of its gem. */
    chunkOf: (node, entry = null) => ({
      archive: GEM_PICTURE_ARCHIVE,
      record: gemPictureRecord(gemId(node.gem, 'chipped')),
      floor: node.local[1],
      ground:
        node.what === GEM_VEIN && entry?.samples
          ? (/** @type {number} */ x, /** @type {number} */ z) => groundAt(entry.samples, x, z)
          : null,
    }),
    where: (node) => (node.what === DEEP_GEM_VEIN ? null : actChecksRefusal(GROUND_WHERE, GROUND_WHERE_WORDS)),
    plan: (node, { entity, rank }) =>
      gemVeinPlan({
        node,
        taken: book.taken(node.key, 'ore'),
        counting: book.counting(node.key, 'ore'),
        rank: rank('mining'),
        pick: !!foragingToolIn(entity, FT.PickAxe),
        full: isFull(node) ? fullWordsIn(book) : null,
      }),
    start(node, plan, { entity, rank }) {
      const refusal = foragingActRefusal(FT.PickAxe, node.what === DEEP_GEM_VEIN ? DUNGEON_SKIP : null);
      if (refusal) return { refused: refusal };
      const help = actHelp(entity, 'gemvein');
      return {
        act: createMineAct({
          tier: node.tier,
          band:
            pickAxeBand({ intelligence: liveStat(entity, 'intelligence'), agility: liveStat(entity, 'agility') }) +
            help.steady,
          haste: help.haste,
          master: rank('mining') >= PROF_RANK_MAX,
          gentle: getPref('gentleActs') === true,
        }),
        harvest: plan.harvest,
        tool: foragingToolIn(entity, FT.PickAxe),
        profession: plan.profession,
        label: '',
        hand: (/** @type {any} */ act) => (act.tool ? { ...PICK_HAND, ...pickHandFrame(act.act.swing) } : null),
      };
    },
    answered: () => {
      noteAct('ore-mined');
      noteFirstUse('jewelcrafting');
    },
    cleanNote: () => ` (${t('gather.gem.clean', 'every strike on the glint')})`,
    title: () => t('profession.miner', 'Miner'),
  };
}
