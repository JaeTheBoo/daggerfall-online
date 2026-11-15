// The Discord end of the bot, set from its token alone: what bot-deploy.yml runs as its last step.
//   DISCORD_BOT_TOKEN=... DISCORD_MOD_CHANNEL=<id> DISCORD_PUBLIC_KEY=<hex> DISCORD_INTERACTIONS_URL=<bot>/v1/discord/interactions \
//     BOT_BASE=<bot> CLIENT_SECRET_SET=yes|no node tools/botSetup.mjs
// It points the Interactions Endpoint URL at the bot, writes every command (the game's and the bot's) and checks the
// bot's permissions in the moderators' channel (discordModCommands.mjs discordSetup does those three), then turns on
// the Server Members and Message Content intents. The token is read from the environment and never printed.
import { isMain } from './lib/isMain.mjs';
import { discordSetup, setupReport } from './discordModCommands.mjs';
import { ALL_COMMANDS } from '../server-bot/src/botCommands.js';
import { USER_AGENT } from '../server-bot/src/botRest.js';

const DISCORD_API = 'https://discord.com/api/v10';

/** The application flags for the privileged intents: the full grant (a verified app) and the limited one (under 100 servers). */
export const APP_FLAG = Object.freeze({
  GUILD_MEMBERS: 1 << 14,
  GUILD_MEMBERS_LIMITED: 1 << 15,
  MESSAGE_CONTENT: 1 << 18,
  MESSAGE_CONTENT_LIMITED: 1 << 19,
});

/** Whether the application holds both intents the Gateway asks for, either grant. @param {number} flags */
export function intentsHeld(flags) {
  const members = (flags & (APP_FLAG.GUILD_MEMBERS | APP_FLAG.GUILD_MEMBERS_LIMITED)) !== 0;
  const content = (flags & (APP_FLAG.MESSAGE_CONTENT | APP_FLAG.MESSAGE_CONTENT_LIMITED)) !== 0;
  return members && content;
}

/**
 * Turn on the two limited intents when they are off. Discord lets an application change these flags alone through
 * its API, so the request carries every flag it has plus the two.
 * @param {{ token: string, fetchFn?: (url: string, init: any) => Promise<Response> }} o
 * @returns {Promise<{ changed: boolean }>}
 */
export async function intentsOn({ token, fetchFn = (u, i) => globalThis.fetch(u, i) }) {
  const headers = { 'content-type': 'application/json', authorization: `Bot ${token}`, 'user-agent': USER_AGENT };
  const res = await fetchFn(`${DISCORD_API}/applications/@me`, { headers });
  if (!res.ok) throw new Error(`reading the application's flags: Discord said ${res.status}`);
  const flags = Number((await res.json())?.flags) || 0;
  if (intentsHeld(flags)) return { changed: false };
  const want = flags | APP_FLAG.GUILD_MEMBERS_LIMITED | APP_FLAG.MESSAGE_CONTENT_LIMITED;
  const set = await fetchFn(`${DISCORD_API}/applications/@me`, {
    method: 'PATCH',
    headers,
    body: JSON.stringify({ flags: want }),
  });
  if (!set.ok) {
    const text = (await set.text()).slice(0, 300);
    throw new Error(
      `turning on Server Members and Message Content: Discord said ${set.status}: ${text} - turn both on under Bot, Privileged Gateway Intents`,
    );
  }
  return { changed: true };
}

/**
 * The whole setup. Answers the report's lines and what stops it.
 * @param {{ token: string, channel: string, publicKey: string, url: string, base: string, secretSet: boolean,
 *   terminal?: string, market?: string, fetchFn?: (url: string, init: any) => Promise<Response>,
 *   wait?: (ms: number) => Promise<void> }} o
 */
export async function botSetup(o) {
  const done = await discordSetup({
    token: o.token,
    channel: o.channel,
    publicKey: o.publicKey,
    url: o.url,
    terminal: o.terminal ?? '',
    market: o.market ?? '',
    commands: ALL_COMMANDS,
    ...(o.fetchFn ? { fetchFn: o.fetchFn } : {}),
    ...(o.wait ? { wait: o.wait } : {}),
  });
  const report = setupReport(done, o.url);
  const intents = await intentsOn({ token: o.token, ...(o.fetchFn ? { fetchFn: o.fetchFn } : {}) });
  const lines = [
    ...report.lines,
    `- the Gateway's intents (Server Members, Message Content): ${intents.changed ? 'turned on now' : 'already on'}`,
    o.secretSet
      ? `- panel sign-in: on. Discord must list \`${o.base}/v1/auth/discord/callback\` under OAuth2, Redirects`
      : '- panel sign-in: off until DISCORD_CLIENT_SECRET is among the repository secrets',
  ];
  return { lines, error: report.error };
}

async function main() {
  const env = process.env;
  try {
    const out = await botSetup({
      token: env.DISCORD_BOT_TOKEN ?? '',
      channel: env.DISCORD_MOD_CHANNEL ?? '',
      publicKey: env.DISCORD_PUBLIC_KEY ?? '',
      url: env.DISCORD_INTERACTIONS_URL ?? '',
      base: env.BOT_BASE ?? '',
      secretSet: env.CLIENT_SECRET_SET === 'yes',
      terminal: env.DISCORD_TERMINAL_CHANNEL ?? '',
      market: env.DISCORD_MARKET_CHANNEL ?? '',
    });
    console.log(out.lines.join('\n'));
    if (out.error) {
      console.error(out.error);
      process.exit(1);
    }
  } catch (e) {
    console.error(String(/** @type {any} */ (e)?.message ?? e));
    process.exit(1);
  }
}

if (isMain(import.meta.url)) await main();
