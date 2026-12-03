// @ts-check
// The claim book: what a character's home keeps to answer the gains its page asks for (server/src/characterHome.js
// `_gain`). A source names itself by a kind and a key, and a key pays once while it lives. Each kind caps one gain,
// and every gain shares a ceiling for an hour of held play. The book rides the held clock (heldClock.js `cb`), so it
// goes where the save goes. Pure: the home, the page and the tests run it.
import { questBookOf, questGoldLeft, questGoldPaid, questTakeOf, questStepsDone, questKeyParts } from './questBook.js';
import { proofValid } from './proofBook.js';
import { questClaimKept } from './questKept.js';
import { cacheGold, CHART_SITE } from '../../systems/naval/cacheGold.js';

/** A chart's cache's gold for a captain of level `lv`, read off its site's key (`chart:<seed>`): 0 for no chart. */
const cacheGoldOf = (/** @type {unknown} */ key, /** @type {number} */ lv) => {
  const m = typeof key === 'string' ? new RegExp(`^${CHART_SITE}(0|[1-9][0-9]{0,9})$`).exec(key) : null;
  return m && Number(m[1]) <= 0xffffffff ? cacheGold(Number(m[1]), lv) : 0;
};

/** The most claims one frame carries. */
export const CLAIMS_MAX = 16;
/** A claim's id as the page mints it, its kind, and the longest key. */
export const CLAIM_ID_RE = /^[0-9a-f]{16}$/;
export const CLAIM_KIND_RE = /^[a-z]{1,16}$/;
export const CLAIM_KEY_MAX = 64;
/** The most coin one claim asks for (homeChange.js GOLD_CHANGE_MOST). */
export const CLAIM_COIN_MOST = 1_000_000_000;
/** The most keys the book holds paid for a time, and for good, and the claim ids it keeps to answer one asked again. */
export const PAID_MAX = 1024;
export const FOREVER_MAX = 256;
export const RECENT_MAX = 64;
/** The most kinds of flag a home holds until its next commit, and a flag's name. */
export const FLAG_KINDS_MAX = 16;
export const FLAG_RE = /^[a-z-]{1,24}$/;
/** The gains the home answers in one minute. */
export const GAINS_PER_MINUTE = 120;
/** The most the purse's room to rise holds. */
export const ROOM_MOST = 1_000_000_000_000;

/**
 * The kinds of gain. `cap(level, claim)` is the most coin one claim is paid. `life` says how its key is spent: null
 * takes no key, 0 keeps the key for good, and a number keeps it that many held seconds. A `soft` kind's gold may be
 * the player's own coming back (a pile picked up, a stake returned, a paper sale): no change is told, the purse is
 * given room to rise, which the next checkpoint settles. A `lone` kind is its own key: it pays once a character. A
 * `held` kind is paid only out of a server's record where the home holds the rules: the hour's ceiling skips it.
 * @type {Readonly<Record<string, { cap: (level: number, claim: any) => number, life: number | null, soft?: boolean, room?: boolean, lone?: boolean, held?: boolean }>>}
 */
export const CLAIM_KINDS = Object.freeze({
  // a source nobody named: nothing but the page's word stands behind it, so where the home holds the rules it pays
  // nothing, and where it only watches it is paid whole and flagged
  misc: { cap: () => 0, life: null },
  // a quest's gold: what its take still holds (questBook.js), which claimsWorked reads off the home's own book
  quest: {
    cap: (_lv, claim) => (Number.isSafeInteger(claim?.left) && claim.left > 0 ? claim.left : 0),
    life: null,
    held: true,
  },
  // a bounty's, a contract's and a spoil's gold: what a receipt's roll holds (homeSpoils.js spoilsClaimed)
  bounty: { cap: () => CLAIM_COIN_MOST, life: 86_400, held: true },
  contract: { cap: () => CLAIM_COIN_MOST, life: null, held: true },
  spoil: { cap: () => CLAIM_COIN_MOST, life: null, held: true },
  pick: { cap: (lv) => 100 + 50 * lv, life: null },
  // a reward a deed earned, a tribute's or an errand's haul: paid where the home rolled it (homeSpoils.js)
  deed: { cap: () => CLAIM_COIN_MOST, life: null, held: true },
  take: { cap: (lv) => 2_000 + 1_000 * lv, life: null, soft: true },
  // a sale to a counter: paid only out of the room its sold pieces gave (saleRoomed), and it waits for them
  sale: { cap: () => CLAIM_COIN_MOST, life: null, soft: true, room: true, held: true },
  // a ship's or a cargo's sale, whose goods no home holds yet
  trade: { cap: (lv) => 100_000 + 50_000 * lv, life: null, soft: true },
  // the sea's sales no home prices yet where the server holds the fleet: a prize, a ship it never sold, crew, plunder
  sea: { cap: (lv) => 100_000 + 50_000 * lv, life: null, soft: true },
  wager: { cap: (lv) => 20_000 + 10_000 * lv, life: null, soft: true },
  // a sea fight's prize, which no server sees: a taken ship's hold, a sunk ship's cask, a prize ship sold, her crew
  prize: { cap: (lv) => 100_000 + 50_000 * lv, life: null, soft: true },
  // a treasure chart's cache: once a chart, and its gold the chart's own (treasureCharts.js cacheGold)
  cache: { cap: (lv, claim) => cacheGoldOf(claim?.key, lv), life: 0, soft: true },
  // creation's gold: a character is made before any home holds it, and its purse is in the first save the vault took
  // (server-account/src/realm.js firstSaveRefusal), so a start asked of a home has no cause the server holds
  start: { cap: () => 0, life: 0, lone: true, soft: true },
});

/**
 * The page's words the homes take under `on` too, each counted and logged by its own name (server/src/homeWatched.js,
 * server/src/homeSites.js): a caravan escort's pay, a caravan counter's pieces and coin, and where a hideout's chest and
 * a fallen resident's remains lie (what they hold is the server's roll). No server holds the living world's trips, so
 * nothing else stands behind them. Delete a name and its kind is refused where the home holds the rules.
 */
export const CLAIM_WATCHED = Object.freeze({
  escort: 'watch-escort-pay',
  counter: 'watch-caravan-counter',
  hideout: 'watch-hideout-site',
  remains: 'watch-remains-site',
});
/** The name a watched kind is counted and logged by, or null where the kind is held strict. @param {unknown} kind */
export const watchedAs = (kind) =>
  typeof kind === 'string' && Object.hasOwn(CLAIM_WATCHED, kind)
    ? /** @type {Record<string, string>} */ (CLAIM_WATCHED)[kind]
    : null;

/** The most coin every gain together pays in an hour of held play at `level`. @param {number} level */
export const hourCeiling = (level) => 100_000 + 50_000 * Math.max(1, Math.floor(Number(level) || 1));

const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const HASH_RE = /^[0-9a-z]{1,11}$/;

/** A kind's key as the book keeps it: 53 bits of the two, in base 36. @param {string} kind @param {string} key */
export function keyOf(kind, key) {
  const text = `${kind}\n${key}`;
  let a = 0xdeadbeef;
  let b = 0x41c6ce57;
  for (let i = 0; i < text.length; i++) {
    const ch = text.charCodeAt(i);
    a = Math.imul(a ^ ch, 2654435761);
    b = Math.imul(b ^ ch, 1597334677);
  }
  a = Math.imul(a ^ (a >>> 16), 2246822507) ^ Math.imul(b ^ (b >>> 13), 3266489909);
  b = Math.imul(b ^ (b >>> 16), 2246822507) ^ Math.imul(a ^ (a >>> 13), 3266489909);
  return (4294967296 * (2097151 & b) + (a >>> 0)).toString(36);
}

/**
 * The book: `pk` the keys paid until a held second, `fv` the keys paid for good, `ri` the newest claims paid (id and
 * coin), and `g` the coin gained in thousandths (`[spent, at]`), which drains at the hour's pace from held second `at`.
 * `rf` is the room the purse has to rise with no change told (purseMoved), `og` the gold put down for others, `sr`
 * the worth of the pieces just sold and when it lapses (saleRoomed), `ov` the gold let past the rules (handOverLaw.js).
 * @typedef {{ pk?: [string, number][], fv?: string[], ri?: [string, number][], g?: [number, number], rf?: number, og?: number, sr?: [number, number], ov?: number }} ClaimBook
 */

/** `v` as a claim book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {ClaimBook | null} */
export function claimBookOf(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const o = /** @type {Record<string, unknown>} */ (v);
  /** @type {ClaimBook} */
  const out = {};
  const pk = Array.isArray(o.pk)
    ? o.pk.filter((e) => Array.isArray(e) && e.length === 2 && HASH_RE.test(e[0]) && count(e[1])).slice(-PAID_MAX)
    : [];
  if (pk.length) out.pk = pk.map((e) => [e[0], e[1]]);
  const fv = Array.isArray(o.fv)
    ? o.fv.filter((h) => typeof h === 'string' && HASH_RE.test(h)).slice(-FOREVER_MAX)
    : [];
  if (fv.length) out.fv = [...fv];
  const ri = Array.isArray(o.ri)
    ? o.ri
        .filter(
          (e) =>
            Array.isArray(e) && e.length === 2 && typeof e[0] === 'string' && CLAIM_ID_RE.test(e[0]) && count(e[1]),
        )
        .slice(-RECENT_MAX)
    : [];
  if (ri.length) out.ri = ri.map((e) => [e[0], e[1]]);
  const g = o.g;
  if (Array.isArray(g) && g.length === 2 && count(g[0]) && count(g[1]) && g[0] > 0) out.g = [g[0], g[1]];
  if (count(o.rf) && /** @type {number} */ (o.rf) > 0) out.rf = Math.min(/** @type {number} */ (o.rf), ROOM_MOST);
  if (count(o.og) && /** @type {number} */ (o.og) > 0) out.og = Math.min(/** @type {number} */ (o.og), ROOM_MOST);
  if (count(o.ov) && /** @type {number} */ (o.ov) > 0) out.ov = Math.min(/** @type {number} */ (o.ov), ROOM_MOST);
  const sr = o.sr;
  if (Array.isArray(sr) && sr.length === 2 && count(sr[0]) && count(sr[1]) && sr[0] > 0)
    out.sr = [Math.min(sr[0], ROOM_MOST), sr[1]];
  return Object.keys(out).length ? out : null;
}

/** Whether `c` is a claim: its id, its kind, its coin, a key when it names one, and a proof when it carries one
 *  (proofBook.js). @param {any} c */
export const claimValid = (c) =>
  !!c &&
  typeof c === 'object' &&
  !Array.isArray(c) &&
  typeof c.i === 'string' &&
  CLAIM_ID_RE.test(c.i) &&
  typeof c.k === 'string' &&
  CLAIM_KIND_RE.test(c.k) &&
  Number.isSafeInteger(c.c) &&
  c.c > 0 &&
  c.c <= CLAIM_COIN_MOST &&
  (c.key === undefined || (typeof c.key === 'string' && c.key.length > 0 && c.key.length <= CLAIM_KEY_MAX)) &&
  proofValid(c.pf);

/** Whether `m` is a gain frame: its number and one to CLAIMS_MAX claims, no id twice. @param {any} m */
export const gainFrameOk = (m) =>
  !!m &&
  count(m.q) &&
  Array.isArray(m.cs) &&
  (m.cs.length > 0 || spendValid(m.sp)) &&
  (m.sp === undefined || spendValid(m.sp)) &&
  m.cs.length <= CLAIMS_MAX &&
  m.cs.every(claimValid) &&
  new Set(m.cs.map((/** @type {any} */ c) => c.i)).size === m.cs.length;
/** Gold a page says it paid out since its last word (`sp`): a whole number past 0. @param {unknown} v */
export const spendValid = (v) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) > 0 && /** @type {number} */ (v) <= CLAIM_COIN_MOST;

/**
 * Gold a character put down for others, told as it does it: kept as offered (`og`). @param {ClaimBook | null} book @param {number} n
 */
export function goldOffered(book, n) {
  const b = claimBookOf(book) ?? {};
  return claimBookOf({ ...b, og: (b.og ?? 0) + n });
}
/**
 * Gold asked of what a character put down for others: given once, out of what was offered and nothing else. Gold
 * it spent is no offer. Answers the book after and whether it was given. @param {ClaimBook | null} book @param {number} n
 */
export function roomGiven(book, n) {
  const b = claimBookOf(book) ?? {};
  const have = b.og ?? 0;
  if (!Number.isSafeInteger(n) || n <= 0 || have < n) return { book: claimBookOf(b), ok: false };
  const { og: _og, ...rest } = b;
  return { book: claimBookOf(have - n > 0 ? { ...rest, og: have - n } : rest), ok: true };
}
/** How many held seconds the worth of a sold piece stays as room for its sale's gold. */
export const SALE_ROOM_S = 60;
/**
 * `book` after pieces worth `worth` were sold at held second `seconds`: that much room for a sale's gold, for a
 * short while. Room that lapsed is gone. @param {ClaimBook | null} book @param {number} worth @param {number} seconds
 */
export function saleRoomed(book, worth, seconds) {
  const b = claimBookOf(book) ?? {};
  const [room, until] = b.sr ?? [0, 0];
  const live = until > seconds ? room : 0;
  return claimBookOf({ ...b, sr: [live + Math.max(0, Math.floor(worth)), seconds + SALE_ROOM_S] });
}
/** `book` with claim `i` kept as paid `c`, so the same claim asked again pays nothing more. @param {ClaimBook | null} book @param {string} i @param {number} c */
export function claimKept(book, i, c) {
  const b = claimBookOf(book) ?? {};
  return claimBookOf({ ...b, ri: [...(b.ri ?? []), [i, c]].slice(-RECENT_MAX) });
}

/**
 * One claim answered on `book` at held second `seconds` for a character of `level`. Answers the book after, the coin
 * paid `c`, and `why` when it was refused or paid short: `kind`, `key`, `paid`, `full`, `cap`, `hour`. A claim paid
 * before says `again` and what it paid (`was`). With `log` it is paid whole, and the book moves as the rules allow.
 * @param {ClaimBook | null} book @param {{ i: string, k: string, key?: string, c: number }} claim
 * @param {{ level: number, seconds: number, log?: boolean, waited?: ReadonlySet<string> }} at @param {typeof CLAIM_KINDS} [kinds]
 * @returns {{ book: ClaimBook | null, c: number, why?: string, again?: true, was?: number }}
 */
export function claimVerdict(book, claim, { level, seconds, log = false, waited = new Set() }, kinds = CLAIM_KINDS) {
  const was = claimBookOf(book) ?? {};
  const b = {
    pk: (was.pk ?? []).filter(([, until]) => until > seconds),
    fv: was.fv ?? [],
    ri: was.ri ?? [],
    g: was.g ?? null,
    rf: was.rf ?? null,
    og: was.og ?? null,
    sr: was.sr ?? null,
    ov: was.ov ?? null,
  };
  const done = () => claimBookOf(b);
  const before = b.ri.find(([i]) => i === claim.i);
  if (before) return { book: done(), c: 0, again: true, was: before[1] };
  const rule = Object.hasOwn(kinds, claim.k) ? kinds[claim.k] : null;
  /** @type {string | null} */
  let why = null;
  let c = claim.c;
  const most = (/** @type {string} */ w, /** @type {number} */ n) => {
    if (c <= n) return;
    why ??= w;
    c = n;
  };
  /** @type {string | null} */
  let h = null;
  let held = false;
  if (!rule) most('kind', 0);
  else {
    if (rule.life != null) {
      const key = rule.lone ? '' : claim.key;
      if (typeof key !== 'string') most('key', 0);
      else {
        h = keyOf(claim.k, key);
        held = b.fv.includes(h) || b.pk.some(([k]) => k === h);
        if (held) most('paid', 0);
        else if (rule.life === 0 ? b.fv.length >= FOREVER_MAX : b.pk.length >= PAID_MAX) most('full', 0);
      }
    }
    most('cap', Math.max(0, Math.floor(rule.cap(level, claim))));
  }
  const ceiling = hourCeiling(level) * 1000;
  const [spent0, at0] = b.g ?? [0, seconds];
  const spent = Math.max(0, spent0 - Math.floor((Math.max(0, seconds - at0) * ceiling) / 3600));
  // the ceiling bounds only the kinds a server record does not pay
  const hourly = !rule?.held;
  if (hourly) most('hour', Math.max(0, Math.floor((ceiling - spent) / 1000)));
  // a sale with no room yet says `wait`; with `log`, one that waited before is paid whole and says `room`
  let ruled = c;
  if (rule?.room && c > 0) {
    const [room, until] = b.sr ?? [0, 0];
    const live = until > seconds ? room : 0;
    if (c <= live) b.sr = live - c > 0 ? [live - c, until] : null;
    else if (log && waited.has(claim.i)) {
      why ??= 'room';
      ruled = live;
    } else return { book: claimBookOf(was), c: 0, why: 'wait' };
  }
  // the book moves by what the rules allow, so a relay that only watched starts to hold with a true book
  if (c > 0 && h && !held && rule) {
    if (rule.life === 0) b.fv = [...b.fv, h];
    else b.pk = [...b.pk, /** @type {[string, number]} */ ([h, seconds + /** @type {number} */ (rule.life)])];
  }
  const counted = hourly ? spent + c * 1000 : spent;
  b.g = counted > 0 ? [counted, seconds] : null;
  const paid = log ? claim.c : c;
  // what only the watching paid is gold past the home's count
  if (paid > ruled) b.ov = (b.ov ?? 0) + paid - ruled;
  if (paid > 0) b.ri = [...b.ri, /** @type {[string, number]} */ ([claim.i, paid])].slice(-RECENT_MAX);
  return { book: done(), c: paid, ...(why ? { why } : {}) };
}

/**
 * The book after a checkpoint whose gold moved by `d`. Gold that fell gives the purse that much room to rise again:
 * a payment undone, a pile put down and picked up. The page says its own falls, so the room is worth no more than a
 * cost it could have left unpaid. A rise spends the room. Answers the book and the rise no room covers.
 * @param {ClaimBook | null} book @param {number} d
 */
export function purseMoved(book, d) {
  const b = claimBookOf(book) ?? {};
  const room = b.rf ?? 0;
  const back = d > 0 ? Math.min(d, room) : 0;
  const left = d > 0 ? room - back : room - d;
  const { rf: _rf, ...rest } = b;
  return { book: claimBookOf(left > 0 ? { ...rest, rf: left } : rest), over: d > 0 ? d - back : 0 };
}

/**
 * The book with `over` more gold past the home's count, the whole held to `total`, the gold the save holds: gold
 * spent is gone, and the mark with it. @param {ClaimBook | null} book @param {number} over @param {number} total
 */
export function overKept(book, over, total) {
  const b = claimBookOf(book) ?? {};
  const ov = Math.min((b.ov ?? 0) + Math.max(0, over), Math.max(0, total));
  const { ov: _ov, ...rest } = b;
  return claimBookOf(ov > 0 ? { ...rest, ov } : rest);
}

/** `v` as flags, a fresh copy: a count past 0 by name, or null when there is none. @param {unknown} v @returns {Record<string, number> | null} */
export function flagsOf(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const kept = Object.entries(v)
    .filter(([k, n]) => FLAG_RE.test(k) && count(n) && /** @type {number} */ (n) > 0)
    .slice(0, FLAG_KINDS_MAX);
  return kept.length ? Object.fromEntries(kept) : null;
}
/** `flags` with one more of `name`. Past FLAG_KINDS_MAX names a new one is not kept. @param {unknown} flags @param {string} name */
export function flagsWith(flags, name) {
  const f = flagsOf(flags) ?? {};
  if (!FLAG_RE.test(name) || (!(name in f) && Object.keys(f).length >= FLAG_KINDS_MAX)) return flagsOf(f);
  return { ...f, [name]: (f[name] ?? 0) + 1 };
}
/** `flags` with `n` more of `name`, as flagsWith counts one. @param {unknown} flags @param {string} name @param {unknown} n */
export function flagsAdded(flags, name, n) {
  const f = flagsOf(flags) ?? {};
  const full = !(name in f) && Object.keys(f).length >= FLAG_KINDS_MAX;
  if (!Number.isSafeInteger(n) || /** @type {number} */ (n) <= 0 || !FLAG_RE.test(name) || full) return flagsOf(f);
  return { ...f, [name]: (f[name] ?? 0) + /** @type {number} */ (n) };
}
/** `flags` less the counts `sent` told, or null when none is left. @param {unknown} flags @param {unknown} sent */
export function flagsLess(flags, sent) {
  const f = flagsOf(flags) ?? {};
  const s = flagsOf(sent) ?? {};
  return flagsOf(Object.fromEntries(Object.entries(f).map(([k, n]) => [k, n - (s[k] ?? 0)])));
}

/**
 * A frame's claims answered in order on held clock `held`: the clock after with its book, the coin they pay together
 * (`c`), the room the soft kinds give the purse (`al`, already in the book), each claim's answer (`{ i, c }`, with
 * `why` or `again`), and `flags` with a count for each rule that spoke, `log-` and its name where it only watched.
 * @param {any} held @param {unknown} flags @param {{ i: string, k: string, key?: string, c: number }[]} claims
 * @param {{ level: number, log?: boolean, waited?: ReadonlySet<string>, rooms?: readonly string[] }} at @param {typeof CLAIM_KINDS} [kinds]
 */
export function claimsWorked(
  held,
  flags,
  claims,
  { level, log = false, waited = new Set(), rooms = [] },
  kinds = CLAIM_KINDS,
) {
  let book = claimBookOf(held?.cb);
  let quests = questBookOf(held?.qb);
  let out = flagsOf(flags);
  let c = 0;
  let al = 0;
  const rs = [];
  for (const asked of claims) {
    // a quest's gold is paid once the server holds the steps its script asks for it, the character seated in `rooms`
    // (questBook.js questStepsDone): until then the home keeps the claim and pays it as they come (questKept.js); a
    // claim paid before is answered
    const take = asked.k === 'quest' && !book?.ri?.some(([i]) => i === asked.i) ? questTakeOf(quests, asked.key) : null;
    if (take && !questStepsDone(take, questKeyParts(asked.key)?.sym ?? '*', rooms)) {
      out = flagsWith(out, log ? 'log-quest-steps' : 'quest-steps');
      const kept = log ? null : questClaimKept(quests, asked);
      if (kept?.kept) {
        quests = kept.book;
        rs.push({ i: asked.i, c: 0, why: 'kept' });
        continue;
      }
    }
    // a quest's gold is its take's: the page names the item, and the home's book says what is left of it
    const left = asked.k === 'quest' ? questGoldLeft(quests, asked.key) : null;
    const claim = left == null ? asked : { ...asked, left };
    const v = claimVerdict(book, claim, { level, seconds: held?.seconds ?? 0, log, waited }, kinds);
    book = v.book;
    if (left != null) quests = questGoldPaid(quests, asked.key, Math.min(v.c, left));
    if (Object.hasOwn(kinds, claim.k) && kinds[claim.k].soft === true) al += v.c;
    else c += v.c;
    // a sale that waits for its pieces is no finding
    if (v.why && v.why !== 'wait') out = flagsWith(out, log ? `log-${v.why}` : v.why);
    rs.push({
      i: claim.i,
      c: v.c,
      ...(v.why ? { why: v.why } : {}),
      ...(v.again ? { again: /** @type {true} */ (true), was: v.was } : {}),
    });
  }
  if (al > 0) book = claimBookOf({ ...(book ?? {}), rf: (book?.rf ?? 0) + al });
  const { cb: _was, qb: _quests, ...rest } = held ?? {};
  return { held: { ...rest, ...(book ? { cb: book } : {}), ...(quests ? { qb: quests } : {}) }, flags: out, c, al, rs };
}
