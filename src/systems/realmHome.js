// @ts-check
// A realm character played through its home on the relay (server/src/characterHome.js, wire in
// src/net/realm/charHome.js). The page holds one socket to the home and sends each checkpoint there. The home keeps it
// and commits to the vault, so the page never writes the save itself. The session answers every call of the realm
// session (systems/realmSaves.js createRealmSession), so the world and the acts do not change. An act that names the
// record's lease borrows it from the home for the act's length.
import { privateRunOn } from '../net/privateServer.js';
import { call, lineHoldMs } from '../net/accountClient.js';
import { tokenBodyOf } from '../net/identityToken.js';
import { CHAR_HOME_PREFIX, HOME_CLOSE, HOME_LEND_MS, HOME_STAMP_FIELD, HOME_LAW_V, framesOf, partsReader } from '../net/realm/charHome.js';
import { ACT_FRAME_MAX, ACT_ASK_AGAIN, ACT_KINDS, PUPIL_ACTS, cellSeated } from '../net/realm/actKinds.js';
import { practiceRoom, sayWhere } from './practiceDoor.js';
import { answeredWithin } from './realmRetry.js';
import { REALM_TEXT_MAX_BYTES } from '../net/realm/realmSaveCodec.js';
import { VAULT_FENCED, VAULT_TRANSIENT } from '../net/realm/vaultWire.js';
import { LOCKED_SAID_MAX } from '../net/realm/realmTradeLaw.js';
import { ownGroupsApart } from '../net/realm/ownedFields.js';
import { mergeServerFields, serverFieldsOf, holdAllSkills } from '../net/realm/saveOwners.js';
import { groupsHeard } from '../net/realm/heldGroups.js';
import { installGuildJoinAsk } from './guildHeld.js';
import { changeValid, TOLD_MAX } from '../net/realm/homeChange.js';
import { readTheftAnswer } from '../net/realm/theftLaw.js';
import { readPocketAnswer } from '../net/realm/pocketLaw.js';
import {
  realmDie, realmRaise, realmWedHalf, REALM_LOST, REALM_ID_SHAPE, REALM_HELD_FIELD, LEDGER_KEY_RE,
  REALM_UNSENT_GRACE_MS, REALM_UNSENT_PACK_OVER, REALM_IDLE_CHECKPOINT_MS,
  keepUnsent, readUnsent, forgetUnsent, claimUnsent, ownsUnsent, packUnsent, unpackUnsent, checkpointKeyOf, whenPageHides,
  realmDeviceCopy, realmSummaryOf,
} from './realmSaves.js';

// the hall's Join asks the home where it holds the guilds
installGuildJoinAsk();

/** How long the page waits for the home to answer a hello, a checkpoint or a lend. */
export const HOME_ANSWER_MS = 15_000;
/** How long the page waits for the home's answer to a realm act once its frame is on the way with nothing ahead of it:
 *  the judge's own wait, and the way there and back. */
export const ACT_ANSWER_MS = 8_000;
/** The bound on one ask's wait, from its ask: the checkpoint's parts ahead of it, then its own answer. The same bound
 *  holds an act behind the one before it. */
export const ACT_WAIT_MAX_MS = HOME_ANSWER_MS + ACT_ANSWER_MS;
/** How many times a lend is asked while the home lends to another ask. */
const LEND_ASKS = 3;
/** An act the home did not keep is asked again this many times at most, the first after about ACT_RETRY_MS, each
 *  wait twice the last: a few asks a minute, well under ACTS_PER_MINUTE. An act that timed out asks the home whether
 *  it kept it (`last`) on the same backoff, up to HOME_AGAIN_MAX_MS apart. */
export const ACT_RETRIES = 3;
export const ACT_RETRY_MS = 1_000;
/** After its socket drops, the page says hello again after about this long, doubling to HOME_AGAIN_MAX_MS. The home
 *  keeps the character 30 s for a reconnect, so the first tries fall inside that wait. */
export const HOME_AGAIN_MS = 1_000;
export const HOME_AGAIN_MAX_MS = 15_000;
/** How long a boot waits in the sign-in line for all its home's tokens before it gives up, and how long each later
 *  hello waits for its one. Well under the loading screen's ceiling (ui/loadingScreen.js BOOT_HOLD_MAX_MS), with the
 *  boot's hellos and their retries on top, so the screen never lets go of a page still in line. */
export const HOME_LINE_WAIT_MAX_MS = 300_000;
/** The WebSocket's own close for "try again later": the home's lease lent, the character leaving, a checkout that met
 *  another join. */
const CLOSE_TRY_AGAIN = 1013;
export { HOME_STAMP_FIELD };
const STAMP_RE = /^([0-9a-f]{16})\.(\d{1,15})$/;
const STAMP_TAIL_RE = /"realmCk":"([0-9a-f]{16})\.(\d{1,15})"\}\s*$/;

/** The home's words, as the realm's door says them: a newer checkout, another tab or another character the account
 *  took is the lease's, a record moved under the home is a sequence's. @param {unknown} why */
export function homeWord(why) {
  const w = typeof why === 'string' && why ? why : 'server';
  if (w === 'stale' || w === 'replaced' || w === 'elsewhere') return 'lease';
  if (w === 'moved') return 'seq';
  if (w === 'try-again' || w === 'maintenance' || w === 'overloaded' || w === 'busy' || w === 'no-storage' || w === 'leaving') return 'offline';
  return w;
}
/** The words that end a session for good: the character is not this page's to play any more. */
const FATAL = Object.freeze([...REALM_LOST, 'dead', 'banned', 'frozen', 'seq', 'no-data', 'token', 'unbooted']);
/** A `no` with no count that is not a commit's refusal: a frame's, a hello's, or the word before a close. */
const NOT_STUCK = Object.freeze(['hello', 'frame', 'held', 'token', 'replaced', 'left', 'moved', 'lent', 'lend', 'leaving', ...VAULT_FENCED, ...VAULT_TRANSIENT]);

/** A fresh mark for this page's checkpoints: 16 hex digits. */
export function newMark(rand = () => Math.random()) {
  const bytes = new Uint8Array(8);
  try { globalThis.crypto.getRandomValues(bytes); } catch { for (let i = 0; i < 8; i++) bytes[i] = Math.floor(rand() * 256); }
  return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}
/** The save's text with this page's stamp as its last field. A text that is not an object's goes as it is. */
export function stampedText(/** @type {string} */ text, /** @type {string} */ mark, /** @type {number} */ n) {
  const tag = `"${HOME_STAMP_FIELD}":"${mark}.${n}"`;
  if (text === '{}') return `{${tag}}`;
  return typeof text === 'string' && text.startsWith('{') && text.endsWith('}') ? `${text.slice(0, -1)},${tag}}` : text;
}
/** A stamp's word, `<mark>.<count>`, read back as `{ mark, n }`, or null. */
function stampOf(/** @type {unknown} */ word) {
  const m = typeof word === 'string' ? STAMP_RE.exec(word) : null;
  return m ? { mark: m[1], n: Number(m[2]) } : null;
}
/** A stamp written as its word, or null. */
export const stampWord = (/** @type {{ mark: string, n: number } | null} */ s) => (s ? `${s.mark}.${s.n}` : null);
/** The stamp a save carries, `{ mark, n }`, or null. Read off the text's end, or out of `snap` when it is parsed. */
export function stampIn(/** @type {unknown} */ text, /** @type {any} */ snap = undefined) {
  const tail = typeof text === 'string' ? STAMP_TAIL_RE.exec(text.slice(-64)) : null;
  if (tail) return { mark: tail[1], n: Number(tail[2]) };
  let s = snap;
  if (s === undefined && typeof text === 'string' && text.includes(`"${HOME_STAMP_FIELD}"`)) {
    try { s = JSON.parse(text); } catch { s = null; }
  }
  return stampOf(s?.[HOME_STAMP_FIELD]);
}
const sameStamp = (/** @type {any} */ a, /** @type {any} */ b) => (a ? !!b && a.mark === b.mark && a.n === b.n : !b);

/** A token's claims, read without a check: the page only asks whether it names its realm character. */
export function claimsOf(/** @type {unknown} */ tok) {
  try {
    const b = tokenBodyOf(String(tok ?? '')).replace(/-/g, '+').replace(/_/g, '/');
    const bin = globalThis.atob(b + '='.repeat((4 - (b.length % 4)) % 4));
    return JSON.parse(new TextDecoder().decode(Uint8Array.from(bin, (c) => c.charCodeAt(0))));
  } catch { return null; }
}

/** A token minted for the character's home. @param {any} io @param {string} id */
export const mintHomeToken = (io, id) => call(answeredWithin(io), '/v1/auth/token', { character: id, home: true });

/**
 * A token the home takes, minted fresh: the character in play (`rc` 1, `ci` its id), or, while no lease stands, the
 * character at rest (`rc` 0, `ri` its id). The world refuses a token at rest at its door, so the account plays one
 * character still. Answers `{ ok, tok }` or `{ ok: false, error }`: 'token' for a token that names neither.
 * @param {any} io @param {string} id @param {{ mint?: (io: any, id: string) => Promise<any> }} [o]
 */
export async function homeToken(io, id, { mint = mintHomeToken } = {}) {
  const r = await mint(io, id);
  if (!r?.ok) return { ok: false, error: r?.error ?? 'server' };
  const c = claimsOf(r.data?.token);
  return (c?.rc === 1 && c.ci === id) || (c?.rc === 0 && c.ri === id) ? { ok: true, tok: r.data.token } : { ok: false, error: 'token' };
}

/** Runs `fn` once after `ms`, and answers its cancel. */
export const defaultLater = (/** @type {() => void} */ fn, /** @type {number} */ ms) => { const t = setTimeout(fn, ms); return () => clearTimeout(t); };

/**
 * A home's token through the sign-in line, which holds `/v1/auth/token` as a sign-in. Told `queue`, the page waits
 * the told wait (accountClient.js lineHoldMs) and asks again, keeping its place, until the next wait would take
 * `spent` past `maxMs` (mints that share `spent` share it) or `stop` says the token is not wanted. Then it answers the
 * line's word. `onLine` hears each place, then null once let in. Any other answer comes back at once.
 * @param {any} io @param {string} id @param {{ mint?: (io: any, id: string) => Promise<any>, maxMs?: number, spent?: { ms: number },
 *   later?: (fn: () => void, ms: number) => (() => void), rand?: () => number, stop?: () => boolean, onLine?: (r: any) => void }} [o]
 */
export async function mintHomeTokenInLine(io, id, { mint = mintHomeToken, later = defaultLater, maxMs = HOME_LINE_WAIT_MAX_MS, spent = { ms: 0 }, rand = Math.random, stop = () => false, onLine } = {}) {
  for (let inLine = false; ; inLine = true) {
    const r = await mint(io, id);
    if (r?.error !== 'queue') { if (inLine) onLine?.(null); return r; }
    const ms = lineHoldMs(r.wait, rand);
    if (spent.ms + ms > maxMs) return r;
    spent.ms += ms;
    onLine?.(r);
    await new Promise((res) => { later(() => res(null), ms); });
    if (stop()) return r;
  }
}
const frameOf = (/** @type {unknown} */ data) => {
  try {
    const f = typeof data === 'string' ? JSON.parse(data) : null;
    return f && typeof f === 'object' && typeof f.t === 'string' ? f : null;
  } catch { return null; }
};

/**
 * One socket to the home, said hello on with `tok`, and `ca`, the last change this page applied (homeChange.js), if it
 * plays the character already. Answers once the home hands its save over: `{ ok, link, seq, svc, summary, text, w, tn }`
 * (`svc` the service's last move on the record or null, `w` the held waits, `tn` the last change the save holds), or
 * `{ ok: false, error }`, `again` if the home said to try later. A socket opening after `stop` says so says nothing.
 * @param {{ url: string, tok: string, WS: any, later?: (fn: () => void, ms: number) => (() => void), waitMs?: number, stop?: () => boolean, ca?: number | null }} at
 * @returns {Promise<any>}
 */
export function helloHome({ url, tok, WS, later = defaultLater, waitMs = HOME_ANSWER_MS, stop: unwanted = () => false, ca = null }) {
  return new Promise((resolve) => {
    let ws;
    try { ws = new WS(url); } catch { resolve({ ok: false, error: 'offline' }); return; }
    const reader = partsReader(REALM_TEXT_MAX_BYTES);
    /** @type {any[]} */
    const queued = [];
    /** @type {any} */
    let ears = null;
    let done = false;
    /** @type {string | null} */
    let why = null;
    /** @type {{ code: number, why: string | null } | null} */
    let closedAs = null;
    const link = {
      get closed() { return closedAs != null; },
      send(/** @type {any} */ f) { try { ws.send(JSON.stringify(f)); return true; } catch { return false; } },
      close(code = 1000, reason = '') { try { ws.close(code, reason); } catch { /* already gone */ } },
      listen(/** @type {(f: any) => void} */ onFrame, /** @type {(code: number, why: string | null) => void} */ onClose) {
        ears = { onFrame, onClose };
        for (const f of queued.splice(0)) onFrame(f);
        if (closedAs) onClose(closedAs.code, closedAs.why);
      },
    };
    const finish = (/** @type {any} */ r) => {
      if (done) return;
      done = true;
      stop();
      resolve(r);
    };
    const stop = later(() => { finish({ ok: false, error: 'offline' }); link.close(1000, 'late'); }, waitMs);
    ws.onopen = () => {
      if (!unwanted()) { link.send({ t: 'hello', tok, hv: HOME_LAW_V, ...(Number.isSafeInteger(ca) ? { ca } : {}) }); return; }
      finish({ ok: false, error: 'offline' });
      link.close(1000, 'gone');
    };
    ws.onerror = () => {};
    ws.onmessage = (/** @type {any} */ e) => {
      const f = frameOf(e?.data);
      if (!f) return;
      // the home says why before it closes a socket: the close is read with the last word
      if ((f.t === 'no' && f.n == null) || f.t === 'lost') why = typeof f.why === 'string' ? f.why : 'server';
      if (done) { if (ears) ears.onFrame(f); else queued.push(f); return; }
      if (f.t !== 'ready') return;
      // the slots the server holds, before the boot reads the save
      groupsHeard(f);
      holdAllSkills(f.ss === 1);
      const text = reader.take(f);
      if (text == null) return;
      finish({ ok: true, link, seq: Number.isSafeInteger(f.seq) ? f.seq : 0, svc: Number.isSafeInteger(f.svc) ? f.svc : null, summary: f.summary ?? null, text, w: f.w ?? null, tn: Number.isSafeInteger(f.tn) && f.tn > 0 ? f.tn : 0, claims: f.claims === 'on' || f.claims === 'log' ? f.claims : 'off', qs: f.qs ?? null });
    };
    ws.onclose = (/** @type {any} */ e) => {
      const code = Number(e?.code ?? 1006);
      if (typeof e?.reason === 'string' && e.reason && why == null) why = e.reason;
      closedAs = { code, why };
      if (!done) finish({ ok: false, error: code === HOME_CLOSE.replaced ? 'lease' : code === HOME_CLOSE.refused || code === HOME_CLOSE.lost ? homeWord(why) : 'offline', ...(code === CLOSE_TRY_AGAIN ? { again: why ?? 'again' } : {}) });
      else ears?.onClose(code, why);
    };
  });
}

/**
 * Which save a boot plays: the home's, or the device's copy of one the home never took. A copy plays when it continues
 * the home's save: a later save of the page that stamped it, or one built on that very save (`base`, the stamp its page
 * last heard, or none) with the record where the copy left it, the home's server fields over it. A copy the home holds
 * is forgotten. One built on a save another page replaced, or older than the service's last move (`svc`), is set aside
 * or dropped (realmSaves.js settleMovedCopy). Answers `{ snap, text, restored?, missed?, stranded?, copy? }`.
 * @param {{ storage: any, id: string, seq: number, svc?: number | null, text: string }} at
 */
export async function homeBootSave({ storage, id, seq, svc = null, text }) {
  const home = realmDeviceCopy.parseSave(text);
  const kept = home ? readUnsent(storage, id) : null;
  if (!kept) return { snap: home, text };
  const keptText = kept.packed ? await unpackUnsent(kept.packed) : kept.text;
  const keptSnap = realmDeviceCopy.parseSave(keptText);
  const hs = stampIn(text);
  const ks = keptSnap ? stampIn(keptText, keptSnap) : null;
  const samePage = !!ks && !!hs && ks.mark === hs.mark;
  if (!keptSnap || (samePage && ks.n <= hs.n)) {
    forgetUnsent(storage, id);
    return { snap: home, text };
  }
  // a seizure, a wreck or a staff move keeps the page's stamp: only its sequence says it came after the copy
  const moved = typeof svc === 'number' && svc > kept.seq;
  if (!moved && (samePage || (kept.seq === seq && sameStamp(hs, stampOf(kept.base))))) {
    const save = mergeServerFields(serverFieldsOf(home), keptSnap).save;
    delete save[HOME_STAMP_FIELD];
    return { snap: save, text: JSON.stringify(save), restored: true, missed: kept.missed, copy: { g: ownGroupsApart(home, save) } };
  }
  if (await realmDeviceCopy.settleMoved(storage, id, kept, text, seq)) return { snap: home, text, stranded: true };
  return { snap: home, text };
}

/**
 * A home's `rolled` frame as the session answers it: the building it named, a list a source, what each search came
 * to (`os`) and the counter's terms (`qy` the shop's quality, `pa` its price index), so the trade window prices at
 * the server's terms (stockLists.js termsLaid). Terms the home did not name are not made up. @param {any} f
 */
export function rollAnswer(f) {
  if (f?.ok !== true || !Array.isArray(f.ls)) return { ok: false, why: typeof f?.why === 'string' ? f.why : 'refused' };
  const terms = Number.isSafeInteger(f.qy) && Number.isSafeInteger(f.pa) ? { qy: f.qy, pa: f.pa } : {};
  return { ok: true, seat: f.seat, ls: f.ls, ...(Array.isArray(f.os) ? { os: f.os } : {}), ...terms };
}

/**
 * THE BOOT, THROUGH THE HOME: a token, the socket's hello, and the save the home hands over, parsed as a join's boot
 * parses it (realmSaves.js openRealmBoot). Answers what that boot answers, with `home(o)` to make the session over
 * the open socket (`o`: createHomeSession's own, `onLost` among them) and the `waits` its ready told, or `{ ok: false,
 * error }`. Its tokens wait in the sign-in line (mintHomeTokenInLine), and `onLine` hears the boot's places in it.
 * @param {{ io: any, id: string, relay: string | null, WS?: any, later?: (fn: () => void, ms: number) => (() => void),
 *   mint?: (io: any, id: string) => Promise<any>, mark?: string, onLine?: (r: any) => void }} at
 */
export async function openHomeBoot({ io, id, relay, WS = globalThis.WebSocket, later = defaultLater, mint, mark = newMark(), onLine }) {
  if (privateRunOn()) return { ok: false, error: 'private' };
  if (!io) return { ok: false, error: 'signed-out' };
  if (typeof id !== 'string' || !REALM_ID_SHAPE.test(id)) return { ok: false, error: 'no-realm-character' };
  if (!relay || typeof WS !== 'function') return { ok: false, error: 'offline' };
  // The boot's tokens share one wait in the sign-in line, under the loading screen; each later hello has its own.
  const inBoot = { ms: 0 };
  const lined = (/** @type {any} */ o) => mint ?? ((/** @type {any} */ i, /** @type {string} */ c) => mintHomeTokenInLine(i, c, { later, ...o }));
  const token = () => homeToken(io, id, { mint: lined({ spent: inBoot, onLine }) });
  const reconnectToken = (/** @type {(() => boolean) | undefined} */ stop) => homeToken(io, id, { mint: lined({ stop }) });
  const t = await token();
  if (!t.ok) {
    if (t.error === 'no-realm-character') realmDeviceCopy.drop(io.storage, id);
    return { ok: false, error: t.error };
  }
  const url = `${relay}${CHAR_HOME_PREFIX}${id}`;
  let h = await helloHome({ url, tok: t.tok, WS, later });
  // a home that cannot take the hello yet is asked again a few times, each with a token of its own
  for (let wait = HOME_AGAIN_MS; !h.ok && h.again && wait <= HOME_AGAIN_MAX_MS; wait *= 2) {
    await new Promise((r) => { later(() => r(null), wait); });
    const again = await token();
    if (!again.ok) return { ok: false, error: again.error };
    h = await helloHome({ url, tok: again.tok, WS, later });
  }
  if (!h.ok) return { ok: false, error: h.error };
  if (!h.text) { h.link.close(1000, 'no-data'); return { ok: false, error: 'no-data' }; }
  claimUnsent(io.storage, id, mark);
  const played = await homeBootSave({ storage: io.storage, id, seq: h.seq, svc: h.svc, text: h.text });
  // the home logs what a played copy changed
  if (played.copy) h.link.send({ t: 'copy', g: played.copy.g, kept: true });
  const snap = played.snap;
  if (!snap) { h.link.close(1000, 'no-data'); return { ok: false, error: 'no-data' }; }
  // a copy played is the session's first checkpoint, so the home holds it before any act reads the save
  const firstSave = played.restored ? { text: played.text, summary: realmSummaryOf(snap) } : null;
  snap.characterId = id;
  const held = realmDeviceCopy.heldList(snap[REALM_HELD_FIELD]);
  delete snap[REALM_HELD_FIELD];
  delete snap[HOME_STAMP_FIELD];
  const known = stampIn(h.text);
  let made = false;
  return {
    ok: true, snap, seq: h.seq, lease: `home.${mark}`, gzip: false, origin: null, held, waits: h.w, claims: h.claims, qs: h.qs ?? null,
    ...(played.restored ? { restored: true, missed: played.missed } : {}),
    ...(played.stranded ? { stranded: true } : {}),
    /** @param {any} [o] */
    home(o = {}) {
      if (made) return null;
      made = true;
      return createHomeSession({ io, id, url, link: h.link, seq: h.seq, mark, known, firstSave, ca: h.tn, token: reconnectToken, WS, later, ...o });
    },
  };
}

/**
 * THE SESSION OVER A CHARACTER'S HOME, with the realm session's members and promises. A checkpoint goes in parts and is
 * answered once the home keeps it (`ckd`). An act borrows the home's lease (`lend`, `acted`, `back`). A socket that
 * drops is said hello on again. The device keeps each save the home has not answered, as the realm session does.
 * @param {{ io: any, id: string, url: string, link: any, seq: number, mark: string, known?: { mark: string, n: number } | null,
 *   firstSave?: { text: string, summary: any } | null, ca?: number, token: (stop?: () => boolean) => Promise<any>, onLost?: (error: string) => void, WS?: any, later?: (fn: () => void, ms: number) => (() => void), hidden?: () => boolean,
 *   watchHidden?: (fn: () => void) => void, pack?: (text: string) => Promise<string | null>, now?: () => number, rand?: () => number }} at
 */
export function createHomeSession({
  io, id, url, link: first, seq, mark, known = null, firstSave = null, ca: heldTn = 0, token, onLost = () => {}, WS = globalThis.WebSocket,
  later = defaultLater,
  hidden = () => globalThis.document?.visibilityState === 'hidden',
  watchHidden = (fn) => whenPageHides(globalThis.document, fn),
  pack = packUnsent,
  now = () => Date.now(),
  rand = () => Math.random(),
}) {
  const storage = io?.storage ?? null;
  const player = io?.player ?? null;
  let current = seq;
  /** @type {any} the socket that said hello and holds the character, or null while it is away */
  let link = null;
  /** @type {Promise<void> | null} */
  let away = null;
  /** Each rejoin starts a new life. A hello or a reconnect of an older one, still in line for its token, goes no
   *  further, so the page never says hello twice and the home never closes the newer socket as replaced. */
  let life = 0;
  /** A rejoin's page went away, and another tab may have taken the device's copy since: the first hello the home
   *  lets in after it claims the copy back. */
  let unclaimed = false;
  let againMs = HOME_AGAIN_MS;
  let ckN = 0;
  let lendN = 0;
  let actN = 0;
  let gainN = 0;
  /** @type {Set<{ frame: any, after: number, go: (ahead: number | null) => void, drop: () => void }>} acts waiting to go
   *  right after checkpoint `after`, so the judge reads it */
  const actsOut = new Set();
  /** the last checkpoint the home answered `ckd` */
  let landedN = 0;
  /** @type {Promise<unknown>} the last act asked, its page's half and its late answer: the home judges one at a time */
  let actTail = Promise.resolve();
  /** @type {{ n: number, run: (f: any) => void, end: () => void } | null} the act that timed out, until the home says
   *  whether it kept it: its late `did` runs the page's half, and no act goes meanwhile */
  let unresolved = null;
  /** the checkpoint the home last said it holds */
  let stamp = known;
  /** @type {{ text: string, summary: any, n: number, ca: number, key: string | null, waiters: Array<(r: any) => void>, again?: boolean } | null} */
  let pending = null;
  /** The last change the home told that this page applied, and the later ones held until the gap before them fills. */
  let ca = Number.isSafeInteger(heldTn) && heldTn > 0 ? heldTn : 0;
  /** @type {Map<number, any>} */
  const early = new Map();
  /** @type {Promise<any> | null} */
  let running = null;
  /** @type {string | null} */
  let lost = null;
  let holding = false;
  let dying = false;
  let rezHeld = false;
  /** @type {string | null} the lease the home last lent: a held fall's, for its tombstone and its raise */
  let fell = null;
  /** @type {{ n: number, seq: number } | null} an act given back and not yet answered */
  let giving = null;
  /** @type {any} the home's last `back`: it takes a lend back on its own once the lend runs out */
  let lastBack = null;
  /** @type {Set<number>} lends given up before the home answered: a late `lent` is given straight back */
  const dropped = new Set();
  /** @type {string | null} a commit the home cannot make until a new checkpoint: the realm holds nothing newer */
  let stuck = null;

  /** @type {string | null} */
  let unkept = null;
  /** @type {(() => void) | null} */
  let unkeptTimer = null;
  /** @type {string | null} */
  let latest = null;
  let latestCa = ca;
  let missed = false;
  /** @type {number | null} */
  let missedSince = null;
  let savedAt = now();
  /** @type {string | null} */
  let landedKey = null;
  let landedAt = -Infinity;
  /** @type {string | null} */
  let landedText = null;
  let idleOk = false;
  let copyGen = 0;
  /** @type {(() => void) | null} */
  let pageSave = null;
  /** the page-hide checkpoint of a page going is being made */
  let going = false;

  const markMissed = () => { missed = true; missedSince ??= now(); };
  const toldAnswered = () => {
    try { session.onCheckpointAnswered?.(); } catch (e) { console.warn('[realm] the answer handler failed', e); }
  };
  const keepNow = (going = false) => {
    if (unkeptTimer) { unkeptTimer(); unkeptTimer = null; }
    if (unkept == null) return;
    // `base`: the save the home held as this page last heard, which a later boot finds still there or replaced
    const text = unkept, at = Math.max(1, current), gen = ++copyGen, how = { lease: mark, missed, player, base: stampWord(stamp) };
    unkept = null;
    if (text.length <= REALM_UNSENT_PACK_OVER) { keepUnsent(storage, id, at, text, how); return; }
    if ((going || hidden()) && keepUnsent(storage, id, at, text, how)) return;
    pack(text).then((packed) => { if (packed && gen === copyGen) keepUnsent(storage, id, at, packed, how); }).catch(() => {});
  };
  const dropCopy = () => {
    if (unkeptTimer) { unkeptTimer(); unkeptTimer = null; }
    unkept = null;
    copyGen++;
    if (ownsUnsent(storage, id, mark)) forgetUnsent(storage, id);
  };
  const revise = (/** @type {{ missed?: boolean }} */ patch) => { if (ownsUnsent(storage, id, mark)) realmDeviceCopy.revise(storage, id, patch); };
  /** The home took a save with a newer one waiting: the copy may be older than what it took, so the newest goes anew. */
  const rebaseCopy = () => {
    if (unkeptTimer) { unkeptTimer(); unkeptTimer = null; }
    if (ownsUnsent(storage, id, mark)) forgetUnsent(storage, id);
    unkept = latest;
    keepNow();
  };
  watchHidden(() => { keepNow(); });

  const lose = (/** @type {string} */ error) => {
    if (lost || (dying && error === 'dead')) return;
    lost = error;
    for (const w of [...waits]) w.settle(null);
    // no late answer comes to a session that ended
    unresolved?.end();
    // the home keeps the character its 30 s and commits what it holds; this page sends nothing more
    const l = link;
    link = null;
    l?.close(1000, 'lost');
    try { onLost(error); } catch (e) { console.warn('[realm] the lost handler failed', e); }
  };

  /** @type {string | null | undefined} */
  let tradeHeld;
  /** @type {{ code: string, t: number | null, until?: number } | null} */
  let tradeHeldWhy = null;
  const heard = (/** @type {unknown} */ v, /** @type {unknown} */ why = null) => {
    if (v === undefined) return;
    const next = typeof v === 'string' ? v : null;
    const w = /** @type {any} */ (why);
    const until = w && typeof w === 'object' && w.code === 'until' && Number.isSafeInteger(w.until) ? /** @type {number} */ (w.until) : null;
    const what = w && typeof w === 'object' && (Number.isInteger(w.t) || until != null) ? { code: String(w.code ?? ''), t: Number.isInteger(w.t) ? w.t : null, ...(until != null ? { until } : {}) } : null;
    const moved = next !== tradeHeld || (what?.until ?? null) !== (tradeHeldWhy?.until ?? null);
    const wasTimed = tradeHeldWhy?.until != null;
    tradeHeldWhy = what;
    if (!moved) return;
    const prev = tradeHeld;
    tradeHeld = next;
    // a timed hold run out while the law still finds a piece is said as a law hold, the piece named
    const ranOut = prev === 'law' && next === 'law' && wasTimed && until == null;
    try { session.onTradeHeld?.(ranOut ? null : prev ?? null, next, what); } catch (e) { console.warn('[realm] the hold handler failed', e); }
  };
  let lockedKeys = realmDeviceCopy.lockedTold(storage, id);
  const heardLocked = (/** @type {unknown} */ v) => {
    if (v === undefined) return;
    const keys = Array.isArray(v) ? [...new Set(v)].filter((k) => typeof k === 'string' && LEDGER_KEY_RE.test(k)).slice(0, LOCKED_SAID_MAX) : [];
    const fresh = keys.filter((k) => !lockedKeys.includes(k));
    lockedKeys = keys;
    realmDeviceCopy.keepLockedTold(storage, id, keys);
    try { session.onLockedKeys?.(keys); } catch (e) { console.warn('[realm] the locked handler failed', e); }
    if (!fresh.length) return;
    try { session.onPiecesLocked?.(fresh); } catch (e) { console.warn('[realm] the locked handler failed', e); }
  };

  /** @type {Set<{ pred: (f: any) => boolean, settle: (f: any) => void, away: boolean }>} */
  const waits = new Set();
  /** A `did` for this page: one with its mark, or with none (the answer on the socket that asked). A reload starts the
   *  page's numbers again under a new mark, so another page's `did` never answers one of this page's acts. */
  const ownDid = (/** @type {any} */ f) => f.m == null || f.m === mark;
  /** The first frame `pred` takes, or null after `ms`, or as the socket drops when `onAway`. */
  const waitFor = (/** @type {(f: any) => boolean} */ pred, /** @type {number} */ ms, onAway = false) =>
    new Promise((resolve) => {
      /** @type {any} */
      const w = { pred, away: onAway, settle: (/** @type {any} */ f) => { if (!waits.delete(w)) return; stop(); resolve(f); } };
      const stop = later(() => w.settle(null), ms);
      waits.add(w);
    });

  const toldWaits = (/** @type {unknown} */ w) => {
    try { session.onHeldWaits?.(w ?? null); } catch (e) { console.warn('[realm] the held waits handler failed', e); }
  };
  /** One change the home told: applied when it is the next, held while one before it is on its way. `all` says the home
   *  keeps none before it now, and the next checkpoint puts the values right. @param {any} ch */
  const takeChange = (ch) => {
    if (!ch || !Number.isSafeInteger(ch.n) || ch.n <= ca) return;
    if (ch.all !== true && ch.n > ca + 1) {
      if (early.size < TOLD_MAX) early.set(ch.n, ch);
      return;
    }
    if (ch.all !== true && changeValid(ch)) {
      try { session.onChange?.(ch); } catch (e) { console.warn('[realm] the change handler failed', e); }
    }
    ca = ch.n;
    for (const n of [...early.keys()]) if (n <= ca) early.delete(n);
    const next = early.get(ca + 1);
    if (next) takeChange(next);
  };
  const onFrame = (/** @type {any} */ f) => {
    // each answer says whether every skill slot is the server's, before the fields it tells are written
    if (f.t === 'ckd' || f.t === 'did') holdAllSkills(f.ss === 1);
    if (f.t === 'ckd' || f.t === 'did') groupsHeard(f);
    if (f.t === 'own' && Number.isSafeInteger(f.n)) takeChange(f);
    if ((f.t === 'ckd' || f.t === 'did' || f.t === 'gained') && f.own && typeof f.own === 'object') takeChange(f.own);
    if (f.t === 'ckd' && f.set && typeof f.set === 'object' && !Array.isArray(f.set)) {
      try { session.onServerFields?.(f.set); } catch (e) { console.warn('[realm] the server fields handler failed', e); }
    }
    // each checkpoint's answer signs the put-ins into the Stores that stand (takeWords.js)
    if (f.t === 'ckd') {
      try { session.onTakes?.(f.tk && typeof f.tk === 'object' ? f.tk : {}); } catch (e) { console.warn('[realm] the put-ins handler failed', e); }
    }
    // each answer tells the held waits anew, and one that tells none says every wait is open
    if (f.t === 'ckd' || f.t === 'did' || f.t === 'loitered') toldWaits(f.w);
    if (f.t === 'sentenced') {
      try { session.onSentenced?.(f); } catch (e) { console.warn('[realm] the sentence handler failed', e); }
    }
    if (f.t === 'served') {
      try { session.onServed?.(f); } catch (e) { console.warn('[realm] the served handler failed', e); }
    }
    if (f.t === 'spawns') {
      try { session.onSpawns?.(f); } catch (e) { console.warn('[realm] the spawns handler failed', e); }
    }
    if (f.t === 'saved') {
      if (Number.isSafeInteger(f.seq) && f.seq > current) current = f.seq;
      heard(f.held, f.why);
      heardLocked(f.locked);
      if (stuck) {
        stuck = null;
        if (!pending && !running) { missed = false; missedSince = null; }
      }
      toldAnswered();
    } else if (f.t === 'lost') lose(homeWord(f.why));
    else if (f.t === 'back') lastBack = f;
    else if (f.t === 'lent' && dropped.has(f.n)) {
      dropped.delete(f.n);
      // after a `bye` the page says nothing more on this socket, and the home takes the lend back in its own time
      if (lost !== 'left') link?.send({ t: 'acted', n: f.n, seq: f.seq });
    } else if (f.t === 'no' && f.n == null && typeof f.why === 'string' && !NOT_STUCK.includes(f.why)) {
      stuck = f.why;
      markMissed();
      toldAnswered();
    } else if (f.t === 'did' && ownDid(f) && unresolved?.n === f.n) unresolved.run(f);
    for (const w of [...waits]) if (w.pred(f)) w.settle(f);
  };
  const attach = (/** @type {any} */ l) => {
    link = l;
    l.listen(onFrame, (/** @type {number} */ code, /** @type {string | null} */ why) => {
      if (link !== l) return;
      link = null;
      for (const w of [...waits]) if (w.away) w.settle(null);
      if (lost) return;
      if (code === HOME_CLOSE.lost) lose(homeWord(why ?? 'stale'));
      else if (code === HOME_CLOSE.replaced) lose('lease');
      else if (code === HOME_CLOSE.refused) lose(homeWord(why ?? 'token'));
      else comeBack();
    });
  };

  /** A hello on a new socket. The home's save must be this page's or the one the home held when this page last heard
   *  it, with no service move since, else the character moved on without this page. Answers `{ ok }` or `{ ok: false,
   *  error, fatal }`, or `stale` for a hello a rejoin outlived. */
  async function hello() {
    const at = life;
    const stale = { ok: false, error: 'again', stale: true };
    const unwanted = () => !!lost || at !== life;
    const t = await token(unwanted);
    if (lost) return { ok: false, error: lost, fatal: true };
    if (at !== life) return stale;
    if (!t.ok) {
      if (FATAL.includes(t.error)) { lose(t.error); return { ok: false, error: t.error, fatal: true }; }
      return { ok: false, error: t.error };
    }
    const h = await helloHome({ url, tok: t.tok, WS, later, stop: unwanted, ca });
    if (lost || at !== life) {
      if (h.ok) h.link.close(1000, 'gone');
      return lost ? { ok: false, error: lost, fatal: true } : stale;
    }
    if (!h.ok) {
      if (FATAL.includes(h.error)) { lose(h.error); return { ok: false, error: h.error, fatal: true }; }
      return { ok: false, error: h.error, again: !!h.again };
    }
    const s = stampIn(h.text);
    const ours = !!s && s.mark === mark && s.n <= ckN;
    // a service move past all this page heard is the record's own, though a seizure keeps this page's stamp
    const moved = typeof h.svc === 'number' && h.svc > Math.max(current, giving?.seq ?? current);
    // a save never stamped is the one this page left where the record stands as it last heard, or as its act left it
    if (moved || (!ours && !(sameStamp(s, stamp) && (s != null || h.seq === current || h.seq === giving?.seq)))) {
      h.link.close(1000, 'moved');
      lose('seq');
      return { ok: false, error: 'seq', fatal: true };
    }
    // the home holds this page's save, so the device's copy is this page's again
    if (unclaimed) { unclaimed = false; claimUnsent(storage, id, mark); }
    const behind = !sameStamp(s, stamp);
    current = h.seq;
    stamp = s;
    againMs = HOME_AGAIN_MS;
    attach(h.link);
    // the waits ran on in the home only while a socket held the character: the ready tells them as they stand
    toldWaits(h.w);
    // an act that timed out may have landed while the socket was away: the home says whether it kept it
    askLast();
    // the home lets no hello in while its lease is lent, so this one finds the lease back and the record read again
    if (giving) { const g = giving; giving = null; onFrame({ t: 'back', n: g.n, seq: h.seq }); }
    // a home that holds less than this page last heard (its commit refused, then let go) is sent the newest save
    if (behind && !pending && latest) pending = { text: latest, summary: null, n: ckN, ca: latestCa, key: null, waiters: [] };
    if (pending && !running) running = drain();
    return { ok: true };
  }
  function comeBack() {
    if (away || lost) return;
    const at = life;
    const p = (async () => {
      while (!lost && !link && at === life) {
        await new Promise((r) => { later(() => r(null), againMs * (0.5 + rand())); });
        if (lost || link || at !== life) return;
        againMs = Math.min(HOME_AGAIN_MAX_MS, againMs * 2);
        const r = await hello();
        if (r.ok || r.fatal) return;
      }
    })().finally(() => { if (away === p) away = null; });
    away = p;
  }

  const answer = (/** @type {{ waiters: Array<(r: any) => void> }} */ job, /** @type {any} */ r) => { for (const settle of job.waiters.splice(0)) settle(r); };
  const sendCk = (/** @type {any} */ l, /** @type {{ text: string, summary: any, n: number, ca: number }} */ job) => {
    for (const f of framesOf({ t: 'ck', n: job.n, ca: job.ca, summary: job.summary, ...practiceRoom() }, job.text)) l.send(f);
  };
  /** The room an act names: the one the page stands in, for an act the mentor's level goes with. @param {string} k */
  const roomFor = (k) => (PUPIL_ACTS.includes(k) ? practiceRoom() : {});
  /** Sends each act that waits on a checkpoint up to `n`, once that checkpoint's parts are on their way: its clock
   *  waits for that checkpoint's answer. */
  const sendActs = (/** @type {number} */ n) => {
    for (const out of actsOut) {
      if (out.after > n) continue;
      actsOut.delete(out);
      if (link && lost !== 'left') { link.send(out.frame); out.go(Number.isFinite(n) ? n : null); } else out.drop();
    }
  };
  async function drain() {
    // never done in the caller's turn: its `running = drain()` comes first, and the end below clears it
    await null;
    /** @type {any} */
    let last = { ok: true, seq: current };
    try {
      while (pending && !lost) {
        const job = pending;
        if (!link) {
          markMissed(); keepNow(); revise({ missed: true });
          last = { ok: false, error: 'offline' };
          answer(job, last);
          break;
        }
        pending = null;
        sendCk(link, job);
        sendActs(job.n);
        const r = await waitFor((f) => (f.t === 'ckd' || f.t === 'no') && f.n === job.n, HOME_ANSWER_MS, true);
        if (r?.t === 'ckd') {
          last = { ok: true, seq: current };
          answer(job, last);
          stamp = { mark, n: job.n };
          landedN = Math.max(landedN, job.n);
          landedText = job.text;
          if (job.key != null) { landedKey = job.key; landedAt = now(); }
          savedAt = now();
          if (!stuck) { missed = false; missedSince = null; }
          // a page going keeps the copy its leave wrote: the newer checkpoint went with the bye, unanswered
          if (lost !== 'left') { if (pending) rebaseCopy(); else dropCopy(); }
          continue;
        }
        if (r?.t === 'no' && r.why === 'held') {
          if (!pending) pending = { ...job, waiters: [] };
          last = { ok: false, error: 'held' };
          answer(job, last);
          break;
        }
        // the home lost a part on the way: the checkpoint goes again, once
        if (r?.t === 'no' && r.why === 'parts' && !job.again) {
          pending = pending ? { ...pending, waiters: [...job.waiters, ...pending.waiters] } : { ...job, again: true };
          continue;
        }
        markMissed(); keepNow(); revise({ missed: true });
        // a save the home will never take: this one waits on the device, and the session goes on
        if (r?.t === 'no' && (r.why === 'too-large' || r.why === 'save')) {
          last = { ok: false, error: r.why };
          answer(job, last);
          break;
        }
        if (r?.t === 'no' && r.why !== 'parts' && r.why !== 'leaving') {
          lose(homeWord(r.why));
          last = { ok: false, error: lost };
          answer(job, last);
          break;
        }
        // no answer, its parts lost twice, or a home letting the character go: it waits on the device, and the next
        // checkpoint carries it
        if (!pending) pending = { ...job, waiters: [] };
        last = { ok: false, error: 'offline' };
        answer(job, last);
        break;
      }
    } finally {
      if (pending) answer(pending, lost ? { ok: false, error: lost } : last);
      running = null;
      // the checkpoint an act waited on is not going now: the act goes on what the home holds
      sendActs(Infinity);
    }
    if (!lost) toldAnswered();
    return last;
  }

  /** Whether a checkpoint made since checkpoint `made` landed: the newest one, or with none made the one on its way.
   *  @param {number} made */
  async function landedSince(made) {
    const want = ckN > made || running || pending ? ckN : 0;
    while (want && landedN < want && running && !lost) await running.catch(() => null);
    return want > 0 && landedN >= want && !lost && !!link;
  }

  /** A `did` as the act's answer: `{ ok: true, set }` or `{ ok: false, why }`; a station's fee carries its voucher (`v`),
   *  a craft the pieces it moved (`pc`) and a court's act its record (`cr`). @param {any} f */
  const didAnswer = (f) => (f.ok === true
    ? { ok: true, set: f.set && typeof f.set === 'object' && !Array.isArray(f.set) ? f.set : {}, ...(f.own && typeof f.own === 'object' ? { own: f.own } : {}), ...(typeof f.v === 'string' ? { v: f.v } : {}), ...(f.pc && typeof f.pc === 'object' ? { pc: f.pc } : {}), ...(f.cr && typeof f.cr === 'object' && !Array.isArray(f.cr) ? { cr: f.cr } : {}) }
    : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' });

  /**
   * One ask of an act: the save as it stands first, as a checkpoint, then `do`. `{ r, late }`: the home's answer;
   * `offline` when the frame never went; `timeout`, with `late` its number, when it went and no answer came. The act's
   * own clock starts once nothing is ahead of its frame: a checkpoint whose parts went first is answered first, and a
   * big save on a slow link takes longer than the act. ACT_WAIT_MAX_MS bounds the whole wait. An act whose rule reads
   * the uses (`landed`) goes only once the home holds that save, and is refused `unlanded` when it holds none newer.
   * @param {any} frame @param {boolean} [landed] @returns {Promise<{ r: any, late: number | null }>}
   */
  async function askAct(frame, landed = false) {
    if (lost || !link) return { r: { ok: false, why: 'offline' }, late: null };
    if (holding) return { r: { ok: false, why: 'busy' }, late: null };
    const made = ckN;
    try { pageSave?.(); } catch (e) { console.warn('[realm] the checkpoint before an act failed', e); }
    if (lost || !link) return { r: { ok: false, why: 'offline' }, late: null };
    if (landed && !(await landedSince(made))) return { r: { ok: false, why: lost || !link ? 'offline' : 'unlanded' }, late: null };
    const l = link;
    /** @type {{ f: any, went: boolean }} */
    const { f, went } = await new Promise((resolve) => {
      let sent = false;
      /** @type {number | null} the checkpoint whose parts went just before the frame, until its answer */
      let ahead = null;
      /** @type {(() => void) | null} */
      let own = null;
      const clock = () => { own ??= later(() => w.settle(null), ACT_ANSWER_MS); };
      const w = {
        away: true,
        pred: (/** @type {any} */ g) => {
          if (g.t === 'did' && g.n === frame.n && ownDid(g)) return true;
          if (ahead != null && (g.t === 'ckd' || g.t === 'no') && g.n === ahead) { ahead = null; clock(); }
          return false;
        },
        settle: (/** @type {any} */ g) => {
          if (!waits.delete(w)) return;
          whole(); own?.(); actsOut.delete(out);
          resolve({ f: g, went: sent });
        },
      };
      const whole = later(() => w.settle(null), ACT_WAIT_MAX_MS);
      const out = {
        frame,
        after: pending?.n ?? 0,
        go: (/** @type {number | null} */ n) => { sent = true; ahead = n; if (n == null) clock(); },
        drop: () => w.settle(null),
      };
      waits.add(w);
      // a checkpoint not yet sent: the act goes right after its parts. One sent and not yet answered is ahead of it.
      if (pending && running) actsOut.add(out);
      else { l.send(frame); out.go(running ? ckN : null); }
    });
    if (f) return { r: didAnswer(f), late: null };
    if (!went || lost) return { r: { ok: false, why: 'offline' }, late: null };
    return { r: { ok: false, why: 'timeout' }, late: frame.n };
  }

  /** An act asked until the home keeps or refuses it: a frame that never went, or an answer that can change by the
   *  next ask (ACT_ASK_AGAIN), is asked again after a backoff, ACT_RETRIES times at most. A timeout is never asked
   *  again: the act may have landed, and its late `did` says so. An act the road's cell may seat says the page's place
   *  to the relay before each ask, so the home hears that cell. @param {string} k @param {any} a */
  async function askKept(k, a) {
    for (let i = 0, ms = ACT_RETRY_MS; ; i++, ms *= 2) {
      if (cellSeated(k)) sayWhere();
      const got = await askAct({ t: 'do', n: ++actN, k, a, m: mark, ...roomFor(k) }, ACT_KINDS[k]?.landed === true);
      const again = got.r.why === 'offline' || ACT_ASK_AGAIN.includes(got.r.why);
      if (got.r.ok || !again || lost || i >= ACT_RETRIES) return got;
      await new Promise((res) => { later(() => res(null), ms * (0.75 + rand() / 2)); });
    }
  }

  /** Asks the home whether it kept the act that timed out: it says the act's `did` again, or `unkept`, once the act
   *  is past its judge. */
  const askLast = () => { if (unresolved && link && lost !== 'left') link.send({ t: 'last', m: mark, n: unresolved.n }); };

  /** An act that timed out, until the home says whether it kept it: its late `did` on this socket, or the answer to
   *  `last` (asked now, after each hello and on a backoff), runs `settle`. Settles then, or as the session ends.
   *  @param {number} n @param {(r: any, late: boolean) => unknown} settle @returns {Promise<void>} */
  const keepLate = (n, settle) => new Promise((resolve) => {
    let stopAsking = () => {};
    const e = {
      n,
      end: () => { if (unresolved === e) unresolved = null; stopAsking(); resolve(); },
      run: (/** @type {any} */ f) => {
        if (unresolved !== e) return;
        unresolved = null;
        try { settle(didAnswer(f), true); } catch (err) { console.warn('[realm] a late act\'s answer failed', err); }
        e.end();
      },
    };
    unresolved = e;
    const ask = (/** @type {number} */ ms) => {
      askLast();
      stopAsking = later(() => ask(Math.min(HOME_AGAIN_MAX_MS, ms * 2)), ms * (0.75 + rand() / 2));
    };
    ask(ACT_RETRY_MS);
  });

  /** Whether `p` settles within `ms`. @param {Promise<unknown>} p @param {number} ms @returns {Promise<boolean>} */
  const settlesWithin = (p, ms) => new Promise((resolve) => {
    const stop = later(() => resolve(false), ms);
    const done = () => { stop(); resolve(true); };
    p.then(done, done);
  });

  /** @type {Promise<any> | null} the act under a lent lease, until the home has the lease back: a leave waits for it */
  let acting = null;
  /** The home's lease for one act (lendOnce), watched while it is out. @param {any} run */
  function lend(run) {
    const p = lendOnce(run);
    acting = p;
    const clear = () => { if (acting === p) acting = null; };
    p.then(clear, clear);
    return p;
  }
  /** The home's lease for one act. `run(at)` answers `{ r, seq }`: the act's answer and the sequence it left the
   *  record at. Given back however the act went; the home's `back` sets the session's sequence. */
  async function lendOnce(/** @type {(at: { io: any, id: string, lease: string, seq: number }) => Promise<{ r: any, seq: number }>} */ run) {
    if (!link) return { ok: false, error: 'offline', why: 'offline' };
    const n = ++lendN;
    /** @type {any} */
    let got = null;
    // a home that is lending to another of this page's asks says `busy`: the lend is asked again, never given up
    for (let i = 0; i < LEND_ASKS && link; i++) {
      link.send({ t: 'lend', n });
      // a home woken from its storage mid-lend drops the lend unanswered, so a lend not answered in its own time is off
      got = await waitFor((f) => (f.t === 'lent' || f.t === 'no') && f.n === n, HOME_LEND_MS, true);
      if (got?.t !== 'no' || got.why !== 'busy') break;
      await new Promise((res) => { later(() => res(null), ACT_RETRY_MS * (0.75 + rand() / 2)); });
    }
    if (got?.t !== 'lent' || typeof got.lease !== 'string' || !Number.isSafeInteger(got.seq)) {
      if (!got) dropped.add(n);
      const why = got ? homeWord(got.why) : 'offline';
      return { ok: false, error: why, why };
    }
    fell = got.lease;
    /** @type {{ r: any, seq: number }} */
    let out = { r: { ok: false, error: 'server' }, seq: got.seq };
    try {
      out = await run({ io, id, lease: got.lease, seq: got.seq });
    } finally {
      giving = { n, seq: Number.isSafeInteger(out.seq) ? out.seq : got.seq };
      if (lost !== 'left') link?.send({ t: 'acted', ...giving });
      // a `back` before `acted`, or `no` for it: the lend ran out and the home took the lease back itself
      const took = (/** @type {any} */ f) => (f.t === 'back' && f.n === n) || (f.t === 'no' && f.n === n && f.why === 'lend') || f.t === 'lost';
      const back = lastBack?.n === n ? lastBack : await waitFor(took, HOME_LEND_MS + HOME_ANSWER_MS);
      if (back) giving = null;
      if (back?.t === 'back' && Number.isSafeInteger(back.seq)) current = back.seq;
      // away, the next hello finds the lease back; here, the home never answered and the record's sequence is not known
      else if (!back && link && !dying) { giving = null; lose('unknown'); }
    }
    return out.r;
  }

  const session = {
    id,
    /** This session's checkout is a home's: acts borrow its lease (`borrow`). */
    home: true,
    get seq() { return current; },
    get missedSince() { return missedSince; },
    get savedAt() { return savedAt; },
    get busy() { return !!running || !!pending; },
    /** @type {(() => void) | null} */
    onCheckpointAnswered: null,
    get tradeHeld() { return tradeHeld; },
    get tradeHeldWhy() { return tradeHeldWhy; },
    get lockedKeys() { return lockedKeys; },
    get landedText() { return landedText; },
    /** @type {((prev: string | null, now: string | null, why: { code: string, t: number | null, until?: number } | null) => void) | null} */
    onTradeHeld: null,
    /** @type {((keys: string[]) => void) | null} */
    onPiecesLocked: null,
    /** @type {((keys: string[]) => void) | null} */
    onLockedKeys: null,
    /** @type {((set: Record<string, unknown>) => void) | null} the server's fields, where the home kept its own against a checkpoint */
    onServerFields: null,
    /** @type {((w: unknown) => void) | null} the held waits the home tells with each answer (heldWaits.js) */
    onHeldWaits: null,
    /** @type {((words: Record<string, string>) => void) | null} the home's voucher for each put-in that stands, told
     *  with every checkpoint taken */
    onTakes: null,
    /** @type {((f: { cr?: unknown, set?: unknown }) => void) | null} a sentence the home passed on a trial its page left (courtHeld.js) */
    onSentenced: null,
    /** @type {((f: { w?: unknown, a?: unknown }) => void) | null} the word on what the server laid in the save (homeServedPieces.js) */
    onServed: null,
    /** @type {((f: { at?: unknown, r?: unknown }) => void) | null} the character's own gathering nodes in sight (homeSpawns.js) */
    onSpawns: null,
    /** @type {((ch: { n: number, u?: Record<string, number>, d?: Record<string, number> }) => void) | null} each change
     *  the home tells, once and in order (homeChange.js placeChange) */
    onChange: null,
    /** The last change applied. */
    get ca() { return ca; },
    /**
     * Pieces asked of the home (pieceBook.js): arrivals (`as`), changes of a held piece's power (`us`) and the
     * wear of held pieces (`ws`), with the count of the last save taken, so the home lays wear over a save older
     * than it. Answers `{ ok: true, rs, us, ws, un }`, the home's answer to each and the sold pieces no counter took,
     * or `{ ok: false, why }` as `gain` does.
     * @param {{ as?: any[], us?: any[], of?: any[], ws?: any[] }} asks
     */
    async pack(asks) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'pack', q, n: ckN, ...asks });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'packed' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      if (f.ok === true) return { ok: true, rs: Array.isArray(f.rs) ? f.rs : [], us: Array.isArray(f.us) ? f.us : [], ws: Array.isArray(f.ws) ? f.ws : [], un: Array.isArray(f.un) ? f.un : [] };
      return { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /** Asks the home for the character's own gathering nodes in sight: it answers `spawns`, heard by `onSpawns`. */
    askSpawns() {
      if (!lost && link) link.send({ t: 'spawn' });
    },
    /**
     * The home's voucher for a roll in sight, for a harvest of its node (homeSpawns.js). Answers `{ ok: true, v }`, or
     * `{ ok: false, why }` as `gain` does. @param {{ x: number, y: number, d: number, w: number }} roll
     */
    async vouch(roll) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'vouch', q, x: roll.x, y: roll.y, d: roll.d, w: roll.w });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'vouched' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return typeof f.v === 'string' ? { ok: true, v: f.v } : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /**
     * The home's word on the gathering tool equipped in `slot`, for a harvest (homeSpawns.js). Answers `{ ok: true, v }`,
     * or `{ ok: false, why }` as `gain` does, `none` where that tool gives a harvest nothing. @param {number} slot
     */
    async toolWord(slot) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'tool', q, s: slot });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'tooled' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return typeof f.v === 'string' ? { ok: true, v: f.v } : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /**
     * A loiter's whole hours told to the home (net/realm/heldClock.js heldLoitered), which counts them for a training
     * session's wait. Answers `{ ok: true }`, or `{ ok: false, why }` as `gain` does. @param {number} hours
     */
    async loiter(hours) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'loiter', q, h: hours });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'loitered' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return f.ok === true ? { ok: true } : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /**
     * The sheet's slice told to the home (net/realm/sheetSlice.js): the pieces worn and the effects on the character,
     * with the count of the last save taken, so the home lays it over a save older than it. Answers `{ ok }`, or
     * `{ ok: false, why }`. @param {{ worn: [string, number][], fx: any[] }} slice
     */
    async sheet(slice) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'sheet', q, n: ckN, worn: slice.worn, fx: slice.fx });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'sheeted' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return f.ok === true ? { ok: true } : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /**
     * A quest taken or ended, told to the home (net/realm/questBook.js). Answers the home's frame: `{ ok, n }` with
     * `gold` and `items` for a take, or `{ ok: false, why }`. @param {Record<string, unknown>} word
     */
    async quest(word) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'quest', q, ...word });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'quested' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return f.ok === true ? f : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused', ...(Number.isSafeInteger(f.n) ? { n: f.n } : {}) };
    },
    /**
     * A relay's receipt handed to the home for its spoils (net/realm/spoilBook.js). Answers `{ ok: true, s, ls }`, the
     * receipt's id and the list the game server rolled, or `{ ok: false, why }` as `gain` does.
     * @param {{ p: string, r: string, hd?: number }} word
     */
    async spoil(word) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'spoil', q, ...word });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'spoiled' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return f.ok === true && Array.isArray(f.ls) ? { ok: true, s: f.s, ls: f.ls } : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /**
     * A sworn one sent abroad or called back, for the home to book (server/src/homeErrand.js). Answers `{ ok: true, s,
     * due, pl, v }`, the booking, or `{ ok: false, why }` as `spoil` does.
     * @param {{ a: 'go' | 'call', r: string, pl?: string, v?: string }} word
     */
    async errand(word) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'errand', q, ...word });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'errand' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return f.ok === true ? { ok: true, s: f.s, due: f.due, pl: f.pl, v: f.v } : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /**
     * A floor's leftovers handed to the home for the Lost and Found (server/src/homeLost.js), with the receipt whose
     * roll they are. Answers `{ ok: true, sent, kept }` or `{ ok: false, why }` as `spoil` does.
     * @param {{ p: string, r: string, day: unknown, pieces: any[] }} word
     */
    async leftovers(word) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'lost', q, ...word });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'losted' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return f.ok === true ? { ok: true, sent: f.sent, kept: f.kept } : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /**
     * A portal the character opened, told to the home (net/realm/leapLaw.js): the far end's map pixel, with the
     * count of the last save taken before the stone was spent (`n`, which a second ask hands back), so the home
     * takes the stone out of a save that old. Answers `{ ok, n }`, or `{ ok: false, why, n }`.
     * @param {number[]} to @param {number} [n]
     */
    async portal(to, n = ckN) {
      if (lost || !link) return { ok: false, why: 'offline', n };
      const q = ++gainN;
      link.send({ t: 'portal', q, n, to });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'portaled' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout', n };
      return f.ok === true ? { ok: true, n } : { ok: false, why: typeof f.why === 'string' ? f.why : 'refused', n };
    },
    /**
     * Gains asked of the home (claimBook.js), each claim with its id. Answers `{ ok: true, rs }`, the home's answer a
     * claim, or `{ ok: false, why }`: `offline` when the frame never went, `timeout` when no answer came. The coin
     * comes as a numbered change, and a claim asked again by its id is paid once. `sp` is gold the page paid out.
     * @param {{ i: string, k: string, key?: string, c: number }[]} cs @param {number} [sp]
     */
    async gain(cs, sp = 0) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'gain', q, cs, ...(sp > 0 ? { sp } : {}) });
      const f = await waitFor((/** @type {any} */ g) => g.t === 'gained' && g.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      if (f.ok === true && Array.isArray(f.rs)) return { ok: true, rs: f.rs };
      return { ok: false, why: typeof f.why === 'string' ? f.why : 'refused' };
    },
    /**
     * The stock of the building the page stands in, asked of the home (stockBook.js): the sources `s` and the
     * character's gender. Answers rollAnswer's reading of the home's frame, or `{ ok: false, why }` as `gain` does.
     * @param {any[]} s @param {string} [g]
     */
    async roll(s, g) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'roll', q, s, ...(g ? { g } : {}) });
      const f = await waitFor((/** @type {any} */ r) => r.t === 'rolled' && r.q === q, HOME_ANSWER_MS, true);
      if (!f) return { ok: false, why: lost || !link ? 'offline' : 'timeout' };
      return rollAnswer(f);
    },
    /** A theft for the home to ask judged (net/realm/theftLaw.js): `k` its kind, `ps` its pieces as a list's asks. */
    async steal(/** @type {'shop' | 'house'} */ k, /** @type {any[]} */ ps) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'steal', q, k, ps });
      const f = await waitFor((r) => r.t === 'stole' && r.q === q, HOME_ANSWER_MS, true);
      return readTheftAnswer(f) ?? { ok: false, why: lost || !link ? 'offline' : 'timeout' };
    },
    /** A pocket for the home to roll (net/realm/pocketLaw.js): `m` the page's mark, `lv` a foe's level. */
    async pocket(/** @type {string} */ m, /** @type {number | undefined} */ lv) {
      if (lost || !link) return { ok: false, why: 'offline' };
      const q = ++gainN;
      link.send({ t: 'pocket', q, m, ...(lv !== undefined ? { lv } : {}) });
      const f = await waitFor((r) => r.t === 'pocketed' && r.q === q, HOME_ANSWER_MS, true);
      return readPocketAnswer(f) ?? { ok: false, why: lost || !link ? 'offline' : 'timeout' };
    },
    get lost() { return lost; },
    get waiting() { return !!pending; },
    /** No lease rides this page: the home holds it. This names the session, so a caller that keys by lease still can;
     *  a call that needs the lease itself goes through `borrow`. */
    get lease() { return lost ? null : `home.${mark}`; },
    /** A checkpoint of this save text, answered once the home keeps it, or by a newer one's answer. */
    checkpoint(/** @type {string} */ text, /** @type {any} */ summary = null) {
      if (lost) return Promise.resolve({ ok: false, error: lost });
      if (holding) return Promise.resolve({ ok: false, error: 'held' });
      const key = checkpointKeyOf(text, summary);
      // the save the home holds, nothing waiting: the periodic one goes now and then, a page going's never
      const holds = landedKey != null && !pending && !running && !missed && key === landedKey;
      if (holds && (going || (idleOk && !hidden() && now() - landedAt < REALM_IDLE_CHECKPOINT_MS))) {
        savedAt = now();
        return Promise.resolve({ ok: true, seq: current, idle: true });
      }
      const n = ++ckN;
      const stamped = stampedText(text, mark, n);
      unkept = stamped;
      latest = stamped;
      // the save was taken in this turn, so it holds each change applied up to now and none after
      latestCa = ca;
      if (hidden()) keepNow(); else if (!unkeptTimer) unkeptTimer = later(keepNow, REALM_UNSENT_GRACE_MS);
      return new Promise((settle) => {
        pending = { text: stamped, summary, n, ca, key, waiters: [...(pending?.waiters ?? []), settle] };
        if (!running) running = drain();
      });
    },
    idle(/** @type {() => any} */ fn) { idleOk = true; try { return fn(); } finally { idleOk = false; } },
    /** A transaction over the record, as the realm session's: under the home's lease, with every checkpoint before
     *  it kept first and none sent while it runs. @param {(at: { io: any, id: string, lease: string, seq: number }) => Promise<any>} call */
    async transact(call) {
      if (lost) return { ok: false, error: lost };
      if (holding) return { ok: false, error: 'busy', why: 'busy' };
      holding = true;
      landedKey = null;
      try {
        if (running) await running;
        // an act on its way holds the save the lend hands out: the lend waits for its answer, within an ask's bound
        await settlesWithin(actTail, ACT_WAIT_MAX_MS);
        if (lost) return { ok: false, error: lost };
        if (pending) return { ok: false, error: 'offline', why: 'offline' };
        const r = await lend(async (at) => {
          const a = await call(at);
          return { r: a, seq: a?.ok && Number.isSafeInteger(a.seq) && a.seq > at.seq ? a.seq : at.seq };
        });
        if (r?.unknown) lose('unknown');
        else if (REALM_LOST.includes(r?.error)) lose(r.error);
        return r;
      } finally {
        holding = false;
      }
    },
    /** A call that names the lease and moves nothing on the record (the Roll's): run under the home's lease. */
    async borrow(/** @type {(at: { io: any, id: string, lease: string, seq: number }) => Promise<any>} */ call) {
      if (lost) return { ok: false, error: lost };
      if (holding) return { ok: false, error: 'busy' };
      holding = true;
      try {
        return await lend(async (at) => ({ r: await call(at), seq: at.seq }));
      } finally {
        holding = false;
      }
    },
    /**
     * A realm act (net/realm/actKinds.js) for the server to judge, sent after the save as it stands, as a checkpoint.
     * Answers `settle(answer, false)`: the home's `did` as `{ ok: true, set }` or `{ ok: false, why }`, `timeout`
     * when it went and none came, `offline` when it could not go. One the home did not keep is asked again (askKept);
     * a late `did` runs `settle(answer, true)`. The next act goes once this one is settled and its page's half run, so
     * its checkpoint reads what this one paid. One that timed out holds it until the home says whether it kept it.
     * @param {string} k @param {any} [a] @param {(r: any, late: boolean) => any} [settle] @returns {Promise<any>}
     */
    act(k, a = {}, settle = (r) => r) {
      const args = a ?? {};
      if (lost) return Promise.resolve(settle({ ok: false, why: 'offline' }, false));
      if (JSON.stringify({ t: 'do', n: actN + 1, k, a: args, m: mark, ...roomFor(k) }).length > ACT_FRAME_MAX) return Promise.resolve(settle({ ok: false, why: 'too-large' }, false));
      const ahead = actTail;
      /** @type {Promise<unknown>} */
      let late = Promise.resolve();
      const p = settlesWithin(ahead, ACT_WAIT_MAX_MS)
        .then((clear) => (clear ? askKept(k, args) : { r: { ok: false, why: 'unanswered' }, late: null }))
        .then((got) => {
          if (got.late != null) late = keepLate(got.late, settle);
          return settle(got.r, false);
        });
      // an act refused behind one not yet answered leaves that one ahead of the next
      actTail = Promise.all([ahead, p.then(() => late, () => late)]);
      return p;
    },
    abandon(/** @type {string} */ error = 'unknown') { lose(error); },
    /** The character's fall, under the home's lease: the realm session's `die`. A fall held for a Resurrect keeps the
     *  lease it fell under, for its tombstone as the page goes and for the raise. */
    async die(/** @type {'fell'|'retired'} */ why = 'fell', { keepalive = false, hold = false } = {}) {
      if (lost && lost !== 'dead') return false;
      if (lost === 'dead' && !(rezHeld && !hold)) return true;
      const closing = lost === 'dead';
      if (keepalive) {
        lost = 'dead'; rezHeld = false; pending = null; realmDeviceCopy.drop(storage, id);
        return fell ? realmDie(io, id, fell, why, { keepalive: true }).then((r) => !!r.ok, () => false) : false;
      }
      if (closing) {
        if (holding) return false;
        // the hold's end goes through the home while it holds the character, so it hears the tombstone
        /** @type {any} */
        let r;
        if (link) {
          holding = true;
          try { r = await lend(async (at) => ({ r: await realmDie(io, id, at.lease, why, {}), seq: at.seq })); } finally { holding = false; }
        } else if (fell) r = await realmDie(io, id, fell, why, {});
        if (!r?.ok) return false;
        rezHeld = false;
        return true;
      }
      if (holding) return false;
      holding = true;
      dying = true;
      try {
        if (running) { try { await running; } catch { /* the last checkpoint's answer does not matter now */ } }
        const r = await lend(async (at) => ({ r: await realmDie(io, id, at.lease, why, { hold }), seq: at.seq }));
        if (!r?.ok) return false;
        lost = 'dead';
        rezHeld = hold && why === 'fell';
        pending = null;
        realmDeviceCopy.drop(storage, id);
        return true;
      } finally {
        holding = false;
        dying = false;
      }
    },
    /** A party's Resurrect of the fall at `diedAt`. Through the home while it still holds the character; under the
     *  lease the fall kept once the home let it go, and then the page says hello to the home again. */
    async raise(/** @type {number} */ diedAt) {
      if (lost && lost !== 'dead') return { ok: false, error: lost };
      if (holding) return { ok: false, error: 'busy' };
      /** @type {any} */
      let r;
      if (link) {
        holding = true;
        try { r = await lend(async (at) => ({ r: await realmRaise(io, id, at.lease, diedAt), seq: at.seq })); } finally { holding = false; }
      } else if (fell) r = await realmRaise(io, id, fell, diedAt);
      else return { ok: false, error: 'lease' };
      if (!r?.ok) return { ok: false, error: r?.error ?? 'server' };
      if (lost === 'dead') { lost = null; rezHeld = false; if (!link) comeBack(); }
      return { ok: true, held: r.data?.held === true };
    },
    /** This character's half of one wedding, under the home's lease. */
    async wed(/** @type {string} */ sid, /** @type {string} */ partner, /** @type {string} */ partnerChar, /** @type {{ withdraw?: boolean }} */ opts = {}) {
      if (lost) return { ok: false, error: lost };
      if (holding) return { ok: false, error: 'busy' };
      holding = true;
      try {
        const r = await lend(async (at) => ({ r: await realmWedHalf(io, id, at.lease, sid, partner, partnerChar, opts), seq: at.seq }));
        return r?.ok ? { ok: true, wed: r.data?.wed === true, union: r.data?.union ?? null } : { ok: false, error: r?.error ?? 'server' };
      } finally {
        holding = false;
      }
    },
    saveAsItGoes(/** @type {() => void} */ fn) { pageSave = fn; },
    /** The session's end: an act under way and what waits go first, the device keeps what the home never answered,
     *  and the home is told `bye`, so it commits and gives the lease back. A page that is going waits for nothing:
     *  its page-hide checkpoint goes at once, ahead of the `bye`, unless the home holds that very save already. The
     *  home takes nothing after a `bye` but a new hello. */
    async leave({ keepalive = false } = {}) {
      if (lost) return { ok: false, error: lost };
      if (keepalive) {
        going = true;
        try { pageSave?.(); } catch (e) { console.warn('[realm] the page\'s last checkpoint failed', e); } finally { going = false; }
      }
      if (!keepalive) {
        while (acting) await acting.catch(() => null);
        if (lost) return { ok: false, error: lost };
        if (running) await running;
        if (pending && !lost) { running = drain(); await running; }
      }
      if (lost) return { ok: false, error: lost };
      // with its socket down, a page going cannot send what waits: the copy is all there is
      if (keepalive && pending && !link) { markMissed(); revise({ missed: true }); }
      keepNow(keepalive);
      lost = 'left';
      const l = link;
      if (!l) return { ok: true, data: { released: false } };
      // the home merges what waits before the bye commits; the copy just kept stands in for a send cut off
      if (keepalive && pending) sendCk(l, pending);
      l.send({ t: 'bye' });
      if (keepalive) return { ok: true, data: { released: false } };
      const bye = await waitFor((f) => f.t === 'bye', HOME_ANSWER_MS, true);
      l.close(1000, 'bye');
      return { ok: true, data: { released: !!bye } };
    },
    /** The page came back from the back-forward cache: a hello again, with a fresh token. A home that holds another
     *  page's save since ends the session. A home that cannot take the hello yet (close 1013: its lease still lent,
     *  the vault away) is said hello again after a backoff, as after a drop, and the answer says so (`again`). */
    async rejoin() {
      if (lost !== 'left') return { ok: false, error: lost ?? 'joined' };
      const old = link;
      link = null;
      old?.close(1000, 'again');
      lost = null;
      life++;
      away = null;
      againMs = HOME_AGAIN_MS;
      unclaimed = true;
      const r = await hello();
      if (r.stale) return { ok: false, error: r.error };
      if (r.again) { comeBack(); return { ok: false, error: r.error, again: true }; }
      if (!r.ok) { lose(r.error); return { ok: false, error: lost }; }
      return { ok: true, seq: current };
    },
  };
  attach(first);
  if (firstSave) session.checkpoint(firstSave.text, firstSave.summary);
  return session;
}
