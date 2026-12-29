// @ts-check
// What a gem vein or an Amber Tree gives. Each has one of three qualities, and a richer one asks a higher rank. The
// quality and the gatherer's rank set the grade of its gem in one roll, and a richer one gives extra low gems beside it. Now and then one gives an Unknown Gem
// too, more likely after each that did not. The account service rolls a harvest (server-account/src/gemHarvest.js); the
// page reads the qualities for its rocks and its words. Pure: odds and dice in, answers out.
import { GEM_GRADES, gemId } from '../systems/loot/gemGrades.js';
import { topTierOf } from './professionLaw.js';
import { pickByWeight } from './commonDraws.js';

/**
 * A vein's quality: its weight among the veins, the low gems it adds, its own chance of an Unknown Gem, the tier it is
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
    unknown: 0.05,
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
    unknown: 0.1,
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
    unknown: 0.2,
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

/** The quality a vein's roll `unit` (in [0, 1)) gives. @param {number} unit */
export const gemQualityAt = (unit) => pickByWeight(GEM_QUALITIES, unit);

/** A vein's odds of each grade at `rank`, in GEM_GRADES' order, in per cent. @param {GemQuality} vein @param {number} rank */
export function gradeOdds(vein, rank) {
  const held = Math.min(ODDS_RANKS[ODDS_RANKS.length - 1], Math.max(ODDS_RANKS[0], rank));
  const next = Math.max(
    1,
    ODDS_RANKS.findIndex((at) => held <= at),
  );
  const [from, to] = [ODDS_RANKS[next - 1], ODDS_RANKS[next]];
  const along = (held - from) / (to - from);
  return vein.odds[next - 1].map((odds, grade) => odds + (vein.odds[next][grade] - odds) * along);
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

/**
 * What a vein of `kind` gives a gatherer of `rank`: its gem, and its extra ones, always Chipped or Flawed at the vein's
 * own odds of the two, all of one grade. `dice()` is the service's, a unit a call: the gem's grade, then the extras'.
 * @param {{ kind: string, vein: GemQuality, rank: number }} found @param {() => number} dice
 * @returns {{ gem: string, extra: string | null, extraQty: number }}
 */
export function gemFinds({ kind, vein, rank }, dice) {
  const odds = gradeOdds(vein, rank);
  const gem = gemMaterial(kind, gradeAt(odds, dice()));
  if (vein.extras === 0) return { gem, extra: null, extraQty: 0 };
  return { gem, extra: gemMaterial(kind, gradeAt(odds.slice(0, EXTRA_GRADES), dice())), extraQty: vein.extras };
}

/** The tier a gem vein's experience is reckoned at: the gatherer's own best, as a herb's is, whatever its quality.
 *  @param {number} rank */
export const gemXpTier = (rank) => topTierOf(rank);

/** The four types of Unknown Gem, each as likely as the next: what refining one can make. */
export const UNKNOWN_GEM_TYPES = Object.freeze(['weapon', 'technique', 'armour', 'accessory']);
/** What each vein with no Unknown Gem adds to the next one's chance, until one is found. */
export const UNKNOWN_GEM_STEP = 0.005;

/** The chance that `vein` gives an Unknown Gem after `misses` veins that gave none.
 *  @param {GemQuality} vein @param {number} misses */
export const unknownGemChance = (vein, misses) => Math.min(1, vein.unknown + UNKNOWN_GEM_STEP * Math.max(0, misses));

/** The type of the Unknown Gem a vein gives, or null for none: two dice, the find's and the type's.
 *  @param {{ vein: GemQuality, misses: number }} found @param {() => number} dice @returns {string | null} */
export function unknownGemFind({ vein, misses }, dice) {
  const found = dice() < unknownGemChance(vein, misses);
  const type = UNKNOWN_GEM_TYPES[Math.floor(dice() * UNKNOWN_GEM_TYPES.length)];
  return found ? type : null;
}
