// @ts-check
// What a gem vein or an Amber Tree gives. Each has one of three qualities, and a richer one asks a higher rank. The
// quality and the gatherer's rank set the grade of its gem in one roll. Low gems come beside it: one in every vein, and
// more in a richer vein or tree. Now and then one gives an Unknown Gem too, more likely after each that did not. The account service rolls a harvest (server-account/src/gemHarvest.js); the
// page reads the qualities for its rocks and its words. Pure: odds and dice in, answers out.
import { GEM_GRADES, gemId } from '../systems/loot/gemGrades.js';
import { TREE_GEM } from './gemTables.js';
import { topTierOf } from './professionLaw.js';
import { pickByWeight, raisedOdds } from './commonDraws.js';

/**
 * A vein's quality: its weight among the veins and the trees, the low gems it adds, its own chance of an Unknown Gem, the tier it is
 * worked at (which sets the rank it asks, as an ore's does, and how many strikes it takes), and its odds of each grade (GEM_GRADES' order, in per cent) at each of
 * ODDS_RANKS.
 * @typedef {{ id: string, weight: number, extras: number, unknown: number, actTier: number, odds: readonly (readonly number[])[] }} GemQuality
 */
/** @param {GemQuality} row @returns {GemQuality} */
const quality = (row) =>
  Object.freeze({ ...row, odds: Object.freeze(row.odds.map((odds) => Object.freeze([...odds]))) });
/** The ranks the odds are written at. Between two of them the odds move in a straight line. */
export const ODDS_RANKS = Object.freeze([0, 50, 100]);
/** The three qualities, poorest first. */
export const GEM_QUALITIES = Object.freeze([
  quality({
    id: 'sparse',
    weight: 70,
    extras: 0,
    unknown: 0.025,
    actTier: 1,
    odds: [
      [65, 27, 7.5, 0.5, 0],
      [48, 30, 17, 4.25, 0.75],
      [30, 30, 25, 12, 3],
    ],
  }),
  quality({
    id: 'plentiful',
    weight: 24,
    extras: 1,
    unknown: 0.05,
    actTier: 3,
    odds: [
      [55, 31, 12.5, 1.25, 0.25],
      [38, 31, 23, 6.5, 1.5],
      [20, 27, 30, 18, 5],
    ],
  }),
  quality({
    id: 'bountiful',
    weight: 6,
    extras: 2,
    unknown: 0.1,
    actTier: 5,
    odds: [
      [45, 34, 17.5, 3, 0.5],
      [28, 30, 28.5, 10.5, 3],
      [10, 22, 34, 26, 8],
    ],
  }),
]);

/** A quality by its id, or null. @param {unknown} id */
export const gemQualityOf = (id) => GEM_QUALITIES.find((row) => row.id === id) ?? null;

/** The qualities as a draw takes them. */
const QUALITY_ROWS = Object.freeze(GEM_QUALITIES.map((row) => ({ row, weight: row.weight })));
/** Whether a vein is of one of the two qualities above Sparse. @param {GemQuality} vein */
const isRich = (vein) => vein.extras > 0;
/** The quality a vein's roll `unit` (in [0, 1)) gives. `rareShare` is what Rare spawns adds to the odds of the two richer
 *  ones. @param {number} unit @param {number} [rareShare] */
export const gemQualityAt = (unit, rareShare = 0) => pickByWeight(raisedOdds(QUALITY_ROWS, isRich, rareShare), unit).row;

/** The two best grades, which Gem Quality favours. @param {number} grade a place in GEM_GRADES */
const isBestGrade = (grade) => grade >= GEM_GRADES.indexOf('flawless');
/** Odds of each grade with those of the two best raised by `share` of what they are. @param {readonly number[]} odds @param {number} share */
const favouringBest = (odds, share) =>
  raisedOdds(
    odds.map((weight, row) => ({ row, weight })),
    isBestGrade,
    share,
  ).map(({ weight }) => weight);

/** A vein's odds of each grade at `rank`, in GEM_GRADES' order, in per cent. `qualityShare` is what a tool's Gem Quality
 *  adds to Flawless and Perfect. @param {GemQuality} vein @param {number} rank @param {number} [qualityShare] */
export function gradeOdds(vein, rank, qualityShare = 0) {
  const held = Math.min(ODDS_RANKS[ODDS_RANKS.length - 1], Math.max(ODDS_RANKS[0], rank));
  const next = Math.max(
    1,
    ODDS_RANKS.findIndex((at) => held <= at),
  );
  const [from, to] = [ODDS_RANKS[next - 1], ODDS_RANKS[next]];
  const along = (held - from) / (to - from);
  const odds = vein.odds[next - 1].map((low, grade) => low + (vein.odds[next][grade] - low) * along);
  return favouringBest(odds, qualityShare);
}

/** The grade a roll `unit` (in [0, 1)) lands on over `odds`, in GEM_GRADES' order: never one with no chance.
 *  @param {readonly number[]} odds @param {number} unit */
const gradeAt = (odds, unit) =>
  pickByWeight(
    odds.map((weight, index) => ({ weight, grade: GEM_GRADES[index] })).filter((row) => row.weight > 0),
    unit,
  ).grade;

/** A gem's key as a material of the Stores and the pack. @param {string} kind @param {string} grade */
export const gemMaterial = (kind, grade) => `gem:${gemId(kind, grade)}`;
/** The grades an extra gem may be: the two lowest. */
const EXTRA_GRADES = 2;
/** The low gems every vein gives beside its own, whatever its quality. An Amber Tree gives none of these. */
export const VEIN_LOW_GEMS = 1;
/** How many low gems a vein or tree of `kind` gives beside its own gem. @param {string} kind @param {GemQuality} vein */
const lowGemsIn = (kind, vein) => vein.extras + (kind === TREE_GEM ? 0 : VEIN_LOW_GEMS);
/** How many gems a vein or tree of `kind` holds in all. @param {string} kind @param {GemQuality} vein */
export const gemsInVein = (kind, vein) => 1 + lowGemsIn(kind, vein);

/**
 * What a vein of `kind` gives a gatherer of `rank`: its gem, and its extra ones, always Chipped or Flawed at the vein's
 * own odds of the two, all of one grade. A tool's Gem Yield adds `more` of them, and its Gem Quality raises the gem's own
 * grade. `dice()` is the service's, a unit a call: the gem's grade, then the extras'.
 * @param {{ kind: string, vein: GemQuality, rank: number, more?: number, qualityShare?: number }} found @param {() => number} dice
 * @returns {{ gem: string, extra: string | null, extraQty: number }}
 */
export function gemFinds({ kind, vein, rank, more = 0, qualityShare = 0 }, dice) {
  const gem = gemMaterial(kind, gradeAt(gradeOdds(vein, rank, qualityShare), dice()));
  const extraQty = lowGemsIn(kind, vein) + more;
  if (extraQty === 0) return { gem, extra: null, extraQty };
  return { gem, extra: gemMaterial(kind, gradeAt(gradeOdds(vein, rank).slice(0, EXTRA_GRADES), dice())), extraQty };
}

/** The tier a gem vein's experience is reckoned at: the gatherer's own best, as a herb's is, whatever its quality.
 *  @param {number} rank */
export const gemXpTier = (rank) => topTierOf(rank);

/** The four types of Unknown Gem, each as likely as the next: what refining one can make. */
export const UNKNOWN_GEM_TYPES = Object.freeze(['weapon', 'technique', 'armour', 'accessory']);
/** What each vein with no Unknown Gem adds to the next one's chance, until one is found. */
export const UNKNOWN_GEM_STEP = 0.001;

/** The chance that `vein` gives an Unknown Gem after `misses` veins that gave none. `findShare` is what a tool adds to the
 *  vein's own chance, beside what the misses add. @param {GemQuality} vein @param {number} misses @param {number} [findShare] */
export const unknownGemChance = (vein, misses, findShare = 0) =>
  Math.min(1, vein.unknown * (1 + findShare) + UNKNOWN_GEM_STEP * Math.max(0, misses));

/** The four types as a draw takes them, each as likely as the next. */
const TYPE_ROWS = Object.freeze(UNKNOWN_GEM_TYPES.map((row) => ({ row, weight: 1 })));

/** The type of the Unknown Gem a vein gives, or null for none: two dice, the find's and the type's.
 *  @param {{ vein: GemQuality, misses: number, findShare?: number, favoured?: { type: string, share: number } | null }} found
 *    `favoured` the type a tool finds more of, and by what share @param {() => number} dice @returns {string | null} */
export function unknownGemFind({ vein, misses, findShare = 0, favoured = null }, dice) {
  const found = dice() < unknownGemChance(vein, misses, findShare);
  const types = raisedOdds(TYPE_ROWS, (type) => type === favoured?.type, favoured?.share ?? 0);
  const type = pickByWeight(types, dice()).row;
  return found ? type : null;
}
