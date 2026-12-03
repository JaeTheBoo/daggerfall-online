// The game server's health, on its own HTTP server at /health, for the machine it runs on: the beta's deploy waits on
// it after a restart (infra/realm/realm-stack.sh). It says how many room workers are up of how many, and answers 503
// until all are. Caddy hands the world's requests to this server from 127.0.0.1 too, with the sender named in
// X-Forwarded-For, so a request that carries one is the world's and is answered as any unknown path is.

export const HEALTH_PATH = '/health';
const LOOPBACK = new Set(['127.0.0.1', '::1', '::ffff:127.0.0.1']);

/** Whether `req` is a health ask from this machine itself. @param {import('node:http').IncomingMessage} req */
export function healthAsked(req) {
  if (req.method !== 'GET' || (req.url ?? '').split('?')[0] !== HEALTH_PATH) return false;
  return LOOPBACK.has(req.socket.remoteAddress ?? '') && req.headers['x-forwarded-for'] === undefined && req.headers.forwarded === undefined;
}

/**
 * The answer: `{ ok, up, of }`, the room workers up of how many. A server holding its rooms on its own thread has
 * none, and is up while it answers. A server that seats one page build names it (`build`), so a deploy can check
 * that the page it serves is that build.
 * @param {{ health?: () => { up: number, of: number } }} holder @param {import('node:http').ServerResponse} res
 * @param {string | null} [build]
 */
export function answerHealth(holder, res, build = null) {
  const { up, of } = holder.health?.() ?? { up: 0, of: 0 };
  const ok = up === of;
  res.writeHead(ok ? 200 : 503, { 'content-type': 'application/json', 'cache-control': 'no-store' }).end(JSON.stringify({ ok, up, of, ...(build ? { build } : {}) }));
}
