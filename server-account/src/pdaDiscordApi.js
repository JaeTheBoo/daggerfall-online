// @ts-check
// The bot's own calls to Discord's API, with its token: posting and editing its cards, opening a DM, finding or making
// its channels and roles. One door, so every call carries the User-Agent Discord asks for, a timeout, and an answer
// that says whether to try again. Never throws, and never puts the token in a log line.

/** Discord's API. */
export const DISCORD_API = 'https://discord.com/api/v10';
/** How long the service waits on Discord's API, ms. */
export const DISCORD_POST_MS = 8000;
import { DISCORD_USER_AGENT } from './discordLaw.js';

export { DISCORD_USER_AGENT };

/** Whether the bot can call Discord at all: its token is set. @param {any} env */
export const botOn = (env) => typeof env?.DISCORD_BOT_TOKEN === 'string' && env.DISCORD_BOT_TOKEN.length > 0;

/**
 * One call. Answers `{ ok: true, json }`, or `{ ok: false, status, code, down }` where `down` means try later (Discord
 * unreachable, rate-limited or erring) and a 4xx is Discord's refusal of this call for good. `code` is Discord's own
 * error code where it gave one (50007: that user takes no DMs).
 * @param {any} env @param {(url: string, init: any) => Promise<Response>} fetchFn
 * @param {string} method @param {string} path @param {any} [payload]
 * @returns {Promise<{ ok: true, json: any } | { ok: false, status: number, code: number, down: boolean }>}
 */
export async function discordApi(env, fetchFn, method, path, payload) {
  return send(env, fetchFn, method, path, payload === undefined ? {} : { json: payload });
}

/**
 * One message posted with files: the message as `payload_json` and each file as `files[n]`, the multipart form Discord
 * takes an attachment in. Answers as discordApi does.
 * @param {any} env @param {(url: string, init: any) => Promise<Response>} fetchFn @param {string} path @param {any} payload
 * @param {ReadonlyArray<{ name: string, type: string, bytes: Uint8Array }>} files
 */
export async function discordUpload(env, fetchFn, path, payload, files) {
  const form = new globalThis.FormData();
  form.append('payload_json', JSON.stringify(payload));
  files.forEach((file, i) => form.append(`files[${i}]`, new globalThis.Blob([file.bytes], { type: file.type }), file.name));
  return send(env, fetchFn, 'POST', path, { form });
}

/**
 * @param {any} env @param {(url: string, init: any) => Promise<Response>} fetchFn @param {string} method @param {string} path
 * @param {{ json?: any, form?: globalThis.FormData }} body
 * @returns {Promise<{ ok: true, json: any } | { ok: false, status: number, code: number, down: boolean }>}
 */
async function send(env, fetchFn, method, path, body) {
  if (!botOn(env)) return { ok: false, status: 0, code: 0, down: true };
  try {
    const res = await fetchFn(`${DISCORD_API}${path}`, {
      method,
      headers: {
        authorization: `Bot ${env.DISCORD_BOT_TOKEN}`,
        'user-agent': DISCORD_USER_AGENT,
        ...('json' in body ? { 'content-type': 'application/json' } : {}),
      },
      ...('json' in body ? { body: JSON.stringify(body.json) } : body.form ? { body: body.form } : {}),
      signal: AbortSignal.timeout(DISCORD_POST_MS),
    });
    const textBody = await res.text().catch(() => '');
    let json = null;
    try {
      json = textBody ? JSON.parse(textBody) : null;
    } catch {
      json = null;
    }
    if (res.ok) return { ok: true, json };
    const down = res.status === 429 || res.status >= 500;
    if (!down) console.warn(`[pda] Discord refused ${method} ${path.replace(/\d{5,}/g, '#')}: ${res.status}`);
    return { ok: false, status: res.status, code: Number(json?.code) || 0, down };
  } catch (e) {
    console.warn('[pda] Discord unreachable:', /** @type {any} */ (e)?.message ?? e);
    return { ok: false, status: 0, code: 0, down: true };
  }
}

/** Discord's code for "this user takes no direct messages from this bot". */
export const CANNOT_DM = 50007;

/**
 * The answer to an interaction, drawn after Discord was told the PDA is working: the original response edited through
 * the interaction's own token (no bot token needed; it lives fifteen minutes). Answers whether Discord took it.
 * @param {(url: string, init: any) => Promise<Response>} fetchFn @param {string} appId @param {string} token @param {any} data
 */
export const editOriginal = (fetchFn, appId, token, data) => lateAnswer(fetchFn, appId, token, data, 'PATCH');

/**
 * A late answer as a new message under the interaction, by its own token: a private refusal to a press that kept its
 * card, which must reach the presser alone and leave the card as it was.
 * @param {(url: string, init: any) => Promise<Response>} fetchFn @param {string} appId @param {string} token @param {any} data
 */
export const followUp = (fetchFn, appId, token, data) => lateAnswer(fetchFn, appId, token, data, 'POST');

/** @param {(url: string, init: any) => Promise<Response>} fetchFn @param {string} appId @param {string} token @param {any} data @param {'PATCH'|'POST'} method */
async function lateAnswer(fetchFn, appId, token, data, method) {
  if (!/^\d{5,25}$/.test(String(appId)) || typeof token !== 'string' || !token) return false;
  try {
    const res = await fetchFn(`${DISCORD_API}/webhooks/${appId}/${encodeURIComponent(token)}${method === 'PATCH' ? '/messages/@original' : ''}`, {
      method,
      headers: { 'content-type': 'application/json', 'user-agent': DISCORD_USER_AGENT },
      body: JSON.stringify(data),
      signal: AbortSignal.timeout(DISCORD_POST_MS),
    });
    if (!res.ok) console.warn(`[pda] Discord refused a late answer: ${res.status}`);
    return res.ok;
  } catch (e) {
    console.warn('[pda] a late answer did not reach Discord:', /** @type {any} */ (e)?.message ?? e);
    return false;
  }
}
