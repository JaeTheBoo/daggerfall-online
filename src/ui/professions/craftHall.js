// @ts-check
// What a crafter needs to see while working: the stations of each craft, a track's progress bar, whether a first-time
// bonus is spent or still owed, and what raises each track. Pure functions over the professions book's state. The craft
// windows (profPages.js) and the Professions page (professionsPage.js) draw them.
import {
  PROFESSIONS,
  trackXpForRank,
  PROF_RANK_MAX,
  trackOf,
  topTierOf,
  harvestXp,
  HARVEST_XP_PER_TIER,
  smeltXp,
  herbXpTier,
  haulTier,
  HIDES,
  tierOpen,
  craftLimitOf,
} from '../../net/professionLaw.js';
import {
  RECIPES,
  recipeOpen,
  craftXp,
  cookXp,
  masonXp,
  firstMakesOf,
  firstMakesSpent,
  firstCraftKey,
  firstPayOf,
  CRAFT_XP_PER_TIER,
} from '../../net/recipeLaw.js';
import { DISENCHANT_XP } from '../../net/alchemyLaw.js';
import { MIX_XP } from '../../net/mixLaw.js';
import { material, VEIN_TABLES, dungeonVeinTable, WOOD_TABLES, PINE_WOOD } from '../../net/nodeLaw.js';
import { REGIONAL_MATERIALS } from '../../net/regionalNodes.js';
import { MOTHERLODE_TIER } from '../../net/motherlodeLaw.js';
import { CLIMATES } from '../../formats/mapsTables.js';
import { t } from '../../systems/textManager.js';

/** The track each station raises, keyed as profPages.js STATIONS. */
export const STATION_TRACKS = Object.freeze({
  forge: trackOf('smithing'),
  anvil: trackOf('smithing'),
  'temper-anvil': trackOf('smithing'),
  jeweller: trackOf('jewelcrafting'),
  workbench: trackOf('carpentry'),
  mason: trackOf('masonry'),
  loom: trackOf('outfitting'),
  'temper-loom': trackOf('outfitting'),
  fire: trackOf('cooking'),
  alchemy: trackOf('alchemy'),
  enchant: trackOf('enchanting'),
});
/** The stations of a craft, a key of STATION_TRACKS each, in the order its window shows them. @param {string} craft */
export const stationsOf = (craft) =>
  Object.keys(STATION_TRACKS).filter(
    (station) => STATION_TRACKS[/** @type {keyof typeof STATION_TRACKS} */ (station)] === craft,
  );
/** The seven crafts, in the Professions page's order. */
export const CRAFT_TRACKS = Object.freeze(PROFESSIONS.filter((p) => p.kind === 'crafting').map((p) => p.id));

const tableTop = (/** @type {string[]} */ keys) => Math.max(0, ...keys.map((k) => material(k)?.tier ?? 0));
/** The regional materials of one node kind (regionalNodes.js). @param {'vein' | 'tree'} kind */
const regionalKeys = (kind) => REGIONAL_MATERIALS.filter((entry) => entry.kind === kind).map((entry) => entry.material);
/** The highest grade each gathering act's own table holds - every climate's veins, a dungeon's, the regions' rare ores
 *  and a Motherlode; every wood, the regions' rare ones too; every hide - so "What raises" names no grade past them. */
export const GATHER_TOPS = Object.freeze({
  mining: Math.max(
    MOTHERLODE_TIER,
    tableTop([
      ...Object.values(VEIN_TABLES).flat(),
      ...Object.values(CLIMATES).flatMap(dungeonVeinTable),
      ...regionalKeys('vein'),
    ]),
  ),
  logging: tableTop([...Object.values(WOOD_TABLES).flat(), ...regionalKeys('tree'), PINE_WOOD]),
  hunting: Math.max(0, ...HIDES.map((h) => h.tier)),
});
/** AUDIT HORIZONTAL A1: the highest grade a station's patterns (`professions` the recipes') the rank opens - the loom's
 *  stop at 5, the workbench's at 6. */
export const benchTop = (/** @type {string[]} */ professions, /** @type {number} */ rank) =>
  Math.max(1, ...RECIPES.filter((r) => professions.includes(r.profession) && recipeOpen(r, rank)).map((r) => r.tier));

/** Whether the bar is full: at Master, or held at its rank by the crafter's limit (the service pays nothing past it). */
const barFull = (track, limit) => track.rank >= PROF_RANK_MAX || !!(limit?.held && track.rank >= limit.rank);

/** A track's bar, `{ now, max }`, from its rank's floor to the next rank, on the track's own curve. */
export function trackBar(track, limit = null) {
  if (barFull(track, limit)) return { now: 1, max: 1 };
  const floor = trackXpForRank(track.profession, track.rank),
    next = trackXpForRank(track.profession, track.rank + 1);
  return { now: Math.max(0, track.xp - floor), max: Math.max(1, next - floor) };
}
/** "350 XP to rank 35", or '' when the bar is full. */
export function toNextWords(track, limit = null) {
  if (barFull(track, limit)) return '';
  return t('prof.hall.toNext', '{xp, number} XP to rank {rank}', {
    xp: Math.max(0, trackXpForRank(track.profession, track.rank + 1) - track.xp),
    rank: track.rank + 1,
  });
}

/**
 * AUDIT HORIZONTAL A2: the made set as the pages read it - the book's, with `closed` the crafts that take no more XP (the
 * crafter's limit holds them, or Master). The service lays a first on as MIN(xp + share, room) and spends it whatever it
 * credited, so a closed craft's first-time bonuses pay nothing and are offered nowhere. Null while nothing is known.
 * @param {any} made the book's `made` @param {Iterable<any>} tracks the book's tracks
 */
export function madeShown(made, tracks) {
  if (!made) return null;
  const list = [...(tracks ?? [])];
  return { ...made, closed: CRAFT_TRACKS.filter((id) => craftLimitOf(list, id).room <= 0) };
}
const closedTo = (made, track) => !!made?.closed?.includes(trackOf(track));

/** Whether a first-time bonus is still owed: true, false, or null when unknown, not this track's, or its craft closed. */
export function firstOwed(made, key, track) {
  if (!key || !firstMakesOf(track).includes(key) || closedTo(made, track)) return null;
  const spent = firstMakesSpent(made, track);
  return spent ? !spent.has(key) : null;
}
export const recipeFirstOwed = (made, r) => (!r ? null : firstOwed(made, firstCraftKey(r), r.profession));
export const workFirstOwed = (made, w) => (!w?.xp ? null : firstOwed(made, w.id, w.xp));

/**
 * What raises a track at a rank, as `[act, figure]` rows. Every figure comes from the law the service pays by, at the
 * best grade the rank works. `pct` is the Firmament's bonus, which never applies to first-time bonuses.
 * @param {string} track @param {number} rank @param {{ pct?: number }} [opts]
 * @returns {Array<[string, string]>}
 */
export function xpSources(track, rank, { pct = 0 } = {}) {
  const id = trackOf(track),
    top = topTierOf(rank);
  const at = (/** @type {number} */ xp, /** @type {number} */ tier) =>
    t('prof.hall.src.atGrade', '{xp, number} XP at grade {tier}', { xp, tier });
  const clean = (/** @type {number} */ xp, /** @type {number} */ more, /** @type {number} */ tier) =>
    t('prof.hall.src.atGradeClean', '{xp, number} XP at grade {tier}, {more, number} for clean work', {
      xp,
      more,
      tier,
    });
  const harvest = (/** @type {number} */ tier) =>
    clean(harvestXp(tier, rank, false), harvestXp(tier, rank, true), tier);
  const gathered = (/** @type {number} */ most) => harvest(Math.min(top, most));
  const piece = (/** @type {string[]} */ professions) => {
    const g = benchTop(professions, rank);
    return at(craftXp(g, rank), g);
  };
  const share = firstPayOf(id, rank);
  const first = () => t('prof.hall.src.firstShare', '+{xp, number} XP, once each', { xp: share });
  // Court writs (writXp) and guild crafting writs (craftWritXp) both pay twice their pay; the test holds them equal
  const twice = () => t('prof.hall.src.writ', 'Twice its pay');
  const none = () => t('prof.hall.src.none', 'No XP');
  /** @type {Array<[string, string]>} */
  const rows = [];
  switch (id) {
    case 'mining':
      rows.push([t('prof.hall.src.vein', 'Mining a vein or boulder'), gathered(GATHER_TOPS.mining)]);
      rows.push([t('prof.hall.src.courtOre', 'Court writ for ore or stone'), twice()]); // AUDIT HORIZONTAL A1: a Court never asks a gem (nodeLaw regionWritTable)
      break;
    case 'logging':
      rows.push([t('prof.hall.src.tree', 'Felling a tree'), gathered(GATHER_TOPS.logging)]);
      rows.push([t('prof.hall.src.courtWood', 'Court writ for wood'), twice()]);
      break;
    case 'herbalism':
      // AUDIT HORIZONTAL A1: a common herb has no clean pick, and below rank 10 only common herbs open
      rows.push([
        t('prof.hall.src.herb', 'Picking herbs'),
        tierOpen(rank, 2) ? harvest(herbXpTier(rank)) : at(harvestXp(herbXpTier(rank), rank, false), herbXpTier(rank)),
      ]);
      rows.push([t('prof.hall.src.courtHerb', 'Court writ for herbs'), twice()]);
      break;
    case 'hunting':
      rows.push([t('prof.hall.src.skin', 'Skinning a kill'), gathered(GATHER_TOPS.hunting)]);
      break;
    case 'fishing':
      rows.push([t('prof.hall.src.haul', 'Hauling a net'), harvest(haulTier(rank))]);
      break;
    case 'smithing':
      rows.push([t('prof.hall.src.anvilOnly', 'A piece at the anvil'), piece(['smithing'])]);
      rows.push([t('prof.hall.src.firstPiece', 'Your first piece at each grade'), first()]);
      rows.push([t('prof.hall.src.smelt', 'Smelting an ingot'), at(smeltXp(top, 1, rank), top)]);
      rows.push([
        t('prof.hall.src.temperAnvil', 'Tempering at the anvil'),
        t('prof.hall.src.temper', "The piece's craft XP"),
      ]);
      rows.push([t('prof.hall.src.kitWrit', 'Guild writ for Repair Kits'), twice()]);
      break;
    case 'jewelcrafting':
      rows.push([t('prof.hall.src.jeweler', "A piece at the jeweler's bench"), piece(['jewelcrafting'])]);
      rows.push([t('prof.hall.src.firstPiece', 'Your first piece at each grade'), first()]);
      break;
    case 'building':
      rows.push([t('prof.hall.src.bench', 'A piece at the workbench'), piece(['carpentry'])]);
      rows.push([
        t('prof.hall.src.mason', "A cut or mix at the mason's bench"),
        t('prof.hall.src.masonXp', '{xp, number} XP each, {more, number} for clean work', {
          xp: masonXp(1, rank),
          more: masonXp(1, rank, { clean: true }),
        }),
      ]);
      rows.push([t('prof.hall.src.firstBuild', 'Your first piece at each grade, first cut and first mix'), first()]);
      rows.push([t('prof.hall.src.saw', 'Sawing planks'), none()]);
      break;
    case 'outfitting':
      rows.push([t('prof.hall.src.loom', 'A piece at the loom'), piece(['outfitting'])]);
      rows.push([
        t('prof.hall.src.firstCloth', 'Your first piece at each grade (not of cloth bought with silver)'),
        first(),
      ]);
      rows.push([
        t('prof.hall.src.temperLoom', 'Tempering at the loom'),
        t('prof.hall.src.temper', "The piece's craft XP"),
      ]);
      rows.push([t('prof.hall.src.cure', 'Curing, weaving and spinning'), none()]);
      break;
    case 'provisioning':
      rows.push([
        t('prof.hall.src.dish', 'Cooking a dish'),
        t('prof.hall.src.dishXp', '{xp, number} XP, {more, number} with every pan on time', {
          xp: cookXp(rank),
          more: cookXp(rank, { clean: true }),
        }),
      ]);
      rows.push([t('prof.hall.src.firstDishOnly', 'Your first of each dish'), first()]);
      rows.push([t('prof.hall.src.dishWrit', 'Guild writ for dishes'), twice()]);
      break;
    case 'alchemy': {
      rows.push([
        t('prof.hall.src.mix', 'Mixing a potion that comes out'),
        t('prof.hall.src.mixXp', '{effect, number} XP an effect, and {tier, number} a grade of its rarest ingredient', {
          effect: MIX_XP.perEffect,
          tier: MIX_XP.perTier,
        }),
      ]);
      rows.push([
        t('prof.hall.src.firstEffect', 'Your first potion of each effect'),
        t('prof.hall.src.discovery', '+{xp, number} XP at your rank, once each', { xp: share }),
      ]);
      rows.push([t('prof.hall.src.brewWrit', 'Guild writ for potions'), twice()]);
      break;
    }
    case 'enchanting':
      rows.push([
        t('prof.hall.src.disenchant', 'Disenchanting a crafted piece'),
        t('prof.hall.src.disenchantXp', '{per, number} XP per Essence per grade ({xp, number} at grade {tier})', {
          per: DISENCHANT_XP,
          xp: DISENCHANT_XP * top,
          tier: top,
        }),
      ]);
      break;
    default:
      break;
  }
  // AUDIT HORIZONTAL A1: the service scales no writ's XP (writXp, a guild writ's xp_given)
  if (pct > 0)
    rows.push([
      t('prof.hall.src.stars', 'Your Firmament stars'),
      t('prof.hall.src.starsPct', '+{pct}%, not on writs or first-time bonuses', { pct }),
    ]);
  return rows;
}
/** The line under the acts: what a grade pays, and the quarter for work more than two grades down. '' for tracks whose
 *  work is always at the rank's own grade. AUDIT HORIZONTAL A1: Smithing's says the ingot's 10 beside the piece's 20. */
export function gradeNote(track, rank) {
  const id = trackOf(track),
    top = topTierOf(rank);
  const per = PROFESSIONS.find((p) => p.id === id)?.kind === 'gathering' ? HARVEST_XP_PER_TIER : CRAFT_XP_PER_TIER;
  if (id === 'herbalism' || id === 'fishing' || id === 'enchanting') return '';
  if (id === 'smithing')
    return t(
      'prof.hall.src.gradeNoteSmith',
      'Each grade is worth {per, number} experience a piece and {ingot, number} an ingot. Work more than two grades below your best (grade {top}) earns a quarter.',
      { per, ingot: smeltXp(1, 1), top },
    );
  return t(
    'prof.hall.src.gradeNote',
    'Each grade is worth {per, number} experience. Work more than two grades below your best (grade {top}) earns a quarter.',
    { per, top },
  );
}
/** A card's mark: "First-time bonus" when owed, "Made before" when spent, '' when unknown. */
export const firstBadge = (owed) =>
  owed === true
    ? t('prof.hall.badge.owed', 'First-time bonus')
    : owed === false
      ? t('prof.hall.badge.made', 'Made before')
      : '';
