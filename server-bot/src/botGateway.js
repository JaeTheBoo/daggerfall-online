// @ts-check
// The Durable Object that holds the bot's one Gateway connection. One instance, by name, for the whole bot. The
// Worker reaches it for its status and to make sure it runs; Discord's events reach the dispatcher through it.

import { GatewayCore } from './botGatewayCore.js';
import { createDispatcher } from './botDispatch.js';
import { createRest } from './botRest.js';

/** The one instance's name. */
export const GATEWAY_NAME = 'main';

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
    this.dispatcher = createDispatcher({ db: env.BOT_DB, now: () => Date.now() });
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
  }
}

/** The Worker's handle on the one instance. @param {any} env */
export function gatewayStub(env) {
  return env.GATEWAY.get(env.GATEWAY.idFromName(GATEWAY_NAME));
}
