// @ts-check
// The bot's Worker: Discord's interactions, the panel's sign-in and API, a health check, and the clock that keeps the
// Gateway running and the database tidy. Each route lives in its own module; this file only wires them.

import {
  STATE_TTL_S,
  TICKET_TTL_S,
  SESSION_IDLE_S,
  SESSION_MAX_S,
  exchange,
  finishLogin,
  revoke,
  startLink,
  startLogin,
  CALLBACK_PATH,
} from './botAuth.js';
import { confirmLink, sweepLinks } from './botLink.js';
import { BotGateway, gatewayStub } from './botGateway.js';
import { corsFor, fail, json } from './botHttp.js';
import { INTERACTION_PATH, interactionRoute } from './botInteractions.js';
import { panelRoute } from './botPanel.js';
import { createRest } from './botRest.js';
import { readSnapshot, sweep } from './botStore.js';
import { createConfigCache } from './botKit.js';
import { SERVER_MODULES } from './botRegistry.js';
import { publicBoard } from './botLevels.js';
import { CARD_PATH, cardRoute } from './botCard.js';
import { MEDIA_PATH, serveMedia } from './botMedia.js';

/** Moves on every change to what the Worker answers, so the deploy can tell the new code is live. */
export const BOT_VERSION = 'bot2';

/** @type {{ token: string, rest: import('./botRest.js').Rest } | null} */
let restCache = null;
/** One REST door per isolate, so its rate-limit memory is shared by every request the isolate serves. @param {any} env */
function restOf(env) {
  const token = String(env.DISCORD_BOT_TOKEN ?? '');
  if (!restCache || restCache.token !== token) restCache = { token, rest: createRest({ token }) };
  return restCache.rest;
}

/** A Worker isolate cannot hear the panel's saves, so it trusts a module's settings this long. */
export const WORKER_CONFIG_TTL_MS = 30_000;
/** @type {WeakMap<object, ReturnType<typeof createConfigCache>>} */
const configCaches = new WeakMap();

/**
 * The context a module runs in on the Worker: interactions, the clock and the panel's acts.
 * @param {any} env @param {{ waitUntil: (p: Promise<any>) => void }} exec @param {() => number} now
 * @returns {import('./botKit.js').BotCtx}
 */
export function workerCtx(env, exec, now) {
  let configs = configCaches.get(env.BOT_DB);
  if (!configs && env.BOT_DB) {
    configs = createConfigCache(env.BOT_DB, now, WORKER_CONFIG_TTL_MS);
    configCaches.set(env.BOT_DB, configs);
  }
  return {
    env,
    db: env.BOT_DB,
    rest: restOf(env),
    now,
    log: (line) => console.warn(line),
    config: async (guildId, moduleId) => (configs ? configs.get(guildId, moduleId) : null),
    snapshot: (guildId) => readSnapshot(env.BOT_DB, guildId),
    later: (work) => exec.waitUntil(work.catch((e) => console.warn(`[bot] later work failed: ${e?.message ?? e}`))),
  };
}

/** @param {any} env @param {string} path @param {any} [init] */
async function askGateway(env, path, init) {
  const res = await gatewayStub(env).fetch(`https://gateway${path}`, init);
  return res.json();
}

/**
 * @param {Request} request @param {any} env @param {{ waitUntil: (p: Promise<any>) => void }} exec
 * @param {{ fetchFn?: (url: string, init: any) => Promise<Response>, nowMs?: number }} [over] tests only
 */
export async function handle(request, env, exec, over = {}) {
  const url = new URL(request.url);
  const nowMs = over.nowMs ?? Date.now();
  const nowS = Math.floor(nowMs / 1000);
  const cors = corsFor(env, request);
  if (request.method === 'OPTIONS') return new Response(null, { status: 204, headers: cors });
  if (url.pathname === '/health') return json({ ok: true, version: BOT_VERSION });
  const ctx = workerCtx(env, exec, () => over.nowMs ?? Date.now());
  if (url.pathname === INTERACTION_PATH) return interactionRoute({ ...ctx, nowS }, request);
  if (!env.BOT_DB) return fail('no-database', 503, cors);

  // Pictures Discord fetches by address: welcome cards the bot signed, and pictures a server uploaded.
  if (url.pathname === CARD_PATH && request.method === 'GET')
    return cardRoute(env, url, (address, init) => fetch(address, init));
  if (url.pathname.startsWith(MEDIA_PATH) && request.method === 'GET') return serveMedia(env, url.pathname);

  const board = /^\/v1\/public\/levels\/(\d{5,25})$/.exec(url.pathname);
  if (board && request.method === 'GET') {
    const found = await publicBoard(ctx, board[1], Number(url.searchParams.get('offset')) || 0);
    return found
      ? json(found, 200, { ...cors, 'cache-control': 'public, max-age=60' })
      : fail('board', 404, cors, 'This leaderboard is not public.');
  }

  const auth = {
    env,
    db: env.BOT_DB,
    fetchFn: over.fetchFn ?? ((url, i) => fetch(url, i)),
    nowS,
    later: (/** @type {Promise<any>} */ promise) => exec.waitUntil(promise.catch(() => {})),
    selfOrigin: url.origin,
    cors,
    ip: request.headers.get('cf-connecting-ip') ?? 'unknown',
  };
  if (url.pathname === '/v1/auth/discord' && request.method === 'GET') return startLogin(auth, url);
  if (url.pathname === CALLBACK_PATH && request.method === 'GET') return finishLogin(auth, url);
  if (url.pathname === '/v1/auth/exchange' && request.method === 'POST') return exchange(auth, request);
  if (url.pathname === '/v1/link/discord' && request.method === 'GET') return startLink(auth, url);
  if (url.pathname === '/v1/link/confirm' && request.method === 'POST') {
    return confirmLink({ env, db: env.BOT_DB, nowS, revoke: (token) => revoke(auth, token) }, request);
  }

  const panel = await panelRoute(
    {
      env,
      db: env.BOT_DB,
      rest: restOf(env),
      nowS,
      nowMs,
      cors,
      gateway: (path, init) => askGateway(env, path, init),
      bot: ctx,
    },
    request,
    url,
  );
  return panel ?? fail('route', 404, cors);
}

/**
 * The minute's clock: the Gateway made sure of, each module's minute run, links nobody confirmed dropped, and once
 * an hour the database swept. A module's job that throws is logged and stops no other.
 * @param {any} env @param {number} nowMs @param {{ waitUntil: (p: Promise<any>) => void }} [exec]
 */
export async function tick(env, nowMs, exec = { waitUntil: () => {} }) {
  await askGateway(env, '/ensure').catch((e) => console.warn(`[bot] the Gateway did not answer: ${e?.message ?? e}`));
  if (env.BOT_DB) {
    const ctx = workerCtx(env, exec, () => nowMs);
    for (const mod of SERVER_MODULES) {
      if (!mod.minute) continue;
      try {
        await mod.minute(ctx);
      } catch (e) {
        console.warn(`[bot] ${mod.id}'s minute failed: ${/** @type {any} */ (e)?.message ?? e}`);
      }
    }
    const fetchFn = (/** @type {string} */ to, /** @type {any} */ init) => fetch(to, init);
    await sweepLinks({
      db: env.BOT_DB,
      nowS: Math.floor(nowMs / 1000),
      revoke: (token) => revoke({ env, fetchFn }, token),
    }).catch((e) => console.warn(`[bot] the link sweep failed: ${e?.message ?? e}`));
  }
  if (env.BOT_DB && new Date(nowMs).getUTCMinutes() === 17) {
    await askGateway(env, '/sweep').catch(() => null);
    await sweep(env.BOT_DB, Math.floor(nowMs / 1000), {
      stateS: STATE_TTL_S,
      ticketS: TICKET_TTL_S,
      sessionIdleS: SESSION_IDLE_S,
      sessionMaxS: SESSION_MAX_S,
    });
  }
}

export { BotGateway };

export default {
  /** @param {Request} request @param {any} env @param {any} exec */
  fetch: (request, env, exec) => handle(request, env, exec),
  /** @param {any} controller @param {any} env @param {any} exec */
  scheduled: (controller, env, exec) =>
    exec.waitUntil(tick(env, Number(controller?.scheduledTime) || Date.now(), exec)),
};
