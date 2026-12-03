// What a fleet's bot has beyond the load harness's: its account calls to the address it is given, its sign-up through
// the service's line and per-address window, a save of a fresh character as the client writes one, and its body on the
// game server - the client's own PlayerMotor walking the level the server builds, its every update sent by the client's
// own shadow host (src/scenes/gsShadowHost.js), so every batch the server judges is honest.
import { PlayerMotor } from '../../src/player/motor.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { motorStats } from '../../src/scenes/shared.js';
import { lineHoldMs } from '../../src/net/accountClient.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { routeLabel } from '../../server-account/src/metrics.js';
import { LOAD_SERVICE, localFetch, BIRTH, saveText } from '../loadHarness.mjs';
import { nextWindowMs } from './fleetPlan.mjs';

const sleep = (ms) => new Promise((r) => setTimeout(r, Math.max(0, ms)));

// ═══ THE ACCOUNT SERVICE ════════════════════════════════════════════════════════════════════════════════════════════

/** The headers a bot names its own address in, where the service's front takes a load key. Live has no such front. */
export const LOAD_KEY_HEADER = 'x-dfo-load-key';
export const LOAD_IP_HEADER = 'x-dfo-load-ip';

/**
 * A bot's way to the account service at `accounts`: a local one by its port, as the harness reaches its own, each bot
 * its own address; or an https one, and no other address. There a bot names its address only with `key`, which the
 * front checks; without one every bot is the box's address. Answers the fetch and the base the client's storage names.
 */
export function accountWay(accounts, { ip, key = '', note = null, fetch = globalThis.fetch } = {}) {
  const local = /^http:\/\/(?:127\.0\.0\.1|localhost):(\d+)\/?$/.exec(accounts);
  if (local) return { base: LOAD_SERVICE, fetch: localFetch({ port: Number(local[1]), ip, note }) };
  if (!/^https:\/\/[^/?#]+$/.test(accounts))
    throw new Error(`--accounts is https://host or http://127.0.0.1:port, not ${accounts}`);
  const extra = key ? { [LOAD_KEY_HEADER]: key, [LOAD_IP_HEADER]: ip } : {};
  const remote = async (url, init = {}) => {
    const u = String(url);
    if (!u.startsWith(`${accounts}/`)) throw new Error(`the fleet reaches its own services only - refused ${u}`);
    const route = routeLabel(new URL(u).pathname);
    const started = Date.now();
    let res = null;
    try {
      res = await fetch(u, { ...init, headers: { ...(init.headers ?? {}), ...extra } });
    } catch (e) {
      note?.(route, 'offline', Date.now() - started);
      throw e;
    }
    let word = '';
    if (res.status >= 400 && /json/.test(res.headers.get('content-type') ?? ''))
      word =
        (
          await res
            .clone()
            .json()
            .catch(() => null)
        )?.error ?? '';
    note?.(route, word ? `${res.status} ${word}` : res.status, Date.now() - started);
    return res;
  };
  return { base: accounts, fetch: remote };
}

/** Tries at a sign-up that fails for any other reason than the line or the window, which are waited out. */
export const SIGN_UP_TRIES = 6;
/** The wait between those tries, ms. */
export const SIGN_UP_RETRY_MS = 5000;

/**
 * A guest, as a player gets one: told a place in the sign-in line (503 `queue`), it waits the told wait; past its
 * address's sign-ups for the window (429 `rate`), it waits for the window to turn. `onWindow(untilMs)` hears that wait.
 * Answers the service's guest, or its last refusal.
 */
export async function signUp(fetch, base, { wait = sleep, now = Date.now, rand = Math.random, onWindow = null } = {}) {
  for (let tries = 0; ;) {
    let res = null;
    let body = null;
    try {
      res = await fetch(`${base}/v1/auth/guest`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ label: 'load', ...ACCEPTED }),
      });
      body = await res.json().catch(() => null);
    } catch {
      body = null;
    }
    if (body?.secret) return body;
    if (body?.error === 'queue') {
      await wait(lineHoldMs(body.wait, rand));
      continue;
    }
    if (res?.status === 429 && body?.error === 'rate') {
      const until = nextWindowMs(now()) + rand() * 2000;
      onWindow?.(until);
      await wait(until - now());
      continue;
    }
    tries += 1;
    if (tries >= SIGN_UP_TRIES) return body ?? { error: 'offline' };
    await wait(SIGN_UP_RETRY_MS);
  }
}

// ═══ A CHARACTER ════════════════════════════════════════════════════════════════════════════════════════════════════

/** A fresh character as the realm takes one: the client's own entity, born as creation makes one (lawfulBirth.mjs).
 *  `birth` is the newborn it is: the fixtures' by default, a fleet's fighter when it must land blows. */
export function freshCharacter(name, birth = BIRTH) {
  // the live equip table is a lazy cache of functions (equip.js equipOf), which no clone carries: the copy builds its own
  const { equip: _table, ...plain } = playerEntity;
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(plain));
  Object.assign(entity, structuredClone(birth), { name });
  return entity;
}

/** The motor's stats of `entity`, as the client folds them, in plain numbers. */
export function statsOf(entity) {
  const s = motorStats(entity);
  return { speed: s.speed, running: s.running, swimming: s.swimming };
}

/**
 * A save of `entity` as the client writes one, the harness's load of items beside it (about `kb` KB) and stamped `at`,
 * so every checkpoint is a save that changed. Both ride a mod's record: the restore reads a mod's record only by its
 * name, and a home keeps the field as the page writes it, where a field in no list would be dropped.
 */
export function saveOf(entity, bot, kb, at) {
  // the character's own clock as its birth stamped it, so its first save meets the birth law's skill clock
  const snap = snapshotPlayer(entity, { classicMinutes: entity.classicMinutes });
  const ballast = { at, items: JSON.parse(saveText(bot, kb, at)).items };
  return JSON.stringify({ ...snap, modData: { ...(snap.modData ?? {}), ballast } });
}

// ═══ THE GAME SERVER ════════════════════════════════════════════════════════════════════════════════════════════════

/** A fresh tally of what a fleet's bots hear from the game server. */
export const gsTally = () => ({ opened: 0, welcomes: 0, batches: 0, frames: {}, flags: {}, fixes: 0, closes: {} });

/** Every count of `tally` from nought, in place: its sockets hold it. */
export function resetGsTally(tally) {
  Object.assign(tally, gsTally());
}

/** The game server's play address, as the shadow host makes it from `?gs=`. */
export const playUrlOf = (url) => (url.endsWith('/play') ? url : `${url.replace(/\/$/, '')}/play`);

/**
 * The bots' game-server socket: Node's own, opened only to `url`'s play address, every frame counted by type, every
 * flag by its reason. A failed connect is closed 1006 as a browser closes it, since Node leaves it open and the shadow
 * host waits on that close to try again. `onWelcome(ms)` on a socket hears its welcome, ms after it opened.
 */
export function gsSocket({ url, tally, Base = globalThis.WebSocket, now = () => Date.now() }) {
  const play = playUrlOf(url);
  return class GsSocket extends Base {
    constructor(u, protocols) {
      if (String(u) !== play) throw new Error(`the fleet reaches its own game server only - refused ${u}`);
      super(u, protocols);
      const openedAt = now();
      tally.opened += 1;
      this.addEventListener('message', (e) => {
        const text = typeof e.data === 'string' ? e.data : '';
        const t = /^\{"t":"([a-z]+)"/.exec(text)?.[1] ?? '?';
        tally.frames[t] = (tally.frames[t] ?? 0) + 1;
        if (t === 'welcome') {
          tally.welcomes += 1;
          this.onWelcome?.(now() - openedAt);
        } else if (t === 'flag') {
          const why = /"why":"([a-z]+)"/.exec(text)?.[1] ?? '?';
          tally.flags[why] = (tally.flags[why] ?? 0) + 1;
        } else if (t === 'fix') tally.fixes += 1;
      });
      let opened = false;
      let closed = false;
      this.addEventListener('open', () => {
        opened = true;
      });
      this.addEventListener('close', (e) => {
        closed = true;
        tally.closes[e.code] = (tally.closes[e.code] ?? 0) + 1;
      });
      this.addEventListener('error', () => {
        if (opened) return;
        setTimeout(() => {
          if (closed) return;
          closed = true;
          tally.closes[1006] = (tally.closes[1006] ?? 0) + 1;
          this.onclose?.({ type: 'close', code: 1006, reason: '', wasClean: false });
        }, 0);
      });
    }
    send(data) {
      if (String(data).startsWith('{"t":"in"')) tally.batches += 1;
      return super.send(data);
    }
  };
}

/** How a walker walks: seconds between its turns, the share of the time it runs, seconds between jumps and a jump key's hold. */
export const WALK = Object.freeze({
  turnEveryS: 4,
  runShare: 0.3,
  jumpEveryS: 9,
  jumpHoldS: 0.12,
  stuckS: 0.6,
  stuckM: 0.15,
});
/** A frame longer than this goes alone, as a browser's after a stall; shorter, a tick is three frames, as at 60 Hz. */
export const LONG_FRAME_S = 0.075;

/** The swim test the dungeon host runs before each motor update: the capsule's middle under the block's surface. */
const SWIM_DEPTH = 50 * 0.025 - 0.95;

/**
 * A body walking a level as a player at the keys would: forward, turning now and then and away from what stops it,
 * running a share of the time and jumping now and then. A stander stands, and still runs its motor every frame.
 */
export class Walker {
  constructor({ level, motor, mover, rand = Math.random }) {
    this.level = level;
    this.motor = motor;
    this.mover = mover;
    this.rand = rand;
    this.yaw = rand() * Math.PI * 2;
    this.input = {
      forward: mover ? 1 : 0,
      strafe: 0,
      run: false,
      autoRun: false,
      back: false,
      sneak: false,
      jump: false,
      up: false,
      down: false,
      crouch: false,
    };
    this.clock = 0;
    this.turnAt = rand() * WALK.turnEveryS;
    this.jumpAt = rand() * WALK.jumpEveryS;
    this.jumpUntil = 0;
    this.mark = { at: 0, pos: motor.pos.slice() };
  }

  /** `elapsedS` of play: three frames, or one long one after a stall. */
  step(elapsedS) {
    const frames = elapsedS > LONG_FRAME_S ? [elapsedS] : [elapsedS / 3, elapsedS / 3, elapsedS / 3];
    for (const dt of frames) {
      this._steer(dt);
      this._water();
      this.motor.update(dt, this.input, this.yaw, 0);
    }
  }

  get moving() {
    return this.input.forward !== 0;
  }

  _steer(dt) {
    this.clock += dt;
    // the key is held a tap's length: a press inside one 60 Hz frame can fall between the motor's physics steps
    this.input.jump = this.clock < this.jumpUntil;
    if (!this.mover) return;
    const r = this.rand;
    if (this.clock >= this.turnAt) {
      this.yaw += (r() - 0.5) * 3;
      this.turnAt = this.clock + WALK.turnEveryS * (0.5 + r());
      this.input.run = r() < WALK.runShare;
    }
    if (this.clock >= this.jumpAt) {
      this.input.jump = true;
      this.jumpUntil = this.clock + WALK.jumpHoldS;
      this.jumpAt = this.clock + WALK.jumpEveryS * (0.5 + r());
    }
    if (this.clock - this.mark.at >= WALK.stuckS) {
      const p = this.motor.pos;
      if (Math.hypot(p[0] - this.mark.pos[0], p[2] - this.mark.pos[2]) < WALK.stuckM)
        this.yaw += Math.PI / 2 + r() * Math.PI;
      this.mark = { at: this.clock, pos: p.slice() };
    }
  }

  _water() {
    const m = this.motor;
    const at = this.level.waterSurfaceYAt;
    if (!at) return;
    const surf = at(m.pos[0], m.pos[2]);
    m.waterSurfaceY = surf;
    m.isPlayerSwimming = m.swimming = surf != null && m.pos[1] + m.height / 2 + SWIM_DEPTH < surf;
  }
}

/** The world's mode as the shadow host reads it: a dungeon at the origin, a building turned as the server stands it and at no place. */
export function modesOf(level) {
  // the server's foes frame lands on no dungeon here: a bot draws nothing
  if (!level.interior) return { mode: 'dungeon', dungeonCtx: { actions: level.actions }, applyDungeonFoes: () => true };
  const [m0, m2, m8, m10] = level.interior.turn;
  const origin = [m0, 0, m2, 0, 0, 1, 0, 0, m8, 0, m10, 0, 0, 0, 0, 1];
  return { mode: 'interior', interiorCtx: { origin, actions: level.actions } };
}

/** Where a body starts: the dungeon's start marker, or one of the building's ways in. */
export function startOf(level, k = 0) {
  if (level.dungeon) {
    const s = level.dungeon.startMarker;
    return [s.x, s.y, s.z];
  }
  const ways = level.enter ?? [];
  return ways.length ? ways[k % ways.length].slice() : null;
}

/**
 * A bot's body in a game-server room: the client's PlayerMotor on `level`, the walls the server builds from the same
 * files, its updates sent by the client's shadow host through `WebSocketImpl` to `url`. `session()` is the bot's
 * presence on the relay in the same room, whose minter signs the hello. Null for a level with nowhere to stand.
 */
export function startBody({
  level,
  stats,
  mover,
  url,
  session,
  WebSocketImpl,
  rand = Math.random,
  k = 0,
  now,
  entity = null,
}) {
  const at = startOf(level, k);
  if (!at) return null;
  const motor = new PlayerMotor(level.collider, stats);
  const walker = new Walker({ level, motor, mover, rand });
  const clock = now ? { now } : {};
  // with its character the seat reports health as a page does: without it the server seats it apart from the foes
  const host = createGsShadowHost(motor, session, modesOf(level), {
    url,
    WebSocketImpl,
    log: () => {},
    ...(entity ? { entity } : {}),
    ...clock,
  });
  motor.spawn(at[0], at[1], at[2]);
  return { motor, walker, host };
}
