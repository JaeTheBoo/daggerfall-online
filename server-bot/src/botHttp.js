// @ts-check
// Answers, CORS and body reads shared by every route. The panel is the only browser caller, so CORS names its origins
// alone; Discord's calls are server to server and need none.

/** The largest JSON body any route reads. */
export const BODY_MAX = 64 * 1024;

/**
 * The origins allowed to call the panel API: PANEL_ORIGINS, comma-separated.
 * @param {any} env
 * @returns {string[]}
 */
export function panelOrigins(env) {
  return String(env?.PANEL_ORIGINS ?? '')
    .split(',')
    .map((origin) => origin.trim().replace(/\/+$/, ''))
    .filter((origin) => /^https?:\/\/[^\s/]+$/.test(origin));
}

/**
 * CORS headers for a request: the caller's origin echoed when it is allowed, nothing otherwise.
 * @param {any} env @param {Request} request
 * @returns {Record<string, string>}
 */
export function corsFor(env, request) {
  const origin = request.headers.get('origin') ?? '';
  if (!origin || !panelOrigins(env).includes(origin)) return {};
  return {
    'access-control-allow-origin': origin,
    'access-control-allow-headers': 'authorization, content-type',
    'access-control-allow-methods': 'GET, POST, PUT, DELETE, OPTIONS',
    'access-control-max-age': '600',
    vary: 'origin',
  };
}

/** @param {any} body @param {number} [status] @param {Record<string, string>} [headers] */
export function json(body, status = 200, headers = {}) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { 'content-type': 'application/json; charset=utf-8', 'cache-control': 'no-store', ...headers },
  });
}

/**
 * An error answer. `error` is a stable code the panel switches on; `message` is words a person can read.
 * @param {string} error @param {number} status @param {Record<string, string>} [headers] @param {string} [message]
 */
export function fail(error, status, headers = {}, message = '') {
  return json(message ? { error, message } : { error }, status, headers);
}

/** @param {string} location */
export function redirect(location) {
  return new Response(null, {
    status: 302,
    headers: { location, 'cache-control': 'no-store', 'referrer-policy': 'no-referrer' },
  });
}

/**
 * Read at most `max` bytes of a request's body. Answers null when it is longer.
 * @param {Request} request @param {number} [max]
 */
export async function readCapped(request, max = BODY_MAX) {
  const declared = Number(request.headers.get('content-length'));
  if (Number.isFinite(declared) && declared > max) return null;
  if (!request.body) return new Uint8Array(0);
  const reader = request.body.getReader();
  const parts = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.byteLength;
    if (size > max) {
      await reader.cancel().catch(() => {});
      return null;
    }
    parts.push(value);
  }
  const out = new Uint8Array(size);
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.byteLength;
  }
  return out;
}

/**
 * A JSON object body, or null.
 * @param {Request} request
 * @returns {Promise<Record<string, any> | null>}
 */
export async function readJson(request) {
  const bytes = await readCapped(request);
  if (!bytes) return null;
  try {
    const value = JSON.parse(new TextDecoder().decode(bytes));
    return value && typeof value === 'object' && !Array.isArray(value) ? value : null;
  } catch {
    return null;
  }
}

/** The bearer token on a request, or ''. @param {Request} request */
export function bearer(request) {
  const header = request.headers.get('authorization') ?? '';
  const match = /^Bearer ([A-Za-z0-9_-]{20,100})$/.exec(header);
  return match ? match[1] : '';
}

/** @param {number} [n] */
export const nowS = (n = Date.now()) => Math.floor(n / 1000);
