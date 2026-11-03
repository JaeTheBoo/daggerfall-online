// A realm character's home: one Durable Object a realm character, keyed by its id. When the player's socket says
// hello, the home checks the character out of the vault with the player's token. It keeps the save in memory and each
// change in its own storage, and commits through a vault line: gold, items and the level within seconds, the rest
// within minutes, and everything before it lets the character go. The vault judges each commit as it judges a
// checkpoint. Behind CHAR_HOME = "on" and VAULT_KEY: off, the path answers 404.
import { verifyToken, importPublicKeyB64, MAX_TTL_S, SKEW_S } from '../../src/net/identityToken.js';
import {
  VAULT_KEY_HEADER,
  VAULT_CHECKOUT_PATH,
  VAULT_COMMIT_PATH,
  VAULT_RELEASE_PATH,
  VAULT_PEEK_PATH,
  VAULT_FENCED,
  VAULT_TRANSIENT,
  VAULT_GROUP_MAX,
  VAULT_GROUP_BYTES_MAX,
} from '../../src/net/realm/vaultWire.js';
import { REALM_TEXT_MAX_BYTES } from '../../src/net/realm/realmSaveCodec.js';
import { judgeSave } from '../../server-account/src/judge.js';
import {
  charHomeIdOf,
  framesOf,
  partsReader,
  urgentPrintOf,
  lineOf,
  HOME_CLOSE,
  HOME_FLUSH_SOON_MS,
  HOME_FLUSH_LATER_MS,
  HOME_LINGER_MS,
  HOME_LEND_MS,
  HOME_RETRY_MS,
  HOME_RETRY_MAX_MS,
  HOME_PART_CHARS,
  LINE_TICK_MS,
} from '../../src/net/realm/charHome.js';

/** The storage keys: the home's record, and its save in parts under a generation, so a crash mid-write keeps the last. */
const META = 'home:meta';
const partKey = (/** @type {number} */ gen, /** @type {number} */ i) => `home:s${gen}:${i}`;
/** A stored part's characters, inside a stored value's bound. */
const STORE_PART_CHARS = 60_000;
/** The most keys one storage call takes. */
const STORE_KEYS_MAX = 128;
/** The longest frame a socket may send: a save's part and its head. */
const FRAME_MAX = HOME_PART_CHARS + 4096;
/** Try Again Later: the vault was away when the home went to check the character out. */
const CLOSE_TRY_AGAIN = 1013;

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const parsed = (/** @type {string | null} */ text) => {
  try {
    return text ? JSON.parse(text) : null;
  } catch {
    return null;
  }
};

/**
 * What of a save the vault must hear of soon: its value (urgentPrintOf) and what the save's judge finds in it, so a
 * piece no honest page mints is held within seconds. The finding only hastens the commit: the vault judges every commit
 * itself, and a finding holds trade there, never refuses the save.
 * @param {any} save @param {any} summary
 */
export const printOf = (save, summary) => {
  const j = judgeSave(save, summary);
  return `${urgentPrintOf(save)}|${j.count}:${j.findings.map((f) => `${f.code}@${f.list ?? ''}.${f.at ?? ''}`).join(',')}`;
};

/** Whether the homes are on: the switch, and the vault's key to reach it with. @param {any} env */
export const charHomesOn = (env) =>
  env?.CHAR_HOME === 'on' && typeof env?.VAULT_KEY === 'string' && env.VAULT_KEY.length > 0;

/** The Worker's door: a socket for `/char/<realm id>`, handed to that character's home. @param {Request} request @param {any} env */
export function charHomeDoor(request, env) {
  if (!charHomesOn(env) || !env.CHARACTERS) return json({ error: 'no such room' }, 404);
  const id = charHomeIdOf(new URL(request.url).pathname);
  if (!id) return json({ error: 'no such room' }, 404);
  if (String(request.headers.get('Upgrade') ?? '').toLowerCase() !== 'websocket')
    return json({ error: 'websocket only' }, 426);
  return env.CHARACTERS.get(env.CHARACTERS.idFromName(id)).fetch(request);
}

/**
 * A request to the vault: through the ACCOUNTS binding where the Worker has it, else to VAULT_URL. Answers the vault's
 * JSON, or `{ error }`: 'offline' for no answer, 'server' for a 5xx that said nothing.
 * @param {any} env @param {string} path @param {unknown} body
 */
export async function vaultAsk(env, path, body) {
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: String(env.VAULT_KEY ?? '') },
    body: JSON.stringify(body),
  };
  try {
    const svc = env.ACCOUNTS;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://vault${path}`, init))
        : await fetch(`${env.VAULT_URL}${path}`, init);
    const out = await res.json().catch(() => null);
    if (!out || typeof out !== 'object') return { error: 'server' };
    return res.status >= 500 && !out.error ? { error: 'server' } : out;
  } catch {
    return { error: 'offline' };
  }
}

let verifyFor = { raw: '', key: /** @type {any} */ (null) };

export class Character {
  constructor(/** @type {any} */ state, /** @type {any} */ env) {
    this.state = state;
    this.env = env;
    /** @type {any} the checkout held: the vault's lease and sequence, the save, and when to commit and let go */
    this.held = null;
    /** @type {Promise<void> | null} */
    this.loaded = null;
    /** @type {Promise<unknown>} every change of `held` runs here, one at a time */
    this.work = Promise.resolve();
    /** @type {Promise<void> | null} the commit in flight, which the alarm and a lend share */
    this.flight = null;
    this.retryMs = 0;
    /** @type {Map<string, number>} tokens said once, until they would have expired */
    this.spent = new Map();
    /** @type {WeakMap<any, ReturnType<typeof partsReader>>} */
    this.readers = new WeakMap();
  }

  /** @param {() => Promise<unknown>} fn */
  _serial(fn) {
    const run = this.work.then(fn, fn);
    this.work = run.catch(() => {});
    return run;
  }
  _ready() {
    return (this.loaded ??= this._load());
  }
  async _load() {
    const meta = await this.state.storage.get(META);
    if (!meta) return;
    const keys = Array.from({ length: meta.parts ?? 0 }, (_, i) => partKey(meta.gen, i));
    const got = new Map();
    for (let i = 0; i < keys.length; i += STORE_KEYS_MAX)
      for (const [k, v] of await this.state.storage.get(keys.slice(i, i + STORE_KEYS_MAX))) got.set(k, v);
    const parts = keys.map((k) => got.get(k));
    // a save that will not come back whole cannot be committed: the vault's own stands
    const whole = parts.every((p) => typeof p === 'string');
    this.held = { ...meta, save: whole ? parts.join('') || null : null, dirty: whole && meta.dirty };
    // a lend cut off before it answered: the page asks again
    if (this.held.lent?.until == null) this.held.lent = null;
  }

  /** The record in storage, and the save too when `withSave`: its parts written first, the record pointing at them. */
  async _keep(withSave = false) {
    const st = this.state.storage;
    const h = this.held;
    if (!h) return;
    const { save, ...meta } = h;
    if (!withSave) return st.put(META, meta);
    const was = { gen: h.gen ?? 0, parts: h.parts ?? 0 };
    const text = save ?? '';
    const gen = was.gen + 1;
    const parts = Math.ceil(text.length / STORE_PART_CHARS);
    const keys = Array.from({ length: parts }, (_, i) => partKey(gen, i));
    for (let i = 0; i < keys.length; i += STORE_KEYS_MAX)
      await st.put(
        Object.fromEntries(
          keys.slice(i, i + STORE_KEYS_MAX).map((k, j) => [k, text.slice((i + j) * STORE_PART_CHARS, (i + j + 1) * STORE_PART_CHARS)]),
        ),
      );
    h.gen = gen;
    h.parts = parts;
    await st.put(META, { ...meta, gen, parts });
    const old = Array.from({ length: was.parts }, (_, i) => partKey(was.gen, i));
    for (let i = 0; i < old.length; i += STORE_KEYS_MAX) await st.delete(old.slice(i, i + STORE_KEYS_MAX));
  }

  /** The alarm at the next thing to do: a commit due, a lent lease's time out, or the end of the wait for a reconnect. A
   *  character is let go only once its commit has landed and its lease is back. */
  async _arm() {
    const h = this.held;
    const wait = h?.dirty && !h.stuck && h.due != null ? h.due : null;
    const lent = h?.lent?.until ?? null;
    const go = h?.linger == null || h.lent ? null : wait != null ? Math.max(h.linger, wait) : h.linger;
    const next = Math.min(wait ?? Infinity, go ?? Infinity, lent ?? Infinity);
    if (Number.isFinite(next)) await this.state.storage.setAlarm(next);
    else await this.state.storage.deleteAlarm();
  }

  /** A hello's token, verified with the relay's key and said only once. @param {unknown} tok */
  async _claims(tok) {
    const raw = String(this.env.IDENTITY_PUBLIC_KEY ?? '');
    if (!raw || typeof tok !== 'string') return null;
    if (verifyFor.raw !== raw) verifyFor = { raw, key: await importPublicKeyB64(raw, { subtle: crypto.subtle }).catch(() => null) };
    if (!verifyFor.key) return null;
    const now = Date.now();
    for (const [t, until] of this.spent) if (until <= now) this.spent.delete(t);
    if (this.spent.has(tok)) return null;
    const r = await verifyToken(tok, verifyFor.key, { subtle: crypto.subtle, nowS: Math.floor(now / 1000), maxTtlS: MAX_TTL_S });
    if (!r.ok) return null;
    this.spent.set(tok, now + (MAX_TTL_S + SKEW_S) * 1000);
    return r.claims;
  }

  async fetch(/** @type {Request} */ request) {
    const id = charHomeIdOf(new URL(request.url).pathname);
    if (!id) return json({ error: 'no such room' }, 404);
    if (String(request.headers.get('Upgrade') ?? '').toLowerCase() !== 'websocket')
      return json({ error: 'websocket only' }, 426);
    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);
    this.state.acceptWebSocket(server);
    server.serializeAttachment({ id, hello: false });
    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(/** @type {any} */ ws, /** @type {unknown} */ raw) {
    if (typeof raw !== 'string' || raw.length > FRAME_MAX) return this._close(ws, HOME_CLOSE.refused, 'frame');
    const m = parsed(raw);
    if (!m || typeof m !== 'object') return;
    if (m.t === 'lend') return this._lend(ws, m);
    if (m.t === 'acted') return this._acted(ws, m);
    return this._serial(async () => {
      await this._ready();
      if (m.t === 'hello') return this._hello(ws, m);
      if (m.t === 'ck') return this._checkpoint(ws, m);
      if (m.t === 'bye') return this._bye(ws);
    });
  }

  async webSocketClose(/** @type {any} */ ws) {
    return this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || this._sockets().some((o) => o !== ws && o.deserializeAttachment()?.hello)) return;
      h.linger ??= Date.now() + HOME_LINGER_MS;
      await this._keep();
      await this._arm();
    });
  }
  webSocketError(/** @type {any} */ ws) {
    return this.webSocketClose(ws);
  }

  async alarm() {
    await this._ready();
    const h = this.held;
    if (!h) return;
    const now = Date.now();
    if (h.lent?.until != null && h.lent.until <= now) await this._takeBack(h);
    const letGo = h.linger != null && h.linger <= now && !h.lent;
    // letting go commits first: a change waiting for later goes now, unless the vault was away and its retry is due later
    if (letGo && h.dirty && !h.stuck && !this.retryMs) h.due = Math.min(h.due ?? now, now);
    if (h.dirty && !h.stuck && h.due != null && h.due <= now) await this._flush();
    if (letGo && this.held === h && (!h.dirty || h.stuck)) await this._release(h);
    await this._serial(() => this._arm());
  }

  /** @param {any} ws @param {any} m */
  async _hello(ws, m) {
    const at = ws.deserializeAttachment() ?? {};
    const claims = await this._claims(m.tok);
    if (!claims || claims.rc !== 1 || claims.ci !== at.id) return this._close(ws, HOME_CLOSE.refused, 'token');
    if (this.held && this.held.player !== claims.s) return this._close(ws, HOME_CLOSE.refused, 'token');
    // while the lease is lent the act may not have landed, so a new socket waits for the record to come back
    if (this.held?.lent) return this._close(ws, CLOSE_TRY_AGAIN, 'lent');
    if (!this.held) {
      const out = await vaultAsk(this.env, VAULT_CHECKOUT_PATH, { tok: m.tok, id: at.id });
      if (out.error) return this._close(ws, VAULT_TRANSIENT.includes(out.error) ? CLOSE_TRY_AGAIN : HOME_CLOSE.refused, out.error);
      this.held = {
        player: out.player,
        id: out.id,
        lease: out.lease,
        epoch: out.epoch,
        seq: out.seq,
        save: out.save ?? null,
        summary: out.summary ?? null,
        sent: printOf(parsed(out.save ?? null), out.summary ?? null),
        print: null,
        dirty: false,
        due: null,
        linger: null,
        stuck: null,
        unsure: false,
        gen: 0,
        parts: 0,
      };
      await this._keep(true);
    }
    // the newest socket holds the character, as the newest tab holds a lease
    for (const other of this._sockets()) if (other !== ws) this._close(other, HOME_CLOSE.replaced, 'replaced');
    ws.serializeAttachment({ ...at, hello: true });
    this.held.linger = null;
    await this._keep();
    const h = this.held;
    for (const f of framesOf({ t: 'ready', seq: h.seq, summary: h.summary }, h.save ?? '')) ws.send(JSON.stringify(f));
    await this._arm();
  }

  /** A checkpoint from the page: kept, answered, and committed soon or later by what it changed. @param {any} ws @param {any} m */
  async _checkpoint(ws, m) {
    const h = this.held;
    if (!h || !ws.deserializeAttachment()?.hello) return this._tellOne(ws, { t: 'no', why: 'hello' });
    if (!Number.isSafeInteger(m.n)) return this._tellOne(ws, { t: 'no', why: 'frame' });
    // the page holds its checkpoints while an act runs, and the dead write nothing
    if (h.lent || h.dead) return this._tellOne(ws, { t: 'no', why: h.dead ? 'dead' : 'held', n: m.n });
    let reader = this.readers.get(ws);
    if (!reader) this.readers.set(ws, (reader = partsReader(REALM_TEXT_MAX_BYTES)));
    const text = reader.take(m);
    if (text == null) return;
    const save = parsed(text);
    if (!save || typeof save !== 'object' || Array.isArray(save)) return this._tellOne(ws, { t: 'no', why: 'save', n: m.n });
    h.save = text;
    if (m.summary && typeof m.summary === 'object') h.summary = m.summary;
    h.print = printOf(save, h.summary);
    const due = Date.now() + (h.print !== h.sent ? HOME_FLUSH_SOON_MS : HOME_FLUSH_LATER_MS);
    h.due = h.dirty && h.due != null ? Math.min(h.due, due) : due;
    h.dirty = true;
    h.stuck = null;
    await this._keep(true);
    this._tellOne(ws, { t: 'ckd', n: m.n });
    await this._arm();
  }

  /** The player leaves: the home commits and lets the character go now, as the alarm does after a reconnect's wait. */
  async _bye(/** @type {any} */ ws) {
    if (!this.held || !ws.deserializeAttachment()?.hello) return;
    this.held.linger = Date.now();
    await this._keep();
    await this.state.storage.setAlarm(Date.now());
  }

  /** One commit through the character's vault line, or the one already in flight; what it answers is applied in turn. */
  _flush() {
    return (this.flight ??= this._commit().finally(() => {
      this.flight = null;
    }));
  }
  async _commit() {
    const h = this.held;
    if (!h?.dirty || h.save == null) return;
    const entry = { player: h.player, id: h.id, lease: h.lease, epoch: h.epoch, seq: h.seq + 1, save: h.save, summary: h.summary };
    const print = h.print;
    const r = await this._line(entry);
    await this._serial(() => this._landed(h, entry, r, print));
  }

  /**
   * An act asks for the lease: what waits is committed first, then the lease and sequence are lent until the page says
   * `acted`. A commit that will not land leaves the record behind the page's save, so the act is refused, as the
   * page's own session refuses one over an unsent save. The commit runs outside the queue, since its answer goes in it.
   * @param {any} ws @param {any} m
   */
  async _lend(ws, m) {
    const h = await this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || !ws.deserializeAttachment()?.hello) return this._refuse(ws, 'hello');
      if (!Number.isSafeInteger(m.n)) return this._refuse(ws, 'frame');
      if (h.lent) {
        if (h.lent.n === m.n && h.lent.until != null) return void this._lent(ws, h);
        return this._refuse(ws, 'busy', m.n);
      }
      h.lent = { n: m.n, until: null };
      if (h.dirty && !h.stuck) h.due = Date.now();
      return h;
    });
    if (!h) return;
    for (let i = 0; i < 2 && this.held === h && h.dirty && !h.stuck; i++) await this._flush();
    return this._serial(async () => {
      if (this.held !== h || h.lent?.n !== m.n) return;
      if (h.dirty) {
        h.lent = null;
        await this._keep();
        await this._arm();
        return this._refuse(ws, h.stuck ?? 'offline', m.n);
      }
      h.lent.until = Date.now() + HOME_LEND_MS;
      await this._keep();
      this._lent(ws, h);
      await this._arm();
    });
  }
  /** @param {any} ws @param {any} h */
  _lent(ws, h) {
    this._tellOne(ws, { t: 'lent', n: h.lent.n, lease: h.lease, seq: h.seq });
  }
  /** A frame refused, and nothing held for it. @param {any} ws @param {string} why @param {number} [n] @returns {null} */
  _refuse(ws, why, n) {
    this._tellOne(ws, { t: 'no', why, ...(n == null ? {} : { n }) });
    return null;
  }

  /** The act is over: the lease comes back, and the record with it. @param {any} ws @param {any} m */
  async _acted(ws, m) {
    const h = await this._serial(async () => {
      await this._ready();
      const h = this.held;
      if (!h || !ws.deserializeAttachment()?.hello) return this._refuse(ws, 'hello');
      if (h.lent?.until == null || h.lent.n !== m.n) return this._refuse(ws, 'lend', m.n);
      return h;
    });
    if (h) await this._takeBack(h);
  }

  /**
   * The lease taken back: the record read again from the vault (peek) and held, the act's change with it, and the page
   * told `back`. A death held for a Resurrect is held as such. A vault away is asked again shortly.
   * @param {any} h
   */
  async _takeBack(h) {
    const r = await vaultAsk(this.env, VAULT_PEEK_PATH, { player: h.player, id: h.id, lease: h.lease, epoch: h.epoch });
    return this._serial(async () => {
      if (this.held !== h || !h.lent) return;
      if (VAULT_TRANSIENT.includes(r.error)) {
        h.lent.until = Date.now() + HOME_RETRY_MS;
        await this._keep();
        return this._arm();
      }
      if (r.error) return this._lose(r.error === 'stale' ? 'moved' : r.error);
      const n = h.lent.n;
      Object.assign(h, { lent: null, seq: r.seq, dead: r.dead === true, dirty: false, due: null, stuck: null, unsure: false });
      if (!h.dead) {
        h.save = r.save ?? null;
        h.summary = r.summary ?? h.summary;
        h.sent = h.print = printOf(parsed(h.save), h.summary);
      }
      await this._keep(!h.dead);
      this._tell({ t: 'back', n, seq: h.seq, ...(h.dead ? { dead: true } : {}) });
      await this._arm();
    });
  }

  /** @param {any} entry */
  async _line(entry) {
    const ns = this.env.VAULT_LINES;
    try {
      if (!ns) {
        const r = await vaultAsk(this.env, VAULT_COMMIT_PATH, { entries: [entry] });
        return r.results?.[0] ?? r;
      }
      const res = await ns.get(ns.idFromName(`line:${lineOf(entry.id)}`)).fetch('https://line/commit', {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(entry),
      });
      return (await res.json().catch(() => null)) ?? { error: 'server' };
    } catch {
      return { error: 'offline' };
    }
  }

  /** @param {any} h the checkout the commit was sent under @param {any} entry @param {any} r @param {string | null} print the entry's */
  async _landed(h, entry, r, print) {
    if (this.held !== h) return;
    if (r.ok) {
      this.retryMs = 0;
      h.unsure = false;
      h.seq = r.seq;
      h.sent = print ?? printOf(parsed(entry.save), entry.summary);
      if (h.save === entry.save) {
        h.dirty = false;
        h.due = null;
      }
      await this._keep();
      return this._tell({ t: 'saved', seq: h.seq, held: r.tradeHeld ?? null, why: r.tradeHeldWhy ?? null, locked: r.locked ?? [] });
    }
    if (r.error === 'seq' && h.unsure && r.seq === entry.seq) {
      // an earlier commit landed and its answer was lost: the vault is one on, and the newest save goes after it
      h.unsure = false;
      h.seq = r.seq;
      h.due = Date.now();
      return this._keep();
    }
    if (r.error === 'seq' || VAULT_FENCED.includes(r.error)) return this._lose(r.error === 'seq' ? 'moved' : r.error);
    if (VAULT_TRANSIENT.includes(r.error)) {
      if (r.error === 'offline' || r.error === 'server') h.unsure = true;
      this.retryMs = Math.min(HOME_RETRY_MAX_MS, this.retryMs ? this.retryMs * 2 : HOME_RETRY_MS);
      h.due = Date.now() + this.retryMs;
      return this._keep();
    }
    // a refusal no retry clears (the first save's law, a save past the bound): it waits for the page's next checkpoint
    h.stuck = String(r.error ?? 'refused');
    h.due = null;
    await this._keep();
    this._tell({ t: 'no', why: h.stuck });
  }

  /** The lease given back, and the home empty. A vault away is asked again later. @param {any} h */
  async _release(h) {
    const r = await vaultAsk(this.env, VAULT_RELEASE_PATH, { player: h.player, id: h.id, lease: h.lease, epoch: h.epoch });
    return this._serial(async () => {
      if (this.held !== h) return;
      if (VAULT_TRANSIENT.includes(r.error)) {
        this.retryMs = Math.min(HOME_RETRY_MAX_MS, this.retryMs ? this.retryMs * 2 : HOME_RETRY_MS);
        h.linger = Date.now() + this.retryMs;
        return this._keep();
      }
      // a socket that said hello while the lease went back holds nothing now: it joins again
      const back = this._sockets().filter((o) => o.deserializeAttachment()?.hello);
      await this._empty();
      this._tell({ t: 'bye' });
      for (const o of back) this._close(o, h.linger == null ? CLOSE_TRY_AGAIN : 1000, 'left');
    });
  }

  /** The character lost to a newer checkout, a death or a ban: the page is told, and nothing of it is kept. @param {string} why */
  async _lose(why) {
    this._tell({ t: 'lost', why });
    for (const o of this._sockets()) this._close(o, HOME_CLOSE.lost, why);
    await this._empty();
  }

  async _empty() {
    this.held = null;
    this.retryMs = 0;
    await this.state.storage.deleteAll();
    await this.state.storage.deleteAlarm();
  }

  _sockets() {
    return /** @type {any[]} */ (this.state.getWebSockets?.() ?? []);
  }
  /** @param {any} msg */
  _tell(msg) {
    for (const o of this._sockets()) if (o.deserializeAttachment()?.hello) this._tellOne(o, msg);
  }
  /** @param {any} ws @param {any} msg */
  _tellOne(ws, msg) {
    try {
      ws.send(JSON.stringify(msg));
    } catch {
      /* a socket already gone */
    }
  }
  /** @param {any} ws @param {number} code @param {string} why */
  _close(ws, code, why) {
    this._tellOne(ws, { t: 'no', why });
    try {
      ws.close(code, why);
    } catch {
      /* a socket already gone */
    }
  }
}

/**
 * The commits waiting for one request: at most VAULT_GROUP_MAX, at most VAULT_GROUP_BYTES_MAX of saves (one save past
 * it goes alone), and one a character, the rest to the next group.
 * @template {{ entry: { id: string, save: string } }} W @param {W[]} waiting @returns {W[][]}
 */
export function groupsOf(waiting) {
  const enc = new TextEncoder();
  /** @type {W[][]} */
  const groups = [];
  let rest = waiting;
  while (rest.length) {
    /** @type {W[]} */
    const group = [];
    /** @type {W[]} */
    const later = [];
    const ids = new Set();
    let bytes = 0;
    for (const w of rest) {
      const n = enc.encode(w.entry.save).byteLength;
      const fits = group.length < VAULT_GROUP_MAX && (!group.length || bytes + n <= VAULT_GROUP_BYTES_MAX);
      if (fits && !ids.has(w.entry.id)) {
        group.push(w);
        ids.add(w.entry.id);
        bytes += n;
      } else later.push(w);
    }
    groups.push(group);
    rest = later;
  }
  return groups;
}

/**
 * A vault line: the commits of many homes gathered for LINE_TICK_MS and sent to the vault as one request, which lands
 * them in one transaction. Each home's request is answered with its own entry's result.
 */
export class VaultLine {
  constructor(/** @type {any} */ state, /** @type {any} */ env) {
    this.state = state;
    this.env = env;
    /** @type {{ entry: any, resolve: (r: any) => void }[]} */
    this.waiting = [];
    /** @type {any} */
    this.timer = null;
  }

  async fetch(/** @type {Request} */ request) {
    const entry = await request.json().catch(() => null);
    if (!entry || typeof entry !== 'object' || typeof entry.id !== 'string' || typeof entry.save !== 'string')
      return json({ error: 'body' }, 400);
    const answer = await new Promise((resolve) => {
      this.waiting.push({ entry, resolve });
      this.timer ??= setTimeout(() => {
        this.timer = null;
        void this.send();
      }, LINE_TICK_MS);
    });
    return json(answer);
  }

  /** Every commit waiting, sent: one request a group. */
  async send() {
    const groups = groupsOf(this.waiting.splice(0));
    await Promise.all(
      groups.map(async (group) => {
        const r = await vaultAsk(this.env, VAULT_COMMIT_PATH, { entries: group.map((w) => w.entry) });
        const by = new Map((Array.isArray(r.results) ? r.results : []).map((x) => [x?.id, x]));
        for (const w of group) w.resolve(by.get(w.entry.id) ?? { id: w.entry.id, error: r.error ?? 'server' });
      }),
    );
  }
}

export const _resetHomeKey = () => {
  verifyFor = { raw: '', key: null };
};
