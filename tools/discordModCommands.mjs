// SAFE8 (2026-10-17, the chat safety plan, bible/11-Multiplayer/Chat-Safety-Arc.md section 9): THE BOT'S COMMANDS,
// REGISTERED WITH DISCORD. The account service answers them (server-account/src/discord.js onCommand); Discord has to be
// told they exist. DISCORD-CODE moved their declaration to server-account/src/discordCommands.js, beside the service that
// answers them; this tool writes that list to Discord, and nothing here declares a command.
//
//   DISCORD_APP_ID=<application id> DISCORD_BOT_TOKEN=<bot token> DISCORD_GUILD_ID=<server id> node tools/discordModCommands.mjs
//   ... --print   the commands' JSON alone, nothing sent
//
// The token is read from the environment and never printed.
//
// DISCORD-SETUP (2026-10-17, Mac: "Can you set the discord end up for me"): THE WHOLE DISCORD END, FROM THE TOKEN ALONE -
// what the deploy runs (account-deploy.yml, "Point Discord at the service"), so the bot's token never leaves the
// repository's secrets and no id is typed twice:
//
//   DISCORD_BOT_TOKEN=... DISCORD_MOD_CHANNEL=<channel id> DISCORD_PUBLIC_KEY=<hex> DISCORD_INTERACTIONS_URL=<url> \
//     node tools/discordModCommands.mjs --setup
//
// The application's id and public key are Discord's answer to its own bot (GET /applications/@me), the server is the
// moderators' channel's (GET /channels/<id>), the Interactions Endpoint URL is set only when it differs (PATCH
// /applications/@me - Discord signs a PING to it and keeps the URL only if the service answers), and the commands are
// written over whatever was registered (PUT, Discord's bulk overwrite). A public key in wrangler.toml that is not the
// application's is said before Discord is asked anything of it: every press would be refused as a bad signature, and
// Discord's own refusal of the URL would not say why.
//
// DISCORD-CODE (2026-10-17, Mac: "Do it"): THE WHOLE LIST, AND THE BOT'S HANDS CHECKED. Every command in
// DISCORD_COMMANDS is written, so the server holds exactly the declared list. Then the bot's permissions in the
// moderators' channel are computed the way Discord computes them (channelPermissions: @everyone and the bot's roles,
// Administrator, then the channel's overwrites - @everyone's, its roles', its own) against what the cards need
// (discord.js MOD_CHANNEL_NEEDS); one missing turns the deploy red and is named, where before a card simply never came.
import { isMain } from './lib/isMain.mjs';
import { DISCORD_USER_AGENT, MOD_CHANNEL_NEEDS } from '../server-account/src/discord.js';
import { DISCORD_COMMANDS, MOD_COMMAND, commandLabel } from '../server-account/src/discordCommands.js';
import { TERMINAL_CHANNEL_NAME } from '../server-account/src/pdaTerminal.js';
import { RANK_TRACK_KEYS } from '../src/net/rankLaw.js';
import { RANK_TITLES } from '../server-account/src/ranks.js';

export { DISCORD_COMMANDS, MOD_COMMAND };

const DISCORD_API = 'https://discord.com/api/v10';
/** Discord's PING can reach an instance of the Worker the deploy has not yet replaced (the password-route check's lesson,
 *  account-deploy.yml): the URL is offered this many times, SETUP_RETRY_MS apart, before its refusal is believed. */
export const SETUP_TRIES = 4;
export const SETUP_RETRY_MS = 10_000;
const SNOWFLAKE_RE = /^\d{5,25}$/;
const ADMINISTRATOR = 1n << 3n;
const ALL = (1n << 64n) - 1n;

/** A member's permissions in a channel, as Discord computes them (its Permissions page, compute_base_permissions then
 *  compute_overwrites): @everyone's and the member's roles, Administrator for everything, then the channel's overwrites -
 *  @everyone's, the member's roles' together, the member's own - each denying before it allows. Permissions are strings
 *  on the wire.
 *  @param {{ guildId: string, roles: { id: string, permissions: string }[], memberRoles: string[], userId: string, overwrites: { id: string, type: number, allow: string, deny: string }[] }} a
 *  @returns {bigint} */
export function channelPermissions({ guildId, roles, memberRoles, userId, overwrites }) {
  const of = new Map(roles.map((r) => [r.id, BigInt(r.permissions ?? 0)]));
  let p = of.get(guildId) ?? 0n;
  for (const id of memberRoles) p |= of.get(id) ?? 0n;
  if ((p & ADMINISTRATOR) === ADMINISTRATOR) return ALL;
  const apply = (allow, deny) => {
    p &= ~deny;
    p |= allow;
  };
  const everyone = overwrites.find((o) => o.id === guildId);
  if (everyone) apply(BigInt(everyone.allow), BigInt(everyone.deny));
  let allow = 0n,
    deny = 0n;
  for (const o of overwrites)
    if (o.type === 0 && o.id !== guildId && memberRoles.includes(o.id)) {
      allow |= BigInt(o.allow);
      deny |= BigInt(o.deny);
    }
  apply(allow, deny);
  const own = overwrites.find((o) => o.type === 1 && o.id === userId);
  if (own) apply(BigInt(own.allow), BigInt(own.deny));
  return p;
}

/** What the PDA does across the server, as Discord's permission bits: make its Terminal's channel, pin the card there,
 *  and post its cards and direct messages. A gap here is said, never red: the PDA's other screens still work. */
export const PDA_SERVER_NEEDS = Object.freeze([
  ['Manage Channels', 1n << 4n],
  ['Pin Messages', 1n << 51n],
  ['Send Messages', 1n << 11n],
]);

/** DISCORD-SETUP: the application pointed at `url`, every command written in the server `channel` is in, and the bot's
 *  permissions there read. Answers `{ app, guild, pointed, commands, missing }` (`pointed`: the URL was changed, not
 *  already right; `missing`: what the cards need that the bot lacks there), or throws an Error saying which step Discord
 *  refused and its words - never the token. */
export async function discordSetup({
  token,
  channel,
  publicKey,
  url,
  terminal = '',
  market = '',
  commands = DISCORD_COMMANDS,
  fetchFn = (u, i) => globalThis.fetch(u, i),
  wait = (ms) => new Promise((r) => setTimeout(r, ms)),
}) {
  if (!token) throw new Error('no bot token');
  if (!SNOWFLAKE_RE.test(channel ?? '')) throw new Error(`DISCORD_MOD_CHANNEL is not a channel id: "${channel ?? ''}"`);
  if (!/^[0-9a-f]{64}$/i.test(publicKey ?? '')) throw new Error('DISCORD_PUBLIC_KEY is not a 64-character hex key');
  if (!/^https:\/\/[^\s/]+\/v1\/discord\/interactions$/.test(url ?? ''))
    throw new Error(`not the service's interactions door: "${url ?? ''}"`);
  const call = async (what, path, method = 'GET', body) => {
    const res = await fetchFn(`${DISCORD_API}${path}`, {
      method,
      headers: { 'content-type': 'application/json', authorization: `Bot ${token}`, 'user-agent': DISCORD_USER_AGENT },
      ...(body === undefined ? {} : { body: JSON.stringify(body) }),
    });
    const text = await res.text();
    if (!res.ok) return { error: `${what}: Discord said ${res.status}: ${text.slice(0, 300)}`, status: res.status };
    return { json: text ? JSON.parse(text) : null };
  };
  const got = (r) => {
    if (r.error) throw new Error(r.error);
    return r.json;
  };
  const app = got(await call('reading the application', '/applications/@me'));
  if (!SNOWFLAKE_RE.test(app?.id ?? '')) throw new Error('reading the application: Discord named no application id');
  if (!SNOWFLAKE_RE.test(app?.bot?.id ?? ''))
    throw new Error('reading the application: it has no bot user - add one in the Developer Portal');
  if (String(app.verify_key ?? '').toLowerCase() !== publicKey.toLowerCase()) {
    throw new Error(
      `DISCORD_PUBLIC_KEY is not this application's public key - set it to ${app.verify_key} in server-account/wrangler.toml`,
    );
  }
  // DISCORD-CODE: the first live run's refusal (2026-10-17) - a 404 is no channel at all, where a channel the bot cannot
  // see is a 403: the id copied was another thing's (a server's, a user's, the application's look the same)
  const read = await call(
    "reading the moderators' channel (is the bot in the server, with View Channel there?)",
    `/channels/${channel}`,
  );
  if (read.status === 404)
    throw new Error(
      `reading the moderators' channel: Discord knows no channel ${channel} (404) - DISCORD_MOD_CHANNEL is likely a server's, a user's or the application's id; with Developer Mode on (User Settings, Advanced), right-click the channel itself and Copy Channel ID`,
    );
  const chan = got(read);
  if (!SNOWFLAKE_RE.test(chan?.guild_id ?? ''))
    throw new Error("the moderators' channel is in no server - DISCORD_MOD_CHANNEL must name a server's channel");
  let pointed = false;
  if (app.interactions_endpoint_url !== url) {
    for (let n = 1; ; n++) {
      const r = await call('setting the Interactions Endpoint URL', '/applications/@me', 'PATCH', {
        interactions_endpoint_url: url,
      });
      if (!r.error) break;
      if (n >= SETUP_TRIES) throw new Error(r.error);
      await wait(SETUP_RETRY_MS);
    }
    pointed = true;
  }
  got(
    await call('registering the commands', `/applications/${app.id}/guilds/${chan.guild_id}/commands`, 'PUT', commands),
  );
  const roles = got(await call("reading the server's roles", `/guilds/${chan.guild_id}/roles`));
  const member = got(
    await call("reading the bot's roles in the server", `/guilds/${chan.guild_id}/members/${app.bot.id}`),
  );
  const have = channelPermissions({
    guildId: chan.guild_id,
    roles: roles ?? [],
    memberRoles: member?.roles ?? [],
    userId: app.bot.id,
    overwrites: chan.permission_overwrites ?? [],
  });
  const missing = MOD_CHANNEL_NEEDS.filter(([, bit]) => (have & bit) !== bit).map(([name]) => name);
  const base = channelPermissions({
    guildId: chan.guild_id,
    roles: roles ?? [],
    memberRoles: member?.roles ?? [],
    userId: app.bot.id,
    overwrites: [],
  });
  const pdaMissing = PDA_SERVER_NEEDS.filter(([, bit]) => (base & bit) !== bit).map(([name]) => name);
  const activity = await activityEntry(call, app.id);
  const courier = activity.on
    ? await courierActivities(call, {
        guildId: chan.guild_id,
        roles: roles ?? [],
        botRoles: member?.roles ?? [],
        botId: app.bot.id,
        terminal,
      })
    : null;
  return {
    app: app.id,
    guild: chan.guild_id,
    pointed,
    commands: commands.map((c) => c.name),
    missing,
    pdaMissing,
    activity,
    ...(courier ? { courier } : {}),
    ...(SNOWFLAKE_RE.test(market)
      ? {
          ranks: await rankNeeds(call, {
            guildId: chan.guild_id,
            roles: roles ?? [],
            botRoles: member?.roles ?? [],
            botId: app.bot.id,
            market,
          }),
        }
      : {}),
  };
}

/** What the rank board needs in the market channel, as Discord's permission bits. */
export const RANK_CHANNEL_NEEDS = Object.freeze([
  ['View Channel', 1n << 10n],
  ['Send Messages', 1n << 11n],
  ['Pin Messages', 1n << 51n],
]);

/**
 * THE RANKS' NEEDS (server-account/src/ranks.js): the board's permissions in the market channel, Manage Roles across
 * the server for the tier roles, and every tier role already in the server standing below the bot's own highest role,
 * since Discord lets a bot give only roles beneath it. Answers what is missing; never red.
 */
export async function rankNeeds(call, { guildId, roles, botRoles, botId, market }) {
  const read = await call('reading the market channel', `/channels/${market}`);
  if (read.error) return { unread: read.error };
  const overwrites = read.json?.permission_overwrites ?? [];
  const inChannel = channelPermissions({ guildId, roles, memberRoles: botRoles, userId: botId, overwrites });
  const inServer = channelPermissions({ guildId, roles, memberRoles: botRoles, userId: botId, overwrites: [] });
  const channelMissing = RANK_CHANNEL_NEEDS.filter(([, bit]) => (inChannel & bit) !== bit).map(([name]) => name);
  const rolesMissing = (inServer & MANAGE_ROLES) === MANAGE_ROLES ? [] : ['Manage Roles'];
  const top = Math.max(0, ...roles.filter((r) => botRoles.includes(r.id)).map((r) => Number(r.position) || 0));
  const titles = new Set(RANK_TRACK_KEYS.flatMap((t) => RANK_TITLES[t]));
  const above = roles.filter((r) => titles.has(r.name) && (Number(r.position) || 0) >= top).map((r) => r.name);
  return { channelMissing, rolesMissing, above };
}

/** The deploy's line on the ranks. @param {any} r */
function ranksLine(r) {
  if (r.unread) return `- the ranks: the market channel could not be read - ${r.unread}`;
  const gaps = [
    ...(r.channelMissing.length
      ? [`the bot lacks ${r.channelMissing.join(', ')} in the market channel, so the board is not kept`]
      : []),
    ...(r.rolesMissing.length ? ['the bot lacks Manage Roles across the server, so no tier role is given'] : []),
    ...(r.above.length
      ? [
          `${r.above.join(', ')} ${r.above.length === 1 ? 'stands' : 'stand'} above the bot's role - move the bot's role above ${r.above.length === 1 ? 'it' : 'them'}`,
        ]
      : []),
  ];
  return gaps.length
    ? `- the ranks: ${gaps.join('; ')}`
    : '- the ranks: the bot can keep the board in the market channel and give the tier roles';
}

/** Use Activities: what Discord asks of a member to open an Activity in a channel. */
export const USE_ACTIVITIES = 1n << 39n;
const MANAGE_ROLES = 1n << 28n;

/**
 * THE COURIER'S DOOR TO THE ACTIVITY. Its "Open the journal" press opens the Activity in the Courier's own channel, and
 * Discord refuses a member without Use Activities there. The service makes that channel read-only (pdaTerminal.js), so
 * when @everyone lacks Use Activities there, its overwrite is given that one bit, every other bit kept. Granting it
 * needs Manage Roles and Use Activities of the bot; a bot without them is said, never red.
 * Answers `{ channel, open, granted }`, or `{ channel: null }` with no Courier found, or `{ open: false, why }`.
 */
export async function courierActivities(call, { guildId, roles, botRoles, botId, terminal = '' }) {
  let chan;
  if (SNOWFLAKE_RE.test(terminal)) {
    const r = await call("reading the Courier's channel", `/channels/${terminal}`);
    if (r.error) return { channel: terminal, open: false, why: r.error };
    chan = r.json;
  } else {
    const list = await call("reading the server's channels", `/guilds/${guildId}/channels`);
    if (list.error) return { channel: null, open: false, why: list.error };
    chan = (Array.isArray(list.json) ? list.json : []).find((c) => c?.type === 0 && c?.name === TERMINAL_CHANNEL_NAME);
    if (!chan) return { channel: null };
  }
  const overwrites = chan?.permission_overwrites ?? [];
  const everyone = channelPermissions({ guildId, roles, memberRoles: [], userId: '', overwrites });
  if ((everyone & USE_ACTIVITIES) === USE_ACTIVITIES) return { channel: chan.id, open: true, granted: false };
  // Discord asks Manage Roles in the channel, and the bit granted in the server: the channel's own deny does not count
  const botAt = (/** @type {any[]} */ over) =>
    channelPermissions({ guildId, roles, memberRoles: botRoles, userId: botId, overwrites: over });
  const lacks = [
    ...((botAt(overwrites) & MANAGE_ROLES) === MANAGE_ROLES ? [] : ['Manage Roles']),
    ...((botAt([]) & USE_ACTIVITIES) === USE_ACTIVITIES ? [] : ['Use Activities']),
  ];
  if (lacks.length) return { channel: chan.id, open: false, lacks };
  const was = overwrites.find((o) => o.id === guildId && o.type === 0);
  const r = await call(
    "giving @everyone Use Activities in the Courier's channel",
    `/channels/${chan.id}/permissions/${guildId}`,
    'PUT',
    {
      type: 0,
      allow: String(BigInt(was?.allow ?? 0) | USE_ACTIVITIES),
      deny: String(BigInt(was?.deny ?? 0) & ~USE_ACTIVITIES),
    },
  );
  return r.error ? { channel: chan.id, open: false, why: r.error } : { channel: chan.id, open: true, granted: true };
}

/** The deploy's line on the Courier's door to the Activity. @param {any} c */
function courierLine(c) {
  if (!c.channel && !c.why)
    return `- the Courier: no #${TERMINAL_CHANNEL_NAME} channel yet - the service makes it, and the next deploy checks it`;
  if (c.open)
    return `- the Courier: everyone may open the journal in its channel${c.granted ? ' (Use Activities given to @everyone there now)' : ''}`;
  const fix = c.lacks
    ? `the bot lacks ${c.lacks.join(', ')} to give it - give its role ${c.lacks.length === 1 ? 'that permission' : 'those permissions'}`
    : `Discord refused: ${c.why}`;
  return `- the Courier: members without Use Activities cannot open the journal from its card - ${fix}; or tick Use Activities for @everyone in the channel's Permissions`;
}

/** The journal's Activity's entry in the App Launcher: its name and words. */
export const ENTRY_NAME = 'journal';
export const ENTRY_DESCRIPTION = 'Open your DFO Online journal and the Eltheric Ocean.';
/**
 * THE ACTIVITY'S LAUNCHER ENTRY. Discord makes it (a global command of type 4, PRIMARY_ENTRY_POINT, launched by Discord
 * itself) when a person turns Activities on in the Developer Portal, which no API can do. The deploy finds it among the
 * global commands and gives it the journal's name; it never makes one, and never touches another global command.
 * Answers `{ on, renamed, id }`, or `{ on: false }` when Activities are off or the list could not be read.
 */
export async function activityEntry(call, appId) {
  const list = await call('reading the global commands', `/applications/${appId}/commands`);
  if (list.error) return { on: false, unread: true };
  const entry = (Array.isArray(list.json) ? list.json : []).find((c) => c?.type === 4);
  if (!entry) return { on: false };
  if (entry.name === ENTRY_NAME && entry.description === ENTRY_DESCRIPTION)
    return { on: true, renamed: false, id: entry.id };
  const r = await call("naming the Activity's launcher entry", `/applications/${appId}/commands/${entry.id}`, 'PATCH', {
    name: ENTRY_NAME,
    description: ENTRY_DESCRIPTION,
  });
  return { on: true, renamed: !r.error, id: entry.id, ...(r.error ? { why: r.error } : {}) };
}

/** What the deploy says of a setup: its lines, and what stops it (`error` - the deploy goes red on it): the cards'
 *  permissions the bot lacks in the moderators' channel. @param {{ app: string, guild: string, pointed: boolean, commands: string[], missing: string[] }} done @param {string} url */
export function setupReport(done, url) {
  const lines = [
    `- the Interactions Endpoint URL: \`${url}\` (${done.pointed ? 'set now' : 'already set'})`,
    `- the commands: ${done.commands.map((n) => commandLabel(DISCORD_COMMANDS.find((c) => c.name === n) ?? { name: n })).join(', ')}, written in server ${done.guild} for application ${done.app}`,
    done.pdaMissing?.length
      ? `- the PDA: the bot lacks ${done.pdaMissing.join(', ')} across the server - the Terminal is not made or pinned until it has them (or DISCORD_TERMINAL_CHANNEL names a channel it can post in)`
      : '- the PDA: the bot can make, post and pin its Terminal',
    done.activity?.on
      ? `- the journal's Activity: on, launched as \`/${ENTRY_NAME}\` and from the App Launcher${done.activity.renamed ? ' (named now)' : ''}${done.activity.why ? ` - ${done.activity.why}` : ''}`
      : `- the journal's Activity: off. A person turns it on once in the Developer Portal (no API can): Activities, Settings, Enable Activities, with Web, iOS and Android ticked; then Activities, URL Mappings, \`/\` to \`${String(
          url,
        )
          .replace(/^https:\/\//, '')
          .replace(/\/v1\/discord\/interactions$/, '')}\`. The next deploy names its launcher entry.`,
    ...(done.courier ? [courierLine(done.courier)] : []),
    ...(done.ranks ? [ranksLine(done.ranks)] : []),
  ];
  if (!done.missing.length)
    return {
      lines: [...lines, "- the bot's permissions in the moderators' channel: everything the cards need"],
      error: null,
    };
  return {
    lines,
    error: `the bot lacks ${done.missing.join(', ')} in the moderators' channel - give its role ${done.missing.length === 1 ? 'that permission' : 'those permissions'} there (the channel's settings, Permissions), or no case card can be posted`,
  };
}

async function main() {
  if (process.argv.includes('--print')) {
    console.log(JSON.stringify(DISCORD_COMMANDS, null, 2));
    return;
  }
  if (process.argv.includes('--setup')) {
    const {
      DISCORD_BOT_TOKEN: token,
      DISCORD_MOD_CHANNEL: channel,
      DISCORD_PUBLIC_KEY: publicKey,
      DISCORD_INTERACTIONS_URL: url,
      DISCORD_TERMINAL_CHANNEL: terminal = '',
      DISCORD_MARKET_CHANNEL: market = '',
    } = process.env;
    try {
      const report = setupReport(await discordSetup({ token, channel, publicKey, url, terminal, market }), url);
      console.log(report.lines.join('\n'));
      if (report.error) {
        console.error(report.error);
        process.exit(1);
      }
    } catch (e) {
      console.error(String(e?.message ?? e));
      process.exit(1);
    }
    return;
  }
  const { DISCORD_APP_ID: app, DISCORD_BOT_TOKEN: token, DISCORD_GUILD_ID: guild } = process.env;
  if (!/^\d{5,25}$/.test(app ?? '') || !/^\d{5,25}$/.test(guild ?? '') || !token) {
    console.error('Set DISCORD_APP_ID, DISCORD_GUILD_ID and DISCORD_BOT_TOKEN (see the header).');
    process.exit(2);
  }
  const res = await fetch(`https://discord.com/api/v10/applications/${app}/guilds/${guild}/commands`, {
    method: 'PUT',
    headers: { 'content-type': 'application/json', authorization: `Bot ${token}`, 'user-agent': DISCORD_USER_AGENT }, // AUDIT SAFE DISCORD-10
    body: JSON.stringify(DISCORD_COMMANDS),
  });
  const text = await res.text();
  if (!res.ok) {
    console.error(`Discord said ${res.status}: ${text}`);
    process.exit(1);
  }
  console.log(`${DISCORD_COMMANDS.map(commandLabel).join(', ')} registered in guild ${guild}.`);
}

if (isMain(import.meta.url)) await main();
