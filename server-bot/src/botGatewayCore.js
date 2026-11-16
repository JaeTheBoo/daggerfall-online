// @ts-check
// The Gateway connection's state machine. It owns one outbound WebSocket to Discord and keeps it alive across the
// Durable Object's life: the heartbeat runs on the object's alarm, not a timer, because an alarm is an event that
// keeps the object resident, while a timer is not and an outbound socket alone holds it for fifteen minutes at most.
// When the object is evicted or redeployed, the next alarm wakes a fresh instance that resumes the stored session,
// so Discord replays what was missed.
//
// Everything with a side effect comes in through `deps`, so tests drive it with a fake socket and a fake clock.

import {
  OPCODE,
  BOT_INTENTS,
  closePolicy,
  fatalReason,
  INTENTS_WAIT_MS,
  firstBeatDelay,
  gatewayUrl,
  heartbeatPayload,
  identifyPayload,
  isZombie,
  parseFrame,
  reconnectDelay,
  resumePayload,
} from './botGatewayLaw.js';

/** How long to wait for Discord's HELLO after the socket opens before giving up on that socket. */
export const HELLO_WAIT_MS = 15_000;
/** @typedef {{ send(data: string): void, close(code?: number, reason?: string): void,
 *   addEventListener(type: string, fn: (ev: any) => void): void }} SocketLike */
/** @typedef {{ get(key: string): Promise<any>, put(key: string, value: any): Promise<void>,
 *   delete(key: string): Promise<boolean | void> }} StorageLike */
/** @typedef {{ id: string, resumeUrl: string, seq: number | null }} Session */
/** Beat a little early: an alarm can land late, and a beat after the interval lets Discord close the socket. */
export const BEAT_EARLY = 0.9;
/** How long the URL from GET /gateway/bot is kept before asking again. */
export const GATEWAY_URL_TTL_MS = 24 * 3600_000;
/** Our own close code for a socket we drop to resume: outside 1000/1001, which would end the session. */
export const CLOSE_RESUME = 4900;
/** How long one event's handlers may hold the queue before the next is let through. */
export const DISPATCH_HOLD_MS = 30_000;

/**
 * @typedef {{ state: 'idle' | 'connecting' | 'identifying' | 'resuming' | 'ready' | 'waiting' | 'fatal',
 *   since: number, readyAt: number, latencyMs: number, attempts: number, lastClose: number, lastError: string,
 *   user: { id: string, username: string } | null, events: number, guilds: number, retryAt: number, fatalKey: string }} Status
 * @returns {Status}
 */
export const blankStatus = () => ({
  state: 'idle',
  since: 0,
  readyAt: 0,
  latencyMs: 0,
  attempts: 0,
  lastClose: 0,
  lastError: '',
  user: null,
  events: 0,
  guilds: 0,
  retryAt: 0,
  fatalKey: '',
});

/**
 * What the core is given: the token and intents, the object's storage and alarm, a clock, the way out to Discord,
 * and where events go.
 * @typedef {{ token: string, intents?: number, storage: StorageLike, setAlarm: (at: number) => Promise<void> | void,
 *   now: () => number, rand: () => number, openSocket: (url: string) => Promise<SocketLike>,
 *   gatewayBot: () => Promise<{ url: string, remaining: number, resetAfterMs: number } | null>,
 *   onDispatch: (type: string, data: any) => Promise<void> | void, log?: (line: string) => void }} GatewayDeps
 */
export class GatewayCore {
  /** @param {GatewayDeps} deps */
  constructor(deps) {
    this.deps = deps;
    this.log = deps.log ?? ((line) => console.log(line));
    /** @type {SocketLike | null} */
    this.ws = null;
    /** Which socket the listeners belong to, so a late event from a dropped socket is ignored. */
    this.gen = 0;
    this.helloAt = 0;
    this.openedAt = 0;
    this.intervalMs = 0;
    this.lastBeatAt = 0;
    this.lastAckAt = 0;
    /** @type {Session | null} */
    this.session = null;
    /** @type {Status} */
    this.status = blankStatus();
    this.loaded = false;
    this.settingsKey = '';
    /** @type {Promise<void> | null} */
    this.connecting = null;
    /** @type {number | null} */
    this.pendingSeq = null;
    /** The last event handled, which the stored session names (`onDispatch`). @type {number | null} */
    this.handled = null;
    /** Events are handled one after another, in Discord's order: a handler that reads and then writes is never run
     *  beside another event's. The heartbeat and the socket's own frames do not wait in it. */
    /** @type {Promise<void>} */
    this.queue = Promise.resolve();
  }

  async load() {
    if (this.loaded) return;
    this.session = (await this.deps.storage.get('session')) ?? null;
    this.handled = this.session?.seq ?? null;
    this.status = { ...blankStatus(), ...((await this.deps.storage.get('status')) ?? {}) };
    // a digest of the token and intents, never the token: what a fatal stop is met with (`fatal`)
    const digest = await crypto.subtle.digest(
      'SHA-256',
      new TextEncoder().encode(`${this.deps.token}|${this.deps.intents ?? ''}`),
    );
    this.settingsKey = [...new Uint8Array(digest).subarray(0, 8)].map((b) => b.toString(16).padStart(2, '0')).join('');
    this.loaded = true;
  }

  async saveStatus() {
    await this.deps.storage.put('status', this.status);
  }

  /** @param {Status['state']} state */
  async setState(state) {
    this.status.state = state;
    this.status.since = this.deps.now();
    await this.saveStatus();
  }

  /** The socket is open and Discord has said hello. */
  get live() {
    return this.ws !== null && this.helloAt > 0;
  }

  /**
   * Make sure a connection exists or is on its way. Safe to call as often as the clock likes.
   * @param {{ force?: boolean }} [o] `force` clears a fatal stop, after the owner fixed its cause.
   */
  async ensure(opts = {}) {
    await this.load();
    if (this.status.state === 'fatal' && !opts.force) {
      // a stop met with other settings (a token put or rotated since, intents fixed by a deploy) is tried again; one
      // the owner pressed, which keeps no key, holds
      if (!this.status.fatalKey || this.status.fatalKey === this.settingsKey) return this.status;
      this.status.attempts = 0;
    }
    if (opts.force && this.status.state === 'fatal') this.status.attempts = 0;
    if (this.ws) return this.status;
    // A back-off already planned stands: the clock's check must not turn an outage into a reconnect a minute.
    if (!opts.force && this.status.state === 'waiting' && this.status.retryAt > this.deps.now()) {
      await this.deps.setAlarm(this.status.retryAt);
      return this.status;
    }
    await this.connect();
    return this.status;
  }

  /** Drop the socket and connect again, resuming the session: the owner's restart. */
  async restart() {
    await this.load();
    if (this.ws) await this.drop(CLOSE_RESUME, 'resume');
    else await this.ensure({ force: true });
    return this.status;
  }

  // Events reach a Durable Object while an await is pending, so the clock's check and an alarm can both arrive here
  // before the first socket exists. They share one attempt.
  connect() {
    this.connecting ??= this.openOnce().finally(() => {
      this.connecting = null;
    });
    return this.connecting;
  }

  async openOnce() {
    const { deps } = this;
    if (!deps.token) return this.fatal('The bot token is not set.');
    let base = this.session?.resumeUrl ?? '';
    if (!base) {
      const info = await this.gatewayInfo();
      if (!info) return this.retryLater('Discord did not say where the Gateway is.');
      if (info.remaining <= 0) return this.retryAt(deps.now() + info.resetAfterMs, 'Out of identifies for today.');
      base = info.url;
    }
    const gen = ++this.gen;
    await this.setState('connecting');
    let ws;
    try {
      ws = await deps.openSocket(gatewayUrl(base));
    } catch (e) {
      return this.retryLater(`The Gateway did not open: ${/** @type {any} */ (e)?.message ?? 'error'}`);
    }
    if (gen !== this.gen) return;
    this.ws = ws;
    this.openedAt = deps.now();
    this.helloAt = 0;
    this.lastBeatAt = 0;
    this.lastAckAt = 0;
    ws.addEventListener('message', (event) => {
      if (gen === this.gen)
        this.onFrame(event.data).catch((e) => this.log(`[gateway] frame failed: ${e?.message ?? e}`));
    });
    ws.addEventListener('close', (event) => {
      if (gen === this.gen) this.onClose(Number(event.code) || 1006).catch(() => {});
    });
    ws.addEventListener('error', () => {
      if (gen === this.gen) this.onClose(1006).catch(() => {});
    });
    await deps.setAlarm(deps.now() + HELLO_WAIT_MS);
  }

  async gatewayInfo() {
    const cached = await this.deps.storage.get('gatewayUrl');
    const info = await this.deps.gatewayBot();
    if (info) {
      await this.deps.storage.put('gatewayUrl', { url: info.url, at: this.deps.now() });
      return info;
    }
    // Discord's own advice is to cache this URL; an old one still works when the API is briefly away.
    if (cached && this.deps.now() - cached.at < GATEWAY_URL_TTL_MS)
      return { url: cached.url, remaining: 1, resetAfterMs: 0 };
    return null;
  }

  /** @param {unknown} raw */
  async onFrame(raw) {
    const frame = parseFrame(raw);
    if (!frame) return;
    const { deps } = this;
    if (frame.s !== null && this.session) this.session.seq = frame.s;
    else if (frame.s !== null) this.pendingSeq = frame.s;
    switch (frame.op) {
      case OPCODE.HELLO: {
        this.intervalMs = Number(frame.d?.heartbeat_interval) || 41_250;
        this.helloAt = deps.now();
        await deps.setAlarm(deps.now() + firstBeatDelay(this.intervalMs * BEAT_EARLY, deps.rand()));
        // a session identified with other intents (a deploy changed them) would never carry the new ones: begin afresh
        const intents = deps.intents ?? BOT_INTENTS;
        if (this.session?.id && this.session.intents !== intents) this.session = null;
        if (this.session?.id) {
          await this.setState('resuming');
          this.sendJson(resumePayload(deps.token, this.session.id, this.session.seq));
        } else {
          await this.setState('identifying');
          this.sendJson(identifyPayload(deps.token, intents));
        }
        return;
      }
      case OPCODE.HEARTBEAT:
        this.beat();
        return;
      case OPCODE.HEARTBEAT_ACK:
        this.lastAckAt = deps.now();
        this.status.latencyMs = this.lastBeatAt ? this.lastAckAt - this.lastBeatAt : 0;
        return;
      case OPCODE.RECONNECT:
        await this.drop(CLOSE_RESUME, 'resume');
        return;
      case OPCODE.INVALID_SESSION:
        // Discord asks for a pause of one to five seconds before the next try.
        if (frame.d !== true) await this.clearSession();
        await this.drop(CLOSE_RESUME, 'wait', 1_000 + Math.floor(deps.rand() * 4_000));
        return;
      case OPCODE.DISPATCH: {
        const run = () => this.onDispatch(/** @type {string} */ (frame.t), frame.d, frame.s);
        this.queue = this.queue.then(() => this.held(run(), String(frame.t)));
        await this.queue;
        return;
      }
      default:
    }
  }

  /** @param {string} type @param {any} data @param {number | null} seq */
  async onDispatch(type, data, seq) {
    const { deps } = this;
    if (type === 'READY') {
      this.handled = null;
      this.session = {
        id: String(data?.session_id ?? ''),
        resumeUrl: String(data?.resume_gateway_url ?? ''),
        seq,
        intents: deps.intents ?? BOT_INTENTS,
      };
      this.status.user = data?.user ? { id: String(data.user.id), username: String(data.user.username) } : null;
      this.status.guilds = Array.isArray(data?.guilds) ? data.guilds.length : 0;
      this.status.readyAt = deps.now();
      this.status.attempts = 0;
      this.status.lastError = '';
      await this.setState('ready');
    } else if (type === 'RESUMED') {
      this.status.attempts = 0;
      this.status.lastError = '';
      await this.setState('ready');
    }
    if (this.session) {
      // only ever forward: a later frame may have moved it while this one waited
      if (seq !== null && (this.session.seq === null || seq > this.session.seq)) this.session.seq = seq;
    }
    this.status.events++;
    try {
      await deps.onDispatch(type, data);
    } catch (e) {
      this.log(`[gateway] ${type} handler failed: ${/** @type {any} */ (e)?.message ?? e}`);
    }
    // Kept only once handled: the sequence a resume after a lost object asks from is the last event handled, so
    // Discord sends again what was received but not yet handled. The heartbeat still names the last one received.
    if (this.session) {
      if (seq !== null && (this.handled === null || seq > this.handled)) this.handled = seq;
      await deps.storage.put('session', { ...this.session, seq: this.handled });
    }
  }

  /**
   * One event's work, given at most DISPATCH_HOLD_MS before the queue moves on: a handler waiting on something that
   * never answers is logged and left to finish alone, and the events after it are not held.
   * @param {Promise<void>} work @param {string} type
   */
  held(work, type) {
    /** @type {any} */
    let timer = null;
    const late = new Promise((resolve) => {
      timer = setTimeout(() => {
        this.log(`[gateway] ${type} took over ${DISPATCH_HOLD_MS} ms; the next events go on`);
        resolve(undefined);
      }, DISPATCH_HOLD_MS);
    });
    const done = work.catch((e) => this.log(`[gateway] ${type} failed: ${e?.message ?? e}`));
    return Promise.race([done, late]).finally(() => clearTimeout(timer));
  }

  /** The object's alarm: the heartbeat, the hello deadline, and the reconnect after a drop or an eviction. */
  async alarm() {
    await this.load();
    const { deps } = this;
    if (this.status.state === 'fatal') return;
    if (!this.ws) {
      await this.connect();
      return;
    }
    if (!this.helloAt) {
      if (deps.now() - this.openedAt >= HELLO_WAIT_MS) await this.drop(CLOSE_RESUME, 'resume');
      else await deps.setAlarm(this.openedAt + HELLO_WAIT_MS);
      return;
    }
    if (isZombie({ lastBeatAt: this.lastBeatAt, lastAckAt: this.lastAckAt })) {
      this.status.lastError = 'Discord stopped answering heartbeats.';
      await this.drop(CLOSE_RESUME, 'resume');
      return;
    }
    this.beat();
    await this.saveStatus();
    await deps.setAlarm(deps.now() + Math.floor(this.intervalMs * BEAT_EARLY));
  }

  beat() {
    this.lastBeatAt = this.deps.now();
    this.sendJson(heartbeatPayload(this.session?.seq ?? this.pendingSeq ?? null));
  }

  /** @param {any} payload */
  sendJson(payload) {
    try {
      this.ws?.send(JSON.stringify(payload));
    } catch (e) {
      this.log(`[gateway] send failed: ${/** @type {any} */ (e)?.message ?? e}`);
    }
  }

  /** @param {number} code */
  async onClose(code) {
    this.ws = null;
    this.gen++;
    this.helloAt = 0;
    this.status.lastClose = code;
    const policy = closePolicy(code);
    if (policy === 'fatal') {
      await this.clearSession();
      await this.fatal(fatalReason(code));
      this.log(`[gateway] stopped: ${this.status.lastError}`);
      return;
    }
    if (policy === 'later') {
      await this.clearSession();
      await this.retryAt(this.deps.now() + INTENTS_WAIT_MS, fatalReason(code));
      return;
    }
    if (policy === 'identify') await this.clearSession();
    await this.retryLater(`The Gateway closed (${code}).`);
  }

  /**
   * Close our own socket and plan the next connection.
   * @param {number} code @param {'resume' | 'wait'} how @param {number} [waitMs]
   */
  async drop(code, how, waitMs = 0) {
    const ws = this.ws;
    this.ws = null;
    this.gen++;
    this.helloAt = 0;
    try {
      ws?.close(code, 'reconnect');
    } catch {
      // A socket that is already gone has nothing to close.
    }
    if (how === 'wait') await this.retryAt(this.deps.now() + waitMs, '');
    else await this.retryAt(this.deps.now() + 250, '');
  }

  /** @param {string} why */
  async retryLater(why) {
    const delay = reconnectDelay(this.status.attempts, this.deps.rand());
    this.status.attempts++;
    await this.retryAt(this.deps.now() + delay, why);
  }

  /** @param {number} at @param {string} why */
  async retryAt(at, why) {
    if (why) this.status.lastError = why;
    this.status.retryAt = at;
    await this.setState('waiting');
    await this.deps.setAlarm(at);
  }

  /** Stop until the settings change or the owner presses Start. @param {string} why */
  async fatal(why) {
    this.status.lastError = why;
    this.status.fatalKey = this.settingsKey;
    await this.setState('fatal');
  }

  async clearSession() {
    this.session = null;
    this.handled = null;
    this.pendingSeq = null;
    await this.deps.storage.delete('session');
  }

  /** Close for good until `ensure({ force: true })`: the owner's off switch. */
  async stop() {
    await this.load();
    const ws = this.ws;
    this.ws = null;
    this.gen++;
    try {
      ws?.close(1000, 'stopped');
    } catch {
      // Already closed.
    }
    await this.clearSession();
    this.status.lastError = 'Stopped from the panel.';
    this.status.fatalKey = '';
    await this.setState('fatal');
  }
}
