// @ts-check
// Discord's interactions: every slash command, button press, menu choice and form the application receives. The bot
// checks Discord's signature, answers what it owns, and passes the rest unchanged to the account service, which
// checks the same signature over the same bytes and answers as it always has.

import { BOT_COMMAND_NAMES, BOT_COMPONENT_PREFIX } from './botCommands.js';
import { discordSigned } from './botCrypto.js';
import { fail, json, readCapped } from './botHttp.js';
import { panelUrl } from './botAuth.js';
import { EPHEMERAL, REPLY, TYPE, privateReply } from './botKit.js';
import { commandOwner, serverModule } from './botRegistry.js';
import { moduleOf } from '../../src/bot/botModules.js';

export { EPHEMERAL, REPLY, TYPE, privateReply };

/** Discord's interactions are small; anything past this is not one. */
export const INTERACTION_MAX = 32 * 1024;
export const INTERACTION_PATH = '/v1/discord/interactions';

/** Whether the bot answers this interaction itself. @param {any} i */
export function ownedByBot(i) {
  if (i?.type === TYPE.COMMAND || i?.type === TYPE.AUTOCOMPLETE)
    return BOT_COMMAND_NAMES.has(String(i?.data?.name ?? ''));
  if (i?.type === TYPE.COMPONENT || i?.type === TYPE.MODAL) {
    return String(i?.data?.custom_id ?? '').startsWith(BOT_COMPONENT_PREFIX);
  }
  return false;
}

/**
 * POST /v1/discord/interactions.
 * @param {import('./botKit.js').BotCtx & { nowS: number }} ctx @param {Request} request
 */
export async function interactionRoute(ctx, request) {
  if (request.method !== 'POST') return fail('method', 405);
  const bytes = await readCapped(request, INTERACTION_MAX);
  if (!bytes) return fail('too-large', 413);
  const sig = request.headers.get('x-signature-ed25519');
  const timestamp = request.headers.get('x-signature-timestamp');
  if (!(await discordSigned(String(ctx.env.DISCORD_PUBLIC_KEY ?? ''), bytes, sig, timestamp, ctx.nowS))) {
    return fail('signature', 401);
  }
  let i;
  try {
    i = JSON.parse(new TextDecoder().decode(bytes));
  } catch {
    return fail('body', 400);
  }
  if (!i || typeof i !== 'object') return fail('body', 400);
  if (i.type === TYPE.PING) return json({ type: REPLY.PONG });
  if (ownedByBot(i)) return json(await answer(ctx, i));
  return forward(ctx.env, bytes, /** @type {string} */ (sig), /** @type {string} */ (timestamp));
}

/** @param {import('./botKit.js').BotCtx} ctx @param {any} i */
async function answer(ctx, i) {
  if (i.type === TYPE.COMMAND && i.data?.name === 'panel') {
    const panel = panelUrl(ctx.env);
    if (!panel) return privateReply('The panel is not set up yet.');
    if (/^\d{5,25}$/.test(String(i.guild_id ?? ''))) panel.hash = `g=${i.guild_id}`;
    return privateReply('Sign in with Discord to manage the bot for this server.', [
      { type: 1, components: [{ type: 2, style: 5, label: 'Open the panel', url: panel.toString() }] },
    ]);
  }
  const guildId = String(i.guild_id ?? '');
  const isCommand = i.type === TYPE.COMMAND || i.type === TYPE.AUTOCOMPLETE;
  const words = isCommand
    ? []
    : String(i.data?.custom_id ?? '')
        .slice(BOT_COMPONENT_PREFIX.length)
        .split(':');
  const mod = isCommand ? commandOwner(String(i.data?.name ?? '')) : serverModule(words[0] ?? '');
  if (!mod || !/^\d{5,25}$/.test(guildId)) return privateReply('That is not something this bot knows yet.');
  const found = await ctx.config(guildId, mod.id);
  if (!found?.enabled) {
    const title = moduleOf(mod.id)?.title ?? mod.id;
    return privateReply(`${title} is off in this server. A manager can turn it on in the panel.`);
  }
  if (isCommand && mod.command) return mod.command(ctx, i, found.config);
  if (!isCommand && mod.component) return mod.component(ctx, i, words.slice(1), found.config);
  return privateReply('That is not something this bot knows yet.');
}

/**
 * Hand an interaction to the account service through its binding, with the bytes and signature Discord sent. The
 * address used is the service's public one, because it builds links from the address it was called on.
 * @param {any} env @param {Uint8Array} bytes @param {string} sig @param {string} timestamp
 */
async function forward(env, bytes, sig, timestamp) {
  const base = String(env.ACCOUNTS_URL ?? '').replace(/\/+$/, '');
  if (!env.ACCOUNTS || typeof env.ACCOUNTS.fetch !== 'function' || !/^https:\/\//.test(base)) {
    return json(privateReply("The game's moderation cannot be reached right now."));
  }
  try {
    const res = await env.ACCOUNTS.fetch(
      new Request(`${base}${INTERACTION_PATH}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', 'x-signature-ed25519': sig, 'x-signature-timestamp': timestamp },
        body: bytes,
      }),
    );
    const body = await res.text();
    return new Response(body, { status: res.status, headers: { 'content-type': 'application/json' } });
  } catch (e) {
    console.warn(`[bot] the account service did not answer an interaction: ${/** @type {any} */ (e)?.name ?? 'error'}`);
    return json(privateReply("The game's moderation cannot be reached right now."));
  }
}
