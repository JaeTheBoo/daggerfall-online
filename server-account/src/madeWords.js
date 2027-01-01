// @ts-check
// The service's signed word on what a professions answer put in a character's pack or laid on a held piece
// (src/net/realm/madeGrant.js): a brew's potions, a withdrawal's units, a carried harvest's goods and its trophy, a
// temper, a reforge with Essence, a try for a socket, a gem refined. The home holding the character takes in only what
// such a word names, once. A crafted
// piece needs no word here: its product record, signed at the craft, is its word. The goods are read off the answer
// the service itself made from its row, and the word's time is the row's: a repeat of the same request carries the
// same word, so a home that let a spent one go by its time refuses it still.
import { madeIdOf, mintMadeWord } from '../../src/net/realm/madeGrant.js';
import { extraStored } from '../../src/net/bagLaw.js';
import { reforgeEssence } from '../../src/net/temperLaw.js';
import { signingKey } from './signing.js';
import { mixGoodOf } from '../../src/net/mixLaw.js';

/** The work each route's answer is, for the routes whose answer the page lays in the pack or on a piece. */
const WORKS = Object.freeze({
  '/v1/prof/brew': 'brew',
  '/v1/prof/mix': 'mix',
  '/v1/stores/withdraw': 'stores',
  '/v1/prof/harvest': 'haul',
  '/v1/prof/temper': 'temper',
  '/v1/prof/reforge': 'reforge',
  '/v1/prof/socket': 'socket',
  '/v1/prof/refine': 'refine',
  '/v1/prof/gem-swap': 'refine',
});

/** The row each work's request is kept in, by its id: its time and its character are the work's. */
const ROWS = Object.freeze({
  brew: 'prof_brews',
  mix: 'prof_mixes',
  stores: 'prof_withdrawals',
  haul: 'node_harvests',
  temper: 'prof_tempers',
  reforge: 'prof_reforges',
  socket: 'prof_sockets',
  refine: 'prof_refines',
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
 * A harvest's trophy as a good: a haul's fish by its key and the climate it was cast on (request `body`), a Trophy
 * Hunter's mount by the hide the service gave. @param {any} r @param {any} body
 */
function trophyGoodOf(r, body) {
  if (r.trophy !== true) return null;
  if (typeof r.node === 'string' && r.node.startsWith('haul:')) return Number.isSafeInteger(body?.climate) ? ['fish', r.node, body.climate] : null;
  return typeof r.material === 'string' ? ['mount', r.material] : null;
}

/**
 * The goods answer `r` of work `w` names, or null where it puts nothing in the pack: a harvest that went to the Stores
 * names only its trophy, and a butchery's meat the Stores keep is no carried good. @param {string} w @param {any} r
 * @param {any} [body] the request's
 */
export function madeGoodsOf(w, r, body = null) {
  if (!r || r.ok !== true) return null;
  if (w === 'brew') return [['potion', r.potion, r.count, r.potent]];
  if (w === 'mix') return r.made > 0 ? [mixGoodOf(r.record, r.made, r.worth)] : null;
  if (w === 'stores') return [['stuff', r.material, r.qty]];
  if (w === 'haul') {
    const g = [];
    if (r.carry === true) {
      g.push(['stuff', r.material, r.qty]);
      if (typeof r.gem === 'string') g.push(['stuff', r.gem, 1]);
      if (typeof r.extra === 'string' && !extraStored(r)) g.push(['stuff', r.extra, Number(r.extraQty) || 1]);
    }
    const trophy = trophyGoodOf(r, body);
    if (trophy) g.push(trophy);
    if (r.unknownGem) g.push(['ugem', r.unknownGem.type, r.unknownGem.id]);
    return g.length ? g : null;
  }
  if (w === 'temper') return [['temper', r.recipe, r.quality, r.provenance ?? null]];
  if (w === 'reforge') {
    const n = reforgesFor(r.tier, r.essence);
    return n === null ? null : [['reforge', r.tier, n, r.seed]];
  }
  if (w === 'socket') return [['socket', r.gear, r.nth, r.fails, r.hard, r.opened]];
  if (w === 'refine') return [r.gem ? ['sgem', r.gem, r.record] : ['ugem', r.type, r.record]];
  return null;
}

/**
 * The made word answer `r` to `path`'s request `body` carries (`mw`), or nothing: a route whose answer moves no piece,
 * a refusal, a service with no key, a request that was another character's: a work's goods go in one pack.
 * @param {{ db: any, subtle: SubtleCrypto, nowS: number }} ctx @param {any} env
 * @param {{ id: string }} player @param {string} path @param {any} body @param {any} r
 */
export async function madeWordOf(ctx, env, player, path, body, r) {
  const w = Object.hasOwn(WORKS, path) ? WORKS[/** @type {keyof typeof WORKS} */ (path)] : null;
  const g = w ? madeGoodsOf(w, r, body) : null;
  if (!w || !g || typeof body?.rid !== 'string' || typeof body?.character !== 'string') return {};
  const key = await signingKey(env, ctx.subtle);
  if (!key) return {};
  const m = await madeIdOf(ctx.subtle, w, player.id, body.rid);
  const row = await ctx.db.prepare(`SELECT at, char_id FROM ${ROWS[/** @type {keyof typeof ROWS} */ (w)]} WHERE player = ?1 AND rid = ?2`).bind(player.id, body.rid).first();
  if (row && row.char_id !== body.character) return {};
  const at = Number.isSafeInteger(Number(row?.at)) && Number(row?.at) > 0 ? Number(row.at) : ctx.nowS;
  const word = await mintMadeWord({ m, s: player.id, h: body.character, w, g }, key, { subtle: ctx.subtle, nowS: at });
  return word ? { mw: word } : {};
}
