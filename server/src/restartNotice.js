// @ts-check
// A restart told ahead, so no player loses work to it, and told done, so players know the disruption is over. A deploy
// asks the relay's door (`RESTART_PATH`, under the vault's key, which only the box holds) before it restarts anything,
// and again once every service answers. The door hands each word to the hub, which sends every player's socket
// `{ t: 'restart', s, w }`, then `{ t: 'restarted', w }`. Each page says the line in its own language, and saves at
// once on the first word (src/net/restartSoon.js). A restarted relay drops every socket, so the hub keeps the second
// word a while and says it to each socket that joins: a page that came back after the deploy asked still hears it.
import { RESTART_PATH, SOCIAL_ROOM } from '../../src/net/wire.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { restartSecondsOk, restartWhatOk } from '../../src/net/restartSoon.js';

export { RESTART_PATH };
/** The hub's own path for the word the door hands it. */
export const RESTART_INTERNAL = '/internal/restart';
/** How long the hub keeps saying that a restart is done to each socket that joins, ms. Longer than a page takes to
 *  come back, a hidden tab's slowed timers included. */
export const RESTART_DONE_HELD_MS = 10 * 60_000;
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
 * The word a body carries: `{ s, w }` before a restart, `{ done: true, w }` after it, `w` what restarts
 * (restartSoon.js RESTART_WHATS). Null for any other shape.
 * @param {any} body
 * @returns {{ s: number, w: import('../../src/net/restartSoon.js').RestartWhat } | { done: true, w: import('../../src/net/restartSoon.js').RestartWhat } | null}
 */
export function restartWord(body) {
  if (!restartWhatOk(body?.w)) return null;
  if (body.done === true && body.s === undefined) return { done: true, w: body.w };
  if (body.done === undefined && restartSecondsOk(body.s)) return { s: body.s, w: body.w };
  return null;
}

/**
 * The Worker's door: `POST` a word (`restartWord`) under the vault's key. Answers `{ ok, n }`, `n` the sockets told, or
 * a refusal: a relay with no key answers nobody.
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
  const word = restartWord(body);
  if (!word) return json({ error: 'shape' }, 400);
  const rooms = env.ROOMS;
  if (!rooms?.idFromName || !rooms?.get) return json({ error: 'unavailable' }, 503);
  try {
    const res = await rooms.get(rooms.idFromName(SOCIAL_ROOM)).fetch(new Request(`https://relay.internal${RESTART_INTERNAL}`, { method: 'POST', body: JSON.stringify(word), signal: AbortSignal.timeout(HUB_WAIT_MS) }));
    const said = res?.ok ? await res.json().catch(() => null) : null;
    return said?.ok === true ? json({ ok: true, n: said.n }) : json({ error: 'unavailable' }, 503);
  } catch (e) {
    console.warn('[restart] the hub', /** @type {any} */ (e)?.message ?? e);
    return json({ error: 'unavailable' }, 503);
  }
}

/** Each hub's last word that a restart is done, and when it came. Memory alone: a hub that restarts again forgets it,
 *  and forgetting only means a late page is not told. */
const doneHeld = new WeakMap();
const doneFrame = (/** @type {string} */ w) => JSON.stringify({ t: 'restarted', w });

/**
 * The hub's side: every socket that named itself is sent the word's frame. Answers how many.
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
  const word = restartWord(body);
  if (!word) return json({ ok: false }, 400);
  if ('done' in word) doneHeld.set(hub, { w: word.w, at: Date.now() });
  const frame = 'done' in word ? doneFrame(word.w) : JSON.stringify({ t: 'restart', s: word.s, w: word.w });
  let n = 0;
  for (const [ws, b] of [...hub._all()]) {
    if (!b?.id) continue;
    hub._send(ws, frame);
    n++;
  }
  console.log('done' in word ? `restart: told ${n} socket(s) the ${word.w} is done` : `restart: told ${n} socket(s), ${word.s} s ahead, of the ${word.w}`);
  return json({ ok: true, n });
}

/**
 * A socket the hub just welcomed hears that a restart is done, while the hub still holds that word.
 * @param {{ _send: (ws: any, text: string) => unknown }} hub @param {any} ws @param {number} now
 */
export function sayRestartDone(hub, ws, now) {
  const held = doneHeld.get(hub);
  if (held && now - held.at < RESTART_DONE_HELD_MS) hub._send(ws, doneFrame(held.w));
}
