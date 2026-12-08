// @ts-check
// The level gate's rates (src/systems/loot/lootLevelGate.js), kept in the loot_rates table so they never enter the
// repository. An Admin reads and sets them on the staff page's Settings tab (staffConfig.js). The game server reads
// them through its own signed door (gsLootRates), and its rooms and judge roll by them. An online page reads them with
// its session (pageLootRates, src/net/lootRatesRead.js) for the loot it rolls itself.
import { lootRatesOf } from '../../src/systems/loot/lootLevelGate.js';
import { openGsLootRates } from '../../src/net/gsLootRatesLaw.js';
import { gsGrantAudienceOf } from '../../src/net/gsGrantLaw.js';
import { grantKeyOf, GS_GRANT_STATUS } from './gsGrants.js';

/** @typedef {import('../../src/systems/loot/lootLevelGate.js').LootRates} LootRates */

/** The status each refusal of the game server's door answers with: the grant door's. */
export const GS_LOOT_RATES_STATUS = GS_GRANT_STATUS;

const READ_RATES = `SELECT rare_floor, rare_hold_to, rare_step, rare_full_at,
  legendary_floor, legendary_hold_to, legendary_step, legendary_full_at, drought_from, at, by
  FROM loot_rates WHERE id = 1`;

const WRITE_RATES = `INSERT INTO loot_rates (id, rare_floor, rare_hold_to, rare_step, rare_full_at,
  legendary_floor, legendary_hold_to, legendary_step, legendary_full_at, drought_from, at, by)
  VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
  ON CONFLICT (id) DO UPDATE SET rare_floor = excluded.rare_floor, rare_hold_to = excluded.rare_hold_to,
  rare_step = excluded.rare_step, rare_full_at = excluded.rare_full_at, legendary_floor = excluded.legendary_floor,
  legendary_hold_to = excluded.legendary_hold_to, legendary_step = excluded.legendary_step,
  legendary_full_at = excluded.legendary_full_at, drought_from = excluded.drought_from, at = excluded.at, by = excluded.by`;

/**
 * The rates a row of loot_rates holds, or null for no row or one the gate cannot read.
 * @param {any} row
 * @returns {LootRates | null}
 */
export function lootRatesOfRow(row) {
  if (!row) return null;
  return lootRatesOf({
    rare: { floor: row.rare_floor, holdTo: row.rare_hold_to, step: row.rare_step, fullAt: row.rare_full_at },
    legendary: {
      floor: row.legendary_floor,
      holdTo: row.legendary_hold_to,
      step: row.legendary_step,
      fullAt: row.legendary_full_at,
    },
    droughtFrom: row.drought_from,
  });
}

/**
 * The rates standing, with who set them and when (seconds), or `rates` null when none are set.
 * @param {any} db
 * @returns {Promise<{ rates: LootRates | null, at: number | null, by: string | null }>}
 */
export async function readLootRates(db) {
  const row = await db.prepare(READ_RATES).first();
  return { rates: lootRatesOfRow(row), at: row?.at ?? null, by: row?.by ?? null };
}

/** How long this instance answers pages from its last read, ms: many pages cost one read of the table a minute. */
export const PAGE_LOOT_RATES_KEPT_MS = 60_000;
/** The last read answered to pages, for the database it was read from. @type {{ db: any, rates: LootRates | null, untilMs: number } | null} */
let keptForPages = null;

/**
 * An online page's read, for any signed-in account: `{ rates }`, null when none are set.
 * @param {any} db @param {number} nowMs
 * @returns {Promise<{ rates: LootRates | null }>}
 */
export async function pageLootRates(db, nowMs) {
  if (keptForPages && keptForPages.db === db && nowMs < keptForPages.untilMs) return { rates: keptForPages.rates };
  const { rates } = await readLootRates(db);
  keptForPages = { db, rates, untilMs: nowMs + PAGE_LOOT_RATES_KEPT_MS };
  return { rates };
}

/**
 * Sets the rates, or clears them with null so nothing is gated. Answers the rates now standing and the ones they
 * replaced (`was`, null when none stood), or null for a value lootRatesOf refuses, which writes nothing.
 * @param {any} db @param {unknown} value @param {number} nowS @param {string | null} by the Admin's handle
 * @returns {Promise<{ rates: LootRates | null, was: LootRates | null } | null>}
 */
export async function saveLootRates(db, value, nowS, by) {
  const rates = value === null ? null : lootRatesOf(value);
  if (value !== null && !rates) return null;
  const { rates: was } = await readLootRates(db);
  keptForPages = null;
  if (!rates) {
    await db.prepare('DELETE FROM loot_rates WHERE id = 1').run();
    return { rates: null, was };
  }
  const { rare, legendary } = rates;
  await db
    .prepare(WRITE_RATES)
    .bind(
      rare.floor,
      rare.holdTo,
      rare.step,
      rare.fullAt,
      legendary.floor,
      legendary.holdTo,
      legendary.step,
      legendary.fullAt,
      rates.droughtFrom,
      nowS,
      by,
    )
    .run();
  return { rates, was };
}

/**
 * The game server's read: `{ rates }` (null when none are set) for an ask signed with its grant key, else `{ error }`
 * (GS_LOOT_RATES_STATUS).
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} env @param {Uint8Array} bytes
 * @param {unknown} sig
 * @returns {Promise<{ rates: LootRates | null } | { error: string }>}
 */
export async function gsLootRates(ctx, env, bytes, sig) {
  const opened = await openGsLootRates(bytes, sig, await grantKeyOf(env, ctx.subtle), {
    subtle: ctx.subtle,
    nowMs: ctx.nowS * 1000,
    audience: gsGrantAudienceOf(env),
  });
  if ('error' in opened) return opened;
  const { rates } = await readLootRates(ctx.db);
  return { rates };
}
