// @ts-check
// The Durable Object that holds the bot's one Gateway connection. One instance, by name, for the whole bot. The
// Worker reaches it for its status and to make sure it runs; Discord's events reach the dispatcher through it.

import { GatewayCore } from './botGatewayCore.js';
import { createDispatcher } from './botDispatch.js';
import { createRest } from './botRest.js';
import { createCache } from './botCache.js';
import { moduleHandlers } from './botRegistry.js';
import { pruneMemory } from './botKit.js';

/** The one instance's name. */
export const GATEWAY_NAME = 'main';
/** How long a message's words are kept for the edit and delete logs. */
export const MESSAGE_KEEP_MS = 7 * 86_400_000;

/** @param {string} url */
async function openSocket(url) {
  const res = await fetch(url, { headers: { upgrade: 'websocket' } });
  const ws = /** @type {any} */ (res).webSocket;
  if (!ws) throw new Error(`Discord answered ${res.status} instead of a WebSocket`);
  ws.accept();
  return ws;
}

/** @param {any} body @param {number} [status] */
const reply = (body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

export class BotGateway {
  /** @param {any} ctx @param {any} env */
  constructor(ctx, env) {
    this.ctx = ctx;
    this.env = env;
    const rest = createRest({ token: env.DISCORD_BOT_TOKEN });
    this.cache = createCache(ctx.storage.sql);
    this.dispatcher = createDispatcher({ db: env.BOT_DB, now: () => Date.now(), cache: this.cache });
    /** @type {import('./botKit.js').BotCtx} */
    const botCtx = {
      env,
      db: env.BOT_DB,
      rest,
      now: () => Date.now(),
      log: (line) => console.warn(line),
      config: (guildId, moduleId) => this.dispatcher.config(guildId, moduleId),
      snapshot: (guildId) => this.dispatcher.snapshot(guildId),
      later: (work) => {
        work.catch((e) => console.warn(`[bot] later work failed: ${e?.message ?? e}`));
      },
      cache: this.cache,
      memory: new Map(),
    };
    this.memory = botCtx.memory;
    this.dispatcher.use(moduleHandlers(botCtx));
    this.core = new GatewayCore({
      token: String(env.DISCORD_BOT_TOKEN ?? ''),
      storage: ctx.storage,
      openSocket,
      setAlarm: (at) => ctx.storage.setAlarm(at),
      now: () => Date.now(),
      rand: Math.random,
      async gatewayBot() {
        const answer = await rest.get('/gateway/bot');
        if (!answer.ok || typeof answer.json?.url !== 'string') return null;
        const limit = answer.json.session_start_limit ?? {};
        return {
          url: answer.json.url,
          remaining: Number.isFinite(limit.remaining) ? limit.remaining : 1,
          resetAfterMs: Number(limit.reset_after) || 0,
        };
      },
      onDispatch: (type, data) => this.dispatcher.dispatch(type, data),
    });
  }

  /** @param {Request} request */
  async fetch(request) {
    const path = new URL(request.url).pathname;
    switch (path) {
      case '/ensure':
        return reply(await this.core.ensure());
      case '/status':
        await this.core.load();
        return reply({ ...this.core.status, live: this.core.live });
      case '/restart':
        return reply(await this.core.restart());
      case '/stop':
        await this.core.stop();
        return reply(this.core.status);
      case '/sweep':
        this.cache.sweepMessages(Date.now() - MESSAGE_KEEP_MS);
        return reply({ ok: true });
      case '/config': {
        const body = /** @type {any} */ (await request.json().catch(() => null));
        if (body?.guildId && body?.module) this.dispatcher.forget(String(body.guildId), String(body.module));
        return reply({ ok: true });
      }
      default:
        return reply({ error: 'route' }, 404);
    }
  }

  async alarm() {
    await this.core.alarm();
    // the member counts that moved since their last write go down with the heartbeat, and the memory lets go of the
    // members no window holds any more
    await this.dispatcher.flush().catch((e) => console.warn(`[bot] the counts were not written: ${e?.message ?? e}`));
    pruneMemory(this.memory, Date.now());
  }
}

/** The Worker's handle on the one instance. @param {any} env */
export function gatewayStub(env) {
  return env.GATEWAY.get(env.GATEWAY.idFromName(GATEWAY_NAME));
}
