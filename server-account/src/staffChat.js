// @ts-check
// The staff page's chat box: World chat's recent lines, read off the relay's hub, and a red line an Aedra says to
// everyone online, exactly as the game's own /red says one (no name). Both are an Admin's alone, asked here as well as
// at the game door, because the panel's own sessions and its signed orders reach these routes too. The hub hears each
// as a signed order of its own kind (net/identityToken.js mintStaffChatOrder, server/src/staffChat.js). A red line is
// written in the audit log with its length and the sockets it reached, never its words.
import { pushLaw } from './sanctions.js';
import { signingKey } from './signing.js';
import { mintStaffChatOrder, staffChatTextOk } from '../../src/net/identityToken.js';
import { sanitizeChat, CHAT_MAX } from '../../src/net/wire.js';

export const CHAT_ROUTES = Object.freeze(['/v1/staff/chat/world', '/v1/staff/chat/red']);
/** The chat doors' own refusals and their statuses: words that are none or too many, and a relay that did not take the order. */
export const CHAT_STATUS = Object.freeze({ 'chat-text': 400, 'chat-relay': 503 });
/** The seconds a staff member waits between two red lines. */
export const STAFF_RED_GAP_S = 5;
/** A read of World chat is written in the audit log once in this, a member (staff.js STAFF_READ_ROW_S's reason). */
const CHAT_READ_ROW_S = 10 * 60;

/** A kept line as the page reads it, its fields checked: the hub's word, never trusted whole. @param {any} line */
const lineOf = (line) => ({
  at: Number.isFinite(line?.at) ? line.at : 0,
  name: typeof line?.name === 'string' ? line.name : null,
  sub: typeof line?.sub === 'string' ? line.sub : null,
  text: typeof line?.text === 'string' ? line.text : '',
  red: line?.red === true,
});

/**
 * THE STAFF PAGE'S CHAT DOORS. Answers the route's body, or `{ error }` (staff.js STAFF_STATUS its status).
 * `/v1/staff/chat/world {}` -> `{ lines: [{ at, name, sub, text, red }] }`, the oldest first.
 * `/v1/staff/chat/red { text }` -> `{ ok, reached }`: the sockets the hub said it to.
 * @param {any} ctx @param {any} env @param {string} path @param {any} body
 * @param {{ player: any, role: string, keyId?: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffChat(ctx, env, path, body, who, audit) {
  const { db, nowS, subtle } = ctx;
  const me = who.player;
  if (who.role !== 'admin') {
    await audit('refused', null, { path, need: 'admin' }, { outcome: 'denied' }).run();
    return { error: 'staff-admin' };
  }

  /** The hub's answer to an order of ours, or null when the relay did not take it. @param {{ cw: string, tx?: string }} order */
  const ask = async (order) => {
    const key = await signingKey(env, subtle);
    const sealed = key ? await mintStaffChatOrder({ s: me.id, ...order }, key, { subtle, nowS }) : null;
    /** @type {any} */
    let said = null;
    const took = await pushLaw(env, (url, init) => globalThis.fetch(url, init), sealed, (answer) => { said = answer; }, (answer) => { said = answer; });
    return { took, said };
  };

  if (path === '/v1/staff/chat/world') {
    const { took, said } = await ask({ cw: 'look' });
    await audit('chat-read', null, null, { onceIn: CHAT_READ_ROW_S }).run();
    if (!took || !Array.isArray(said?.l)) return { error: 'chat-relay' };
    return { lines: said.l.map(lineOf) };
  }

  if (path === '/v1/staff/chat/red') {
    // a line too long is refused, never cut: chat's own sanitizer would cut it silently
    const asked = typeof body?.text === 'string' ? body.text.trim() : '';
    const words = asked.length <= CHAT_MAX ? sanitizeChat(asked) : '';
    if (!staffChatTextOk(words)) return { error: 'chat-text' };
    // one red line a staff member every STAFF_RED_GAP_S, asked of the audit log every isolate shares
    const last = await db.prepare("SELECT 1 AS said FROM staff_audit WHERE actor = ?1 AND act = 'chat-red' AND outcome = 'ok' AND at > ?2 LIMIT 1").bind(me.id, nowS - STAFF_RED_GAP_S).first();
    if (last) return { error: 'rate' };
    const { took, said } = await ask({ cw: 'say', tx: words });
    const reached = Number.isSafeInteger(said?.n) ? said.n : 0;
    await audit('chat-red', null, { length: words.length, reached }, { outcome: took ? 'ok' : 'failed' }).run();
    if (!took) return { error: said?.why === 'rate' ? 'rate' : 'chat-relay' };
    return { ok: true, reached };
  }
  return { error: 'not-found' };
}
