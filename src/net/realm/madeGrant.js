// @ts-check
// What the account service made for a character, proved to the character's home. The service signs its word on what
// an answer put in the pack or laid on a held piece (server-account/src/madeWords.js): a brew's potions, a withdrawal
// from the Stores, a haul's goods, a temper, a reforge with Essence, a try for a socket, a gem refined or traded for.
// A crafted piece's word is its own product record (productRecord.js), signed at the craft. The page sends the words as
// the proof of an arrival or a change of kind `made` (`pf: { mg }`, proofBook.js). The made prover (server/src/homeMade.js)
// verifies them with the service's key, has the judge mint what they name (game-server/src/madeMints.js) and spends each
// good once (madeBook.js), so the piece, its kind and its count are the service's. Pure: all three run it.
import { _b64url, SIG_BYTES, ID_RE } from '../identityToken.js';
import { verifyProductRecord, PRODUCT_RECORD_V, PRODUCT_RECORD_MAX } from '../productRecord.js';
import { madeBookOf, madeSpent, madeSpentIn, madeUnderFloor } from './madeBook.js';
import { pieceBookOf, WORN_MAX, wearOk } from './pieceBookShape.js';
import { mixGoodOk } from '../mixLaw.js';
import { UNKNOWN_GEM_TYPES } from '../gemVeins.js';
import { socketFailsMost, socketTryOf } from '../socketLaw.js';
import { specialGemById } from '../specialGemLaw.js';

/** The only version of a made word. */
export const MADE_V = 'm1';
/** The longest made word. */
export const MADE_WORD_MAX = 512;
/** The kind the judge mints a made word's goods by, beside its acts; and the proved kind its arrivals are asked as. */
export const MADE_ROLL_KIND = 'made';
/** How long a made word stays good: a kept craft or withdrawal may be answered days after it was asked. */
export const MADE_LIFE_S = 30 * 86_400;
/** The most words one arrival or change carries. */
export const MADE_PER_ENTRY = 4;
/** The works a made word names. */
export const MADE_WORKS = Object.freeze(['brew', 'mix', 'stores', 'haul', 'temper', 'reforge', 'socket', 'refine']);
/** The most goods one word names: a harvest's material, its gem, its second find, and its trophy or its Unknown Gem. */
const GOODS_MAX = 4;
/** A haul's key (net/nodeLaw.js haulKey): its pixel, its day and its id. */
const HAUL_KEY = /^haul:-?\d{1,4}:-?\d{1,4}:\d{1,6}:[0-9a-f]{12}$/;
const CHAR_RE = /^[A-Za-z0-9_-]{4,64}$/;
const NAME_RE = /^[A-Za-z0-9 '_:.-]{1,48}$/;
const PROVENANCE = /^[0-9a-f]{16}$/;
const MADE_ID = /^[0-9a-f]{16}$/;

const enc = new TextEncoder();
const dec = new TextDecoder();
const int = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;
const named = (/** @type {unknown} */ v) => typeof v === 'string' && NAME_RE.test(v);

/**
 * Whether `g` is one of the goods work `w` names: a brew's `['potion', id, count, potent]`, a mix's (mixLaw.js
 * mixGoodOf), a withdrawal's or a harvest's `['stuff', material, n]`, a haul's trophy `['fish', haul, climate]`, a
 * Trophy Hunter's `['mount', hide]`, a gem vein's Unknown Gem `['ugem', type, id]`, a temper's `['temper', recipe,
 * quality, provenance | null]`, a reforge's `['reforge', tier, count, seed]`, a try for a socket's `['socket', gear,
 * nth, fails, hard, opened]`, and a refining's special gem `['sgem', gem, id]` or, for three of them, an Unknown Gem.
 * @param {string} w @param {unknown} g
 */
export function madeGoodOk(w, g) {
  if (!Array.isArray(g)) return false;
  if (w === 'brew') return g.length === 4 && g[0] === 'potion' && named(g[1]) && int(g[2], 1, 3) && int(g[3], 0, 100);
  if (w === 'mix') return mixGoodOk(g);
  const stuff = g.length === 3 && g[0] === 'stuff' && named(g[1]) && int(g[2], 1, 1000);
  if (w === 'stores') return stuff;
  if (w === 'haul')
    return (
      stuff ||
      (g.length === 3 && g[0] === 'fish' && typeof g[1] === 'string' && HAUL_KEY.test(g[1]) && int(g[2], 0, 255)) ||
      (g.length === 2 && g[0] === 'mount' && named(g[1])) ||
      gemGoodOk(g, 'ugem', UNKNOWN_GEM_TYPES.includes(g[1]))
    );
  if (w === 'temper')
    return (
      g.length === 4 &&
      g[0] === 'temper' &&
      named(g[1]) &&
      int(g[2], 0, 4) &&
      (g[3] === null || (typeof g[3] === 'string' && PROVENANCE.test(g[3])))
    );
  if (w === 'reforge')
    return g.length === 4 && g[0] === 'reforge' && named(g[1]) && int(g[2], 0, 64) && int(g[3], 0, 0xffffffff);
  if (w === 'socket') return g.length === 6 && g[0] === 'socket' && socketGoodOk(g);
  if (w === 'refine')
    return (
      gemGoodOk(g, 'sgem', specialGemById(g[1]) !== null) || gemGoodOk(g, 'ugem', UNKNOWN_GEM_TYPES.includes(g[1]))
    );
  return false;
}

/** Whether a good is one gem of a kind with its record's id, where its second word `isKnown`.
 *  @param {unknown[]} g @param {string} kind @param {boolean} isKnown */
const gemGoodOk = (g, kind, isKnown) =>
  g.length === 3 && g[0] === kind && isKnown && typeof g[2] === 'string' && PROVENANCE.test(g[2]);

/** Whether a try's word names a socket its gear can have, a count of failed tries it can come to, and two yes or no
 *  answers. @param {unknown[]} g */
function socketGoodOk([, gear, nth, fails, isHard, opened]) {
  const attempt = socketTryOf(gear, nth);
  if (!attempt || typeof isHard !== 'boolean' || typeof opened !== 'boolean') return false;
  return int(fails, 0, socketFailsMost(attempt, isHard));
}

/** Whether `c` is a made word's claims and nothing else: its id, the account, the character, the work, its goods
 *  and when it was made. @param {any} c */
export function madeClaimsValid(c) {
  if (!c || typeof c !== 'object' || Array.isArray(c)) return false;
  if (Object.keys(c).some((k) => !['m', 's', 'h', 'w', 'g', 'i'].includes(k))) return false;
  if (typeof c.m !== 'string' || !MADE_ID.test(c.m)) return false;
  if (typeof c.s !== 'string' || !ID_RE.test(c.s) || typeof c.h !== 'string' || !CHAR_RE.test(c.h)) return false;
  if (!MADE_WORKS.includes(c.w) || !Number.isSafeInteger(c.i) || c.i < 0) return false;
  if (!Array.isArray(c.g) || c.g.length < 1 || c.g.length > GOODS_MAX) return false;
  return c.g.every((/** @type {unknown} */ g) => madeGoodOk(c.w, g));
}

/** The id of work `w` asked by account `s` as request `rid`: the same for every answer to that request.
 *  @param {SubtleCrypto} subtle @param {string} w @param {string} s @param {string} rid */
export async function madeIdOf(subtle, w, s, rid) {
  const d = new Uint8Array(await subtle.digest('SHA-256', enc.encode(`made|${w}|${s}|${rid}`)));
  return Array.from(d.subarray(0, 8), (b) => b.toString(16).padStart(2, '0')).join('');
}

/**
 * A made word, signed with the service's identity key; with no key, none (a word nobody can verify proves nothing).
 * @param {{ m: string, s: string, h: string, w: string, g: unknown[][] }} what @param {CryptoKey | null} privateKey
 * @param {{ subtle: SubtleCrypto, nowS: number }} env @returns {Promise<string | null>}
 */
export async function mintMadeWord({ m, s, h, w, g }, privateKey, { subtle, nowS }) {
  const claims = { m, s, h, w, g, i: nowS };
  if (!privateKey || !madeClaimsValid(claims)) return null;
  const body = _b64url.encode(enc.encode(JSON.stringify(claims)));
  const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, enc.encode(`${MADE_V}.${body}`)));
  const word = `${MADE_V}.${body}.${_b64url.encode(sig)}`;
  return word.length <= MADE_WORD_MAX ? word : null;
}

/** A made word's claims, read with no verdict on them: the page's, to know what a word names. @param {unknown} word */
export function readMadeWord(word) {
  if (typeof word !== 'string' || word.length > MADE_WORD_MAX) return null;
  const parts = word.split('.');
  if (parts.length !== 3 || parts[0] !== MADE_V) return null;
  const raw = _b64url.decode(parts[1]);
  if (!raw) return null;
  try {
    const c = JSON.parse(dec.decode(raw));
    return madeClaimsValid(c) ? c : null;
  } catch {
    return null;
  }
}

/**
 * A made word's claims when its signature is the service's, else null. The version is read first and the signature
 * before the body. @param {unknown} word @param {CryptoKey} publicKey @param {{ subtle: SubtleCrypto }} env
 */
export async function verifyMadeWord(word, publicKey, { subtle }) {
  if (typeof word !== 'string' || word.length > MADE_WORD_MAX) return null;
  const parts = word.split('.');
  if (parts.length !== 3 || parts[0] !== MADE_V || !parts[2]) return null;
  const sig = _b64url.decode(parts[2]);
  if (!sig || sig.length !== SIG_BYTES) return null;
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, enc.encode(`${parts[0]}.${parts[1]}`));
  } catch {
    return null;
  }
  return good ? readMadeWord(word) : null;
}

/** The words a proof carries (`pf: { mg }`, one word or a list), each a made word or a product record.
 *  @param {unknown} pf @returns {string[]} */
export function madeWordsOf(pf) {
  const mg = pf && typeof pf === 'object' ? /** @type {any} */ (pf).mg : undefined;
  const list = typeof mg === 'string' ? [mg] : Array.isArray(mg) ? mg : [];
  const most = Math.max(MADE_WORD_MAX, PRODUCT_RECORD_MAX);
  return list.filter((w) => typeof w === 'string' && w.length <= most).slice(0, MADE_PER_ENTRY);
}

/** Whether `word` is a crafted piece's product record rather than a made word. @param {string} word */
export const madeIsRecord = (word) => word.startsWith(`${PRODUCT_RECORD_V}.`);

/**
 * A word heard, verified: a crafted piece's record (`w` 'piece') or a made word, with its id `m`, its time `i` and what
 * the judge is to mint (`r` the record, `g` the goods). `no` where it is not the service's (`forged`) or is another
 * character's (`foreign`). @param {string} word @param {CryptoKey} key
 * @param {{ subtle: SubtleCrypto, account: string | null, character: string }} at
 * @returns {Promise<{ m: string, i: number, w: string, g?: unknown[][], r?: string } | { no: string }>}
 */
export async function madeHeard(word, key, { subtle, account, character }) {
  let out = null;
  if (madeIsRecord(word)) {
    const v = await verifyProductRecord(word, key, { subtle });
    if (v.ok) out = { m: v.claims.p, i: v.claims.i, w: 'piece', s: v.claims.s, h: v.claims.h, r: word };
  } else {
    const c = await verifyMadeWord(word, key, { subtle });
    if (c) out = { m: c.m, i: c.i, w: c.w, s: c.s, h: c.h, g: c.g };
  }
  if (!out) return { no: 'forged' };
  if (out.s !== account || out.h !== character) return { no: 'foreign' };
  const { s: _s, h: _h, ...kept } = out;
  return kept;
}

/** The ids a word's goods are spent by: a crafted piece's by its provenance, a made word's each by its place.
 *  @param {{ m: string, w: string, g?: unknown[] }} v */
export const madeGoodIds = (v) => (v.w === 'piece' ? [v.m] : (v.g ?? []).map((_, gi) => `${v.m}.${gi}`));

/** The reasons a proof is refused, the one nearest a proof last: the one a refusal names. */
const REASONS = ['forged', 'foreign', 'unlike', 'stale', 'spent'];
const nearer = (/** @type {string} */ a, /** @type {string} */ b) => (REASONS.indexOf(b) > REASONS.indexOf(a) ? b : a);

/**
 * What the words heard prove of one arrival or change, on the made book `book`: `like` says whether a good the judge
 * minted is the thing the page holds (a piece by its print, a stack by its kind). Each good proves once: a piece
 * takes the first open one, a stack every open one of its kind (`n`). Answers the book and goods spent, or a refusal.
 * @param {unknown} book @param {{ v: any, outs: (any | null)[] }[]} heard each word's verdict and the judge's mint of each good
 * @param {(o: any) => boolean} like @param {{ nowS: number, one: boolean }} at
 * @returns {{ book: any, ids: string[], n: number } | { no: string }}
 */
export function madeVerdict(book, heard, like, { nowS, one }) {
  let b = madeBookOf(book);
  let why = 'forged';
  /** @type {string[]} */
  const ids = [];
  let n = 0;
  for (const { v, outs } of heard) {
    if (!v || 'no' in v) {
      why = nearer(why, v?.no ?? 'forged');
      continue;
    }
    const stale = nowS - v.i > MADE_LIFE_S || madeUnderFloor(b, v.i);
    const goods = madeGoodIds(v);
    why = nearer(why, 'unlike');
    for (let gi = 0; gi < goods.length; gi++) {
      const o = outs[gi];
      if (!o || !like(o)) continue;
      if (stale || madeSpentIn(b, goods[gi])) {
        why = nearer(why, stale ? 'stale' : 'spent');
        continue;
      }
      b = madeSpent(b, goods[gi], v.i);
      ids.push(goods[gi]);
      n += Number.isSafeInteger(o.n) ? o.n : 1;
      if (one) return { book: b, ids, n };
    }
  }
  return ids.length ? { book: b, ids, n } : { no: why };
}

/**
 * Piece book `book` with the wear a proved change leaves on piece `it`, told as the page's save numbered `n`: a temper
 * keeps the share of wear the piece had (`was` the home's copy before it, its wear as last told), so the wear it rose
 * to is the change's and no mend. Wear past that share stays the page's word.
 * @param {any} book @param {any} was @param {any} it @param {number} n
 */
export function madeWorn(book, was, it, n) {
  const b = pieceBookOf(book) ?? {};
  const uid = it?.uid;
  if (
    typeof uid !== 'string' ||
    !was ||
    !(was.maxCondition > 0) ||
    !wearOk(it.currentCondition) ||
    !(it.maxCondition > 0)
  )
    return pieceBookOf(b);
  const told = (b.wr ?? []).find(([u]) => u === uid);
  const have = told ? told[1] : wearOk(was.currentCondition) ? was.currentCondition : null;
  if (have === null) return pieceBookOf(b);
  const most = Math.max(0, Math.min(it.maxCondition, Math.round(it.maxCondition * (have / was.maxCondition))));
  const kept = /** @type {[string, number, number]} */ ([uid, Math.min(it.currentCondition, most), n]);
  b.wr = [...(b.wr ?? []).filter(([u]) => u !== uid), kept].slice(-WORN_MAX);
  return pieceBookOf(b);
}
