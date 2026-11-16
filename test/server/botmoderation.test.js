import { test } from 'node:test';
import assert from 'node:assert/strict';

import { handle, tick } from '../../server-bot/src/botWorker.js';
import { createDispatcher } from '../../server-bot/src/botDispatch.js';
import { writeConfig } from '../../server-bot/src/botStore.js';
import { sha256Hex } from '../../server-bot/src/botCrypto.js';
import { ALL_COMMANDS } from '../../server-bot/src/botCommands.js';
import { MODERATION_COMMANDS } from '../../server-bot/src/botModeration.js';
import { validate } from '../../src/bot/botConfigLaw.js';
import { MODERATION_SHAPE } from '../../src/bot/moderationShape.js';
import {
  ADMIN_ROLE,
  BOT_ROLE,
  GUILD,
  LOG_CHANNEL,
  MEMBER,
  MOD,
  MOD_ROLE,
  OWNER,
  TARGET,
  TEXT_CHANNEL,
  botDb,
  botEnv,
  exec,
  fakeAccounts,
  fakeGatewayNs,
  guildDiscord,
  guildWithRanks,
  interactionFrom,
  interactionKeys,
} from '../botRig.mjs';

const MODERATE = String(1n << 40n);
const ALL = String((1n << 53n) - 1n);

/** A bot in one server with moderation on and its settings as given. */
async function standModeration({ config = {}, enabled = true } = {}) {
  const db = botDb();
  const discord = guildDiscord();
  const keys = await interactionKeys();
  const gw = fakeGatewayNs();
  const env = botEnv({ BOT_DB: db, GATEWAY: gw.ns, ACCOUNTS: fakeAccounts().binding, DISCORD_PUBLIC_KEY: keys.publicKeyHex });
  await createDispatcher({ db, now: () => Date.now() }).dispatch('GUILD_CREATE', guildWithRanks());
  const checked = validate(MODERATION_SHAPE.schema, { logChannel: LOG_CHANNEL, ...config });
  assert.equal(checked.ok, true, JSON.stringify(checked.errors));
  await writeConfig(db, { guildId: GUILD, moduleId: 'moderation', config: checked.value, enabled, rev: 0, by: OWNER, nowS: Math.floor(Date.now() / 1000) });
  const real = globalThis.fetch;
  globalThis.fetch = discord.fetchFn;
  const x = exec();
  /** Send an interaction and wait for the work after the answer. */
  const send = async (interaction) => {
    const res = await handle(await keys.signed(interaction), env, x);
    const body = await res.json();
    await x.settle();
    return body;
  };
  /** The words the bot drew last, whether in the answer or after a deferral. */
  const said = (body) => body.data?.content ?? discord.state.edits.filter((e) => e.original).at(-1)?.content ?? '';
  const panelToken = async (userId) => {
    const token = `panel-token-${userId}-000000000000000000`;
    const nowS = Math.floor(Date.now() / 1000);
    db._raw.prepare('INSERT INTO panel_sessions VALUES (?, ?, ?, ?, ?)').run(await sha256Hex(token), userId, JSON.stringify({ id: userId, username: `user${userId.slice(-2)}`, globalName: '' }), nowS, nowS);
    return token;
  };
  const panel = (token, path, init = {}) =>
    handle(new Request(`https://bot.test${path}`, { ...init, headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' } }), env, x);
  const cases = () => db._raw.prepare('SELECT * FROM mod_cases ORDER BY case_no').all();
  return { db, discord, env, send, said, x, cases, panelToken, panel, restore: () => (globalThis.fetch = real) };
}

const member = (userId, name) => ({ type: 6, name: 'member', value: userId, resolved: name });
const asMod = (name, options, extra = {}) =>
  interactionFrom(MOD, { perms: MODERATE, roles: [MOD_ROLE], name, options, resolved: { users: { [TARGET]: { id: TARGET, username: 'target' } } }, ...extra });

test('moderation: the commands are declared once, each behind its Discord permission, and written with the rest', () => {
  const names = MODERATION_COMMANDS.map((c) => c.name);
  for (const name of ['warn', 'timeout', 'untimeout', 'kick', 'ban', 'unban', 'note', 'cases', 'unwarn', 'purge', 'slowmode', 'lock', 'unlock']) {
    assert.ok(names.includes(name), name);
  }
  for (const c of MODERATION_COMMANDS) assert.match(c.default_member_permissions, /^\d+$/);
  assert.ok(ALL_COMMANDS.some((c) => c.name === 'ban'));
});

test('moderation: a warning is answered after a deferral, numbered, told to the member and posted in the log', async () => {
  const bot = await standModeration();
  try {
    const body = await bot.send(asMod('warn', [member(TARGET), { type: 3, name: 'reason', value: 'spam' }]));
    assert.deepEqual([body.type, body.data.flags], [5, 64]);
    assert.match(bot.said(body), /target was warned\. Case 1\./);
    const [row] = bot.cases();
    assert.deepEqual([row.case_no, row.action, row.user_id, row.mod_id, row.reason, row.active], [1, 'warn', TARGET, MOD, 'spam', 1]);
    assert.equal(bot.discord.state.dms[0].to, TARGET);
    const log = bot.discord.state.posts.find((p) => p.channel === LOG_CHANNEL);
    assert.equal(log.embeds[0].title, 'Case 1 | Warning');
    assert.deepEqual(log.allowed_mentions, { parse: [] });
  } finally {
    bot.restore();
  }
});

test('moderation: Discord\'s own permission is checked, not just the command\'s look', async () => {
  const bot = await standModeration();
  try {
    const body = await bot.send(interactionFrom(MEMBER, { perms: '0', name: 'warn', options: [member(TARGET)] }));
    assert.match(bot.said(body), /lack the Discord permission/);
    assert.equal(bot.cases().length, 0);
  } finally {
    bot.restore();
  }
});

test('moderation: no one acts on the owner, themselves, or a member at or above their highest role or the bot\'s', async () => {
  const bot = await standModeration();
  try {
    assert.match(bot.said(await bot.send(asMod('warn', [member(OWNER)]))), /server owner/);
    assert.match(bot.said(await bot.send(asMod('warn', [member(MOD)]))), /yourself/);
    bot.discord.state.members.get(TARGET).roles = [ADMIN_ROLE];
    assert.match(bot.said(await bot.send(asMod('warn', [member(TARGET)]))), /not below yours/);
    const asOwner = interactionFrom(OWNER, { perms: ALL, name: 'kick', options: [member(TARGET)] });
    assert.match(bot.said(await bot.send(asOwner)), /not below the bot's/);
    assert.equal(bot.cases().length, 0);
  } finally {
    bot.restore();
  }
});

test('moderation: the automatic step runs at its count of warnings, as the bot', async () => {
  const bot = await standModeration({ config: { steps: [{ warnings: 2, action: 'timeout', minutes: 60 }] } });
  try {
    await bot.send(asMod('warn', [member(TARGET)]));
    assert.equal(bot.discord.state.timeouts.has(TARGET), false);
    await bot.send(asMod('warn', [member(TARGET)]));
    const until = Date.parse(bot.discord.state.timeouts.get(TARGET));
    assert.ok(Math.abs(until - Date.now() - 3_600_000) < 60_000, 'an hour from now');
    const actions = bot.cases().map((c) => [c.action, c.mod_name]);
    assert.deepEqual(actions, [['warn', 'user10'], ['warn', 'user10'], ['timeout', 'DFO Bot']]);
  } finally {
    bot.restore();
  }
});

test('moderation: a removed warning stops counting toward the steps', async () => {
  const bot = await standModeration({ config: { steps: [{ warnings: 2, action: 'kick', minutes: 0 }] } });
  try {
    await bot.send(asMod('warn', [member(TARGET)]));
    assert.match(bot.said(await bot.send(asMod('unwarn', [{ type: 4, name: 'case', value: 1 }]))), /Warning 1 removed/);
    await bot.send(asMod('warn', [member(TARGET)]));
    assert.ok(bot.discord.state.members.has(TARGET), 'one counting warning is not two');
    const list = await bot.send(asMod('cases', [member(TARGET)]));
    assert.match(list.data.content, /#2 Warning/);
    assert.match(list.data.content, /#1 Warning \(cleared\)/);
    // a server that opened the command to everyone in its own settings still shows a record to moderators alone
    const open = await bot.send(asMod('cases', [member(TARGET)], { perms: 0n, roles: [] }));
    assert.match(bot.said(open), /lack the Discord permission/);
    assert.doesNotMatch(bot.said(open), /Warning/);
  } finally {
    bot.restore();
  }
});

test('moderation: a temporary ban ends on the clock, with a case of its own', async () => {
  const bot = await standModeration();
  try {
    const asOwner = interactionFrom(OWNER, {
      perms: ALL,
      name: 'ban',
      options: [member(TARGET), { type: 3, name: 'duration', value: '1d' }, { type: 3, name: 'delete', value: '3600' }],
      resolved: { users: { [TARGET]: { id: TARGET, username: 'target' } } },
    });
    assert.match(bot.said(await bot.send(asOwner)), /banned for 1 day/);
    assert.deepEqual(bot.discord.state.bans.get(TARGET), { delete_message_seconds: 3600 });
    await tick(bot.env, Date.now() + 3_600_000);
    assert.ok(bot.discord.state.bans.has(TARGET), 'not yet');
    await tick(bot.env, Date.now() + 2 * 86_400_000);
    assert.equal(bot.discord.state.bans.has(TARGET), false);
    const rows = bot.cases();
    assert.deepEqual(rows.map((c) => [c.action, c.active]), [['ban', 0], ['unban', 1]]);
    assert.ok(bot.discord.state.posts.some((p) => p.embeds?.[0]?.title === 'Case 2 | Unban'));
  } finally {
    bot.restore();
  }
});

test('moderation: a ban ends the ban cases before it, so an old time limit never lifts it', async () => {
  const bot = await standModeration();
  try {
    const ban = (options) => interactionFrom(OWNER, { perms: ALL, name: 'ban', options: [member(TARGET), ...options], resolved: { users: { [TARGET]: { id: TARGET, username: 'target' } } } });
    await bot.send(ban([{ type: 3, name: 'duration', value: '1d' }]));
    await bot.send(ban([]));
    assert.deepEqual(bot.cases().map((c) => [c.action, c.active]), [['ban', 0], ['ban', 1]]);
    await tick(bot.env, Date.now() + 2 * 86_400_000);
    assert.ok(bot.discord.state.bans.has(TARGET), 'still banned, for good');
  } finally {
    bot.restore();
  }
});

test('moderation: a member is told of a ban only once the bot holds Ban Members, and told again if Discord refuses', async () => {
  const bot = await standModeration();
  try {
    const ban = interactionFrom(OWNER, { perms: ALL, name: 'ban', options: [member(TARGET)], resolved: { users: { [TARGET]: { id: TARGET, username: 'target' } } } });
    await createDispatcher({ db: bot.db, now: () => Date.now() }).dispatch('GUILD_ROLE_UPDATE', { guild_id: GUILD, role: { id: BOT_ROLE, name: 'DFO Bot', color: 0, position: 4, permissions: '0', managed: true } });
    assert.match(bot.said(await bot.send(ban)), /lacks the permission/);
    assert.equal(bot.discord.state.dms.length, 0, 'nothing reached the member');
    await createDispatcher({ db: bot.db, now: () => Date.now() }).dispatch('GUILD_ROLE_UPDATE', { guild_id: GUILD, role: { id: BOT_ROLE, name: 'DFO Bot', color: 0, position: 4, permissions: String(1n << 3n), managed: true } });
    bot.discord.state.extra = [['PUT', /^\/guilds\/\d+\/bans\/\d+$/, () => new Response(JSON.stringify({ code: 50013, message: 'Missing Permissions' }), { status: 403 })]];
    assert.match(bot.said(await bot.send(ban)), /lacks the permission/);
    assert.equal(bot.discord.state.dms.length, 2);
    assert.match(JSON.stringify(bot.discord.state.dms.at(-1)), /Ignore the last message: you were not banned/);
  } finally {
    bot.restore();
  }
});

test('moderation: a temporary ban the bot cannot lift waits an hour, and does not hold the line for the rest', async () => {
  const bot = await standModeration();
  try {
    const ban = interactionFrom(OWNER, { perms: ALL, name: 'ban', options: [member(TARGET), { type: 3, name: 'duration', value: '1d' }], resolved: { users: { [TARGET]: { id: TARGET, username: 'target' } } } });
    await bot.send(ban);
    bot.discord.state.extra = [['DELETE', /^\/guilds\/\d+\/bans\/\d+$/, () => new Response(JSON.stringify({ code: 50013, message: 'Missing Permissions' }), { status: 403 })]];
    const at = Date.now() + 2 * 86_400_000;
    await tick(bot.env, at);
    const [row] = bot.cases();
    assert.equal(row.active, 1);
    assert.ok(row.expires_at >= Math.floor(at / 1000) + 3500, 'pushed an hour on');
  } finally {
    bot.restore();
  }
});

test('moderation: a time-out needs a duration within 28 days; a reason can be required', async () => {
  const bot = await standModeration({ config: { requireReason: true } });
  try {
    assert.match(bot.said(await bot.send(asMod('timeout', [member(TARGET), { type: 3, name: 'duration', value: '60d' }, { type: 3, name: 'reason', value: 'x' }]))), /28 days/);
    assert.match(bot.said(await bot.send(asMod('timeout', [member(TARGET), { type: 3, name: 'duration', value: 'soon' }, { type: 3, name: 'reason', value: 'x' }]))), /10m, 2h or 7d/);
    assert.match(bot.said(await bot.send(asMod('timeout', [member(TARGET), { type: 3, name: 'duration', value: '10m' }]))), /reason is required/);
    assert.match(bot.said(await bot.send(asMod('timeout', [member(TARGET), { type: 3, name: 'duration', value: '10m' }, { type: 3, name: 'reason', value: 'calm down' }]))), /timed out for 10 minutes/);
  } finally {
    bot.restore();
  }
});

test('moderation: purge deletes only young, unpinned messages, only the member\'s when named', async () => {
  const bot = await standModeration();
  try {
    const now = Date.now();
    const msg = (id, author, ageMs, pinned = false) => ({ id, author: { id: author }, timestamp: new Date(now - ageMs).toISOString(), pinned });
    bot.discord.state.messages.set(TEXT_CHANNEL, [
      msg('100000000000000001', TARGET, 1000),
      msg('100000000000000002', MEMBER, 2000),
      msg('100000000000000003', TARGET, 3000, true),
      msg('100000000000000004', TARGET, 4000),
      msg('100000000000000005', TARGET, 20 * 86_400_000),
    ]);
    const body = await bot.send(interactionFrom(MOD, { perms: String(1n << 13n), name: 'purge', options: [{ type: 4, name: 'count', value: 10 }, member(TARGET)] }));
    assert.match(bot.said(body), /Deleted 2 messages/);
    assert.deepEqual(bot.discord.state.deleted, ['100000000000000001', '100000000000000004']);
  } finally {
    bot.restore();
  }
});

test('moderation: lock takes sending from @everyone and keeps every other overwrite; unlock gives it back', async () => {
  const bot = await standModeration();
  try {
    const manage = String(1n << 4n);
    await bot.send(interactionFrom(MOD, { perms: manage, name: 'lock' }));
    let everyone = bot.discord.state.channels.get(TEXT_CHANNEL).permission_overwrites.find((o) => o.id === GUILD);
    const sendBits = (1n << 11n) | (1n << 38n);
    assert.equal(BigInt(everyone.deny) & sendBits, sendBits);
    assert.equal(everyone.allow, String(1 << 6), 'the reactions it allowed stay allowed');
    await bot.send(interactionFrom(MOD, { perms: manage, name: 'unlock' }));
    everyone = bot.discord.state.channels.get(TEXT_CHANNEL).permission_overwrites.find((o) => o.id === GUILD);
    assert.equal(BigInt(everyone.deny) & sendBits, 0n);
    const slow = await bot.send(interactionFrom(MOD, { perms: manage, name: 'slowmode', options: [{ type: 4, name: 'seconds', value: 30 }] }));
    assert.match(slow.data.content, /30 seconds/);
    assert.equal(bot.discord.state.channels.get(TEXT_CHANNEL).rate_limit_per_user, 30);
  } finally {
    bot.restore();
  }
});

test('moderation: with the module off, its commands say so and do nothing', async () => {
  const bot = await standModeration({ enabled: false });
  try {
    const body = await bot.send(asMod('warn', [member(TARGET)]));
    assert.match(body.data.content, /Moderation is off in this server/);
    assert.equal(bot.cases().length, 0);
  } finally {
    bot.restore();
  }
});

test('moderation panel: an act needs the Discord permission it names, not only the panel level; each is audited', async () => {
  const bot = await standModeration();
  try {
    const mod = await bot.panelToken(MOD);
    const refused = await bot.panel(mod, `/v1/panel/g/${GUILD}/m/moderation/a/ban`, { method: 'POST', body: JSON.stringify({ input: { user: TARGET, reason: 'x' } }) });
    assert.equal(refused.status, 403);
    assert.equal((await refused.json()).error, 'permission');
    const bad = await bot.panel(mod, `/v1/panel/g/${GUILD}/m/moderation/a/warn`, { method: 'POST', body: JSON.stringify({ input: { user: 'nobody' } }) });
    assert.equal(bad.status, 400);
    const warned = await bot.panel(mod, `/v1/panel/g/${GUILD}/m/moderation/a/warn`, { method: 'POST', body: JSON.stringify({ input: { user: TARGET, reason: 'from the panel' } }) });
    await bot.x.settle();
    assert.equal(warned.status, 200);
    assert.match((await warned.json()).message, /warned\. Case 1/);
    const owner = await bot.panelToken(OWNER);
    const banned = await bot.panel(owner, `/v1/panel/g/${GUILD}/m/moderation/a/ban`, { method: 'POST', body: JSON.stringify({ input: { user: TARGET, duration: '', reason: 'done' } }) });
    assert.equal(banned.status, 200);
    assert.ok(bot.discord.state.bans.has(TARGET));
    const audit = await (await bot.panel(owner, `/v1/panel/g/${GUILD}/audit`)).json();
    assert.deepEqual(audit.entries.map((e) => e.action), ['moderation.ban', 'moderation.warn'], 'refused before the act, nothing is logged');
    const table = await (await bot.panel(owner, `/v1/panel/g/${GUILD}/m/moderation/v/cases`)).json();
    assert.deepEqual(table.rows.map((r) => r.action), ['Ban', 'Warning']);
    const filtered = await (await bot.panel(owner, `/v1/panel/g/${GUILD}/m/moderation/v/cases?user=${MEMBER}`)).json();
    assert.deepEqual(filtered.rows, []);
    const bans = await (await bot.panel(owner, `/v1/panel/g/${GUILD}/m/moderation/v/bans`)).json();
    assert.equal(bans.rows.length, 1);
  } finally {
    bot.restore();
  }
});
