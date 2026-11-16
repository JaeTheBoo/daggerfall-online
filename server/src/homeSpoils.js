// @ts-check
// A home's spoils (src/net/realm/spoilBook.js): a relay's receipt verified with the relay's own key, its account the
// home's player, rolled once by the game server at the level the home holds, and the roll's pieces and gold proved
// by it when they arrive or are claimed, once each. The home's own methods call these; nothing here writes a store.
import { JUDGE_KEY_HEADER, JUDGE_PATH, JUDGE_WAIT_MS } from '../../src/net/realm/actKinds.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { flagsWith } from '../../src/net/realm/claimBook.js';
import { stacks, stackKeyOf, countOf, pieceBookOf } from '../../src/net/realm/pieceBook.js';
import { servedPut, pieceMarked, markOf, markedCopy } from './homeServedArrivals.js';
import {
  SPOIL_ROLL_KIND, SPOIL_EARNED, SPOIL_SLOTS_MAX, spoilBookOf, spoilIdOf, spoilFrameOk, spoilTermsOf, spoilLevelOf, spoilSlotsOf, spoilOpen, spoilDone,
  spoilTaken, spoilShown, spoilGoldAsked, spoilPieceAsked, spoilsTidied, spoilTributeAsked,
} from '../../src/net/realm/spoilBook.js';
import { _b64url } from '../../src/net/identityToken.js';
import { verifyReceipt } from '../../src/net/gate/gateReceipt.js';
import { verifyRaidReceipt } from '../../src/net/raid/raidReceipt.js';
import { verifyStaffReceipt } from '../../src/net/staffEvent/staffEventReceipt.js';
import { verifyDragonReceipt } from '../../src/net/dragon/dragonReceipt.js';
import { verifySerpentReceipt } from '../../src/net/serpent/serpentReceipt.js';
import { verifyKetchReceipt } from '../../src/net/ketch/ketchReceipt.js';
import { verifySdReceipt } from '../../src/net/superDungeon/sdReceipt.js';
import { verifyStarReceipt } from '../../src/net/starfall/starReceipt.js';
import { verifyEgReceipt } from '../../src/net/eliteGates/egReceipt.js';
import { verifyTitheReceipt } from '../../src/net/gate/titheReceipt.js';
import { verifyDelveReceipt } from '../../src/net/delve/delveReceipt.js';
import { judgeOn } from './homeActs.js';
import { earnedAsked } from './homeEarned.js';
import { egTermsOf } from './homeEgSpoils.js';
import { errandAsked } from './homeErrand.js';
import { siteAsked } from './homeSites.js';
import { SITE_POOLS } from '../../src/net/realm/siteTerms.js';

/** Each pool's verifier: the relay's own, as the account service reads it. */
const VERIFIERS = Object.freeze({
  gate: verifyReceipt,
  raid: verifyRaidReceipt,
  staff: verifyStaffReceipt,
  dragon: verifyDragonReceipt,
  serpent: verifySerpentReceipt,
  ketch: verifyKetchReceipt,
  sd: verifySdReceipt,
  star: verifyStarReceipt,
  eg: verifyEgReceipt,
  tithe: verifyTitheReceipt,
  delve: verifyDelveReceipt,
});
/** The same, for the Lost and Found's door (homeLost.js). */
export const SPOIL_VERIFIERS = VERIFIERS;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);
/** Whether a relay with no key or judge was said once. */
let spoilsUnheld = false;

/** The relay's public key, worked out once from its signing key (GATE_SIGNING_KEY), or null for none. */
let relayKey = { raw: '', key: /** @type {CryptoKey | null} */ (null) };
/** @param {any} env @returns {Promise<CryptoKey | null>} */
export async function relayVerifyKey(env) {
  const raw = typeof env?.GATE_SIGNING_KEY === 'string' ? env.GATE_SIGNING_KEY : '';
  if (!raw) return null;
  if (relayKey.raw === raw) return relayKey.key;
  let key = null;
  try {
    const bytes = _b64url.decode(raw.replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, ''));
    if (bytes) {
      const priv = await crypto.subtle.importKey('pkcs8', bytes, { name: 'Ed25519' }, true, ['sign']);
      const jwk = /** @type {JsonWebKey} */ (await crypto.subtle.exportKey('jwk', priv));
      key = await crypto.subtle.importKey('jwk', { kty: 'OKP', crv: 'Ed25519', x: jwk.x }, { name: 'Ed25519' }, false, ['verify']);
    }
  } catch {
    key = null;
  }
  relayKey = { raw, key };
  return key;
}

/** The spoils book of held character `h`, or null. @param {any} h */
export const spoilBookHeld = (h) => spoilBookOf(/** @type {any} */ (heldOf(h.heldClock) ?? newHeld()).sb);
/** `h` with its held clock carrying spoils book `book`. @param {any} h @param {unknown} book */
export function spoilBookSet(h, book) {
  const clock = /** @type {any} */ ({ ...(heldOf(h.heldClock) ?? newHeld()) });
  delete clock.sb;
  const sb = spoilBookOf(book);
  h.heldClock = sb ? { ...clock, sb } : clock;
}

/**
 * The game server's roll for `ask`, the list as it answered, or null when it cannot be reached or did not answer well.
 * @param {any} env @param {Record<string, unknown>} ask @returns {Promise<any[] | null>}
 */
export async function askSpoilRoll(env, ask) {
  const out = await spoilJudged(env, ask);
  return out?.ok === true && Array.isArray(out.ls) ? out.ls : null;
}

/** The judge's answer to a spoils ask, whole, or null when it cannot be reached. @param {any} env @param {Record<string, unknown>} ask */
export async function spoilJudged(env, ask) {
  if (!judgeOn(env)) return null;
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body: JSON.stringify({ k: SPOIL_ROLL_KIND, ...ask }),
    signal: AbortSignal.timeout(JUDGE_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res = typeof svc?.fetch === 'function' ? await svc.fetch(new Request(`https://judge${JUDGE_PATH}`, init)) : await fetch(`${env.GS_JUDGE_URL}${JUDGE_PATH}`, init);
    const out = await res.json().catch(() => null);
    return record(out) ? out : null;
  } catch {
    return null;
  }
}

/**
 * A page's ask for a receipt's spoils (spoilBook.js spoilFrameOk). The receipt must verify with the relay's key and
 * name the home's player. Rolled once, at the level the home holds and no higher than the receipt allows; asked again
 * it answers what is left of the same roll, and a receipt spent answers nothing. Answers `spoiled` with the list the
 * page shows (`ls`), or a refusal: `sign` (a forgery, expired), `acct` (another's), `spent`, `judge`; under `log`
 * the first three are `off`.
 * @param {any} home the Character @param {any} ws @param {any} m @param {string} mode the home's claims, `on`, `log` or `off`
 */
export function spoilAsked(home, ws, m, mode) {
  if (SPOIL_EARNED.includes(m?.p)) return earnedAsked(home, ws, m, mode);
  if (m?.p === 'errand') return errandAsked(home, ws, m, mode);
  if (SITE_POOLS.includes(m?.p)) return siteAsked(home, ws, m, mode);
  return home._serial(async () => {
    await home._ready();
    const h = home.held;
    const q = Number.isSafeInteger(m?.q) ? m.q : null;
    const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'spoiled', q, ok: false, why });
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (mode === 'off') return no('off');
    if (!spoilFrameOk(m)) return no('shape');
    if (h.dead || h.going || typeof h.save !== 'string') return no('held');
    if (!home.gains.take()) return no('busy');
    const nowS = Math.floor(Date.now() / 1000);
    const key = await relayVerifyKey(home.env);
    // a relay with no receipt key or no judge rolls no spoils: the page rolls its own, as before
    if (!key || !judgeOn(home.env)) {
      if (!spoilsUnheld) console.warn(`spoils: ${h.id} the relay has no ${key ? 'judge' : 'receipt key'}: the pages roll the spoils`);
      spoilsUnheld = true;
      return no('off');
    }
    const v = await /** @type {any} */ (VERIFIERS)[m.p](m.r, key, { subtle: crypto.subtle, nowS });
    // under `log` a refusal is only counted, and the page rolls its own as before
    const refused = (/** @type {string} */ why, /** @type {string} */ said) => {
      h.flags = flagsWith(h.flags, mode === 'log' ? `log-spoil-${why}` : `spoil-${why}`);
      console.log(`spoils: ${h.id} ${mode} ${m.p} receipt refused: ${said}`);
      return no(mode === 'log' ? 'off' : why);
    };
    if (!v.ok) return refused('sign', v.why);
    if (v.claims.s !== h.player) return refused('acct', 'another account');
    const id = spoilIdOf(m.p, m.r);
    let book = spoilsTidied(spoilBookHeld(h), nowS);
    if (spoilDone(book, id)) return refused('spent', 'spent');
    // an Elite Breach's terms are the account service's claim's: its seed, its pity, the week's pay and its embers
    const eg = m.p === 'eg' ? await egTermsOf(home.env, h.player, v.claims) : null;
    if (home.held !== h) return;
    if (eg && 'no' in eg) return eg.no === 'server' ? no('judge') : refused('terms', eg.no);
    const terms = eg ?? spoilTermsOf(m.p, v.claims, { hd: m.hd });
    if (!terms) return refused('sign', 'terms');
    const open = spoilOpen(book, id);
    const lv = home._fieldsOf(h).level;
    const level = open ? open[2] : spoilLevelOf(Number.isSafeInteger(lv) ? lv : 1, terms.cap);
    const list = await askSpoilRoll(home.env, { p: m.p, c: terms.seed, lv: level, t: terms.terms });
    if (home.held !== h) return;
    if (!list) return no('judge');
    if (!open) {
      book = spoilTaken(book, { id, until: v.claims.e, level, slots: spoilSlotsOf(list) }, nowS);
      spoilBookSet(h, book);
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      await home._keepLight();
      await home._arm();
      console.log(`spoils: ${h.id} ${mode} ${m.p} rolled at level ${level}: ${list.length} things`);
    }
    // the roll as the game server answered it: what arrives off it is laid as these records (homeServedArrivals.js)
    await spoilRolled(home, h, id, list);
    const entry = spoilOpen(book, id);
    home._tellOne(ws, { t: 'spoiled', q, ok: true, s: id, ls: entry ? spoilShown(list, entry) : [] });
  });
}

const slotTag = (/** @type {string} */ id, /** @type {number} */ i) => `s:${id}.${i}`;
/**
 * Piece book `book` with receipt `id`'s roll `list` kept slot by slot, as the game server rolled it: a stack's record,
 * a piece's marks (homeServedArrivals.js), each slot still open in `slots`. A receipt's that `open` no longer holds is
 * let go. `out` the grants its bound pushed out, to lay. @param {any} book @param {string} id @param {any[]} list
 * @param {Set<string>} open @param {any[]} slots
 */
export function spoilRecordsKept(book, id, list, open, slots) {
  const b = pieceBookOf(book) ?? {};
  const live = (/** @type {string} */ tag) => !tag.startsWith('s:') || (open.has(tag.slice(2).split('.')[0]) && !tag.startsWith(`s:${id}.`));
  let next = pieceBookOf({ ...b, sr: (b.sr ?? []).filter((e) => live(e[0])), pm: (b.pm ?? []).filter((e) => live(e[0])) });
  /** @type {{ it: any, n: number }[]} */
  const out = [];
  for (const [i, p] of list.slice(0, SPOIL_SLOTS_MAX).entries()) {
    if (p?.kind !== 'item' || !record(p.item) || !slots[i]) continue;
    if (!stacks(p.item)) next = pieceMarked(next, slotTag(id, i), p.item);
    else {
      const r = servedPut(next, slotTag(id, i), [{ it: p.item, n: countOf(p.item) }]);
      next = r.book;
      out.push(...r.out);
    }
  }
  return { book: next, out };
}

/** Receipt `id`'s roll `list` kept in the piece book of character `h` of home `home`, and stored, where it moved
 *  anything: a restart lays what arrives off it as rolled. @param {any} home @param {any} h @param {string} id @param {any[]} list */
export async function spoilRolled(home, h, id, list) {
  const sb = spoilBookHeld(h);
  const entry = spoilOpen(sb, id);
  if (!entry || !Array.isArray(list)) return;
  const was = home._pieceBook(h);
  const r = spoilRecordsKept(was, id, list, new Set((sb?.o ?? []).map((e) => e[0])), entry[3]);
  if (!r.out.length && JSON.stringify(pieceBookOf(was)) === JSON.stringify(r.book)) return;
  home._servedSet(h, r.book, r.out);
  h.dirty = true;
  h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  await home._keepLight();
}

/**
 * The records the piece book `pb` holds of the slots that went from `was` to spent in `now`: a stack's by its slot,
 * a piece's marks. Answers them and the book with them let go.
 * @param {any} was @param {any} now @param {any} pb @returns {{ pb: any, recs: { it: any, n: number }[], mk: any[] | null }}
 */
function slotsSpent(was, now, pb) {
  /** @type {{ it: any, n: number }[]} */
  const recs = [];
  let mk = null;
  let book = pb;
  for (const e of was?.o ?? []) {
    const after = (now?.o ?? []).find((/** @type {any} */ x) => x[0] === e[0]);
    for (const [i, slot] of e[3].entries()) {
      if (slot === 0 || (after && after[3][i] !== 0)) continue;
      const tag = slotTag(e[0], i);
      const rec = (pieceBookOf(book)?.sr ?? []).find((x) => x[0] === tag);
      if (rec) recs.push({ it: rec[1], n: slot[1] });
      mk = markOf(book, tag)?.slice(2) ?? mk;
      const b = pieceBookOf(book);
      if (b) book = pieceBookOf({ ...b, sr: (b.sr ?? []).filter((x) => x[0] !== tag), pm: (b.pm ?? []).filter((x) => x[0] !== tag) });
    }
  }
  return { pb: book, recs, mk };
}

/**
 * The arrivals of a pack frame a roll proves: a fresh piece whose print an open slot holds, a stacking kind's rise
 * by the slots of its key, spent from the book. Answers the piece book after, with each stacking kind's room, and adds
 * each single piece proved to `stocked`. Each slot's roll as the piece book keeps it (spoilRecordsKept) is noted by its
 * arrival, in `served` or `copies`, and let go; a slot with no record is laid as the least (homeServedArrivals.js).
 * @param {any} h @param {any[]} arrivals @param {{ by: Map<string, any>, counts: Map<string, number> }} held @param {any} book
 * @param {Map<string, any>} arrived @param {Set<string>} stocked @param {{ served?: Map<string, { it: any, n: number }[]>, copies?: Map<string, any> }} [rolls]
 */
export function spoilsArrived(h, arrivals, held, book, arrived, stocked, { served = new Map(), copies = new Map() } = {}) {
  let sb = spoilBookHeld(h);
  if (!sb?.o?.length) return { book };
  let pb = book;
  for (const a of arrivals) {
    if (!record(a?.it) || stocked.has(a.i) || a.k === 'pile' || a.k === 'quest') continue;
    if (stacks(a.it)) {
      const k = stackKeyOf(a.it);
      const need = (a.n ?? countOf(a.it)) - (held.counts.get(k) ?? 0) + (pb?.on?.[k] ?? 0) - (pb?.sk?.[k] ?? 0);
      const was = JSON.parse(JSON.stringify(sb));
      const got = spoilPieceAsked(sb, a.it, need);
      if (!got.n) continue;
      sb = got.book;
      const spent = slotsSpent(was, sb, pb);
      if (spent.recs.length) served.set(a.i, spent.recs);
      pb = { ...(spent.pb ?? {}), sk: { ...(pb?.sk ?? {}), [k]: (pb?.sk?.[k] ?? 0) + got.n } };
      continue;
    }
    const uid = typeof a.it.uid === 'string' ? a.it.uid : null;
    if (uid && (held.by.has(uid) || arrived.has(uid))) continue;
    const was = JSON.parse(JSON.stringify(sb));
    const got = spoilPieceAsked(sb, a.it);
    if (!got.n) continue;
    sb = got.book;
    const spent = slotsSpent(was, sb, pb);
    pb = spent.pb;
    const copy = markedCopy(a.it, spent.mk);
    if (copy) copies.set(a.i, copy);
    stocked.add(a.i);
  }
  spoilBookSet(h, sb);
  return { book: pb };
}

/**
 * The kinds of gold the home pays only out of what the game server rolled for it: a receipt's spoils, a bounty's or
 * a hunter's mark's purse, a contract's pay, and a deed's (a tribute, an errand's haul).
 */
export const ROLLED_KINDS = Object.freeze(['spoil', 'bounty', 'contract', 'deed']);

/**
 * A gain frame's claims with each claim of a rolled kind held to the coin its key's slot has left, spent now. Gold the
 * home never rolled has no slot, so nothing is left of it. A deed's claim with no key is a Tribute's: under `on` the
 * home paid it on the kill (spoilsTribute), so nothing is left of a claim; under `log` it is held to the gold the game
 * server told the kills' Tributes paid. Under `on` a claim asks no more than is left; under `log` it stands, and what
 * `on` would have cut is counted (`log-` and the kind, `-left`). The claim book then pays the rest.
 * @param {any} h @param {any[]} cs @param {string} mode the home's claims, `on` or `log`
 */
export function spoilsClaimed(h, cs, mode) {
  if (!cs.some((c) => ROLLED_KINDS.includes(c?.k))) return cs;
  let sb = spoilBookHeld(h);
  const out = cs.map((c) => {
    if (!ROLLED_KINDS.includes(c?.k)) return c;
    const tribute = c.k === 'deed' && c.key === undefined;
    const got = tribute ? (mode === 'on' ? { book: sb, left: 0 } : spoilTributeAsked(sb, c.c)) : spoilGoldAsked(sb, c.key);
    sb = got.book;
    if (!(c.c > got.left)) return c;
    h.flags = flagsWith(h.flags, mode === 'on' ? `${c.k}-left` : `log-${c.k}-left`);
    return mode === 'on' ? { ...c, c: got.left } : c;
  });
  spoilBookSet(h, sb);
  return out;
}

/**
 * The Tribute a batch's kill pays, which the home pays on the kill under `on`: the gold the game server said the seat's
 * worn Tributes pay, a whole number past 0, or 0. @param {any} ev a kill event @param {string} mode the home's claims
 */
export const spoilsTribute = (ev, mode) => (mode === 'on' && ev?.k === 'kill' && ev.nb !== 1 && Number.isSafeInteger(ev.tg) && ev.tg > 0 ? ev.tg : 0);
