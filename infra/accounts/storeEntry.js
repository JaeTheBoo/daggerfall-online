// The store's front to one of miniflare's D1 or R2 objects, as miniflare's own object entry fronts it: every request
// goes to the one object MINIFLARE_NAMESPACE names. It also asks a read again once when the object call is lost on
// the way: a statement that only reads has nothing to undo, and anything else is answered as it failed.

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
    const name = env.MINIFLARE_NAMESPACE;
    const ns = env.MINIFLARE_OBJECT;
    const body = request.body ? await request.arrayBuffer() : null;
    const send = () => ns.get(ns.idFromName(name)).fetch(request.url, { method: request.method, headers: request.headers, body, cf: { miniflare: { name } } });
    try {
      return await send();
    } catch (e) {
      const again = env.DFO_KIND === 'd1' && readsOnly(body);
      console.error(`[store] ${env.DFO_KIND} call lost (${String(/** @type {any} */ (e)?.message ?? e)}); ${again ? 'asked again' : 'not asked again'}`);
      if (again) return send();
      throw e;
    }
  },
};
