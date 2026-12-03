// The two hops between the Worker and miniflare's D1 and R2 objects.
//   - In the store (DFO_HOP "object"): every request goes to the one object MINIFLARE_NAMESPACE names, as miniflare's
//     own object entry sends it.
//   - In a worker process (DFO_HOP "store"): every D1 request goes to the store; one lost on the way is asked once
//     more when every statement in it only reads. A write is never asked twice: it may have landed.

/** SQL that may be asked twice: it starts as a read and names no write. */
const READ_RE = /^\s*(?:SELECT|WITH)\b/i;
const WRITE_RE = /\b(?:INSERT|UPDATE|DELETE|REPLACE|CREATE|DROP|ALTER|PRAGMA|VACUUM|ATTACH|DETACH)\b/i;

/** True when every statement in a D1 request body only reads. @param {ArrayBuffer|null} body */
export function readsOnly(body) {
  if (!body) return false;
  try {
    const parsed = JSON.parse(new TextDecoder().decode(body));
    const queries = Array.isArray(parsed) ? parsed : [parsed];
    return queries.length > 0 && queries.every((q) => typeof q?.sql === 'string' && READ_RE.test(q.sql) && !WRITE_RE.test(q.sql));
  } catch {
    return false;
  }
}

export default {
  async fetch(/** @type {Request} */ request, /** @type {any} */ env) {
    if (env.DFO_HOP === 'object') {
      const name = env.MINIFLARE_NAMESPACE;
      const ns = env.MINIFLARE_OBJECT;
      return ns.get(ns.idFromName(name)).fetch(request, { cf: { miniflare: { name } } });
    }
    const body = request.body ? await request.arrayBuffer() : null;
    const send = () => env.STORE.fetch(request.url, { method: request.method, headers: request.headers, body });
    try {
      return await send();
    } catch (e) {
      if (!readsOnly(body)) throw e;
      console.warn(`[store hop] a read was lost on the way (${String(/** @type {any} */ (e)?.message ?? e)}); asked again`);
      return send();
    }
  },
};
