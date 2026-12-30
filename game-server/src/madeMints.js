// @ts-check
// The judge's mint of what the account service made (src/net/realm/madeGrant.js): a home that verified a made word
// asks what it names, and this answers the pieces as the page's own code makes them. A crafted piece is minted off its
// record, a brew's potions and a material's units as the station and the Stores mint them, a haul's and a hunt's
// trophy as the harvest's answer mints them, a temper, a reforge and a socket laid on the home's own copy of the piece. The home compares them with what its page holds; nothing here reads a save.
import { MADE_ROLL_KIND } from '../../src/net/realm/madeGrant.js';
import { readProductRecord, madeOfClaims } from '../../src/net/productRecord.js';
import { mintPiece, temperItem, reforgeItem } from '../../src/systems/smithItems.js';
import { brewItems, mixedPotionOf } from '../../src/systems/alchemyItems.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { temperRecipeOf } from '../../src/net/temperLaw.js';
import { reforgeCount } from '../../src/systems/loot/lootRarity.js';
import { laySocketTry } from '../../src/systems/loot/socketCraft.js';
import { asOnlinePage } from './lootRolls.js';
import { speciesOfHaul } from '../../src/world/haulSpecies.js';
import { createFishItem } from '../../src/systems/deepWater/deepWatersFishItems.js';
import { mintTrophy } from '../../src/systems/hunt/trophies.js';
import { HIDES } from '../../src/net/professionLaw.js';
import { mintSpecialGem, mintUnknownGem } from '../../src/systems/gems.js';

/** The most words one ask names. */
const ASK_MAX = 24;
const SHAPE = { ok: false, why: 'shape' };
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/**
 * A crafted piece off its record, as the page's craft mints it (smithItems.js mintPieces), or null. A Master Joiner's
 * piece with no maker's name is marked by the craft's answer and not by its record, and a mark with no name is no
 * mark, so that piece is minted beside it. @param {string} rec
 */
function pieceOf(rec) {
  const c = readProductRecord(rec);
  if (!c) return null;
  const mint = (/** @type {boolean} */ marked) =>
    mintPiece({ ...madeOfClaims(c), marked }, c.p);
  const it = mint(c.a === 1);
  const unnamed = it && c.a !== 1 && c.m == null ? mint(true) : null;
  return it ? { it, ...(unnamed && unnamed.marked === true ? { alt: [unnamed] } : {}) } : null;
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

/** A Trophy Hunter's mount of hide `key`: the trophy of each beast that hide is skinned from, the first its piece and
 *  the rest beside it, its name the page's own words (`free`). @param {unknown} key */
function mountOf(key) {
  const hide = HIDES.find((h) => h.key === key);
  const all = (hide?.foes ?? []).map((f) => mintTrophy(f)).filter((it) => !!it);
  return all.length ? { it: all[0], ...(all.length > 1 ? { alt: all.slice(1) } : {}), free: 'name' } : null;
}

/** One good of a verified word, minted: a piece, or a stack with its count; null where it mints nothing.
 *  @param {any} w the word as the home asks it @param {unknown} g */
function goodOf(w, g) {
  if (!Array.isArray(g)) return null;
  if (g[0] === 'potion') {
    const items = brewItems({ potion: g[1], count: g[2], potent: g[3] });
    return items.length ? { it: { ...items[0], stackCount: items.length } } : null;
  }
  if (g[0] === 'mix') {
    const it = mixedPotionOf(g);
    return it ? { it: { ...it, stackCount: g[3] } } : null;
  }
  if (g[0] === 'stuff') return stuffOf(g[1], g[2]);
  if (g[0] === 'fish') {
    const it = createFishItem(speciesOfHaul(g[1], g[2]));
    return it ? { it } : null;
  }
  if (g[0] === 'mount') return mountOf(g[1]);
  if (g[0] === 'ugem' || g[0] === 'sgem') {
    const it = g[0] === 'ugem' ? mintUnknownGem(g[1], g[2]) : mintSpecialGem(g[1], g[2]);
    return it ? { it } : null;
  }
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
  if (g[0] === 'socket' && record(w.was)) {
    // a try's result, on a piece that stands as the try said: its next socket, its failed tries and its hardness
    const it = globalThis.structuredClone(w.was);
    const [, gear, nth, fails, hard, opened] = g;
    return laySocketTry(it, { gear, nth, fails, hard, opened }) ? { it } : null;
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
