// The staff page's chat box, the hub's half: a red line an Aedra says from the page, and World chat's recent lines for
// the page to read. Both come as a signed order of their own kind ('schat', net/identityToken.js) that the account
// service pushes through the Worker's law door; the Worker checks the signature and hands the order here.
// A red line is the frame RED1's /red sends, `{t:'red', text, at}` with no id and no name, so every game already draws
// it red on every tab; the account service's audit log keeps who said it. The hub keeps the last WORLD_RING_MAX World
// lines in memory, players' and red alike, for the page's read: they are lost when the hub restarts, which is fine
// for "recent". The read is asked again and again, so the door keeps no replay of it; a say's replay is refused here.
import { verifyOrder, STAFF_CHAT_KIND } from '../../src/net/identityToken.js';
import { sanitizeChat, tokenGate } from '../../src/net/wire.js';

/** Whether an order's kind is a staff chat order's. @param {unknown} kind */
export const isStaffChatKind = (kind) => kind === STAFF_CHAT_KIND;

/** The World lines the hub keeps for the staff page's read. */
export const WORLD_RING_MAX = 100;
/** The staff red lines the hub says a second, every staff member together; a burst of three at most. */
export const STAFF_RED_HZ_MAX = 1;
export const STAFF_RED_BURST = 3;

/**
 * One World line kept for the staff page's read, the oldest let go past WORLD_RING_MAX.
 * @param {any} room the hub @param {{ at: number, name?: string, sub?: string, text: string, red?: boolean }} line
 */
export function keepWorldLine(room, line) {
  const ring = (room._worldRing ??= []);
  ring.push(line);
  if (ring.length > WORLD_RING_MAX) ring.splice(0, ring.length - WORLD_RING_MAX);
}

/** A frame to everyone online the hub can reach: every shard once, and its own sockets, as a World line goes. */
function sayToEveryone(room, frame) {
  let reached = 0;
  if (room._vper?.size) {
    room._vsendAll(frame);
    for (const [, count] of room._vper) reached += count > 0 ? count : 0;
    for (const [socket, held] of room._reals()) if (held.id && room._send(socket, frame)) reached++;
    return reached;
  }
  for (const [socket, held] of [...room._all()]) if (held.id && room._send(socket, frame)) reached++;
  return reached;
}

/**
 * A staff chat order taken at the hub's door: `say` answers `{ ok, n }` (the sockets it reached), `look` answers
 * `{ ok, l }` (the kept lines, oldest first). A refusal is `{ ok: false, why? }`.
 * @param {any} room the hub @param {unknown} order @param {number} now
 */
export async function takeStaffChatLaw(room, order, now) {
  if (typeof order !== 'string' || !order || order.length > 1024) return { ok: false };
  await room._loadKey();
  if (!room._verifyKey) return { ok: false };
  const verified = await verifyOrder(order, room._verifyKey, { subtle: crypto.subtle, nowS: Math.floor(now / 1000), kind: STAFF_CHAT_KIND });
  if (!verified.ok) return { ok: false };
  const claims = verified.claims;
  if (claims.cw === 'look') return { ok: true, l: [...(room._worldRing ?? [])] };
  // a say is said once: its signature is remembered until the order expires, so a replay reaches nobody twice
  const signature = order.slice(order.lastIndexOf('.') + 1);
  const said = (room._staffRedSaid ??= new Map());
  for (const [kept, expires] of said) if (expires * 1000 <= now) said.delete(kept);
  if (said.has(signature)) return { ok: true, n: 0, again: true };
  const text = sanitizeChat(claims.tx);
  if (!text) return { ok: false, why: 'empty' };
  const budget = tokenGate(room._staffRed, now, STAFF_RED_HZ_MAX, STAFF_RED_BURST);
  room._staffRed = budget.bucket;
  if (!budget.pass) return { ok: false, why: 'rate' };
  said.set(signature, claims.e);
  const reached = sayToEveryone(room, JSON.stringify({ t: 'red', text, at: now }));
  keepWorldLine(room, { at: now, text, red: true });
  return { ok: true, n: reached };
}

/**
 * The Worker's half: a staff chat order checked with the relay's key, then handed to the hub, whose answer is passed
 * back whole. A forged order wakes no room. `hub` is the hub's stub, `path` its law route.
 * @param {string} order @param {{ key: any, hub: any, path: string, timeoutMs: number }} deps
 * @returns {Promise<Response>}
 */
export async function staffChatAtDoor(order, { key, hub, path, timeoutMs }) {
  if (!key) return Response.json({ error: 'unavailable' }, { status: 503 });
  const verified = await verifyOrder(order, key, { subtle: crypto.subtle, nowS: Math.floor(Date.now() / 1000), kind: STAFF_CHAT_KIND });
  if (!verified.ok) return Response.json({ error: 'bad law' }, { status: 403 });
  try {
    const answer = await hub.fetch(new Request(`https://relay.internal${path}`, { method: 'POST', body: JSON.stringify({ order }), signal: AbortSignal.timeout(timeoutMs) }));
    if (!answer?.ok) return Response.json({ error: 'unavailable' }, { status: 503 });
    const said = await answer.json().catch(() => null);
    if (said?.ok !== true) return Response.json({ ok: false, error: 'not taken', why: said?.why ?? null }, { status: 409 });
    return Response.json(said);
  } catch (e) {
    console.warn('[law] the hub, staff chat', e?.message ?? e);
    return Response.json({ error: 'unavailable' }, { status: 503 });
  }
}
