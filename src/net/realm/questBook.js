// @ts-check
// The quest book: what a character's home keeps to decide what a quest pays (server/src/characterHome.js `_quest`).
// A quest taken is a take: its script, the number of the roll it was made on, and what the judge minted for it on
// the home's own seed, each gold item and each piece by its symbol. Gold is paid out of a take's gold and a piece is
// proved by a take's piece, once each, and a take ends with its quest. The book rides the held clock as `qb`, so it
// is read with the save at the hello and written with it. Pure: the home, the page and the tests run it.

/** The kind the judge mints a quest's items by, beside its acts (game-server/src/questRolls.js). */
export const QUEST_ROLL_KIND = 'questroll';
/** The kind the judge mints a questline's ending gear by, on the save's own character (game-server/src/questGear.js). */
export const QUEST_GEAR_KIND = 'questgear';
/** The most ended takes a book keeps for their ending's gear: never fewer than the page keeps waiting to be chosen
 *  (systems/questlines/qlLayer.js OFFERS_MAX), so a reward the page still offers is one the home still holds. */
export const QUEST_WON_MAX = 16;
/** The most scripts a book remembers the named piece of as taken. */
export const QUEST_NAMED_MAX = 64;
/** The symbol of piece `i` of an ending's gear: no script's symbol is spelt so. @param {number} i */
export const questGearSym = (i) => `ql-${i}`;
/** The seed an ending's gear is rolled on (qlRewards.js rollRewardChoice): its dice's name hashed (FNV-1a, 32 bits).
 *  The page and the judge both seed it so. @param {string} sd @param {number} n @param {string} s @param {string} o */
export function questGearSeed(sd, n, s, o) {
  const name = questDiceName(sd, n, s, `ql:${o}`);
  let h = 0x811c9dc5;
  for (let i = 0; i < name.length; i++) {
    h ^= name.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
}
/** The most takes a book holds, the most ended takes it remembers, and the most items one take keeps. */
export const QUEST_TAKES_MAX = 32;
export const QUEST_DONE_MAX = 64;
export const QUEST_ITEMS_MAX = 32;
/** How far behind the book's number a take's roll may be: a quest is parsed before it is taken, and another may be
 *  taken between. */
export const QUEST_SEED_BACK = 2;
/** The most a quest's gold is paid over what was minted: none. A questline's outcome over it (systems/questlines/
 *  qlRewards.js goldFactor) is settled by the page's own state of the quest, which the home cannot see. */
export const QUEST_GOLD_FACTOR = 1;
/** The most foe kinds a take keeps, and the held seconds a take whose script names no foe stands before it pays. */
export const QUEST_FOES_MAX = 8;
/** The most terms a reward's steps keep, and the most atoms a term keeps (systems/quest/questSteps.js). */
export const STEPS_TERMS_MAX = 8;
export const STEPS_ATOMS_MAX = 6;
/** A step's atom: a kill of a kind, the questor's seat, another building, a building of another town, a dungeon, a
 *  quest piece packed; where an ending's gear is asked, pieces held as it ends (its group, template and count). */
export const STEP_ATOM_RE = /^(k\d{1,5}|q|b|r|d|i:[\w$.-]{1,48}|h:\d{1,3}\.\d{1,5}\.\d{1,5})$/;
/** The longest seat a take keeps. */
const ROOM_MAX = 160;
/** The most gold one item of a quest is minted at. */
export const QUEST_GOLD_MOST = 1_000_000;
/** The roll's number of a take made before the home kept quests: taken as the save held it. */
export const QUEST_OLD = -1;
/** The bounds of what a page says of the questor's guild and the region's prices (the gold formula's own). */
export const QUEST_RANK_MOST = 9;
export const QUEST_POWER_MOST = 100;
export const QUEST_PRICE_MOST = 4000;
export const QUEST_SEED_RE = /^[0-9a-f]{16}$/;
/** A script's name and an item's symbol, as a key carries them. */
export const QUEST_NAME_RE = /^[\w$-]{1,48}$/;
const NAME_RE = QUEST_NAME_RE;
/** A person's symbol as a script's `change repute with` line names it, and the most such a line moves. */
export const QUEST_SYMBOL_RE = /^[\w.-]{1,48}$/;
export const QUEST_REGARD_MOST = 100;
/** The most a script's `legal repute` line moves the legal standing (lawBook.js's room for a charge below). */
export const QUEST_LEGAL_MOST = 1000;
/** A questline's ending, as its sheet names it (systems/questlines/qlSheets.js). */
export const QUEST_OUTCOME_RE = /^[\w-]{1,48}$/;
const KEY_RE = /^([\w$-]{1,48})\|(-?\d{1,9})\|([\w$*-]{1,48})$/;

const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const within = (/** @type {unknown} */ v, /** @type {number} */ most) => count(v) && /** @type {number} */ (v) <= most;
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** A quest item's key: its script, its take's number and its symbol; `*` stands for the take's gold as a whole.
 *  @param {string} s @param {number} n @param {string} sym */
export const questKeyOf = (s, n, sym) => `${s}|${n}|${sym}`;
/** The name of the dice an item is minted on: the home's seed, the roll's number, the script and the symbol. The
 *  page and the judge both name them so. @param {string} sd @param {number} n @param {string} s @param {string} sym */
export const questDiceName = (sd, n, s, sym) => `quest|${sd}|${n}|${s}|${sym}`;
/**
 * The key of a quest's gold as a whole (`*`), read off the key any of its items carries; null for a quest whose
 * items carry none. @param {any} quest a quest as the machine holds it
 */
export function questWholeKey(quest) {
  for (const r of quest?.resources?.values?.() ?? []) {
    const k = questKeyParts(r?.daggerfallUnityItem?.questKey);
    if (k) return questKeyOf(k.s, k.n, '*');
  }
  return null;
}
/** `key` as its parts, or null. @param {unknown} key @returns {{ s: string, n: number, sym: string } | null} */
export function questKeyParts(key) {
  const m = typeof key === 'string' ? KEY_RE.exec(key) : null;
  return m ? { s: m[1], n: Number(m[2]), sym: m[3] } : null;
}

/**
 * A take: script `s`, roll `n`, held second `at`, gold `g` (symbol, minted, paid), pieces not yet packed `p` (symbol,
 * print, count) and each as minted `pk` (symbol, known 1 or 0, wear or -1), foe kinds `fo`, regard lines given `r`;
 * of its play, each reward's steps `st`, the kinds slain `kt`, its seat `tr`, `sb` `sd` another building or a dungeon
 * sat in (`so` one of another town), kept gold `kc`, pieces `kq`, stacks `ks`; level `lv`; `w` ended, `nq` named.
 * @typedef {{ s: string, n: number, at: number, g?: [string, number, number][], p?: [string, string, number][], f?: number, fo?: number[], st?: Record<string, string[][]>, kt?: number[], tr?: string, sb?: 1, so?: 1, sd?: 1, r?: [string, number, number][], kc?: [string, string, number][], kq?: [string, any][], ks?: [string, any, number][], lg?: [number, number][], lk?: [number, string][], pk?: [string, number, number][], lv?: number, w?: 1, nq?: string }} Take
 */
/** @param {unknown} v @returns {Take | null} */
function takeOf(v) {
  const o = /** @type {any} */ (v);
  if (!record(o) || !NAME_RE.test(o.s) || !Number.isSafeInteger(o.n) || o.n < QUEST_OLD || !count(o.at)) return null;
  const g = (Array.isArray(o.g) ? o.g : [])
    .filter(
      (e) => Array.isArray(e) && e.length === 3 && NAME_RE.test(e[0]) && within(e[1], QUEST_GOLD_MOST) && count(e[2]),
    )
    .slice(0, QUEST_ITEMS_MAX);
  const p = (Array.isArray(o.p) ? o.p : [])
    .filter(
      (e) =>
        Array.isArray(e) &&
        e.length === 3 &&
        NAME_RE.test(e[0]) &&
        typeof e[1] === 'string' &&
        e[1].length <= 24 &&
        within(e[2], 65_535),
    )
    .slice(0, QUEST_ITEMS_MAX);
  const r = (Array.isArray(o.r) ? o.r : [])
    .filter(
      (e) => Array.isArray(e) && e.length === 3 && QUEST_SYMBOL_RE.test(e[0]) && regardOk(e[1]) && within(e[2], 1000),
    )
    .slice(0, QUEST_ITEMS_MAX);
  // a script's `legal repute` lines given by amount and how often, and the gains kept for the take's steps (questLegal.js)
  const lg = (Array.isArray(o.lg) ? o.lg : [])
    .filter((e) => Array.isArray(e) && e.length === 2 && legalOk(e[0]) && within(e[1], 1000))
    .slice(0, QUEST_ITEMS_MAX);
  // what each minted piece arrives with, as the judge made it: whether it is known, and its wear
  const pk = (Array.isArray(o.pk) ? o.pk : [])
    .filter(
      (e) =>
        Array.isArray(e) &&
        e.length === 3 &&
        NAME_RE.test(e[0]) &&
        (e[1] === 0 || e[1] === 1) &&
        Number.isSafeInteger(e[2]) &&
        e[2] >= -1 &&
        e[2] <= 1_000_000,
    )
    .slice(0, QUEST_ITEMS_MAX);
  const lk = (Array.isArray(o.lk) ? o.lk : [])
    .filter(
      (e) =>
        Array.isArray(e) &&
        e.length === 2 &&
        legalOk(e[0]) &&
        e[0] > 0 &&
        typeof e[1] === 'string' &&
        e[1].length > 0 &&
        e[1].length <= ROOM_MAX,
    )
    .slice(0, QUEST_ITEMS_MAX);
  return {
    s: o.s,
    n: o.n,
    at: o.at,
    ...(g.length ? { g: g.map((e) => /** @type {[string, number, number]} */ ([e[0], e[1], e[2]])) } : {}),
    ...(p.length ? { p: p.map((e) => /** @type {[string, string, number]} */ ([e[0], e[1], e[2]])) } : {}),
    // the questor's faction, which a success's regard goes to where the server holds the guilds
    ...(within(o.f, 1_000_000) && o.f > 0 ? { f: o.f } : {}),
    ...(foesOf(o.fo).length ? { fo: foesOf(o.fo) } : {}),
    ...(stepsBookOf(o.st) ? { st: /** @type {Record<string, string[][]>} */ (stepsBookOf(o.st)) } : {}),
    ...(foesOf(o.kt).length ? { kt: foesOf(o.kt) } : {}),
    ...(typeof o.tr === 'string' && o.tr.length > 0 && o.tr.length <= ROOM_MAX ? { tr: o.tr } : {}),
    ...(o.sb === 1 ? { sb: /** @type {1} */ (1) } : {}),
    ...(o.so === 1 ? { so: /** @type {1} */ (1) } : {}),
    ...(o.sd === 1 ? { sd: /** @type {1} */ (1) } : {}),
    // each script line of regard the server gave, by its person and amount, and how many times
    ...(r.length ? { r: r.map((e) => /** @type {[string, number, number]} */ ([e[0], e[1], e[2]])) } : {}),
    ...(keptOf(o.kc).length ? { kc: keptOf(o.kc) } : {}),
    ...(keptPiecesOf(o.kq).length ? { kq: keptPiecesOf(o.kq) } : {}),
    ...(keptStacksOf(o.ks).length ? { ks: keptStacksOf(o.ks) } : {}),
    ...(lg.length ? { lg: lg.map((e) => /** @type {[number, number]} */ ([e[0], e[1]])) } : {}),
    ...(lk.length ? { lk: lk.map((e) => /** @type {[number, string]} */ ([e[0], e[1]])) } : {}),
    ...(pk.length ? { pk: pk.map((e) => /** @type {[string, number, number]} */ ([e[0], e[1], e[2]])) } : {}),
    ...(within(o.lv, 1000) && o.lv >= 1 ? { lv: o.lv } : {}),
    ...(o.w === 1 ? { w: /** @type {1} */ (1) } : {}),
    ...(o.w === 1 && NAME_RE.test(o.nq) ? { nq: o.nq } : {}),
  };
}
/** `v` as the pieces a take keeps for its steps (questKeptPieces.js): symbol, the piece under the id it was answered.
 *  @param {unknown} v @returns {[string, any][]} */
const keptPiecesOf = (v) =>
  (Array.isArray(v) ? v : [])
    .filter(
      (e) =>
        Array.isArray(e) &&
        e.length === 2 &&
        NAME_RE.test(e[0]) &&
        record(e[1]) &&
        KEPT_ID_RE.test(e[1].uid) &&
        typeof e[1].questKey === 'string',
    )
    .slice(0, QUEST_ITEMS_MAX)
    .map((e) => /** @type {[string, any]} */ ([e[0], e[1]]));
/** `v` as the stacks a take keeps for its steps (questKeptPieces.js): symbol, the stack's record, how many.
 *  @param {unknown} v @returns {[string, any, number][]} */
const keptStacksOf = (v) =>
  (Array.isArray(v) ? v : [])
    .filter(
      (e) =>
        Array.isArray(e) &&
        e.length === 3 &&
        NAME_RE.test(e[0]) &&
        record(e[1]) &&
        typeof e[1].questKey === 'string' &&
        within(e[2], 65_535) &&
        e[2] > 0,
    )
    .slice(0, QUEST_ITEMS_MAX)
    .map((e) => /** @type {[string, any, number]} */ ([e[0], e[1], e[2]]));
/** `v` as the gold claims a take keeps for its steps (questKept.js): id, reward, coin. @param {unknown} v @returns {[string, string, number][]} */
const keptOf = (v) =>
  (Array.isArray(v) ? v : [])
    .filter(
      (e) =>
        Array.isArray(e) &&
        e.length === 3 &&
        KEPT_ID_RE.test(e[0]) &&
        (e[1] === '*' || NAME_RE.test(e[1])) &&
        within(e[2], 1_000_000_000) &&
        e[2] > 0,
    )
    .slice(0, QUEST_ITEMS_MAX + 1)
    .map((e) => /** @type {[string, string, number]} */ ([e[0], e[1], e[2]]));
const KEPT_ID_RE = /^[0-9a-f]{16}$/;
/** An instance's tag at a room key's end, as net/instanceRoom.js INSTANCE_TAG_SOURCE spells it. */
const INSTANCE_TAIL_RE = /\.i[0-9a-f]{16}\.[0-9a-f]{8}$/;
/** Room `room` as the world's own: a private copy of a building is that building. @param {unknown} room */
export const publicRoom = (room) => (typeof room === 'string' ? room.replace(INSTANCE_TAIL_RE, '') : '');
/** Whether a character seated in `rooms` sits in the room `tr` a quest was taken in, or a copy of it; true where the
 *  take names none. @param {readonly string[]} rooms @param {string | undefined} tr */
export const seatedAt = (rooms, tr) => !tr || rooms.some((r) => publicRoom(r) === publicRoom(tr));
/** `v` as a reward's steps the home keeps, or null where it is none. @param {unknown} v @returns {string[][] | null} */
export function stepsOf(v) {
  if (!Array.isArray(v) || v.length === 0 || v.length > STEPS_TERMS_MAX) return null;
  const terms = [];
  for (const t of v) {
    if (
      !Array.isArray(t) ||
      t.length > STEPS_ATOMS_MAX ||
      !t.every((a) => typeof a === 'string' && STEP_ATOM_RE.test(a))
    )
      return null;
    terms.push([...t]);
  }
  return terms;
}
/** `v` as each reward's steps by its symbol, or null. @param {unknown} v */
function stepsBookOf(v) {
  if (!record(v)) return null;
  const out = Object.fromEntries(
    Object.entries(/** @type {Record<string, unknown>} */ (v))
      .filter(([sym]) => NAME_RE.test(sym))
      .slice(0, QUEST_ITEMS_MAX)
      .map(([sym, st]) => [sym, stepsOf(st)])
      .filter(([, st]) => st !== null),
  );
  return Object.keys(out).length ? out : null;
}
/** `v` as the foe kinds a take keeps: distinct, each a kind's id. @param {unknown} v @returns {number[]} */
const foesOf = (v) =>
  [...new Set((Array.isArray(v) ? v : []).filter((t) => within(t, 65_535)))].slice(0, QUEST_FOES_MAX);
/**
 * The book: seed `sd`, next roll `n`, takes `t`, ended keys `dn`, `ad`, the scripts whose named piece was taken `nm`,
 * the endings whose gear was paid on the page's word alone `eg` (`script|ending`, questWatchedPaid).
 * @typedef {{ sd?: string, n?: number, ad?: 1, t?: Take[], dn?: string[], nm?: string[], eg?: string[] }} QuestBook
 */
/** `v` as a quest book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {QuestBook | null} */
export function questBookOf(v) {
  if (!record(v)) return null;
  const o = /** @type {Record<string, any>} */ (v);
  /** @type {QuestBook} */
  const out = {};
  if (QUEST_SEED_RE.test(o.sd)) out.sd = o.sd;
  if (count(o.n)) out.n = o.n;
  if (o.ad === 1) out.ad = 1;
  const all = /** @type {Take[]} */ ((Array.isArray(o.t) ? o.t : []).map(takeOf).filter(Boolean));
  const open = all.filter((x) => !x.w).slice(-QUEST_TAKES_MAX);
  // an ended take stands while its gear waits, or gold its quest won and never paid; past the most, the oldest that
  // waits for gold alone goes first, then the oldest naming no piece, as on the page
  const won = all.filter((x) => x.w && (x.p?.length || x.kq?.length || goldOwed(x)));
  while (won.length > QUEST_WON_MAX) {
    const gold = won.findIndex((x) => !x.p?.length && !x.kq?.length);
    const i = gold >= 0 ? gold : won.findIndex((x) => !x.nq);
    won.splice(i < 0 ? 0 : i, 1);
  }
  const t = all.filter((x) => open.includes(x) || won.includes(x));
  if (t.length) out.t = t;
  const dn = (Array.isArray(o.dn) ? o.dn : [])
    .filter((k) => typeof k === 'string' && k.length <= 64)
    .slice(-QUEST_DONE_MAX);
  if (dn.length) out.dn = [...dn];
  const nm = [
    ...new Set((Array.isArray(o.nm) ? o.nm : []).filter((s) => typeof s === 'string' && NAME_RE.test(s))),
  ].slice(-QUEST_NAMED_MAX);
  if (nm.length) out.nm = nm;
  const eg = [
    ...new Set((Array.isArray(o.eg) ? o.eg : []).filter((k) => typeof k === 'string' && WATCHED_RE.test(k))),
  ].slice(-QUEST_WATCHED_MAX);
  if (eg.length) out.eg = eg;
  return Object.keys(out).length ? out : null;
}
/** Whether an ended take still holds gold it never began to pay. @param {Take} take */
const goldOwed = (take) => (take.g ?? []).some(([, , paid]) => paid === 0);
/** The open take of script `s` in `b`'s takes, or undefined: an ended take kept for its gear is no quest running.
 *  @param {Take[] | undefined} t @param {string} s */
const openOf = (t, s) => (t ?? []).find((x) => x.s === s && !x.w);
/** `book` with a seed and a number, minted where it has none. @param {QuestBook | null} book @param {() => string} mint @returns {QuestBook} */
export const questBookSeeded = (book, mint) => {
  const b = questBookOf(book) ?? {};
  return { ...b, sd: b.sd ?? mint(), n: b.n ?? 0 };
};

/** What a page says of the questor's guild: its group, the character's rank in it and its power. @param {any} g */
/** A script line's amount of regard: whole, never nothing. @param {unknown} v */
const regardOk = (v) => Number.isSafeInteger(v) && v !== 0 && Math.abs(/** @type {number} */ (v)) <= QUEST_REGARD_MOST;
/** A script's `legal repute` amount: whole, never nothing. @param {unknown} v */
const legalOk = (v) => Number.isSafeInteger(v) && v !== 0 && Math.abs(/** @type {number} */ (v)) <= QUEST_LEGAL_MOST;
const guildOk = (g) =>
  record(g) && within(g.gg, 1_000_000) && within(g.rk, QUEST_RANK_MOST) && within(g.pw, QUEST_POWER_MOST);
/**
 * Whether `m` is a quest frame: its number and `take` (script `s`, roll `n`, the questor's faction `f`, its guild `g`
 * where the character is a member, the region's prices `rp`), `end` (script `s`, its success `ok`, a questline's
 * ending `o`) or `rep` (a `change repute with` line of script `s` that ran: person `p`, amount `v`, the faction `f` the
 * page's person stands in), or `law` (a `legal repute` line of script `s` that ran, by `v`). @param {any} m
 */
export const questFrameOk = (m) =>
  record(m) &&
  count(m.q) &&
  NAME_RE.test(m.s) &&
  ((m.k === 'end' &&
    (m.ok === undefined || m.ok === 0 || m.ok === 1) &&
    (m.o === undefined || QUEST_OUTCOME_RE.test(m.o))) ||
    (m.k === 'rep' && QUEST_SYMBOL_RE.test(m.p) && regardOk(m.v) && within(m.f, 1_000_000) && m.f > 0) ||
    (m.k === 'law' && legalOk(m.v)) ||
    (m.k === 'take' &&
      count(m.n) &&
      within(m.f, 1_000_000) &&
      (m.g === undefined || guildOk(m.g)) &&
      within(m.rp, QUEST_PRICE_MOST)));

const doneKey = (/** @type {string} */ s, /** @type {number} */ n) => `${s}|${n}`;
/**
 * Why script `s` cannot be taken on roll `n`, or null: `seed` (the book has none), `stale` (a roll the book is past,
 * or not at yet), `held` (the script is taken and not ended), `again` (that roll of it was taken before), `full`.
 * @param {QuestBook | null} book @param {string} s @param {number} n
 */
export function takeRefused(book, s, n) {
  const b = questBookOf(book);
  if (!b?.sd || b.n === undefined) return 'seed';
  if (n > b.n || n < b.n - QUEST_SEED_BACK) return 'stale';
  if (openOf(b.t, s)) return 'held';
  if ((b.dn ?? []).includes(doneKey(s, n))) return 'again';
  return (b.t ?? []).filter((t) => !t.w).length >= QUEST_TAKES_MAX ? 'full' : null;
}

/**
 * `book` with script `s` taken on roll `n` at held second `at`: `gold` what the judge minted for each gold item, and
 * `prints` the print of each piece and how many, `f` the questor's faction, `foes` the kinds of foe its script names.
 * The book's number moves past the roll.
 * @param {QuestBook | null} book
 * @param {{ s: string, n: number, at: number, gold?: Record<string, number>, prints?: Record<string, [string, number, number?, number?]>, f?: number, foes?: number[], steps?: unknown, room?: string | null, lv?: number }} take
 * @returns {QuestBook}
 */
export function questTaken(
  book,
  { s, n, at, gold = {}, prints = {}, f = 0, foes = [], steps = null, room = null, lv = 0 },
) {
  const b = questBookOf(book) ?? {};
  // the kinds a kill counts for: those the steps name, or where they name none the foes the script declares
  const st = stepsBookOf(steps);
  const named = st
    ? [
        ...new Set(
          Object.values(st)
            .flat(2)
            .filter((a) => a.startsWith('k'))
            .map((a) => Number(a.slice(1))),
        ),
      ]
    : foes;
  const t = takeOf({
    s,
    n,
    at,
    f,
    fo: named,
    lv,
    ...(st ? { st } : {}),
    ...(room ? { tr: room } : {}),
    g: Object.entries(gold).map(([sym, c]) => [sym, Math.min(QUEST_GOLD_MOST, Math.max(0, Math.floor(c) || 0)), 0]),
    p: Object.entries(prints).map(([sym, [print, many]]) => [sym, print, Math.max(1, Math.floor(many) || 1)]),
    pk: Object.entries(prints)
      .filter(([, e]) => e.length >= 3)
      .map(([sym, [, , known, wear]]) => [sym, known === 1 ? 1 : 0, Number.isSafeInteger(wear) ? wear : -1]),
  });
  if (!t) return b;
  return { ...b, n: Math.max(b.n ?? 0, n + 1), t: [...(b.t ?? []), t].slice(-QUEST_TAKES_MAX) };
}

/**
 * The take key `key` names, or null. @param {QuestBook | null} book @param {unknown} key @returns {Take | null}
 */
export function questTakeOf(book, key) {
  const k = questKeyParts(key);
  return (k && (questBookOf(book)?.t ?? []).find((t) => t.s === k.s && t.n === k.n)) || null;
}
/**
 * Whether the server holds the steps take `take` asks before it gives reward `sym` (`*` any of its rewards), the
 * character seated in `rooms` now: a kill of a kind since the take (`k16`), its seat back where it took the quest
 * (`q`), another building (`b`) or a dungeon (`d`) sat in since, a quest piece packed (`i:_sym_`). A take whose
 * script's steps were not read is played once a foe its script names is slain, where it names one. A take from
 * before the home kept quests stands as the save held it. @param {Take | null} take @param {string} sym @param {readonly string[]} rooms
 */
export function questStepsDone(take, sym, rooms) {
  if (!take || take.n === QUEST_OLD) return true;
  const kt = take.kt ?? [];
  if (!take.st) return !take.fo?.length || take.fo.some((t) => kt.includes(t));
  const atom = (/** @type {string} */ a) => {
    if (a.startsWith('k')) return kt.includes(Number(a.slice(1)));
    if (a.startsWith('i:')) return !(take.p ?? []).some(([s]) => s === a.slice(2));
    if (a === 'q') return seatedAt(rooms, take.tr);
    return a === 'b' ? take.sb === 1 : a === 'r' ? take.so === 1 : a === 'd' ? take.sd === 1 : true;
  };
  const steps = sym === '*' ? Object.values(take.st).flat(1) : take.st[sym];
  return !steps || steps.some((term) => term.every(atom));
}
/**
 * What take `take` still waits for before it gives reward `sym`, the character seated in `rooms`, in words for the
 * home's log: the atoms of its nearest term the record does not hold, with the seat it wants where that is one.
 * @param {Take | null} take @param {string} sym @param {readonly string[]} rooms
 */
export function questStepsWanted(take, sym, rooms) {
  if (!take) return 'no take';
  const kt = take.kt ?? [];
  if (!take.st) return `a kill of one of ${JSON.stringify(take.fo ?? [])}, has ${JSON.stringify(kt)}`;
  const terms = sym === '*' ? Object.values(take.st).flat(1) : (take.st[sym] ?? []);
  const missing =
    terms
      .map((term) => term.filter((a) => !questStepsDone({ ...take, st: { x: [[a]] } }, 'x', rooms)))
      .sort((a, b) => a.length - b.length)[0] ?? [];
  const said = missing.map((a) => (a === 'q' ? `q (took in ${take.tr}, sits in ${JSON.stringify(rooms)})` : a));
  return `${said.join(' and ') || 'nothing'}; kills held ${JSON.stringify(kt)}`;
}
/** The scripts whose success is the only door into the Thieves Guild and the Dark Brotherhood (guilds.js
 *  guildInitiationQuestEnded reads the same names off its GUILDS). */
export const GUILD_INITIATIONS = Object.freeze(['O0A0AL00', 'L0A01L00']);
/**
 * Whether the server holds the steps of every reward take `take` gives, the character seated in `rooms`: what a guild's
 * initiation is held to at its end, since one reward of it (a letter in hand) asks no step at all. A take with no take
 * is none. @param {Take | null} take @param {readonly string[]} rooms
 */
export function questStepsAllDone(take, rooms) {
  if (!take) return false;
  return take.st
    ? Object.keys(take.st).every((sym) => questStepsDone(take, sym, rooms))
    : questStepsDone(take, '*', rooms);
}
/**
 * `book` after the game server told a kill of foe kind `t`: the oldest take that counts a kill of that kind and has
 * not seen one has seen it. One kill is one take's. @param {QuestBook | null} book @param {number} t @returns {QuestBook | null}
 */
export function questKilled(book, t) {
  const b = questBookOf(book);
  const at = (b?.t ?? []).findIndex((take) => (take.fo ?? []).includes(t) && !(take.kt ?? []).includes(t));
  if (!b || at < 0) return b;
  return questBookOf({
    ...b,
    t: (b.t ?? []).map((take, i) => (i === at ? { ...take, kt: [...(take.kt ?? []), t] } : take)),
  });
}
/**
 * `book` after the relay seated the character in `room`: each open take marks another building than its own seat,
 * or a dungeon, sat in since it was taken. @param {QuestBook | null} book @param {string} room @returns {QuestBook | null}
 */
export function questSeated(book, room) {
  const b = questBookOf(book);
  const kind = room.startsWith('dungeon:') ? 'sd' : room.startsWith('interior:') ? 'sb' : null;
  if (!b?.t?.length || !kind) return b;
  /** @param {Take} take */
  const marked = (take) => {
    if (kind === 'sd') return take.sd === 1 ? take : { ...take, sd: /** @type {1} */ (1) };
    if (publicRoom(take.tr) === publicRoom(room)) return take;
    // a building of another town than the questor's seat: where a person another town holds is met
    const far = !!townOf(room) && townOf(room) !== townOf(take.tr ?? '');
    if (take.sb === 1 && (take.so === 1 || !far)) return take;
    return { ...take, sb: /** @type {1} */ (1), ...(far ? { so: /** @type {1} */ (1) } : {}) };
  };
  const t = b.t.map(marked);
  return t.some((x, i) => x !== b.t?.[i]) ? questBookOf({ ...b, t }) : b;
}
/** The town a building's seat is in (`interior:m<place>.<building>`), or '' for none. @param {string} room */
const townOf = (room) => /^interior:(m\d+)\./.exec(room)?.[1] ?? '';

/** The most a gold item minted at `base` pays, the questlines' best outcome over it. @param {number} base */
const goldMost = (base) => Math.ceil(base * QUEST_GOLD_FACTOR);
/**
 * The gold the take `key` names may still pay: its item's, or under `*` what is left of the items it began to pay
 * (a settling of how the quest ended adds to a reward, never to an item unpaid). @param {QuestBook | null} book @param {unknown} key
 */
export function questGoldLeft(book, key) {
  const k = questKeyParts(key);
  const take = k ? (questBookOf(book)?.t ?? []).find((t) => t.s === k.s && t.n === k.n) : null;
  if (!k || !take) return 0;
  return (take.g ?? [])
    .filter(([sym, , paid]) => (k.sym === '*' ? paid > 0 : sym === k.sym))
    .reduce((sum, [, base, paid]) => sum + Math.max(0, goldMost(base) - paid), 0);
}
/** `book` after the take `key` names paid `c` coin: off its item, or under `*` off the items it began to pay, in
 *  their order. @param {QuestBook | null} book @param {unknown} key @param {number} c @returns {QuestBook | null} */
export function questGoldPaid(book, key, c) {
  const b = questBookOf(book);
  const k = questKeyParts(key);
  if (!b || !k || !(c > 0)) return b;
  let left = c;
  const t = (b.t ?? []).map((take) => {
    if (take.s !== k.s || take.n !== k.n) return take;
    const g = (take.g ?? []).map(([sym, base, paid]) => {
      if (k.sym === '*' ? !(paid > 0) : sym !== k.sym)
        return /** @type {[string, number, number]} */ ([sym, base, paid]);
      const pay = Math.min(left, Math.max(0, goldMost(base) - paid));
      left -= pay;
      return /** @type {[string, number, number]} */ ([sym, base, paid + pay]);
    });
    return { ...take, g };
  });
  return questBookOf({ ...b, t });
}

/**
 * A piece that arrived under the take `key` names: proved when the take holds a piece of that symbol with that
 * print, and the take holds it no more. Answers the book after, whether it was proved, and how many were minted.
 * @param {QuestBook | null} book @param {unknown} key @param {string} print
 */
export function questPieceProved(book, key, print) {
  const b = questBookOf(book);
  const k = questKeyParts(key);
  const at =
    b && k
      ? (b.t ?? []).findIndex(
          (t) => t.s === k.s && t.n === k.n && (t.p ?? []).some(([sym, p]) => sym === k.sym && p === print),
        )
      : -1;
  if (!b || !k || at < 0) return { book: b, ok: false, many: 0 };
  let many = 1;
  let nm = b.nm ?? [];
  const t = (b.t ?? []).map((take, i) => {
    if (i !== at) return take;
    const one = (take.p ?? []).findIndex(([sym, p]) => sym === k.sym && p === print);
    many = take.p?.[one]?.[2] ?? 1;
    // an ending's gear is a choice: the one taken spends the rest, and the named one its script's name
    if (take.w && take.nq === k.sym) nm = [...nm, take.s];
    return { ...take, p: take.w ? [] : (take.p ?? []).filter((_, j) => j !== one) };
  });
  return { book: questBookOf({ ...b, t, nm }), ok: true, many };
}

/**
 * `book` with the open take of script `s` ended on an ending that pays gear: it stands for that gear, pieces
 * `prints` (questPrints' rows, `named` the one bearing the ending's name) held to the ending's `steps`, less what
 * the record holds now (a piece packed, the questor's seat in `rooms`): the gear is chosen later, anywhere. A won
 * quest (`wonGold`) keeps its proved gold too (goldKept). Null where the take is none or no term can still hold.
 * @param {QuestBook | null} book @param {string} s @param {{ prints: Record<string, [string, number, number, number]>, named: string | null, steps: unknown, rooms: readonly string[], wonGold?: boolean }} gear
 * @returns {QuestBook | null}
 */
export function questWon(book, s, { prints, named, steps, rooms, wonGold = false }) {
  const b = questBookOf(book);
  const take = openOf(b?.t, s);
  const terms = stepsOf(steps);
  if (!b || !take || !terms) return null;
  const packed = (/** @type {string} */ a) => !(take.p ?? []).some(([sym]) => sym === a.slice(2));
  const seated = seatedAt(rooms, take.tr);
  // and what the record already holds goes: a kill, a building or a dungeon sat in stay held
  const now = (/** @type {string} */ a) =>
    a.startsWith('i:') ||
    (a === 'q' && seated) ||
    (a === 'b' && take.sb === 1) ||
    (a === 'r' && take.so === 1) ||
    (a === 'd' && take.sd === 1) ||
    (a.startsWith('k') && (take.kt ?? []).includes(Number(a.slice(1))));
  const left = terms
    .filter((term) => term.every((a) => !a.startsWith('i:') || packed(a)))
    .map((term) => term.filter((a) => !now(a)));
  const syms = Object.keys(prints)
    .filter((sym) => NAME_RE.test(sym))
    .slice(0, QUEST_ITEMS_MAX);
  if (!left.length || !syms.length) return null;
  const kinds = [
    ...new Set(
      left
        .flat()
        .filter((a) => a.startsWith('k'))
        .map((a) => Number(a.slice(1))),
    ),
  ];
  const gold = goldKept(take, rooms);
  const won = takeOf({
    s: take.s,
    n: take.n,
    at: take.at,
    w: 1,
    ...(named && syms.includes(named) ? { nq: named } : {}),
    ...(wonGold && gold ? { g: gold.g, kc: gold.kc } : {}),
    fo: kinds,
    kt: take.kt,
    tr: take.tr,
    sb: take.sb,
    so: take.so,
    sd: take.sd,
    st: { ...(wonGold && gold ? gold.st : {}), ...Object.fromEntries(syms.map((sym) => [sym, left])) },
    p: syms.map((sym) => [sym, prints[sym][0], 1]),
    pk: syms.map((sym) => [
      sym,
      prints[sym][2] === 1 ? 1 : 0,
      Number.isSafeInteger(prints[sym][3]) ? prints[sym][3] : -1,
    ]),
  });
  if (!won) return null;
  return questBookOf({
    ...b,
    t: (b.t ?? []).map((x) => (x === take ? won : x)),
    dn: [...(b.dn ?? []), doneKey(take.s, take.n)].slice(-QUEST_DONE_MAX),
  });
}

/** The most endings a book keeps as paid on the page's word: far more than the scripts that have such an ending. */
export const QUEST_WATCHED_MAX = 64;
const WATCHED_RE = /^[\w$-]{1,48}\|[\w-]{1,48}$/;
/** Whether ending `o` of script `s`, which shows the server no step of its play, may still pay its gear: once a
 *  character, so a quest taken and ended at once again pays its gold and items but no second set.
 *  @param {QuestBook | null} book @param {string} s @param {string} o */
export const questWatchedFree = (book, s, o) => !(questBookOf(book)?.eg ?? []).includes(`${s}|${o}`);
/** `book` with ending `o` of script `s` paid on the page's word. @param {QuestBook | null} book @param {string} s
 *  @param {string} o @returns {QuestBook | null} */
export const questWatchedPaid = (book, s, o) =>
  questBookOf({ ...book, eg: [...(questBookOf(book)?.eg ?? []), `${s}|${o}`] });

/** Whether an ending of script `s` may bear its name: its named piece was never taken, nor waits in an ended take.
 *  @param {QuestBook | null} book @param {string} s */
export const questNameFree = (book, s) => {
  const b = questBookOf(book);
  return !(b?.nm ?? []).includes(s) && !(b?.t ?? []).some((t) => t.w && t.s === s && t.nq);
};

/** What piece `sym` of take `take` arrives with, as the judge minted it: whether it is known, and its wear (null for
 *  none); null where the take kept none. @param {Take | null} take @param {string} sym */
export function questPieceMarks(take, sym) {
  const e = (take?.pk ?? []).find(([s]) => s === sym);
  return e ? { known: e[1] === 1, wear: e[2] >= 0 ? e[2] : null } : null;
}

/** The take of script `s`, or null. @param {QuestBook | null} book @param {string} s @returns {Take | null} */
export const questTakeByScript = (book, s) => openOf(questBookOf(book)?.t, s) ?? null;
/** How many times the take of script `s` was given its line of regard to person `t` by `v`: 0 for a take that never
 *  was. @param {Take | null} take @param {string} t @param {number} v */
export const questRegardGiven = (take, t, v) => (take?.r ?? []).find((e) => e[0] === t && e[1] === v)?.[2] ?? 0;
/** `book` with that line of the take of script `s` given once more. @param {QuestBook | null} book @param {string} s
 *  @param {string} t @param {number} v @returns {QuestBook | null} */
export function questRegarded(book, s, t, v) {
  const b = questBookOf(book);
  const take = openOf(b?.t, s);
  if (!b || !take) return b;
  const n = questRegardGiven(take, t, v) + 1;
  const r = [
    ...(take.r ?? []).filter((e) => e[0] !== t || e[1] !== v),
    /** @type {[string, number, number]} */ ([t, v, n]),
  ];
  return questBookOf({ ...b, t: (b.t ?? []).map((x) => (x === take ? { ...take, r } : x)) });
}
/**
 * The gold take `take` never began to pay and whose steps the record holds now, the character seated in `rooms`, as
 * it stands once its quest is won: each such item, the claims kept for it, and no step left to show. A page hands a
 * reward over after its script's `end quest` ran, so the claim for it comes after the end. Gold whose steps the
 * record does not hold at the end goes with the take: a kill after the end pays nothing. Null where there is none.
 * @param {Take} take @param {readonly string[]} rooms
 */
export function goldKept(take, rooms) {
  const g = (take.g ?? []).filter(([sym, , paid]) => paid === 0 && questStepsDone(take, sym, rooms));
  if (!g.length) return null;
  return {
    g,
    st: Object.fromEntries(g.map(([sym]) => [sym, /** @type {string[][]} */ ([[]])])),
    kc: (take.kc ?? []).filter(([, sym]) => g.some((e) => e[0] === sym)),
  };
}

/**
 * `book` with the take of script `s` ended: its roll is taken no more. A quest that was won (`won`, the character
 * seated in `rooms`) keeps the gold it never began to pay (goldKept); otherwise what it had not paid is gone.
 * @param {QuestBook | null} book @param {string} s @param {{ won?: boolean, rooms?: readonly string[] }} [o] @returns {QuestBook | null}
 */
export function questEnded(book, s, { won = false, rooms = [] } = {}) {
  const b = questBookOf(book);
  const take = openOf(b?.t, s);
  if (!b || !take) return b;
  const gold = won ? goldKept(take, rooms) : null;
  const after = gold
    ? takeOf({
        s: take.s,
        n: take.n,
        at: take.at,
        w: 1,
        g: gold.g,
        kc: gold.kc,
        st: gold.st,
        fo: take.fo,
        kt: take.kt,
        tr: take.tr,
        sb: take.sb,
        so: take.so,
        sd: take.sd,
      })
    : null;
  return questBookOf({
    ...b,
    t: (b.t ?? []).flatMap((t) => (t !== take ? [t] : after ? [after] : [])),
    dn: [...(b.dn ?? []), doneKey(take.s, take.n)].slice(-QUEST_DONE_MAX),
  });
}

/**
 * The rank the save `save` holds its character at in the guild of group `gg`, or null where it is no member: the
 * home's own copy, which a page's word of its rank is held to. @param {any} save @param {number} gg
 */
export function guildRankHeld(save, gg) {
  const store = save?.guildMemberships;
  const books =
    record(store) && (record(store.mortal) || record(store.vampire)) ? [store.mortal, store.vampire] : [store];
  let best = null;
  for (const book of books) {
    const m = record(book) ? book[gg] : null;
    if (record(m) && count(m.rank)) best = Math.max(best ?? 0, m.rank);
  }
  return best;
}

/**
 * The quests of a save taken in once, as they stand in it (`QUEST_OLD`): each running quest's gold items not yet
 * paid and its pieces, by `print`. So a quest taken before the home kept quests still pays what its script minted.
 * @param {QuestBook | null} book @param {any} save @param {(it: any) => string} print @param {number} at @returns {QuestBook}
 */
export function questsAdopted(book, save, print, at) {
  let b = questBookOf(book) ?? {};
  if (b.ad === 1) return b;
  const quests = Array.isArray(save?.quest?.machine?.quests) ? save.quest.machine.quests : [];
  for (const q of quests.slice(0, QUEST_TAKES_MAX)) {
    if (!record(q) || !NAME_RE.test(q.questName) || q.questTombstoned || (b.t ?? []).some((t) => t.s === q.questName))
      continue;
    /** @type {Record<string, number>} */
    const gold = {};
    /** @type {Record<string, [string, number]>} */
    const prints = {};
    for (const r of Array.isArray(q.resources) ? q.resources : []) {
      const it = r?.resourceSpecific?.item;
      const sym = r?.symbol?.original;
      if (!record(it) || !NAME_RE.test(sym)) continue;
      if (it.group === 'Currency') {
        if (!r.resourceSpecific.goldPaid) gold[sym] = count(it.stackCount) ? it.stackCount : 0;
      } else prints[sym] = [print(it), count(it.stackCount) && it.stackCount > 0 ? it.stackCount : 1];
    }
    const n = b.n ?? 0;
    b = { ...questTaken(b, { s: q.questName, n: QUEST_OLD, at, gold, prints }), n };
  }
  return { ...b, ad: 1 };
}
