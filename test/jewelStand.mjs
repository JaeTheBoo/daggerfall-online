// The account service stood up for the jeweler's tests: Stores, tracks and crafts, with the service's dice steered.
import { standService, T0 } from './accountDb.mjs';
import { recipeById } from '../src/net/recipeLaw.js';
import { MINT_VERSION } from '../src/net/productRecord.js';

let requests = 0;
/** A request id no other ask of the process has. */
export const freshRid = () => `gemcraft-${String((requests += 1)).padStart(8, '0')}`;

const realRandom = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
/**
 * Runs `run` with the service's dice drawn from `draws`, whole 32-bit numbers in their order: a craft draws its quality,
 * its gems' seed, then its own. The last stands for every draw past them.
 * @param {number[]} draws @param {() => Promise<any>} run
 */
export async function drawing(draws, run) {
  let next = 0;
  globalThis.crypto.getRandomValues = (bytes) => {
    if (bytes.byteLength !== 4) return realRandom(bytes);
    new Uint8Array(bytes.buffer, bytes.byteOffset, 4).set(
      new Uint8Array(new Uint32Array([draws[Math.min(next, draws.length - 1)]]).buffer),
    );
    next += 1;
    return bytes;
  };
  try {
    return await run();
  } finally {
    globalThis.crypto.getRandomValues = realRandom;
  }
}

/** The service with the professions, the silver and the boards open, and what the jeweler's tests ask of it. */
export async function standJeweler({ now = () => T0, ...env } = {}) {
  const service = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', BOARD_OPEN: 'on', ...env });
  const raw = service.env.DB._raw;
  /** Units added to a character's Stores. */
  const give = (who, material, origin, qty) =>
    raw
      .prepare(
        `INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?)
        ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = prof_stores.qty + excluded.qty`,
      )
      .run(who.id, who.character, material, origin, qty);
  return {
    ...service,
    raw,
    give,
    /** What the Stores hold of a material, by its origins. */
    stores: (who, material) =>
      raw
        .prepare(
          'SELECT origin, qty FROM prof_stores WHERE player = ? AND char_id = ? AND material = ? ORDER BY origin',
        )
        .all(who.id, who.character, material)
        .map((row) => [row.origin, Number(row.qty)]),
    /** The goods of `times` crafts of a recipe, without gems. */
    stock: (who, recipe, times = 1, origin = 'own') => {
      for (const { key, n } of recipeById(recipe).inputs) give(who, key, origin, n * times);
    },
    xpOf: (who, profession = 'jewelcrafting') =>
      Number(
        raw
          .prepare('SELECT xp FROM prof_tracks WHERE player = ? AND char_id = ? AND profession = ?')
          .get(who.id, who.character, profession)?.xp ?? 0,
      ),
    setXp: (who, xp, { spec50 = null, spec100 = null, profession = 'jewelcrafting' } = {}) =>
      raw
        .prepare(
          `INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)
          ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp, spec50 = excluded.spec50, spec100 = excluded.spec100`,
        )
        .run(who.id, who.character, profession, xp, spec50, spec100, now()),
    /** A craft asked by a page of this build. */
    craft: (who, recipe, asked = {}) =>
      service.call(
        '/v1/prof/craft',
        {
          character: who.character,
          recipe,
          clean: false,
          name: 'Silverthorn',
          mint: MINT_VERSION,
          rid: freshRid(),
          ...asked,
        },
        who.secret,
      ),
    product: (provenance) => raw.prepare('SELECT * FROM products WHERE provenance = ?').get(provenance),
    fund: (who, silver) =>
      raw
        .prepare(
          'INSERT INTO marks (account, balance) VALUES (?, ?) ON CONFLICT (account) DO UPDATE SET balance = excluded.balance',
        )
        .run(who.id, silver),
    /** One switch of the release as an Admin sets it, before any request reads it. */
    setPart: (part, value) =>
      raw
        .prepare('INSERT INTO realm_config (key, value, at, by) VALUES (?, ?, ?, ?)')
        .run(`jewel:${part}`, JSON.stringify(value), now(), 'Mac'),
  };
}
