// @ts-check
// A floor's leftovers to the Lost and Found, through the character's home (server-account/src/lostSpoils.js). The
// home mails only the pieces the game server rolled for a receipt it verified, still open in the spoils book: each
// piece's print must be an open slot of that receipt's roll, and is spent from the book once the post has it. Under
// `log` a refusal is counted and the page sends its own as before (`off`).
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { flagsWith } from '../../src/net/realm/claimBook.js';
import { stacks, countOf } from '../../src/net/realm/pieceBook.js';
import { spoilIdOf, spoilPieceAsked, SPOIL_RECEIPT_MAX } from '../../src/net/realm/spoilBook.js';
import { VAULT_LOST_PATH } from '../../src/net/realm/vaultWire.js';
import { relayVerifyKey, spoilBookHeld, spoilBookSet, SPOIL_VERIFIERS } from './homeSpoils.js';
import { vaultAsk } from './characterHome.js';
import { egSpoilsOf } from '../../src/systems/eliteGates/egSpoils.js';

/** The pools whose floors leave pieces to the Lost and Found, and the most pieces one send carries (lostLaw.js). */
export const LOST_POOLS = Object.freeze(['gate', 'sd', 'eg']);
const LOST_PIECES_MOST = 32;

const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** The receipt's day a floor's key names (lostLaw.js lostKillOf): a gate's day, an Hour's `sd:<slot>`, a Redoubt's
 *  `eg:<breach>:<w>` as its breach and number; or null. */
export function lostDayOf(/** @type {string} */ pool, /** @type {unknown} */ day) {
  if (pool === 'eg') return egSpoilsOf(day);
  if (pool === 'gate') return Number.isSafeInteger(day) && /** @type {number} */ (day) >= 1 ? /** @type {number} */ (day) : null;
  const m = pool === 'sd' && typeof day === 'string' ? /^sd:(\d{1,9})$/.exec(day) : null;
  return m && Number(m[1]) >= 1 ? Number(m[1]) : null;
}

/** Whether floor key `day` is Redoubt receipt `c`'s own: its breach and its number. @param {any} c @param {unknown} day */
const egFloorOf = (c, day) => {
  const f = egSpoilsOf(day);
  return !!f && c?.q === 'w' && c.b === f.b && c.w === f.w;
};

/** Whether `m` asks a send: its pool, receipt, the floor's key and its pieces, each a place and an item. @param {any} m */
export const lostFrameOk = (m) =>
  record(m) &&
  LOST_POOLS.includes(m.p) &&
  typeof m.r === 'string' &&
  m.r.length > 0 &&
  m.r.length <= SPOIL_RECEIPT_MAX &&
  lostDayOf(m.p, m.day) != null &&
  Array.isArray(m.pieces) &&
  m.pieces.length >= 1 &&
  m.pieces.length <= LOST_PIECES_MOST &&
  m.pieces.every((/** @type {any} */ p) => record(p) && Number.isSafeInteger(p.i) && p.i >= 0 && record(p.item)) &&
  new Set(m.pieces.map((/** @type {any} */ p) => p.i)).size === m.pieces.length;

/** `book` with each piece of `pieces` spent from receipt `id`'s open slots, or null where one is not there. */
function spent(/** @type {any} */ book, /** @type {string} */ id, /** @type {any[]} */ pieces) {
  let b = book;
  for (const p of pieces) {
    const n = stacks(p.item) ? countOf(p.item) : 1;
    const got = spoilPieceAsked(b, p.item, n, id);
    if (got.n < n) return null;
    b = got.book;
  }
  return b;
}

/**
 * A page's send of a floor's leftovers: `p` the pool, `r` its receipt, `day` the floor's key, `pieces` as the post
 * takes them. Answers `losted` with the post's `sent` and `kept`, or a refusal: `sign`, `acct`, `day` (another
 * fight's floor), `source` (a piece the roll does not hold open), or the post's own word.
 * @param {any} home the Character @param {any} ws @param {any} m @param {string} mode the home's claims
 */
export function lostAsked(home, ws, m, mode) {
  return home._serial(async () => {
    await home._ready();
    const h = home.held;
    const q = Number.isSafeInteger(m?.q) ? m.q : null;
    const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'losted', q, ok: false, why });
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (mode === 'off') return no('off');
    if (!lostFrameOk(m)) return no('shape');
    if (h.dead || h.going || typeof h.save !== 'string') return no('held');
    const key = await relayVerifyKey(home.env);
    if (!key) return no('off');
    const v = await /** @type {any} */ (SPOIL_VERIFIERS)[m.p](m.r, key, { subtle: crypto.subtle, nowS: Math.floor(Date.now() / 1000) });
    if (home.held !== h) return;
    const refused = (/** @type {string} */ why) => {
      h.flags = flagsWith(h.flags, mode === 'log' ? `log-lost-${why}` : `lost-${why}`);
      console.log(`spoils: ${h.id} ${mode} ${m.p} lost refused: ${why}`);
      return no(mode === 'log' ? 'off' : why);
    };
    if (!v.ok) return refused('sign');
    if (v.claims.s !== h.player) return refused('acct');
    if (m.p !== 'eg' && v.claims.d !== lostDayOf(m.p, m.day)) return refused('day');
    if (m.p === 'eg' && !egFloorOf(v.claims, m.day)) return refused('day');
    const id = spoilIdOf(m.p, m.r);
    const open = spent(spoilBookHeld(h), id, m.pieces);
    // pieces no longer open may be a send that landed with its answer lost: the post's yes for those alone
    const r = await vaultAsk(home.env, VAULT_LOST_PATH, { player: h.player, day: m.day, pieces: m.pieces, ...(open ? {} : { there: true }) });
    if (home.held !== h) return;
    if (!open && r?.error === 'lost-not-there') return refused('source');
    if (!r?.ok) return no(typeof r?.error === 'string' ? r.error : 'server');
    // spent from the book as it stands now: a kill told meanwhile stays in it
    const after = open ? spent(spoilBookHeld(h), id, m.pieces) : null;
    if (after) spoilBookSet(h, after);
    h.dirty = true;
    h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
    await home._keepLight();
    console.log(`spoils: ${h.id} ${mode} ${m.p} lost: ${m.pieces.length} pieces to the post, ${r.sent} new`);
    home._tellOne(ws, { t: 'losted', q, ok: true, sent: r.sent, kept: r.kept });
  });
}
