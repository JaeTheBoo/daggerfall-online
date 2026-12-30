// @ts-check
// Herbalism's kind in the gathering host (gatherHost.js). Each built wilderness pixel stands its day's herb patches
// (net/nodeLaw.js, the same for every client). A ground herb stands where Daggerfall's nature would stand on its tile,
// as a small cluster of its item's picture. A herb that grows on trees (herbLands.js TREE_HERBS) stands at one of the
// forest's own trees, never one Logging takes that day. A patch has one harvest, its herbs: every herb needs a Basket,
// and an uncommon or rarer one a Sickle as well. Its plaque shows the ingredient's effects as far as Alchemy reads them.
import { fallingWeather } from '../systems/weather/weatherSim.js';
import { herbPatches, nodeKey, HERB_TABLES } from '../net/nodeLaw.js';
import { spawnShareFor } from '../net/toolGifts.js';
import { TREE_HERBS } from '../net/herbLands.js';
import {
  tierOpen,
  TIER_RANKS,
  actBand,
  herbKey,
  storesFullIn,
  goneIn,
  fullWordsIn,
  GROUND_WHERE,
  GROUND_WHERE_WORDS,
} from '../net/professionLaw.js';
import { mixEffectById } from '../net/mixLaw.js';
import { natureStandsAt, insideRocks } from '../world/terrain/terrainNature.js';
import { TERRAIN_SIZE } from '../world/terrain/terrainSampler.js';
import { createHerbAct } from '../systems/herbAct.js';
import { actHelp, givingTool } from '../systems/gatheringGear.js';
import { FT } from '../systems/foraging/foragingLaw.js';
import { foragingActRefusal, foragingToolIn, actChecksRefusal } from '../systems/foraging/foragingInstall.js';
import { materialLabel } from '../systems/professions/profItems.js';
import { templateByIndex } from '../systems/item/itemTemplates.js';
import { ingredientEffectsSeen, mixEffectName, mixRank } from '../systems/mixShown.js';
import { liveStat } from '../systems/statMods.js';
import { getPref } from '../systems/uiPrefs.js';
import { WORLD_MAP_TILE_DIM } from '../world/terrain/terrainTiles.js';
import { noteAct } from '../systems/questlines/qlActs.js';
import { standTrees, forestPictures, jungleTreeMark, TREE_MARK, TRUNK_LIFT } from './treeHost.js';

/** A patch is this many of its herb's flats, spread this far (m) about its point, at this times the item's own size. */
export const PATCH_FLATS = 5;
export const PATCH_SPREAD = 0.7;
export const PATCH_SCALE = 1.6;
/** The patches whose picture is larger than an herb's, each at its own scale so it stands about as tall: the Mushroom
 *  is one of the land's own flats, and the Egg's picture is 64 pixels square. */
export const PATCH_SCALES = Object.freeze(
  new Map([
    [1610, 0.5],
    [1611, 0.6],
  ]),
);
/** A patch's glow about its point: its flats' ring and their height (m). */
export const PATCH_MARK = Object.freeze({ w: 2.2, h: 1.3 });

/**
 * The nearest of `flats` to the law's point (`lx`, `lz`, pixel-local metres) that no other node took, or null.
 * @param {Array<{ id: number, x: number, z: number }>} flats @param {Set<number>} claimed
 * @param {number} lx @param {number} lz
 */
function nearestFree(flats, claimed, lx, lz) {
  let best = null,
    bestD = Infinity;
  for (const f of flats) {
    if (claimed.has(f.id)) continue;
    const d = (f.x - lx) ** 2 + (f.z - lz) ** 2;
    if (d < bestD) {
      bestD = d;
      best = f;
    }
  }
  return best;
}

/**
 * A PIXEL'S PATCHES AS THE CLIENT STANDS THEM: the law's patches of the day, `{ key, slot, herb, tier, offSeason, local }`
 * with `local` in pixel-local metres. A ground herb stands at the tile its (u, v) falls on, where Daggerfall's nature
 * would stand, and never inside a rock piece or with its glow over a road. A tree's herb stands at the forest's tree
 * nearest its point (`tree` the flat, `lift` its trunk) that neither Logging (`loggedTrees`, its flats' ids, asked once
 * and only for a tree's herb) nor another patch took; with no free tree, it stands nowhere.
 * `seed`, `w`, `tables`, `rareShare` - the home's roll of the pixel (systems/spawnHome.js). `region` - the pixel's, read
 * on `confirmed` ground.
 * @param {{ px: number, py: number, day: number, seed?: number, w?: number, tables?: import('../net/regionalNodes.js').RegionalTables, climate: number, region?: number|null, confirmed?: boolean, seasonalEye?: boolean, rareShare?: number,
 *   samples: Float32Array, tilemap: Uint8Array, locationRect?: any, rocks?: number[][],
 *   verge?: ((x: number, z: number, reach: number) => boolean)|null, beach?: ?Float32Array,
 *   forest?: { trees: Array<{ id: number, group: string, i: number, x: number, y: number, z: number, jungle?: number }> }|null,
 *   loggedTrees?: () => Set<number> }} p
 */
export function standPatches({
  px,
  py,
  day,
  seed = day,
  w,
  tables,
  climate,
  region = null,
  confirmed = false,
  seasonalEye = false,
  rareShare = 0,
  samples,
  tilemap,
  locationRect = null,
  rocks = [],
  verge = null,
  beach = null,
  forest = null,
  loggedTrees = () => new Set(),
}) {
  const out = [];
  if (!HERB_TABLES[climate]) return out;
  const clear = verge ? (x, z) => verge(x, z, PATCH_MARK.w / 2) : null;
  /** @type {{ flats: any[], claimed: Set<number> } | null} the forest's free trees, read at the first tree's herb */
  let woods = null;
  for (const p of herbPatches({
    x: px,
    y: py,
    day,
    seed,
    tables,
    climate,
    region,
    confirmed,
    seasonalEye,
    rareShare,
  })) {
    const key = nodeKey({ kind: 'herb', x: px, y: py, day, slot: p.slot, w });
    const own = { key, slot: p.slot, herb: p.herb, tier: p.tier, offSeason: p.offSeason };
    if (TREE_HERBS.has(p.herb)) {
      woods ??= {
        flats: (forest?.trees ?? []).filter((f) => !insideRocks(rocks, f.x, f.z)),
        claimed: new Set(loggedTrees()),
      };
      const tree = nearestFree(woods.flats, woods.claimed, p.u * TERRAIN_SIZE, p.v * TERRAIN_SIZE);
      if (!tree) continue;
      woods.claimed.add(tree.id);
      out.push({ ...own, tree, local: [tree.x, tree.y, tree.z], lift: TRUNK_LIFT });
      continue;
    }
    const tx = Math.min(WORLD_MAP_TILE_DIM - 1, Math.floor(p.u * WORLD_MAP_TILE_DIM));
    const ty = Math.min(WORLD_MAP_TILE_DIM - 1, Math.floor(p.v * WORLD_MAP_TILE_DIM));
    const base = natureStandsAt(samples, tilemap, locationRect, tx, ty, clear, beach);
    if (!base || insideRocks(rocks, base.x, base.z)) continue;
    out.push({ ...own, local: [base.x, base.y, base.z] });
  }
  return out;
}
/** A patch's flats: PATCH_FLATS base positions, one at its point and the rest in a ring turned by its slot. */
export function patchFlats(patch) {
  const [x, y, z] = patch.local;
  const out = [[x, y, z]];
  for (let i = 1; i < PATCH_FLATS; i++) {
    const a = patch.slot * 1.3 + (i * 2 * Math.PI) / (PATCH_FLATS - 1);
    const r = PATCH_SPREAD * (i % 2 ? 1 : 0.6);
    out.push([x + Math.cos(a) * r, y, z + Math.sin(a) * r]);
  }
  return out;
}

/**
 * WHAT E DOES AT A PATCH, and the prompt that says it: `{ harvest, verb, rest, ready, needsRank? }`. `ready` false with
 * `rest` naming what is missing, in order: the rank (and `needsRank`), a Basket, and for an uncommon or rarer herb a
 * Sickle, then the Stores' room. Taken today, its verb says so and `rest` is empty, or "being counted".
 * @param {{ patch: any, taken: boolean, counting: boolean, rank: number, basket: boolean, sickle: boolean,
 *   storesFull: (key: string) => boolean, herbKeyOf: (t: number) => string|null, fullWords?: string }} o
 */
export function patchPlan({
  patch,
  taken,
  counting,
  rank,
  basket,
  sickle,
  storesFull,
  herbKeyOf,
  fullWords = 'Stores full',
}) {
  const name = templateByIndex(patch.herb)?.name ?? 'the herb';
  const verb = `Pick ${name}`;
  if (taken || counting)
    return { harvest: 'herbs', verb: `${name} - gathered today`, rest: counting ? 'being counted' : '', ready: false };
  if (!tierOpen(rank, patch.tier)) {
    const needsRank = TIER_RANKS[patch.tier - 1];
    return { harvest: 'herbs', verb, rest: `needs Herbalism ${needsRank}`, ready: false, needsRank };
  }
  const missing = [basket ? '' : 'a Basket', patch.tier > 1 && !sickle ? 'a Sickle' : ''].filter(Boolean);
  if (missing.length) return { harvest: 'herbs', verb, rest: `needs ${missing.join(' and ')}`, ready: false };
  const key = herbKeyOf(patch.herb);
  if (key && storesFull(key))
    return { harvest: 'herbs', verb, rest: `${fullWords} - ${materialLabel(key)}`, ready: false };
  return { harvest: 'herbs', verb, rest: `Herbalism ${rank}`, ready: true };
}

/** The Sickle in the hand for the steady hand's length: DFU's own Tanto, its idle frame. */
export const SICKLE_HAND = Object.freeze({ group: 'Weapons', templateIndex: 114, material: 0 });

/** Rain wets the herbs: rain or thunder falling on the player narrows the steady hand's window (HERB_ACT.wet). */
export const herbsWet = (weather = fallingWeather().word) => weather === 'rain' || weather === 'thunder';

/** A patch's name, its herb's ("Red Rose"): the menu's title, and its own mark on the Overworld. */
const herbNodeName = (patch) => templateByIndex(patch.herb)?.name ?? 'Herbs';

/**
 * A patch's alchemy for its plaque: each effect of its ingredient, `text` null for one Alchemy cannot read yet (by
 * the player's rank, 0 before the book says it); null for a patch whose herb mixes nothing.
 * @param {{ herb: number }} patch
 */
export function patchEffects(patch) {
  const seen = ingredientEffectsSeen(patch.herb, mixRank() ?? 0);
  if (!seen) return null;
  return seen.map((id) => ({
    text: id ? mixEffectName(id) : null,
    harmful: id ? mixEffectById(id)?.harmful === true : false,
  }));
}

/**
 * HERBALISM'S KIND in the gathering host (scenes/gatherHost.js): its patches, their pictures, the plan, the act.
 * @param {{ book: any }} deps
 * @returns {import('./gatherHost.js').GatherKind}
 */
export function herbKind({ book }) {
  const gone = (p) => goneIn(book, p.key, 'herbs');
  /** NODE-OUTLINE: each tree's pictures, made once a batch it stands in */
  const pictured = new WeakMap();
  return {
    id: 'herb',
    professions: Object.freeze(['herbalism']),
    nodesOf({ px, py, day, seed, w, tables, shares, info, confirmed, specs, entry, near }) {
      if (seed === null || !HERB_TABLES[info.climate]) return []; // no seed: the character's home rolled no patches here
      const rocks = [...(entry.rocks ?? []), ...(near ?? [])];
      const forest = entry.forest ?? null;
      // the trees Logging stands today, which a tree's herb never shares
      const loggedTrees = () =>
        new Set(
          standTrees({
            px,
            py,
            day,
            seed,
            w,
            tables,
            climate: info.climate,
            region: info.region,
            confirmed,
            jungle: info.jungle === true,
            rareShare: spawnShareFor(shares, 'tree'),
            forest,
            rocks,
          }).map((t) => t.flat.id),
        );
      return standPatches({
        px,
        py,
        day,
        seed,
        w,
        tables,
        climate: info.climate,
        region: info.region,
        confirmed,
        seasonalEye: specs('herbalism')[100] === 'seasonal-eye',
        rareShare: spawnShareFor(shares, 'herb'),
        samples: entry.samples,
        tilemap: entry.tilemap,
        locationRect: entry.locationRect ?? entry.wodSite ?? null,
        rocks,
        verge: entry.verge ?? null,
        beach: entry.beach ?? null,
        forest,
        loggedTrees,
      });
    },
    /** A ground patch's picture is its herb's item picture: a Daggerfall plant's TEXTURE.254 record, Resin's Forestry
     *  one, a new herb's found picture, cropped to the plant. A tree's herb adds none: the tree is the forest's own. */
    flatsOf(p) {
      if (p.tree) return [];
      const template = templateByIndex(p.herb);
      const archive = template?.worldTextureArchive;
      const record = template?.worldTextureRecord;
      return Number.isInteger(archive) && Number.isInteger(record)
        ? [{ archive, record, scale: PATCH_SCALES.get(p.herb) ?? PATCH_SCALE, centers: patchFlats(p) }]
        : [];
    },
    /** A tree's herb is outlined on its tree: the forest's flat, and the 3D tree that stands for it near the eye. */
    picturesOf: (p, entry) => (p.tree ? forestPictures(p, p.tree, entry, pictured) : null),
    gone,
    mark: (p) => (gone(p) ? null : p.tree ? (p.tree.jungle != null ? jungleTreeMark(p.tree) : TREE_MARK) : PATCH_MARK),
    tools: Object.freeze([FT.Sickle, FT.Basket]),
    where: () => actChecksRefusal(GROUND_WHERE, GROUND_WHERE_WORDS),
    nodeName: herbNodeName,
    overworldOne: herbNodeName,
    effectsOf: patchEffects,
    plan(p, { entity, info, rank }) {
      const plan = patchPlan({
        patch: p,
        taken: book.taken(p.key, 'herbs'),
        counting: book.counting(p.key, 'herbs'),
        rank: rank('herbalism'),
        basket: !!foragingToolIn(entity, FT.Basket),
        sickle: !!foragingToolIn(entity, FT.Sickle),
        storesFull: (key) => storesFullIn(book, key),
        fullWords: fullWordsIn(book),
        herbKeyOf: (h) => herbKey(h, info?.region ?? 0), // every origin, as the service counts
      });
      return { ...plan, profession: 'herbalism' };
    },
    start(p, plan, { entity, keyLabel = () => 'E', tool: usedTool = null, byPress = false }) {
      const used = usedTool ?? (byPress || null); // a click's or a list's press holds the act as a tool's Use does
      const refusal = foragingActRefusal(FT.Sickle);
      if (refusal) return { refused: refusal };
      const common = p.tier === 1;
      const kind = common ? 'hand' : 'steady';
      const basket = foragingToolIn(entity, FT.Basket);
      const sickle = common ? null : foragingToolIn(entity, FT.Sickle);
      // the equipped tool gives its affixes to every herb, so it wears at every herb
      const giving = givingTool(entity, 'herb');
      const help = actHelp(entity, 'herb');
      return {
        act: createHerbAct({
          kind,
          band: actBand(liveStat(entity, 'intelligence')) + help.steady,
          haste: help.haste,
          botanist: book.track('herbalism').specs?.[50] === 'botanist',
          gentle: getPref('gentleActs') === true,
          wet: herbsWet(),
        }),
        harvest: plan.harvest,
        tool: sickle ?? basket,
        wears: [...new Set([basket, sickle, giving])].filter(Boolean),
        profession: 'herbalism',
        // the steady hand's key, which E's start must hold to the end (a Use holds it itself: no key to name)
        label: kind === 'steady' && !used ? keyLabel('Interact') : '',
        hand: (a) => (a.tool?.templateIndex === FT.Sickle ? SICKLE_HAND : null),
        heldByUse: !!used && kind === 'steady',
        material: (info) => herbKey(p.herb, info?.region ?? 0),
      };
    },
    cleanNote: () => ' (unbruised)',
    /** A harvest the service answered, heard by the running quests. */
    answered() {
      noteAct('herb-gathered');
    },
    title: () => 'Herbalist',
  };
}
