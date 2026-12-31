// @ts-check
// The made prover (homeProofs.js PROVERS): an arrival or a change of kind `made` carries the account service's signed
// words on what it made (src/net/realm/madeGrant.js) as its proof, `pf: { mg, x? }`. Each word is verified with the
// service's key and held to this character, the judge mints what it names, and the piece the page holds must be one
// of those goods, each spent once in the prover's own book (madeBook.js). With no key or no judge to read a word by,
// the thing keeps the rules it had before; a judge that does not answer asks the page to wait.
import { JUDGE_KEY_HEADER, JUDGE_PATH, JUDGE_WAIT_MS } from '../../src/net/realm/actKinds.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';
import { MADE_ROLL_KIND, madeWordsOf, madeIsRecord, madeHeard, madeVerdict } from '../../src/net/realm/madeGrant.js';
import { printOf, stacks, stackKeyOf, countOf } from '../../src/net/realm/pieceBook.js';
import { judgeOn } from './homeActs.js';

/** The most mints of words kept for the arrivals that follow them: a harvest's goods arrive one kind at a time. */
const MINTS_KEPT = 64;
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
let keyHeld = { raw: '', key: /** @type {CryptoKey | null} */ (null) };
/** @type {Map<string, any[]>} what the judge minted of a word that makes goods, by the word's id and work */
const mintsKept = new Map();

/** The account service's public key, as the home reads tokens with it. @param {any} env */
async function serviceKey(env) {
  const raw = String(env?.IDENTITY_PUBLIC_KEY ?? '');
  if (!raw) return null;
  if (keyHeld.raw !== raw) keyHeld = { raw, key: await importPublicKeyB64(raw, { subtle: crypto.subtle }).catch(() => null) };
  return keyHeld.key;
}

/** A piece's print with its name left out: a good whose name is the page's own words (`free`). @param {any} it */
const namelessPrint = (it) => printOf({ ...it, name: '' });

/** A stack's Potent share: its kind's key leaves it out, so a plain brew's word would prove Potent potions. @param {any} it */
const potencyOf = (it) => it?.potent ?? 0;

/** A minted good as a verdict reads it: a single piece by its print, or by its print with no name where the name is
 *  the page's words, any of its alternatives too; a stack by its kind, its Potent share and count. @param {any} o */
function outOf(o) {
  const it = o?.it;
  if (!record(it)) return null;
  if (!stacks(it)) {
    const all = [it, ...(Array.isArray(o.alt) ? o.alt : []).filter((x) => record(x) && !stacks(x))];
    return o.free === 'name' ? { pn: all.map(namelessPrint) } : { p: printOf(it), ...(all.length > 1 ? { ap: all.slice(1).map(printOf) } : {}) };
  }
  const alt = (Array.isArray(o.alt) ? o.alt : []).filter((x) => record(x) && stacks(x)).map((x) => [stackKeyOf(x), potencyOf(x)]);
  return { s: stackKeyOf(it), pt: potencyOf(it), n: countOf(it), ...(alt.length ? { alt } : {}) };
}

/**
 * The judge's mint of each word asked, by its id: each good in the word's order, null where one mints nothing. Null
 * when the judge cannot be reached or did not answer well. @param {any} env @param {any[]} w
 * @returns {Promise<Map<string, any[]> | null>}
 */
async function askMade(env, w) {
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body: JSON.stringify({ k: MADE_ROLL_KIND, w }),
    signal: AbortSignal.timeout(JUDGE_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://judge${JUDGE_PATH}`, init))
        : await fetch(`${env.GS_JUDGE_URL}${JUDGE_PATH}`, init);
    const out = await res.json().catch(() => null);
    if (out?.ok !== true || !record(out.w)) return null;
    return new Map(w.map((a) => [a.m, (Array.isArray(out.w[a.m]) ? out.w[a.m] : []).map(outOf)]));
  } catch {
    return null;
  }
}

/** What the judge minted of the goods-making words `asks`, the kept first. @param {any} env @param {any[]} asks */
async function mintsOf(env, asks) {
  const keyOf = (/** @type {any} */ a) => `${a.m}|${a.w}`;
  const want = asks.filter((a) => !mintsKept.has(keyOf(a)));
  if (want.length) {
    const got = await askMade(env, want);
    if (!got) return null;
    for (const a of want) mintsKept.set(keyOf(a), got.get(a.m) ?? []);
    while (mintsKept.size > MINTS_KEPT) mintsKept.delete(/** @type {string} */ (mintsKept.keys().next().value));
  }
  return new Map(asks.map((a) => [a.m, mintsKept.get(keyOf(a)) ?? []]));
}

/** What a verified word asks the judge to mint. @param {any} v */
const askOf = (v) => ({ m: v.m, w: v.w, ...(v.g ? { g: v.g } : {}), ...(v.r ? { r: v.r } : {}) });
/** The works that change a held piece and put none in the pack. */
const CHANGE_WORKS = Object.freeze(['temper', 'reforge', 'socket']);
const changeWork = (/** @type {string} */ w) => CHANGE_WORKS.includes(w);

/**
 * The words of proof `pf` heard for the character `at` names, or null where none can be read here.
 * @param {import('./homeProofs.js').ProofAt} at @param {unknown} pf
 */
async function heardOf(at, pf) {
  const words = madeWordsOf(pf);
  if (!words.length || !judgeOn(at.env)) return null;
  const key = await serviceKey(at.env);
  if (!key) return null;
  const by = { subtle: crypto.subtle, account: at.account, character: at.id };
  const heard = [];
  for (const w of words) heard.push({ word: w, v: await madeHeard(w, key, by) });
  return { heard };
}

/**
 * An arrival of kind `made`: the piece, or the stack's kind, one the service made. Answers the good's id and, for a
 * stack, how many its words give. @param {import('./homeProofs.js').ProofAt} at @param {any} a
 */
async function madePiece(at, a) {
  const got = record(a?.it) ? await heardOf(at, a.pf) : null;
  if (!got) return null;
  // a temper's, a reforge's and a socket's word change a piece: no arrival is theirs
  const heard = got.heard.map(({ v }) => ('no' in v || !changeWork(v.w) ? v : { no: 'unlike' }));
  const asks = heard.filter((v) => !('no' in v)).map(askOf);
  const mints = asks.length ? await mintsOf(at.env, asks) : new Map();
  if (!mints) return { no: 'wait' };
  const stack = stacks(a.it) ? stackKeyOf(a.it) : null;
  const print = stack === null ? printOf(a.it) : null;
  const nameless = stack === null ? namelessPrint(a.it) : null;
  const pt = stack !== null ? potencyOf(a.it) : null;
  const like = (/** @type {any} */ o) =>
    stack !== null
      ? (o.s === stack && o.pt === pt) || (o.alt ?? []).some((/** @type {any[]} */ [s, p]) => s === stack && p === pt)
      : o.p === print || (o.ap ?? []).includes(print) || (o.pn ?? []).includes(nameless);
  const outs = heard.map((v) => ({ v, outs: 'no' in v ? [] : (mints.get(v.m) ?? []) }));
  const v = madeVerdict(at.book, outs, like, { nowS: Math.floor(Date.now() / 1000), one: stack === null });
  if ('no' in v) return v;
  return { id: v.ids[0], ...(stack !== null ? { n: v.n } : {}), b: v.book };
}

/**
 * A change of a held piece of kind `made`: a temper, a reforge or a socket the service made, laid on the home's own copy
 * (`was`). A temper's word may carry the piece's record re-signed at its new quality beside it.
 * @param {import('./homeProofs.js').ProofAt} at @param {any} u @param {any} was
 */
async function madePower(at, u, was) {
  const got = record(u?.it) && record(was) ? await heardOf(at, u.pf) : null;
  if (!got) return null;
  // a record beside the work is read only for it: the service's, and this character's
  const rec = got.heard.find(({ word, v }) => madeIsRecord(word) && !('no' in v))?.word ?? null;
  const heard = got.heard
    .filter(({ word }) => !madeIsRecord(word))
    .map(({ v }) => ('no' in v || changeWork(v.w) ? v : { no: 'unlike' }));
  const x = Number.isSafeInteger(u.pf?.x) ? { x: u.pf.x } : {};
  const outs = [];
  for (const v of heard) {
    if ('no' in v) {
      outs.push({ v, outs: [] });
      continue;
    }
    // the home's copy is the piece the work is laid on, so a change's mint is never kept for another
    const mint = await askMade(at.env, [{ ...askOf(v), was, ...x, ...(rec ? { r: rec } : {}) }]);
    if (!mint) return { no: 'wait' };
    outs.push({ v, outs: mint.get(v.m) ?? [] });
  }
  const print = printOf(u.it);
  const v = madeVerdict(at.book, outs, (o) => o.p === print, { nowS: Math.floor(Date.now() / 1000), one: true });
  return 'no' in v ? v : { id: v.ids[0], b: v.book };
}

/** The made prover: an arrival's piece and a held piece's change. */
export const madeProver = Object.freeze({ piece: madePiece, power: madePower });
