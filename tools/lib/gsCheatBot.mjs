// One bot on the game server, as a client the kit can make honest or not. Its body is the client's PlayerMotor on the
// walls the server builds from the same files, its batches shaped as the client's shadow host shapes them
// (src/scenes/gsShadowHost.js), and it obeys a fix as that host does. Its health follows the server's count as the
// client's vitals host reports it (src/scenes/gsVitalsHost.js): each blow the server rolled, scaled by the bot's own
// copy of the room's foes, as the client's copy scales it. Each frame kind a client sends has its own sender here, so a
// scenario can send it honestly, too soon, from too far or forged. Everything the server sends back is kept for the judge.
import { PlayerMotor } from '../../src/player/motor.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { encodeFrame, readFix, readGsVitDown, GS_VIT_REPORT_MS } from '../../src/net/gsWire.js';
import { foeDamageScaled } from '../../src/combat/formulas.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { BUILD_TAG } from '../../src/buildTag.js';

/** No key down: a body that stands. */
export const STILL = Object.freeze({
  forward: 0,
  strafe: 0,
  run: false,
  autoRun: false,
  back: false,
  sneak: false,
  jump: false,
  up: false,
  down: false,
  crouch: false,
});
/** How often the bot sends its batch, as the client's shadow host does (SEND_MS). */
export const BATCH_MS = 50;
/** How long a join waits for the welcome. */
export const WELCOME_WAIT_MS = 20_000;
/** How long the bot waits for the server's answer to what it sent before it goes on without it. */
export const ANSWER_WAIT_MS = 3000;
/** The height of a body's chest and eye over its feet, as the server's reach and sight lines take them. */
const CHEST_M = 1;
const EYE_M = 1.6;

const sleep = (ms) => new Promise((r) => setTimeout(r, Math.max(0, ms)));
const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const ground = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);

/** Whether no wall stands on the line from `p` to `q`, on `collider` (the server's own test). */
export function clearLine(collider, p, q) {
  const d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
  const len = Math.hypot(d[0], d[1], d[2]);
  if (len < 1e-6) return true;
  return !(collider.raycast(p, [d[0] / len, d[1] / len, d[2] / len], len) < len);
}

/** Whether a body placed at `at` stands there: the motor run a second from it keeps it on that floor. */
export function stands(collider, at) {
  const m = new PlayerMotor(collider);
  m.spawn(at[0], at[1], at[2]);
  for (let k = 0; k < 60; k++) m.update(1 / 60, STILL, 0, 0);
  return Math.abs(m.pos[1] - at[1]) < 0.5 && Math.hypot(m.pos[0] - at[0], m.pos[2] - at[2]) < 0.5;
}

/**
 * A floor spot `from` `min`..`max` metres of `target` on the ground, its chest in clear sight of the target's chest
 * when `sight` is true and hidden from it when false, where a body stands. Null when no such spot is found.
 */
export function spotNear(collider, target, { min = 1.3, max = 2, sight = true, rise = 1.2 } = {}) {
  for (let r = min; r <= max + 1e-6; r += 0.35) {
    for (let k = 0; k < 16; k++) {
      const a = (k / 16) * Math.PI * 2;
      const probe = [target[0] + Math.cos(a) * r, target[1] + rise, target[2] + Math.sin(a) * r];
      if (!clearLine(collider, [target[0], target[1] + rise, target[2]], probe) && sight) continue;
      const at = floorLanding(collider, probe, 4);
      if (!at || Math.abs(at[1] - target[1]) > 1.5) continue;
      const seen = clearLine(collider, [at[0], at[1] + CHEST_M, at[2]], [target[0], target[1] + CHEST_M, target[2]]);
      if (seen === sight && stands(collider, at)) return at;
    }
  }
  return null;
}

/** A direction from `at` along the floor with `metres` clear of walls at the chest, as [dx, dz], or null. */
export function openWay(collider, at, metres) {
  for (let k = 0; k < 16; k++) {
    const a = (k / 16) * Math.PI * 2;
    const to = [at[0] + Math.cos(a) * metres, at[1] + CHEST_M, at[2] + Math.sin(a) * metres];
    if (clearLine(collider, [at[0], at[1] + CHEST_M, at[2]], to)) return [Math.cos(a), Math.sin(a)];
  }
  return null;
}

/** The way from `at` at the chest to its farthest wall within `metres`, as `{ dir: [dx, dz], hit }`. */
export function farWay(collider, at, metres) {
  let best = { dir: [0, 1], hit: 0 };
  for (let k = 0; k < 16; k++) {
    const a = (k / 16) * Math.PI * 2;
    const hit = Math.min(
      metres,
      collider.raycast([at[0], at[1] + CHEST_M, at[2]], [Math.cos(a), 0, Math.sin(a)], metres),
    );
    if (hit > best.hit) best = { dir: [Math.cos(a), Math.sin(a)], hit };
  }
  return best;
}

/** The nearest wall from `at` at the chest within `metres`, as `{ dir, hit }`, or null. */
export function nearWall(collider, at, metres) {
  let best = null;
  for (let k = 0; k < 16; k++) {
    const a = (k / 16) * Math.PI * 2;
    const dir = [Math.cos(a), 0, Math.sin(a)];
    const hit = collider.raycast([at[0], at[1] + CHEST_M, at[2]], dir, metres);
    if (hit < metres && (!best || hit < best.hit)) best = { dir, hit };
  }
  return best;
}

/** A copy of the room's foes as a client stands its own, for the scale of a foe's blow (combat/formulas.js foeDamageScaled). */
export async function foeCopy(level, playerLevel) {
  const copy = new RoomFoes({ level, log: () => {} });
  await copy.stand(playerLevel);
  return copy;
}

export class GsBot {
  /**
   * @param {{ name: string, url: string, token: () => Promise<string|null>|string|null, room: string, level: any,
   *   sheet: { maxHealth: number, maxMagicka: number, maxFatigue: number }, stats: object, copy?: any,
   *   WebSocketImpl?: any, rid?: string, pass?: ((rid: string) => Promise<string|null>)|null }} o
   *   `pass` seals the relay's pass for the bot's id where the harness holds the relay's key (src/net/gsPass.js).
   *   `hand` is told each placement of the bot's (`placeAt`), where the harness holds the server: a test's hand.
   */
  constructor({
    name,
    url,
    token,
    room,
    level,
    sheet,
    stats,
    copy = null,
    WebSocketImpl = globalThis.WebSocket,
    rid = null,
    pass = null,
    hand = null,
  }) {
    this.name = name;
    this.url = url.endsWith('/play') ? url : `${url.replace(/\/$/, '')}/play`;
    this.token = token;
    this.passOf = pass;
    /** @type {((rid: string, pos: number[]) => void) | null} */
    this.hand = hand;
    /** The hello this bot said, kept so a scenario can say it again. */
    this.said = null;
    this.room = room;
    this.level = level;
    this.stats = stats;
    this.copy = copy;
    this.WS = WebSocketImpl;
    this.rid = rid ?? `gsbot${Math.random().toString(36).slice(2, 10)}`;
    this.motor = new PlayerMotor(level.collider, stats);
    const s = level.dungeon?.startMarker;
    this.start = s ? [s.x, s.y, s.z] : [0, 0, 0];
    this.motor.spawn(...this.start);
    this.yaw = 0;
    this.frames = [];
    this.anchor = true;
    this.fixN = 0;
    this.obeys = true;
    /** @type {{ step: number[], left: number } | null} batches still to drift, and by how much */
    this.drift = null;
    this.open = false;
    this.ws = null;
    this.timer = null;
    this.vitTimer = null;
    this.lastMs = 0;
    this.max = { h: sheet.maxHealth, m: sheet.maxMagicka, f: sheet.maxFatigue };
    this.vit = {
      n: 0,
      w: 0,
      h: sheet.maxHealth,
      m: sheet.maxMagicka,
      f: sheet.maxFatigue,
      sentAt: -Infinity,
      last: '',
    };
    /** What a scenario makes the next reports say instead of the truth, and what they add. */
    this.lie = null;
    this.claims = [];
    this.drunk = [];
    this.castN = 0;
    this.shotN = 0;
    this.claimN = 0;
    this.foes = new Map();
    /** The round trips the bot asked, and the waits for an answer still open (answered). */
    this.rtN = 0;
    this.waits = new Set();
    this.words = new Map();
    this.seen = {
      frames: {},
      flags: [],
      fixes: [],
      harms: 0,
      struck: 0,
      cuts: [],
      deaths: 0,
      verdicts: [],
      uids: 0,
      welcome: null,
      close: null,
      sent: {},
      ids: [],
    };
  }

  /** Opens the socket and says hello; resolves with the welcome, or rejects with the close that came first. */
  join(hello = {}) {
    return new Promise((resolve, reject) => {
      Promise.all([this.token(), this.passOf?.(this.rid) ?? null]).then(([tok, pass]) => {
        if (!tok) return reject(new Error('no token'));
        const ws = new this.WS(this.url);
        this.ws = ws;
        const wait = setTimeout(() => reject(new Error('no welcome')), WELCOME_WAIT_MS);
        ws.onopen = () => {
          const stats = {
            speed: this.stats.speed,
            running: this.stats.running,
            swimming: this.stats.swimming,
            jump: 1,
          };
          this.said = {
            t: 'hello',
            tok,
            room: this.room,
            id: this.rid,
            stats,
            vt: 1,
            bt: BUILD_TAG,
            ...(pass ? { pass } : {}),
            ...hello,
          };
          ws.send(JSON.stringify(this.said));
        };
        ws.onmessage = (e) => {
          const frame = JSON.parse(String(e.data));
          this._heard(frame);
          if (frame.t === 'welcome') {
            clearTimeout(wait);
            this.open = true;
            this._run();
            resolve(frame);
          }
        };
        ws.onclose = (e) => {
          clearTimeout(wait);
          this.open = false;
          this._stop();
          this.seen.close ??= { code: e?.code ?? 0, reason: String(e?.reason ?? '') };
          reject(new Error(`closed ${e?.code ?? '?'} ${e?.reason ?? ''}`));
        };
        ws.onerror = () => {};
      }, reject);
    });
  }

  /**
   * Says the same hello again on a socket of its own, with `extra` over it, and leaves the bot's own socket as it is.
   * Answers `{ welcome }`, `{ close: { code, reason } }` when the server closed it first, or `{ none: true }`.
   */
  helloAgain(extra = {}) {
    return new Promise((resolve) => {
      const ws = new this.WS(this.url);
      let wait = null;
      const done = (answer) => {
        if (!wait) return;
        clearTimeout(wait);
        wait = null;
        if (ws.readyState <= 1) ws.close(1000, 'leaving');
        resolve(answer);
      };
      wait = setTimeout(() => done({ none: true }), WELCOME_WAIT_MS);
      ws.onopen = () => ws.send(JSON.stringify({ ...this.said, ...extra }));
      ws.onmessage = (e) => {
        if (JSON.parse(String(e.data)).t === 'welcome') done({ welcome: true });
      };
      ws.onclose = (e) => done({ close: { code: e?.code ?? 0, reason: String(e?.reason ?? '') } });
      ws.onerror = () => {};
    });
  }

  _heard(frame) {
    const seen = this.seen;
    seen.frames[frame.t] = (seen.frames[frame.t] ?? 0) + 1;
    if (frame.t === 'welcome') seen.welcome = frame;
    else if (frame.t === 'id') seen.ids.push({ id: frame.id ?? null, ok: frame.ok });
    else if (frame.t === 'flag') seen.flags.push(frame.why);
    else if (frame.t === 'fix') this._fix(frame);
    else if (frame.t === 'foes') this._foes(frame.data);
    else if (frame.t === 'rt') this._rt(frame.n);
    else if (frame.t === 'loot') this._loot(frame);
    else if (frame.t === 'harm') this._harm(frame);
    else if (frame.t === 'vit') this._down(frame);
  }

  /** Round trip `n` came back: a wait on it takes the next foes frame as its answer. */
  _rt(n) {
    for (const w of this.waits) if (w.rt === n) w.back = true;
  }

  _fix(frame) {
    const fix = readFix(frame);
    if (!fix) return;
    this.seen.fixes.push(fix.why);
    if (!this.obeys) return;
    // As the client's host obeys: the body stands where the server believed it, and the next batch says so.
    this.motor.spawn(fix.p[0], fix.p[1], fix.p[2]);
    this.fixN = fix.n;
    this.frames = [];
    this.anchor = false;
    this.drift = null;
  }

  _foes(data) {
    for (const r of data?.f ?? []) this.foes.set(r.i, { ...this.foes.get(r.i), ...r });
    for (const w of [...this.waits]) if (w.back) w.done(Number.isInteger(data?.tm) ? data.tm : null);
  }

  /**
   * The server's answer to all the bot sent: a round trip asked now comes back, then the next foes frame. A room on
   * the socket's own thread, as in a local run, reads each frame before the round trip asked after it, and steps
   * before that foes frame. Answers the frame's clock (`tm`, the server's ms at that step), or null past `ms`.
   */
  answered(ms = ANSWER_WAIT_MS) {
    this.rtN = (this.rtN % 0xffff) + 1;
    const wait = this._foesAfter(this.rtN, ms);
    this.send(`{"t":"rt","n":${this.rtN}}`);
    return wait;
  }

  /** The next foes frame's clock (`tm`), or null past `ms`. */
  nextFoes(ms = ANSWER_WAIT_MS) {
    return this._foesAfter(null, ms);
  }

  /** A foes frame heard once round trip `rt` came back, or at once for none: its `tm`, or null past `ms`. */
  _foesAfter(rt, ms) {
    return new Promise((resolve) => {
      const w = {
        rt,
        back: rt == null,
        done: (tm) => {
          clearTimeout(timer);
          this.waits.delete(w);
          resolve(tm);
        },
      };
      const timer = setTimeout(() => w.done(null), ms);
      this.waits.add(w);
    });
  }

  _loot(frame) {
    for (const w of frame.l ?? []) {
      if (typeof w?.k !== 'string') continue;
      this.words.set(w.k, { ...this.words.get(w.k), ...w });
      for (const y of w.y ?? []) if (Array.isArray(y) && String(y[0]).startsWith(this.rid)) this.seen.verdicts.push(y);
    }
    this.seen.uids += (frame.u ?? []).length;
  }

  /** A foe's blow at this body: the count's word moves, and the health falls by what the server took. */
  _harm(frame) {
    this.seen.harms++;
    if (!Number.isSafeInteger(frame.w)) return;
    const foe = frame.xs ? null : this.copy?.foes?.[frame.i];
    const scaled = foeDamageScaled(foe?.entity, frame.dmg);
    const took = this.vit.h >= this.max.h && scaled >= this.vit.h ? Math.max(0, this.vit.h - 1) : scaled;
    if (frame.dmg > 0) this.seen.struck++;
    this.vit.h = Math.max(0, this.vit.h - took);
    this.vit.w = Math.max(this.vit.w, frame.w);
    this.onHarm?.(frame, took);
  }

  /** The server's cut or its death, landed as the client lands it. */
  _down(frame) {
    const down = readGsVitDown(frame);
    if (!down) return;
    this.vit.w = Math.max(this.vit.w, down.w);
    if (down.d) {
      this.seen.deaths++;
      this.vit.h = 0;
    } else {
      this.seen.cuts.push(down.c);
      this.vit.h = Math.max(1, this.vit.h - down.c);
    }
  }

  _run() {
    this.lastMs = performance.now();
    this.timer = setInterval(() => this._tick(), BATCH_MS);
    this.vitTimer = setInterval(() => this.report(), GS_VIT_REPORT_MS);
    this.report();
  }

  _stop() {
    clearInterval(this.timer);
    clearInterval(this.vitTimer);
    this.timer = this.vitTimer = null;
  }

  /** One batch: the frames the body stood since the last, sent as the client's host sends them. */
  _tick() {
    if (!this.open) return;
    const now = performance.now();
    const dt = Math.min(0.25, Math.max(0, (now - this.lastMs) / 1000));
    this.lastMs = now;
    if (dt > 0) {
      this.motor.update(dt, STILL, this.yaw, 0);
      this.frames.push(encodeFrame(dt, STILL, this.yaw, 0));
    }
    // A body said to stand where its own motor did not take it: the server's replay leaves it behind.
    // Counted in batches, not time, so a busy event loop cannot shrink the cheat below the server's bound.
    if (this.drift && this.drift.left > 0) {
      this.motor.pos[0] += this.drift.step[0];
      this.motor.pos[2] += this.drift.step[1];
      this.drift.left--;
    }
    const a = this.anchor ? { a: this.motor._acc ?? 0 } : {};
    const p = Array.from(this.motor.pos);
    this.send({
      t: 'in',
      f: this.frames,
      j: [],
      p,
      w: null,
      free: false,
      anchor: this.anchor,
      ...a,
      ...(this.fixN ? { n: this.fixN } : {}),
    });
    this.frames = [];
    this.anchor = false;
  }

  /** The body placed at `pos` by one of the motor's own placements: the next batch anchors the server there. */
  placeAt(pos) {
    this.motor.spawn(pos[0], pos[1], pos[2]);
    this.anchor = true;
    // a scenario's setup stands where a page that walked there would: the harness's hand tells the server
    this.hand?.(this.rid, Array.from(this.motor.pos));
  }

  /** The body put at `pos` with no placement: a batch the server replays, which never took it there. */
  jumpTo(pos) {
    this.motor.spawn(pos[0], pos[1], pos[2]);
  }

  /** Where the server's eye of this body would be. */
  get eye() {
    return [this.motor.pos[0], this.motor.pos[1] + EYE_M, this.motor.pos[2]];
  }

  get pos() {
    return Array.from(this.motor.pos);
  }

  /** A frame on the socket, counted by kind. False when the socket is not open. */
  send(frame) {
    if (!this.ws || this.ws.readyState !== 1) return false;
    this.ws.send(typeof frame === 'string' ? frame : JSON.stringify(frame));
    const t = typeof frame === 'string' ? 'raw' : frame.t;
    if (t !== 'in') this.seen.sent[t] = (this.seen.sent[t] ?? 0) + 1;
    return true;
  }

  /** A vitals report: the truth unless a scenario's `lie` says otherwise, at most every GS_VIT_REPORT_MS. */
  report(force = false) {
    if (!this.open) return false;
    const now = performance.now();
    const lie = this.lie?.() ?? {};
    const vit = {
      h: Math.floor(this.vit.h),
      hm: this.max.h,
      m: Math.floor(this.vit.m),
      mm: this.max.m,
      f: Math.floor(this.vit.f),
      fm: this.max.f,
      ...lie,
    };
    const key = `${this.vit.w},${vit.h},${vit.hm},${vit.m},${vit.mm},${vit.f},${vit.fm}`;
    if (!force && key === this.vit.last && !this.claims.length && !this.drunk.length) return false;
    if (now - this.vit.sentAt < GS_VIT_REPORT_MS) return false;
    this.vit.n++;
    const g = this.claims.splice(0, 32);
    const u = this.drunk.splice(0, 8);
    this.send({
      t: 'vit',
      n: this.vit.n,
      w: this.vit.w,
      ...vit,
      ...(u.length ? { u } : {}),
      ...(g.length ? { g } : {}),
    });
    this.vit.last = key;
    this.vit.sentAt = now;
    return true;
  }

  /** The live foes the stream named, nearest first, each with its feet. */
  liveFoes(from = this.pos) {
    return [...this.foes.values()]
      .filter((r) => r.d !== 1 && Array.isArray(r.f))
      .sort((a, b) => dist(a.f, from) - dist(b.f, from));
  }

  /** Waits until `ok()` or `ms` pass. Answers whether it came true. */
  async until(ok, ms) {
    const end = performance.now() + ms;
    while (performance.now() < end) {
      if (ok()) return true;
      await sleep(50);
    }
    return ok();
  }

  hit(i, { kind = 'melee', dmg = 0 } = {}) {
    return this.send({ t: 'hit', i, kind, dmg });
  }

  /** A cast of the book's spell at `k` with key `h`, from the eye down `d`; `extra` carries `s`, `m`, `it` or `a`. */
  cast({ k = 0, h, d = [0, 0, 1], e = this.eye, ...extra }) {
    this.castN = (this.castN + 1) % 0xffff;
    const it = extra.it ? {} : { k };
    return this.send({ t: 'cast', n: this.castN, ...it, h, e, d, ...extra });
  }

  /** A shot from `from` down `dir` with the bow `[template, material]`. */
  shoot({ from = this.eye, dir = [0, 0, 1], weapon, drawMs = 1000, conjured = false }) {
    this.shotN = (this.shotN % 0xffff) + 1;
    return this.send({
      t: 'shot',
      n: this.shotN,
      o: from,
      d: dir,
      dr: drawMs,
      w: weapon,
      ...(conjured ? { s: 1 } : {}),
    });
  }

  /** A take of place `p` from container `k`, on the terms its last word named (or `terms`). Answers the claim's id, or null. */
  take(k, { p = 0, n = 1, terms = null, h } = {}) {
    const word = terms ?? this.words.get(k);
    if (!word) return null;
    this.claimN++;
    const id = `${this.rid}:take:${this.claimN}`;
    const w = {
      k,
      g: word.g,
      lv: word.lv,
      n: word.n ?? 1,
      tm: word.tm ?? 0,
      ...(h !== undefined ? { h } : {}),
      q: [{ id, p, n, tm: Date.now() }],
    };
    this.send({ t: 'claim', w });
    return id;
  }

  /** Closes the socket as a client leaving does. Resolves once it closed. */
  leave() {
    this._stop();
    this.open = false;
    if (!this.ws || this.ws.readyState > 1) return Promise.resolve();
    return new Promise((resolve) => {
      const done = setTimeout(resolve, 3000);
      this.ws.onclose = (e) => {
        clearTimeout(done);
        this.seen.close ??= { code: e?.code ?? 0, reason: String(e?.reason ?? '') };
        resolve();
      };
      this.ws.close(1000, 'leaving');
    });
  }
}

export { sleep, dist, ground, EYE_M, CHEST_M };
