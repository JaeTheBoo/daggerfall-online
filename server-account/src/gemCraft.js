// @ts-check
// A craft with gems, as the service decides it: the roll of its affixes (src/net/gemCraftLaw.js), once, which the piece's
// record signs, and the player's pick where a gem came out Wild. The craft's own decision, its goods and its experience
// are every craft's (professions.js craftAtAnvil).
import {
  rollGemCraft,
  gemIdOfKey,
  gemLinesOf,
  affixesOfGemLines,
  withWildChoice,
  WILD_CHOICES,
} from '../../src/net/gemCraftLaw.js';
import { mintProductRecord, readProductRecord, gemCraftOfClaims, claimsToMint } from '../../src/net/productRecord.js';
import { socketGoods } from '../../src/net/socketLaw.js';
import { dice } from './unitRoll.js';
import { signingKey } from './signing.js';

/** How long a Wild gem's choice stays open, in seconds. After it the piece keeps the first one shown. */
export const WILD_WINDOW_S = 600;
/** One past the greatest 32-bit seed. */
const SEEDS = 2 ** 32;

/** @typedef {{ results: { gem: string, result: string }[], kept: string[], wild: { at: number, offers: import('../../src/net/gemCraftLaw.js').CraftedAffix[] }[], picks: number[]|null }} GemRoll */

/**
 * A craft's gems rolled by the service's dice.
 * @param {{ recipe: any, gems: readonly string[], quality: number, spec50: string|null, newAffixes: boolean }} craft
 * @param {any} rand
 * @returns {{ made: import('../../src/net/productRecord.js').GemCraftMade, spent: string[], roll: string|null }} what the
 *   record signs, the gems the craft spends, and the text its row keeps
 */
export function rollCraftGems({ recipe, gems, quality, spec50, newAffixes }, rand) {
  const made = rollGemCraft({ recipe, gems, quality, spec50, newAffixes, seed: Math.floor(dice(rand) * SEEDS) });
  const spent = [...gems];
  for (const key of made.kept) spent.splice(spent.indexOf(key), 1);
  return { made, spent, roll: gems.length ? textOfRoll({ ...made, picks: null }) : null };
}

/** A roll as a craft's row keeps it. @param {GemRoll} roll */
const textOfRoll = ({ results, kept, wild, picks }) =>
  JSON.stringify({
    results: results.map(({ gem, result }) => [gem, result]),
    kept,
    wild: wild.map(({ at, offers }) => ({ at, offers: offers.map((offer) => gemLinesOf([offer])[0]) })),
    ...(picks ? { picks } : {}),
  });

/**
 * What a kit's craft uses beside its recipe's own goods, as the jeweler picked it: one gem of the try's grade, and for a
 * third kit one of the three ores. Null where the picks are not the kit's.
 * @param {import('../../src/net/socketLaw.js').SocketKit} kit @param {unknown} gems the gems' keys @param {unknown} ore the ore's key
 * @returns {string[]|null} their Stores keys
 */
export function kitPicks(kit, gems, ore) {
  if (!Array.isArray(gems) || gems.length !== 1) return null;
  if (!socketGoods(kit.attempt, gemIdOfKey(gems[0]), ore)) return null;
  return [gems[0], ...(kit.attempt.ore ? [String(ore)] : [])];
}

/** What a Socket Kit's craft used of the jeweler's own choice, the gem's key and an ore's, as its row keeps it. A kit's
 *  gem is not rolled. @param {readonly string[]} picked */
export const textOfPicks = (picked) => JSON.stringify({ picked });

/** A row's roll read back, or null for a craft with no gem and for a Socket Kit's. @param {unknown} text @returns {GemRoll|null} */
export function gemRollOf(text) {
  if (typeof text !== 'string') return null;
  const kept = JSON.parse(text);
  if (kept.picked) return null;
  return {
    results: kept.results.map((/** @type {string[]} */ [gem, result]) => ({ gem, result })),
    kept: kept.kept,
    wild: kept.wild.map((/** @type {any} */ choice) => ({
      at: choice.at,
      offers: affixesOfGemLines(choice.offers) ?? [],
    })),
    picks: kept.picks ?? null,
  };
}

/** The Stores' keys of every gem a craft set, a Dud's too, or of a kit's gem and ore. @param {unknown} text the row's roll
 *  @returns {string[]} */
export const gemKeysOf = (text) =>
  (typeof text === 'string' ? JSON.parse(text).picked : null) ??
  (gemRollOf(text)?.results ?? []).map(({ gem }) => `gem:${gem}`);

/** The gems each of a player's pieces was made with, by its provenance; a piece made with none is not in it.
 *  @param {any} db @param {string} player @param {readonly string[]} provenances @returns {Promise<Map<string, string[]>>} */
export async function gemsUsedIn(db, player, provenances) {
  const { results = [] } = await db
    .prepare(
      `SELECT provenance, gem_roll FROM prof_crafts WHERE player = ?1 AND gem_roll IS NOT NULL
        AND provenance IN (SELECT value FROM json_each(?2))`,
    )
    .bind(player, JSON.stringify(provenances))
    .all();
  return new Map(
    results.map((/** @type {any} */ row) => [
      row.provenance,
      (gemRollOf(row.gem_roll)?.results ?? []).map(({ gem }) => gem),
    ]),
  );
}

/**
 * What a craft's answer says of its gems: what each came to, the ones kept, and the choices a Wild gem still offers with
 * the seconds left to make them. Null for a craft with no gem.
 * @param {any} row the craft's row in prof_crafts @param {number} nowS
 */
export function gemCraftWord(row, nowS) {
  const roll = gemRollOf(row.gem_roll);
  if (!roll) return null;
  const wildLeftS = Math.max(0, WILD_WINDOW_S - (nowS - Number(row.at)));
  const open = roll.picks === null && wildLeftS > 0;
  return {
    results: roll.results,
    kept: roll.kept,
    wild: open ? roll.wild : [],
    ...(open && roll.wild.length ? { wildLeftS } : {}),
  };
}

/** Whether a list of picks answers every open choice of a roll. @param {unknown} picks @param {GemRoll} roll */
const picksOk = (picks, roll) =>
  Array.isArray(picks) &&
  picks.length === roll.wild.length &&
  picks.every((pick) => Number.isInteger(pick) && pick >= 0 && pick < WILD_CHOICES);

/**
 * The player's pick for each Wild gem of a craft, once, while the choice is open: the piece's record signed again with
 * the affixes picked. A piece that has reached a save, a market or another hand is past choosing, since the pack holds it
 * as it was minted. Answers null where the choice is made (or was made before), else `{ error }`.
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} player @param {any} env
 * @param {{ row: any, picks: unknown }} choice `row` the craft's row in prof_crafts
 * @returns {Promise<{ error: string }|null>}
 */
export async function pickWild({ db, nowS, subtle }, player, env, { row, picks }) {
  const roll = gemRollOf(row.gem_roll);
  if (!roll?.wild.length) return { error: 'prof-wild' };
  if (roll.picks) return null;
  if (!picksOk(picks, roll)) return { error: 'prof-wild' };
  if (nowS - Number(row.at) > WILD_WINDOW_S) return { error: 'prof-wild-late' };
  const product = await db.prepare('SELECT record FROM products WHERE provenance = ?1').bind(row.provenance).first();
  const claims = readProductRecord(product?.record);
  const made = gemCraftOfClaims(claims);
  if (!claims || !made) return { error: 'prof-no-piece' };
  const chosen = /** @type {number[]} */ (picks);
  const affixes = roll.wild.reduce((list, choice, index) => withWildChoice(list, choice, chosen[index]), made.affixes);
  const record = await mintProductRecord(
    { ...claimsToMint(claims), gemCraft: { ...made, affixes } },
    await signingKey(env, subtle),
    {
      subtle,
      nowS: claims.i,
    },
  );
  const text = textOfRoll({ ...roll, picks: chosen });
  await db.batch([
    db
      .prepare(
        `UPDATE prof_crafts SET gem_roll = ?3 WHERE player = ?1 AND rid = ?2 AND gem_roll = ?4
          AND EXISTS (SELECT 1 FROM products WHERE provenance = ?5 AND owner = ?1 AND quality = prof_crafts.quality AND listed = 0 AND credited = 0)`,
      )
      .bind(player.id, row.rid, text, row.gem_roll, row.provenance),
    db
      .prepare(
        `UPDATE products SET record = ?4 WHERE provenance = ?3 AND record = ?6
          AND EXISTS (SELECT 1 FROM prof_crafts WHERE player = ?1 AND rid = ?2 AND gem_roll = ?5)`,
      )
      .bind(player.id, row.rid, row.provenance, record, text, product.record),
  ]);
  const after = await db
    .prepare('SELECT gem_roll FROM prof_crafts WHERE player = ?1 AND rid = ?2')
    .bind(player.id, row.rid)
    .first();
  return gemRollOf(after?.gem_roll)?.picks ? null : { error: 'prof-wild-late' };
}
