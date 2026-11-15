// @ts-check
// The judge's mint of what the account service made (src/net/realm/madeGrant.js): a home that verified a made word
// asks what it names, and this answers the pieces as the page's own code makes them. A crafted piece is minted off its
// record, a brew's potions and a material's units as the station and the Stores mint them, a temper and a reforge laid
// on the home's own copy of the piece. The home compares them with what its page holds; nothing here reads a save.
import { MADE_ROLL_KIND } from '../../src/net/realm/madeGrant.js';
import { readProductRecord } from '../../src/net/productRecord.js';
import { mintPiece, temperItem, reforgeItem } from '../../src/systems/smithItems.js';
import { brewItems } from '../../src/systems/alchemyItems.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { temperRecipeOf } from '../../src/net/temperLaw.js';
import { reforgeCount } from '../../src/systems/loot/lootRarity.js';
import { asOnlinePage } from './lootRolls.js';

/** The most words one ask names. */
const ASK_MAX = 24;
const SHAPE = { ok: false, why: 'shape' };
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** A crafted piece off its record, as the page's craft mints it (smithItems.js mintPieces), or null. @param {string} rec */
function pieceOf(rec) {
  const c = readProductRecord(rec);
  if (!c) return null;
  const it = mintPiece(
    { recipe: c.r, quality: c.q, seed: c.c, maker: c.m, marked: c.a === 1, dye: c.u ?? null, hand: c.f ?? null, version: c.v ?? 0, lines: c.l ?? null },
    c.p,
  );
  return it ? { it } : null;
}

/** A material's units as the Stores mint them: Climates & Calories on or off makes another food, so both are said.
 *  @param {string} key @param {number} n */
function stuffOf(key, n) {
  const on = mintMaterialItem(key, true);
  const off = mintMaterialItem(key, false);
  const it = on ?? off;
  if (!it) return null;
  return { it: { ...it, stackCount: n }, ...(on && off ? { alt: [{ ...off, stackCount: n }] } : {}) };
}

/** One good of a verified word, minted: a piece, or a stack with its count; null where it mints nothing.
 *  @param {any} w the word as the home asks it @param {unknown} g */
function goodOf(w, g) {
  if (!Array.isArray(g)) return null;
  if (g[0] === 'potion') {
    const items = brewItems({ potion: g[1], count: g[2], potent: g[3] });
    return items.length ? { it: { ...items[0], stackCount: items.length } } : null;
  }
  if (g[0] === 'stuff') return stuffOf(g[1], g[2]);
  if (g[0] === 'temper' && record(w.was)) {
    // the home's own copy of the piece, a step better: its recipe and its id as the service tempered it
    const it = globalThis.structuredClone(w.was);
    if (temperRecipeOf(it)?.id !== g[1] || (g[3] !== null && it.provenance !== g[3])) return null;
    return temperItem(it, { quality: g[2], record: typeof w.r === 'string' ? w.r : null }) ? { it } : null;
  }
  if (g[0] === 'reforge' && record(w.was) && Number.isSafeInteger(w.x)) {
    // the line the player chose, rolled again on the service's seed, at the tier and the count it paid for
    const it = globalThis.structuredClone(w.was);
    if (it.rarity !== g[1] || reforgeCount(it) !== g[2]) return null;
    return reforgeItem(it, w.x, g[3]) ? { it } : null;
  }
  return null;
}

/** What one verified word names, minted good by good, in the word's order. @param {any} w */
function minted(w) {
  if (w.w === 'piece') return [typeof w.r === 'string' ? pieceOf(w.r) : null];
  return (Array.isArray(w.g) ? w.g : []).map((g) => goodOf(w, g));
}

/** The answer to a made mint's body, as the judge answers an act: never a save. Each word's goods by its id, in
 *  its order, null where one mints nothing. @param {any} m */
export function madeMintedBody(m) {
  if (!record(m) || m.k !== MADE_ROLL_KIND || !Array.isArray(m.w) || m.w.length > ASK_MAX || !m.w.every(record))
    return { status: 400, body: SHAPE, k: MADE_ROLL_KIND, id: '-' };
  try {
    /** @type {Record<string, any[]>} */
    const w = {};
    asOnlinePage(() => {
      for (const one of m.w) if (typeof one.m === 'string') w[one.m] = minted(one);
    });
    return { status: 200, body: { ok: true, w }, k: MADE_ROLL_KIND, id: '-' };
  } catch (e) {
    return { status: 500, body: { ok: false, why: 'failed' }, k: MADE_ROLL_KIND, id: '-', note: /** @type {any} */ (e)?.name ?? 'Error' };
  }
}
