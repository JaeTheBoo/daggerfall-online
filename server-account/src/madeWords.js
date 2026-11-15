// @ts-check
// The service's signed word on what a professions answer put in a character's pack or laid on a held piece
// (src/net/realm/madeGrant.js): a brew's potions, a withdrawal's units, a carried harvest's goods, a temper, a reforge
// with Essence. The home holding the character takes in only what such a word names, once. A crafted piece needs no
// word here: its product record, signed at the craft, is its word. The goods are read off the answer the service
// itself made from its row, and the word's time is the row's: a repeat of the same request carries the same word, so
// a home that let a spent one go by its time refuses it still.
import { madeIdOf, mintMadeWord } from '../../src/net/realm/madeGrant.js';
import { extraStored } from '../../src/net/bagLaw.js';
import { reforgeEssence } from '../../src/net/temperLaw.js';
import { signingKey } from './signing.js';

/** The work each route's answer is, for the routes whose answer the page lays in the pack or on a piece. */
const WORKS = Object.freeze({
  '/v1/prof/brew': 'brew',
  '/v1/stores/withdraw': 'stores',
  '/v1/prof/harvest': 'haul',
  '/v1/prof/temper': 'temper',
  '/v1/prof/reforge': 'reforge',
});

/** The row each work's request is kept in, by its id: its time is the work's. */
const ROWS = Object.freeze({
  brew: 'prof_brews',
  stores: 'prof_withdrawals',
  haul: 'node_harvests',
  temper: 'prof_tempers',
  reforge: 'prof_reforges',
});

/** The reforges a piece had when a reforge cost `essence` at `tier`: the count its price doubles by. */
function reforgesFor(/** @type {unknown} */ tier, /** @type {unknown} */ essence) {
  for (let n = 0; n <= 31; n++) {
    const cost = reforgeEssence(/** @type {string} */ (tier), n);
    if (cost === null || cost > Number(essence)) return null;
    if (cost === Number(essence)) return n;
  }
  return null;
}

/**
 * The goods answer `r` of work `w` names, or null where it puts nothing in the pack: a harvest that went to the Stores
 * names none, and a butchery's meat the Stores keep is no carried good. @param {string} w @param {any} r
 */
export function madeGoodsOf(w, r) {
  if (!r || r.ok !== true) return null;
  if (w === 'brew') return [['potion', r.potion, r.count, r.potent]];
  if (w === 'stores') return [['stuff', r.material, r.qty]];
  if (w === 'haul') {
    if (r.carry !== true) return null;
    const g = [['stuff', r.material, r.qty]];
    if (typeof r.gem === 'string') g.push(['stuff', r.gem, 1]);
    if (typeof r.extra === 'string' && !extraStored(r)) g.push(['stuff', r.extra, Number(r.extraQty) || 1]);
    return g;
  }
  if (w === 'temper') return [['temper', r.recipe, r.quality, r.provenance ?? null]];
  if (w === 'reforge') {
    const n = reforgesFor(r.tier, r.essence);
    return n === null ? null : [['reforge', r.tier, n, r.seed]];
  }
  return null;
}

/**
 * The made word answer `r` to `path`'s request `body` carries (`mw`), or nothing: a route whose answer moves no piece,
 * a refusal, a service with no key. @param {{ db: any, subtle: SubtleCrypto, nowS: number }} ctx @param {any} env
 * @param {{ id: string }} player @param {string} path @param {any} body @param {any} r
 */
export async function madeWordOf(ctx, env, player, path, body, r) {
  const w = Object.hasOwn(WORKS, path) ? WORKS[/** @type {keyof typeof WORKS} */ (path)] : null;
  const g = w ? madeGoodsOf(w, r) : null;
  if (!w || !g || typeof body?.rid !== 'string' || typeof body?.character !== 'string') return {};
  const key = await signingKey(env, ctx.subtle);
  if (!key) return {};
  const m = await madeIdOf(ctx.subtle, w, player.id, body.rid);
  const row = await ctx.db.prepare(`SELECT at FROM ${ROWS[/** @type {keyof typeof ROWS} */ (w)]} WHERE player = ?1 AND rid = ?2`).bind(player.id, body.rid).first();
  const at = Number.isSafeInteger(Number(row?.at)) && Number(row?.at) > 0 ? Number(row.at) : ctx.nowS;
  const word = await mintMadeWord({ m, s: player.id, h: body.character, w, g }, key, { subtle: ctx.subtle, nowS: at });
  return word ? { mw: word } : {};
}
