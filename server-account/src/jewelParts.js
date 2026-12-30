// @ts-check
// Where the Jewelcrafting switches (src/net/jewelParts.js) are kept: a realm_config row for each part an Admin has
// changed. A part with no row, or with a value this build does not take, stands at its first setting.
import { ALL_JEWEL_PARTS, jewelPartValueOf } from '../../src/net/jewelParts.js';
import { saveRealmConfig } from './realmConfig.js';

/** What each part's key in realm_config starts with. */
const KEY_PREFIX = 'jewel:';

/** @typedef {{ value: string|number, held: boolean, by: string|null, at: number|null }} JewelPartStanding */

/** A saved text's value, or null for one no switch takes. @param {string} part @param {unknown} text */
function savedValueOf(part, text) {
  try {
    return jewelPartValueOf(part, JSON.parse(String(text)));
  } catch {
    return null;
  }
}

/**
 * Every part's standing: its value, whether an Admin set it, and who and when.
 * @param {any} db
 * @returns {Promise<Record<string, JewelPartStanding>>}
 */
export async function jewelParts(db) {
  const { results } = await db.prepare('SELECT key, value, at, by FROM realm_config WHERE key LIKE ?').bind(`${KEY_PREFIX}%`).all();
  const rows = new Map((results ?? []).map((/** @type {any} */ row) => [row.key, row]));
  return Object.fromEntries(
    Object.entries(ALL_JEWEL_PARTS).map(([part, first]) => {
      const row = rows.get(KEY_PREFIX + part);
      const saved = row ? savedValueOf(part, row.value) : null;
      if (saved === null) return [part, { value: first, held: false, by: null, at: null }];
      return [part, { value: saved, held: true, by: row.by ?? null, at: row.at ?? null }];
    }),
  );
}

/**
 * Saves a part's switch under `by` (a handle). Answers the value kept and the text it replaced, or null for a value the
 * switch does not take.
 * @param {any} db @param {string} part @param {unknown} value @param {number} nowS @param {string|null} by
 */
export async function setJewelPart(db, part, value, nowS, by) {
  const config = jewelPartValueOf(part, value);
  if (config === null) return null;
  return { config, was: await saveRealmConfig(db, KEY_PREFIX + part, config, nowS, by) };
}
