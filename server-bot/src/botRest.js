// @ts-check
// The bot's one door to Discord's HTTP API. Every call carries the User-Agent Discord asks for and a timeout, and
// respects Discord's rate limits: the per-route buckets its headers describe, and the global limit. A call never
// throws and never logs the token. A 429 short enough to wait out is waited out once; a longer one comes back as
// `down` with how long to wait, so a clock job can try again on its next firing.

export const DISCORD_API = 'https://discord.com/api/v10';
export const USER_AGENT = 'DiscordBot (https://github.com/Lattymoy/daggerfall-js-source, 2)';
export const REST_TIMEOUT_MS = 8_000;
/** The longest wait a call will sit through itself before answering `down` instead. */
export const WAIT_MAX_MS = 5_000;
/** Discord's limit on the audit-log reason header, in characters. */
export const REASON_MAX = 512;
/** @typedef {{ ok: true, status: number, json: any }} RestOk */
/** @typedef {{ ok: false, status: number, code: number, down: boolean, retryAfterMs: number, message: string }} RestFail */
/** @typedef {RestOk | RestFail} RestResult */

/**
 * The bucket a call belongs to before Discord has named one. Discord keys buckets by route with the channel, guild or
 * webhook id kept and every other id folded, so a route key does the same.
 * @param {string} method @param {string} path
 */
export function routeKey(method, path) {
  const bare = path.split('?')[0];
  const parts = bare.split('/');
  const out = parts.map((part, i) => {
    if (!/^\d{5,25}$/.test(part)) return part;
    const prev = parts[i - 1];
    return prev === 'channels' || prev === 'guilds' || prev === 'webhooks' ? part : ':id';
  });
  // A webhook's token is a major parameter too, but it must never reach a log line or a map key in the clear.
  const webhook = out.indexOf('webhooks');
  if (webhook >= 0 && out[webhook + 2] && !out[webhook + 2].startsWith(':')) out[webhook + 2] = ':token';
  return `${method} ${out.join('/')}`;
}

/** A route key's major parameters - the channel, guild or webhook id Discord limits each bucket by. @param {string} key */
export const majorOf = (key) => (key.match(/(?:channels|guilds|webhooks)\/\d+/g) ?? []).join(',');

/** A path fit for a log line: every id folded. @param {string} path */
export const logPath = (path) =>
  path
    .split('?')[0]
    .replace(/\/webhooks\/(\d+)\/[^/]+/g, '/webhooks/$1/:token')
    .replace(/\d{5,25}/g, '#');

/** @param {string} reason */
export const reasonHeader = (reason) => encodeURIComponent(String(reason).slice(0, REASON_MAX));

/** @typedef {{ json?: any, form?: globalThis.FormData, reason?: string, query?: Record<string, string | number | boolean> }} CallOpts */
/** @typedef {(url: string, init: any) => Promise<Response>} FetchFn */
/**
 * @param {{ token: string | undefined, fetchFn?: FetchFn, now?: () => number,
 *   sleep?: (ms: number) => Promise<void>, log?: (line: string) => void }} opts
 */
export function createRest(opts) {
  const token = typeof opts.token === 'string' ? opts.token : '';
  const fetchFn = opts.fetchFn ?? ((url, init) => fetch(url, init));
  const now = opts.now ?? (() => Date.now());
  const sleep = opts.sleep ?? ((delayMs) => new Promise((resolve) => setTimeout(resolve, delayMs)));
  const log = opts.log ?? ((line) => console.warn(line));
  /** route key -> Discord's bucket id */
  const bucketOf = new Map();
  /** a bucket id with its major parameters (or the route key until named) -> { remaining, resetAt } */
  const buckets = new Map();
  let globalUntil = 0;

  /** Discord shares one bucket id across channels and servers, but counts each one apart. @param {string} key */
  const stateKey = (key) => {
    const bucket = bucketOf.get(key);
    return bucket ? `${bucket}|${majorOf(key)}` : key;
  };
  /** @param {string} key */
  const stateOf = (key) => buckets.get(stateKey(key));

  /** @param {string} key @param {Response} res */
  function learn(key, res) {
    const bucket = res.headers.get('x-ratelimit-bucket');
    const remaining = Number(res.headers.get('x-ratelimit-remaining'));
    const resetAfter = Number(res.headers.get('x-ratelimit-reset-after'));
    if (bucket) bucketOf.set(key, bucket);
    if (Number.isFinite(remaining) && Number.isFinite(resetAfter)) {
      buckets.set(stateKey(key), { remaining, resetAt: now() + Math.ceil(resetAfter * 1000) });
    }
  }

  /** How long this route must wait before it may call, ms. @param {string} key */
  function waitFor(key) {
    const nowMs = now();
    const state = stateOf(key);
    const routeWait = state && state.remaining <= 0 && state.resetAt > nowMs ? state.resetAt - nowMs : 0;
    return Math.max(routeWait, globalUntil > nowMs ? globalUntil - nowMs : 0);
  }

  /**
   * @param {string} method @param {string} path @param {CallOpts} [opts]
   * @returns {Promise<RestResult>}
   */
  async function call(method, path, opts = {}) {
    if (!token) return fail(0, 0, true, 0, 'The bot token is not set.');
    const key = routeKey(method, path);
    for (let attempt = 0; attempt < 2; attempt++) {
      const wait = waitFor(key);
      if (wait > WAIT_MAX_MS) return fail(429, 0, true, wait, 'Rate limited.');
      if (wait > 0) await sleep(wait);
      const res = await send(method, path, opts);
      if (!res) return fail(0, 0, true, 0, 'Discord could not be reached.');
      learn(key, res);
      const body = await res.text().catch(() => '');
      const json = parseJson(body);
      if (res.ok) return { ok: true, status: res.status, json };
      if (res.status === 429) {
        const retryMs = Math.ceil(1000 * (Number(json?.retry_after) || Number(res.headers.get('retry-after')) || 1));
        if (json?.global || res.headers.get('x-ratelimit-global')) globalUntil = now() + retryMs;
        else buckets.set(stateKey(key), { remaining: 0, resetAt: now() + retryMs });
        if (attempt === 0 && retryMs <= WAIT_MAX_MS) continue;
        return fail(429, Number(json?.code) || 0, true, retryMs, 'Rate limited.');
      }
      const down = res.status >= 500;
      if (!down)
        log(`[bot] Discord refused ${method} ${logPath(path)}: ${res.status} ${Number(json?.code) || ''}`.trim());
      return fail(res.status, Number(json?.code) || 0, down, 0, String(json?.message ?? `HTTP ${res.status}`));
    }
    return fail(429, 0, true, 0, 'Rate limited.');
  }

  /** @param {string} method @param {string} path @param {CallOpts} opts */
  async function send(method, path, opts) {
    const url = new URL(`${DISCORD_API}${path}`);
    for (const [k, value] of Object.entries(opts.query ?? {})) url.searchParams.set(k, String(value));
    /** @type {Record<string, string>} */
    const headers = { authorization: `Bot ${token}`, 'user-agent': USER_AGENT };
    if (opts.json !== undefined) headers['content-type'] = 'application/json';
    if (opts.reason) headers['x-audit-log-reason'] = reasonHeader(opts.reason);
    try {
      return await fetchFn(url.toString(), {
        method,
        headers,
        ...(opts.json !== undefined ? { body: JSON.stringify(opts.json) } : opts.form ? { body: opts.form } : {}),
        signal: AbortSignal.timeout(REST_TIMEOUT_MS),
      });
    } catch (e) {
      log(`[bot] Discord unreachable on ${method} ${logPath(path)}: ${/** @type {any} */ (e)?.name ?? 'error'}`);
      return null;
    }
  }

  return {
    call,
    on: () => token.length > 0,
    /** @param {string} path @param {CallOpts} [opts] */
    get: (path, opts) => call('GET', path, opts),
    /** @param {string} path @param {any} json @param {CallOpts} [opts] */
    post: (path, json, opts) => call('POST', path, { ...opts, json }),
    /** @param {string} path @param {any} json @param {CallOpts} [opts] */
    patch: (path, json, opts) => call('PATCH', path, { ...opts, json }),
    /** @param {string} path @param {any} json @param {CallOpts} [opts] */
    put: (path, json, opts) => call('PUT', path, { ...opts, json }),
    /** @param {string} path @param {CallOpts} [opts] */
    del: (path, opts) => call('DELETE', path, opts),
  };
}

/** @typedef {ReturnType<typeof createRest>} Rest */

/** @param {string} body */
function parseJson(body) {
  if (!body) return null;
  try {
    return JSON.parse(body);
  } catch {
    return null;
  }
}

/**
 * @param {number} status @param {number} code @param {boolean} down @param {number} retryAfterMs @param {string} message
 * @returns {RestFail}
 */
function fail(status, code, down, retryAfterMs, message) {
  return { ok: false, status, code, down, retryAfterMs, message };
}

/** Discord's error code for "this user takes no direct messages from this bot". */
export const CANNOT_DM = 50007;
/** Discord's error codes for a resource that is gone. */
export const UNKNOWN = Object.freeze({
  CHANNEL: 10003,
  GUILD: 10004,
  MEMBER: 10007,
  MESSAGE: 10008,
  ROLE: 10011,
  USER: 10013,
});
/** Discord's error code for "the bot lacks the permission for this". */
export const MISSING_PERMISSIONS = 50013;
