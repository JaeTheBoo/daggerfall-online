// @ts-check
// A restart told ahead (bible/11-Multiplayer/Server-Character.md, A restart told). A deploy asks the relay's door
// (`RESTART_PATH`, under the vault's key, which only the box holds) before it restarts anything. The door hands the
// word to the hub, which sends every player's socket `{ t: 'restart', s }` and a line in the chat. Each page saves at
// once and tells its player (src/net/restartSoon.js), so no one loses the minutes since their last save.
import { RESTART_PATH, SOCIAL_ROOM } from '../../src/net/wire.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { restartSecondsOk, restartSoonText } from '../../src/net/restartSoon.js';

export { RESTART_PATH };
/** The hub's own path for the word the door hands it. */
export const RESTART_INTERNAL = '/internal/restart';
const BODY_MAX = 256;
const HUB_WAIT_MS = 5_000;

const json = (/** @type {unknown} */ body, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const sameKey = (/** @type {unknown} */ a, /** @type {unknown} */ b) => {
  if (typeof a !== 'string' || typeof b !== 'string' || !a || a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
};

/**
 * The Worker's door: `POST { s }` under the vault's key. Answers `{ ok, n }`, `n` the sockets told, or a refusal: a
 * relay with no key answers nobody.
 * @param {Request} request @param {any} env
 */
export async function restartDoor(request, env) {
  if (request.method !== 'POST') return json({ error: 'method' }, 405);
  const key = typeof env?.VAULT_KEY === 'string' ? env.VAULT_KEY : '';
  if (!key || !sameKey(request.headers.get(VAULT_KEY_HEADER) ?? '', key)) return json({ error: 'forbidden' }, 403);
  const raw = await request.text().catch(() => '');
  /** @type {any} */
  let body = null;
  try {
    body = raw.length <= BODY_MAX ? JSON.parse(raw) : null;
  } catch {
    body = null;
  }
  if (!restartSecondsOk(body?.s)) return json({ error: 'shape' }, 400);
  const rooms = env.ROOMS;
  if (!rooms?.idFromName || !rooms?.get) return json({ error: 'unavailable' }, 503);
  try {
    const res = await rooms.get(rooms.idFromName(SOCIAL_ROOM)).fetch(new Request(`https://relay.internal${RESTART_INTERNAL}`, { method: 'POST', body: JSON.stringify({ s: body.s }), signal: AbortSignal.timeout(HUB_WAIT_MS) }));
    const said = res?.ok ? await res.json().catch(() => null) : null;
    return said?.ok === true ? json({ ok: true, n: said.n }) : json({ error: 'unavailable' }, 503);
  } catch (e) {
    console.warn('[restart] the hub', /** @type {any} */ (e)?.message ?? e);
    return json({ error: 'unavailable' }, 503);
  }
}

/**
 * The hub's side: every socket that named itself is sent the restart's frame and the chat's line. Answers how many.
 * @param {{ _all: () => Iterable<[any, any]>, _send: (ws: any, text: string) => void }} hub @param {Request} request
 */
export async function restartInternal(hub, request) {
  /** @type {any} */
  let body = null;
  try {
    body = await request.json();
  } catch {
    body = null;
  }
  if (!restartSecondsOk(body?.s)) return json({ ok: false }, 400);
  const frame = JSON.stringify({ t: 'restart', s: body.s });
  const line = JSON.stringify({ t: 'red', text: restartSoonText(body.s), at: Date.now() });
  let n = 0;
  for (const [ws, b] of [...hub._all()]) {
    if (!b?.id) continue;
    hub._send(ws, frame);
    hub._send(ws, line);
    n++;
  }
  console.log(`restart: told ${n} socket(s), ${body.s} s ahead`);
  return json({ ok: true, n });
}
