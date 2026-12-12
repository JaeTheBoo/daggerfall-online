// The game server's feed to the characters' homes on the relay (server/src/characterHome.js gsEvDoor, src/net/gsEvLaw.js):
// the loot its rooms grant, and the skill uses, kills, deaths, joins and leaves of its seats (seatEvents.js). Each
// event takes this server's producer id and its next sequence as it is pushed, and a home applies each sequence of a
// producer once, so an event sent twice costs nothing. The engine keeps a lane for each character (laneFeed.js), its
// records kept on disk under GS_FEED_DIR until their home has stored them. The producer id and the sequences are kept
// with the log's mark, a block of sequences at a time, so a restart goes on past every sequence the last run could have
// handed out.
import { sealGsEvs, gsEvValid, GS_EV_PATH, GS_EV_SIG_HEADER, GS_EV_BATCH_MAX, GS_EV_ITEM_MAX_BYTES, GS_EV_MAX_BYTES, GS_EV_PRODUCER_RE } from '../../src/net/gsEvLaw.js';
import { gsGrantAudienceOf, GS_GRANT_AUDIENCE_LIVE } from '../../src/net/gsGrantLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { createLaneFeed } from './laneFeed.js';
import { openFeedLog } from './feedLog.js';
import { seatNonceOk } from '../../src/net/realm/ownSeats.js';

/** How many sequences one write of the log's mark keeps: a restart starts past the block it was in. */
export const HOME_SEQ_BLOCK = 10_000;
/** The most events waiting to go past those owed (laneFeed.js trim): 1.5k seats' events for a minute, and more. */
export const HOME_FEED_QUEUE_MAX = 100_000;

const { subtle: defaultSubtle } = globalThis.crypto;

/** A fresh producer id, 16 hex digits. */
const mintProducer = () => Array.from(globalThis.crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');

/** A grant (loot.js) as the loot event its character's home applies: its gold, or its piece. */
export const lootEventOf = (/** @type {any} */ grant) => (grant && typeof grant === 'object' ? { ci: grant.ci ?? null, k: 'loot', gold: grant.gold, item: grant.item ?? null } : null);

/**
 * The feed to the homes at `url` (the relay), signing with `key` for `audience` as the grant feed does. Answers the
 * feed (laneFeed.js createLaneFeed) and its `producer`. `push(ev)` takes one event `{ ci, k, ... }` as the rooms make
 * it; one with no realm character is counted and sent nowhere. A home that asks its seat to read the record again
 * (`rr`, src/net/realm/ownRead.js) is handed to `reread` with the seat's nonce, and one that holds no pupil state
 * (`pupil: false`) to `pupilLost`.
 * @param {Parameters<typeof createLaneFeed>[1] & { reread?: ((ci: string, nonce: string) => void) | null, pupilLost?: ((ci: string) => void) | null }} options
 */
export function createHomeFeed(options) {
  const { reread = null, pupilLost = null, ...rest } = options;
  const answered = (/** @type {string} */ ci, /** @type {any} */ a) => {
    if (reread && seatNonceOk(a?.rr)) reread(ci, a.rr);
    if (pupilLost && a?.pupil === false) pupilLost(ci);
  };
  const store = options.store ?? null;
  const meta = store?.meta ?? {};
  const producer = typeof meta.p === 'string' && GS_EV_PRODUCER_RE.test(meta.p) ? meta.p : mintProducer();
  let seq = Number.isSafeInteger(meta.seqTo) && Number(meta.seqTo) > 0 ? Number(meta.seqTo) : 0;
  let seqTo = seq;
  const next = () => {
    seq++;
    if (seq > seqTo) {
      seqTo = seq + HOME_SEQ_BLOCK - 1;
      if (store) {
        store.meta = { ...store.meta, p: producer, seqTo };
        store.keepMeta();
      }
    }
    return seq;
  };
  /** The fields the law reads, in a record of their own, a piece copied, and the event's sequence. */
  const wire = (/** @type {any} */ ev) => {
    if (ev.ci == null) return null;
    /** @type {any} */
    const rec = { s: next(), ci: ev.ci, k: ev.k };
    if (ev.k === 'loot') {
      rec.gold = ev.gold;
      if (ev.item != null) rec.item = globalThis.structuredClone(ev.item);
    } else if (ev.k === 'use') {
      rec.u = { ...ev.u };
      if (ev.w) rec.w = Object.fromEntries(Object.entries(ev.w).map(([s, at]) => [s, [...at]]));
      if (ev.n !== undefined) {
        rec.n = ev.n;
        rec.m = ev.m;
      }
    } else if (ev.k === 'join' || ev.k === 'leave') rec.n = ev.n;
    // the worn set the seat's room judged, for its home to lay on the save (seatWear.js)
    else if (ev.k === 'wear') Object.assign(rec, { worn: ev.worn.map((/** @type {[string, number]} */ [u, s]) => [u, s]), n: ev.n });
    // a piece's wear a big boss's cast spent, for its home to hold the page's next save to (bossBlows.js)
    else if (ev.k === 'spent') Object.assign(rec, { u: ev.u, c: ev.c, w: ev.w });
    else if (ev.k === 'kill') {
      rec.t = ev.t;
      rec.l = ev.l;
      // a hunter's mark's: its purse is paid on it (server/src/homeEarned.js)
      if (ev.hm === 1) rec.hm = 1;
      // and a worn Tribute's gold on it, which the home pays (seatTribute.js)
      if (Number.isSafeInteger(ev.tg) && ev.tg > 0) rec.tg = ev.tg;
      // the party its Renown pays for, and a kill the seat fought without the last blow (src/net/realm/killRenown.js)
      if (ev.p !== undefined) rec.p = ev.p;
      if (ev.as === 1) rec.as = 1;
      // the region it was earned in, where a war guild's seat counts its Renown (killRegion.js)
      if (ev.rg !== undefined) rec.rg = ev.rg;
      // a world event's foe: its tag and what the event's ledger reads of the kill (src/net/eventKillLaw.js)
      if (ev.e !== undefined) Object.assign(rec, { e: ev.e, r: ev.r, q: ev.q, a: ev.a, h: ev.h, w: [...ev.w], ...(ev.nb === 1 ? { nb: 1 } : {}) });
    }
    // a mate's kill the seat stood in the fight of, for the bounty and the mark it holds (seatEvents.js killBeside)
    else if (ev.k === 'beside') Object.assign(rec, { t: ev.t, l: ev.l, ...(ev.hm === 1 ? { hm: 1 } : {}) });
    // a crime the seat's room saw, and whether a watchman fell to it (seatCrimes.js)
    else if (ev.k === 'crime') Object.assign(rec, { c: ev.c, ...(ev.w === 1 ? { w: 1 } : {}) });
    // the pieces the home lays (servedPieceLaw.js): a soul the trap took, a Create Item's piece, an Identify's pass
    else if (ev.k === 'soul') Object.assign(rec, { t: ev.t, ok: ev.ok });
    else if (ev.k === 'conj') Object.assign(rec, { x: ev.x, r: ev.r });
    else if (ev.k === 'idfy') Object.assign(rec, { u: [...ev.u], y: [...ev.y] });
    return rec;
  };
  /** @type {import('./laneFeed.js').LaneSpec} */
  const spec = {
    name: 'home feed',
    far: 'the homes',
    noun: 'events',
    off: 'home feed: off (no GS_GRANT_KEY or GS_HOME_URL): the homes hear nothing from this server',
    path: GS_EV_PATH,
    header: GS_EV_SIG_HEADER,
    batchMax: GS_EV_BATCH_MAX,
    maxBytes: GS_EV_MAX_BYTES,
    itemMaxBytes: GS_EV_ITEM_MAX_BYTES,
    valid: gsEvValid,
    seal: (recs, key, o) => sealGsEvs(recs, key, { ...o, producer }),
    wire,
    report: (c, now) =>
      `home feed: taken ${c.taken} sent ${c.sent} applied ${c.applied} unheld ${c.unheld} waiting ${now.waiting} held ${now.holding} failing ${now.failing} dropped ${c.dropped + c.stale} bad ${c.bad + c.rejected} no character ${c.unseated}`,
  };
  return { ...createLaneFeed(spec, { ...rest, answered, queueMax: options.queueMax ?? HOME_FEED_QUEUE_MAX }), producer };
}

/**
 * The feed the environment asks for: GS_HOME_URL, the relay that holds the homes, and the grant feed's key and audience
 * (grantFeed.js grantFeedFromEnv, which says what is wrong with either). Its queue is kept under GS_FEED_DIR when that
 * is set. Off with no URL, no key, a bad one, or an audience that is no name. `reread` takes each seat a home asks to
 * read its record again, and `pupilLost` each character whose home holds no pupil state.
 * @param {Record<string, string|undefined>} env @param {{ log?: (line: string) => void, reread?: ((ci: string, nonce: string) => void) | null, pupilLost?: ((ci: string) => void) | null }} [options]
 */
export async function homeFeedFromEnv(env, { log = console.log, reread = null, pupilLost = null } = {}) {
  const raw = env.GS_GRANT_KEY ?? '';
  const url = env.GS_HOME_URL ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && url && audience ? await importReceiptKey(raw, { subtle: defaultSubtle }) : null;
  const store = key && env.GS_FEED_DIR ? openFeedLog(`${env.GS_FEED_DIR}/homes.log`, { log }) : null;
  return createHomeFeed({ url, key, audience: audience ?? GS_GRANT_AUDIENCE_LIVE, log, store, reread, pupilLost });
}
