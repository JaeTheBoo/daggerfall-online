// @ts-check
// Linking a game account with Discord's sign-in. The game asks the account service for an address carrying a sealed
// state; here the bot signs the person in with Discord, shows both names on a page of its own, and only when they
// press Link hands the state and Discord's token to the account service, which asks Discord whose token it is. The
// page is the defence against a link sent to someone else: no one is linked without seeing whose account it is.

import { randomToken, sha256Hex } from './botCrypto.js';
import { readCapped } from './botHttp.js';

/** How long a link waits on its confirm page. */
export const LINK_TICKET_TTL_S = 300;
const STATE_RE = /^[A-Za-z0-9_-]{40,600}$/;

/** @param {string} text */
const html = (text) => text.replace(/[&<>"']/g, (char) => `&#${char.charCodeAt(0)};`);

/** A small page of the bot's own, styled inline, that runs no script. @param {string} title @param {string} body @param {number} [status] */
export function page(title, body, status = 200) {
  return new Response(
    `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${html(title)}</title><style>
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0e1013;color:#e9e4d9;font:16px/1.5 system-ui,sans-serif}
main{max-width:440px;margin:16px;padding:24px;border:2px solid #2b323b;background:#171b21}
h1{font-size:22px;margin:0 0 12px;color:#c08a3e}p{margin:0 0 12px}
button{font:inherit;padding:8px 18px;border:2px solid #c08a3e;background:#2b323b;color:#e9e4d9;cursor:pointer}
</style></head><body><main><h1>${html(title)}</h1>${body}</main></body></html>`,
    {
      status,
      headers: {
        'content-type': 'text/html; charset=utf-8',
        'cache-control': 'no-store',
        'content-security-policy':
          "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'",
        'referrer-policy': 'no-referrer',
      },
    },
  );
}

/** @param {string} words */
const para = (words) => `<p>${html(words)}</p>`;

const START_AGAIN = 'Start again from the launcher or the website.';

/** Why a link stopped, in the person's words. */
const REFUSED = Object.freeze({
  'login-off': 'Discord sign-in is not set up yet.',
  rate: 'Too many tries. Wait a minute.',
  denied: 'You did not allow the sign-in on Discord.',
  discord: 'Discord did not answer.',
  'discord-taken': 'This Discord account is linked to another DFO account. Unlink it there first.',
});

/** A link that cannot go on: a page that says why. @param {string} error */
export const linkRefused = (error) =>
  page(
    'The link was not made',
    `${para(REFUSED[/** @type {keyof typeof REFUSED} */ (error)] ?? 'This link has run out.')}${para(START_AGAIN)}`,
    400,
  );

/** The state a link starts with, when well formed. @param {URL} url */
export const linkStateOf = (url) => {
  const state = url.searchParams.get('state') ?? '';
  return STATE_RE.test(state) ? state : '';
};

/**
 * Ask the account service, through its binding, about a link.
 * @param {any} env @param {'peek' | 'finish'} step @param {any} body
 */
async function askAccounts(env, step, body) {
  const base = String(env.ACCOUNTS_URL ?? '').replace(/\/+$/, '');
  if (!env.ACCOUNTS || typeof env.ACCOUNTS.fetch !== 'function' || !/^https:\/\//.test(base)) return null;
  try {
    const res = await env.ACCOUNTS.fetch(
      new Request(`${base}/v1/discord/link/${step}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(body),
      }),
    );
    return await res.json().catch(() => null);
  } catch {
    return null;
  }
}

/**
 * After Discord's sign-in, for a link: the confirm page, with a one-use ticket that carries the rest.
 * @param {{ env: any, db: any, nowS: number }} ctx @param {string} linkState @param {string} accessToken
 * @param {{ username: string, globalName: string }} user @param {() => Promise<void>} revoke
 */
export async function confirmPage(ctx, linkState, accessToken, user, revoke) {
  const peek = await askAccounts(ctx.env, 'peek', { state: linkState });
  if (!peek?.name) {
    await revoke();
    return linkRefused('state');
  }
  const ticket = randomToken(32);
  const discordName = user.globalName || user.username;
  await ctx.db
    .prepare(
      'INSERT INTO link_tickets (ticket_hash, link_state, access_token, discord_name, account_name, created_at) VALUES (?, ?, ?, ?, ?, ?)',
    )
    .bind(await sha256Hex(ticket), linkState, accessToken, discordName, String(peek.name), ctx.nowS)
    .run();
  return page(
    'Link your Discord',
    `${para(`Link the Discord account ${discordName} to the DFO Online account ${peek.name}?`)}${para('Link only your own account.')}
<form method="post" action="/v1/link/confirm"><input type="hidden" name="ticket" value="${html(ticket)}"><button type="submit">Link</button></form>`,
  );
}

/**
 * POST /v1/link/confirm: the person pressed Link. The ticket is used once whatever happens, and Discord's token is
 * revoked once the account service has asked Discord about it.
 * @param {{ env: any, db: any, nowS: number, revoke: (token: string) => Promise<void> }} ctx @param {Request} request
 */
export async function confirmLink(ctx, request) {
  const bytes = await readCapped(request, 4096);
  const ticket = new URLSearchParams(new TextDecoder().decode(bytes ?? new Uint8Array())).get('ticket') ?? '';
  if (!/^[A-Za-z0-9_-]{40,64}$/.test(ticket)) return linkRefused('ticket');
  const row = await ctx.db
    .prepare('DELETE FROM link_tickets WHERE ticket_hash = ? RETURNING link_state, access_token, created_at')
    .bind(await sha256Hex(ticket))
    .first();
  if (!row || ctx.nowS - Number(row.created_at) > LINK_TICKET_TTL_S) return linkRefused('ticket');
  const done = await askAccounts(ctx.env, 'finish', { state: row.link_state, accessToken: row.access_token });
  await ctx.revoke(String(row.access_token));
  if (!done?.ok)
    return done?.error === 'banned'
      ? page('The link was not made', para('This account is barred.'), 400)
      : linkRefused(done?.error === 'discord-taken' ? 'discord-taken' : 'finish');
  return page('Linked', para(`Your Discord ${done.name} is linked to ${done.account}. You can close this page.`));
}

/**
 * Links nobody confirmed: drop their tickets and revoke the Discord tokens they held.
 * @param {{ db: any, nowS: number, revoke: (token: string) => Promise<void> }} ctx
 */
export async function sweepLinks(ctx) {
  const { results } = await ctx.db
    .prepare('DELETE FROM link_tickets WHERE created_at < ? RETURNING access_token')
    .bind(ctx.nowS - LINK_TICKET_TTL_S)
    .all();
  await Promise.all((results ?? []).map((/** @type {any} */ row) => ctx.revoke(String(row.access_token))));
}
