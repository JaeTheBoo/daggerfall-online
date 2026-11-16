import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';

import { handle, tick, BOT_VERSION } from '../../server-bot/src/botWorker.js';
import { resetStarts } from '../../server-bot/src/botAuth.js';
import { resetMembers } from '../../server-bot/src/botPanel.js';
import { createDispatcher } from '../../server-bot/src/botDispatch.js';
import { ALL_COMMANDS, BOT_COMMANDS } from '../../server-bot/src/botCommands.js';
import { DISCORD_COMMANDS } from '../../server-account/src/discordCommands.js';
import {
  ADMIN_ROLE,
  BOT_ROLE,
  GUILD,
  MEMBER,
  MOD,
  MOD_ROLE,
  OWNER,
  botDb,
  botEnv,
  exec,
  fakeAccounts,
  fakeDiscord,
  fakeGatewayNs,
  guildCreate,
  guildWithRanks,
  interactionKeys,
  panelRequest,
  signInPanel,
  standWorker,
} from '../botRig.mjs';

beforeEach(() => {
  resetStarts();
  resetMembers();
});

const standBot = standWorker;
const signIn = signInPanel;
const panel = panelRequest;

test('worker: health names the version', async () => {
  const bot = await standBot();
  try {
    const r = await bot.call(new Request('https://bot.test/health'));
    assert.deepEqual(await r.json(), { ok: true, version: BOT_VERSION });
  } finally {
    bot.restore();
  }
});

test('commands: the bot\'s names never shadow the game\'s, and the deploy writes both', () => {
  const names = ALL_COMMANDS.map((c) => c.name);
  assert.equal(new Set(names).size, names.length);
  for (const c of DISCORD_COMMANDS) assert.ok(names.includes(c.name));
  for (const c of BOT_COMMANDS) assert.ok(names.includes(c.name));
});

test('interactions: a bad or stale signature is refused; a ping is answered', async () => {
  const bot = await standBot();
  try {
    const good = await bot.keys.signed({ type: 1 });
    assert.deepEqual(await (await bot.call(good)).json(), { type: 1 });
    const stale = await bot.keys.signed({ type: 1 }, { ts: Math.floor(Date.now() / 1000) - 3600 });
    assert.equal((await bot.call(stale)).status, 401);
    const forged = new Request('https://bot.test/v1/discord/interactions', {
      method: 'POST',
      headers: { 'x-signature-ed25519': 'ab'.repeat(64), 'x-signature-timestamp': String(Math.floor(Date.now() / 1000)) },
      body: '{"type":1}',
    });
    assert.equal((await bot.call(forged)).status, 401);
  } finally {
    bot.restore();
  }
});

test('interactions: /panel answers privately with a link to this server\'s panel, pinging no one', async () => {
  const bot = await standBot();
  try {
    const r = await bot.call(await bot.keys.signed({ type: 2, guild_id: GUILD, data: { name: 'panel' } }));
    const body = await r.json();
    assert.equal(body.type, 4);
    assert.equal(body.data.flags, 64);
    assert.deepEqual(body.data.allowed_mentions, { parse: [] });
    assert.equal(body.data.components[0].components[0].url, `https://daggerfalljs.dev/panel/#g=${GUILD}`);
    assert.equal(bot.accounts.got.length, 0);
  } finally {
    bot.restore();
  }
});

test('interactions: the game\'s command and buttons go to the account service with Discord\'s exact bytes', async () => {
  const bot = await standBot();
  try {
    const mod = { type: 2, guild_id: GUILD, data: { name: 'mod', options: [{ name: 'lookup', type: 1 }] } };
    const req = await bot.keys.signed(mod);
    const sig = req.headers.get('x-signature-ed25519');
    const r = await bot.call(req);
    assert.deepEqual(await r.json(), { type: 4, data: { content: 'from the game' } });
    const sent = bot.accounts.got[0];
    assert.equal(sent.url, 'https://daggerfall-accounts.example.workers.dev/v1/discord/interactions');
    assert.equal(sent.body, JSON.stringify(mod));
    assert.equal(sent.headers['x-signature-ed25519'], sig);
    await bot.call(await bot.keys.signed({ type: 3, data: { custom_id: 'safe:m30:0123456789abcdef' } }));
    assert.equal(bot.accounts.got.length, 2);
    await bot.call(await bot.keys.signed({ type: 3, data: { custom_id: 'bot:anything' } }));
    assert.equal(bot.accounts.got.length, 2, 'a bot: button stays with the bot');
  } finally {
    bot.restore();
  }
});

test('interactions: with the account service unreachable, the game\'s command gets a private answer, not an error', async () => {
  const bot = await standBot({ accountsAnswer: () => { throw new Error('down'); } });
  try {
    const r = await bot.call(await bot.keys.signed({ type: 2, data: { name: 'mod' } }));
    const body = await r.json();
    assert.equal(body.data.flags, 64);
    assert.match(body.data.content, /cannot be reached/);
  } finally {
    bot.restore();
  }
});

test('sign-in: Discord is asked for identify alone, with PKCE, and sent back to the bot', async () => {
  const bot = await standBot();
  try {
    const r = await bot.call(new Request('https://bot.test/v1/auth/discord?to=/panel/'));
    assert.equal(r.status, 302);
    const go = new URL(r.headers.get('location'));
    assert.equal(go.origin + go.pathname, 'https://discord.com/oauth2/authorize');
    assert.equal(go.searchParams.get('scope'), 'identify');
    assert.equal(go.searchParams.get('code_challenge_method'), 'S256');
    assert.equal(go.searchParams.get('redirect_uri'), 'https://bot.test/v1/auth/discord/callback');
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM oauth_states').get().n, 1);
  } finally {
    bot.restore();
  }
});

test('sign-in: the whole flow ends in a panel token; the ticket and the state work once; Discord\'s token is revoked', async () => {
  const bot = await standBot();
  try {
    const token = await signIn(bot);
    assert.match(token, /^[A-Za-z0-9_-]{43}$/);
    assert.ok(bot.discord.calls.some((c) => c.path === '/api/v10/oauth2/token/revoke'), 'the access token was revoked');
    const tokenCall = bot.discord.calls.find((c) => c.path === '/api/v10/oauth2/token');
    assert.match(tokenCall.body, /code_verifier=/);
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM panel_tickets').get().n, 0);
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM oauth_states').get().n, 0);
    const stored = bot.db._raw.prepare('SELECT token_hash FROM panel_sessions').get().token_hash;
    assert.notEqual(stored, token, 'only the hash is kept');
  } finally {
    bot.restore();
  }
});

test('sign-in: a replayed state, a bad code, and Discord\'s refusal each come back to the panel as an error', async () => {
  const bot = await standBot();
  try {
    const start = await bot.call(new Request('https://bot.test/v1/auth/discord?to=/panel/'));
    const state = new URL(start.headers.get('location')).searchParams.get('state');
    const bad = await bot.call(new Request(`https://bot.test/v1/auth/discord/callback?code=badcodebadcode&state=${state}`));
    assert.equal(new URL(bad.headers.get('location')).hash, '#error=discord');
    const replay = await bot.call(new Request(`https://bot.test/v1/auth/discord/callback?code=goodcode00000&state=${state}`));
    assert.equal(new URL(replay.headers.get('location')).hash, '#error=state');
    const start2 = await bot.call(new Request('https://bot.test/v1/auth/discord'));
    const state2 = new URL(start2.headers.get('location')).searchParams.get('state');
    const denied = await bot.call(new Request(`https://bot.test/v1/auth/discord/callback?error=access_denied&state=${state2}`));
    assert.equal(new URL(denied.headers.get('location')).hash, '#error=denied');
  } finally {
    bot.restore();
  }
});

test('sign-in: the way back is a path on the panel\'s own site, never another site', async () => {
  const bot = await standBot();
  try {
    for (const to of ['//evil.example/x', 'https://evil.example/', '/\\evil']) {
      await bot.call(new Request(`https://bot.test/v1/auth/discord?to=${encodeURIComponent(to)}`));
    }
    const kept = bot.db._raw.prepare('SELECT return_to FROM oauth_states').all().map((r) => r.return_to);
    assert.deepEqual(kept, ['/panel/', '/panel/', '/panel/']);
  } finally {
    bot.restore();
  }
});

test('sign-in: a page on another of the panel\'s sites gets its sign-in back there; a look-alike or a dressed-up address does not', async () => {
  const SITE = 'https://daggerfallonline.com/panel/';
  const origins = { PANEL_ORIGINS: 'https://daggerfalljs.dev,https://daggerfallonline.com' };
  const bot = await standBot({ env: origins });
  /** @param {string} to */
  const start = (to) => bot.call(new Request(`https://bot.test/v1/auth/discord?to=${encodeURIComponent(to)}`));
  /** @param {Response} r @param {string} [extra] */
  const callback = (r, extra = 'code=goodcode00000') =>
    bot.call(new Request(`https://bot.test/v1/auth/discord/callback?${extra}&state=${new URL(r.headers.get('location')).searchParams.get('state')}`));
  try {
    const done = await callback(await start(SITE));
    const back = new URL(done.headers.get('location'));
    assert.equal(`${back.origin}${back.pathname}`, SITE, 'the ticket goes to the site the sign-in started on');
    assert.match(back.hash, /^#ticket=[A-Za-z0-9_-]{43}$/);
    const refused = new URL((await callback(await start(SITE), 'error=access_denied')).headers.get('location'));
    assert.equal(refused.toString(), `${SITE}#error=denied`, 'a refusal goes back there too');
    for (const to of [
      'https://daggerfallonline.com.evil.example/panel/',
      'http://daggerfallonline.com/panel/',
      'https://someone:pw@daggerfallonline.com/panel/',
      'https://daggerfallonline.com/panel/?next=//evil.example',
      'https://daggerfallonline.com/panel/#x',
      'https://daggerfallonline.com/pa%20nel/',
    ]) await start(to);
    const kept = bot.db._raw.prepare('SELECT return_to FROM oauth_states').all().map((r) => r.return_to);
    assert.deepEqual(kept, Array(6).fill('/panel/'), 'anything else comes back to the panel\'s own path');
  } finally {
    bot.restore();
  }
  const off = await standBot({ env: { ...origins, DISCORD_CLIENT_SECRET: '' } });
  try {
    const r = await off.call(new Request(`https://bot.test/v1/auth/discord?to=${encodeURIComponent(SITE)}`));
    assert.equal(r.headers.get('location'), `${SITE}#error=login-off`, 'a sign-in that cannot start says so on the page it came from');
  } finally {
    off.restore();
  }
});

test('sign-in: with no client secret the panel is told sign-in is off', async () => {
  const bot = await standBot({ env: { DISCORD_CLIENT_SECRET: '' } });
  try {
    const r = await bot.call(new Request('https://bot.test/v1/auth/discord'));
    assert.equal(new URL(r.headers.get('location')).hash, '#error=login-off');
  } finally {
    bot.restore();
  }
});

test('panel: without a session every route is 401; CORS names the panel\'s origin only', async () => {
  const bot = await standBot();
  try {
    const r = await bot.call(panel('x'.repeat(43), '/v1/panel/me'));
    assert.equal(r.status, 401);
    assert.equal(r.headers.get('access-control-allow-origin'), 'https://daggerfalljs.dev');
    const other = await bot.call(new Request('https://bot.test/v1/panel/me', { headers: { origin: 'https://evil.example' } }));
    assert.equal(other.headers.get('access-control-allow-origin'), null);
    const pre = await bot.call(new Request('https://bot.test/v1/panel/me', { method: 'OPTIONS', headers: { origin: 'http://localhost:5173' } }));
    assert.equal(pre.status, 204);
    assert.equal(pre.headers.get('access-control-allow-origin'), 'http://localhost:5173');
  } finally {
    bot.restore();
  }
});

test('panel: a moderator sees the server and the modules their level allows; a plain member sees nothing', async () => {
  const bot = await standBot();
  try {
    const modToken = await signIn(bot, MOD);
    const me = await (await bot.call(panel(modToken, '/v1/panel/me'))).json();
    assert.deepEqual(me.guilds.map((g) => [g.id, g.level]), [[GUILD, 'moderator']]);
    assert.equal(me.owner, false);
    const ov = await (await bot.call(panel(modToken, `/v1/panel/g/${GUILD}`))).json();
    assert.equal(ov.level, 'moderator');
    assert.equal(ov.gateway.state, 'ready');
    assert.ok(!ov.modules.some((m) => m.id === 'core'), 'core needs manager to view');
    assert.ok(ov.channels.some((c) => c.name === 'general'));
    const memberToken = await signIn(bot, MEMBER);
    const none = await (await bot.call(panel(memberToken, '/v1/panel/me'))).json();
    assert.deepEqual(none.guilds, []);
    assert.equal((await bot.call(panel(memberToken, `/v1/panel/g/${GUILD}`))).status, 403);
  } finally {
    bot.restore();
  }
});

test('panel: the owner saves core settings; a stale save is refused; a bad one names its fields; each save is audited', async () => {
  const bot = await standBot();
  try {
    const t = await signIn(bot, OWNER);
    const get = await (await bot.call(panel(t, `/v1/panel/g/${GUILD}/m/core`))).json();
    assert.equal(get.rev, 0);
    assert.equal(get.canEdit, true);
    const config = { ...get.config, panelGrants: [{ role: MOD_ROLE, level: 'manager' }] };
    const put = await bot.call(panel(t, `/v1/panel/g/${GUILD}/m/core`, { method: 'PUT', body: JSON.stringify({ config, rev: 0 }) }));
    assert.equal(put.status, 200);
    assert.equal((await put.json()).rev, 1);
    assert.deepEqual(bot.gw.asked.at(-1), { path: '/config', body: { guildId: GUILD, module: 'core' } });
    const stale = await bot.call(panel(t, `/v1/panel/g/${GUILD}/m/core`, { method: 'PUT', body: JSON.stringify({ config, rev: 0 }) }));
    assert.equal(stale.status, 409);
    assert.equal((await stale.json()).rev, 1);
    const bad = await bot.call(panel(t, `/v1/panel/g/${GUILD}/m/core`, { method: 'PUT', body: JSON.stringify({ config: { accent: 'red' }, rev: 1 }) }));
    assert.equal(bad.status, 400);
    assert.deepEqual((await bad.json()).errors.map((e) => e.path), ['accent']);
    const log = await (await bot.call(panel(t, `/v1/panel/g/${GUILD}/audit`))).json();
    assert.equal(log.entries.length, 1);
    assert.deepEqual([log.entries[0].action, log.entries[0].target, log.entries[0].detail.changed], ['module.save', 'core', ['panelGrants']]);
  } finally {
    bot.restore();
  }
});

test('panel: a grant takes effect on the next read once the member\'s roles are asked again', async () => {
  const bot = await standBot();
  try {
    const owner = await signIn(bot, OWNER);
    const mod = await signIn(bot, MOD);
    const config = { panelGrants: [{ role: MOD_ROLE, level: 'manager' }], problemsChannel: '', accent: '#8a5a2b' };
    await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/core`, { method: 'PUT', body: JSON.stringify({ config, rev: 0 }) }));
    const ov = await (await bot.call(panel(mod, `/v1/panel/g/${GUILD}`))).json();
    assert.equal(ov.level, 'manager');
    const put = await bot.call(panel(mod, `/v1/panel/g/${GUILD}/m/core`, { method: 'PUT', body: JSON.stringify({ config, rev: 1 }) }));
    assert.equal(put.status, 403, 'core stays the owner\'s to change');
  } finally {
    bot.restore();
  }
});

test('panel: a role named in the settings is held to Discord\'s rule for giving it - the server\'s, givable, and below the person\'s highest', async () => {
  const bot = await standBot();
  await bot.dispatcher.dispatch('GUILD_CREATE', guildWithRanks());
  try {
    const owner = await signIn(bot, OWNER);
    const mod = await signIn(bot, MOD);
    const core = { panelGrants: [{ role: MOD_ROLE, level: 'manager' }], problemsChannel: '', accent: '#8a5a2b' };
    await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/core`, { method: 'PUT', body: JSON.stringify({ config: core, rev: 0 }) }));
    const welcome = (await (await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/welcome`))).json()).config;
    const save = (who, joinRoles, rev, extra = {}) =>
      bot.call(panel(who, `/v1/panel/g/${GUILD}/m/welcome`, { method: 'PUT', body: JSON.stringify({ config: { ...welcome, ...extra, joinRoles }, rev, enabled: true }) }));
    // a manager by grant holds no Manage Roles: they may not hand out any role, even one below their own
    const refused = await save(mod, [MOD_ROLE], 0);
    assert.equal(refused.status, 403);
    assert.deepEqual([(await refused.clone().json()).error, (await refused.json()).role], ['role', MOD_ROLE]);
    // the bot's own role is Discord's, and a role not in the server is no role - not even for the owner
    assert.match((await (await save(owner, [BOT_ROLE], 0)).json()).message, /belongs to Discord or an app/);
    assert.match((await (await save(owner, ['900000000000000777'], 0)).json()).message, /not in the server/);
    // the owner may name any of the server's roles; a manager may then change the rest and keep what the owner named
    assert.equal((await save(owner, [ADMIN_ROLE], 0)).status, 200);
    const kept = await save(mod, [ADMIN_ROLE], 1, { delayMinutes: 5 });
    assert.equal(kept.status, 200, 'a role already named is not asked about again');
    // moved from where it was only named to where it is given out, a role is new there and asked about
    const moved = await save(mod, [], 2, { botRoles: [ADMIN_ROLE] });
    assert.deepEqual([moved.status, (await moved.json()).role], [403, ADMIN_ROLE], 'from new members to new bots: asked');
    const levels = (await (await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/levels`))).json()).config;
    const saveLevels = (who, change, rev) =>
      bot.call(panel(who, `/v1/panel/g/${GUILD}/m/levels`, { method: 'PUT', body: JSON.stringify({ config: { ...levels, ...change }, rev, enabled: true }) }));
    assert.equal((await saveLevels(owner, { noXpRoles: [ADMIN_ROLE] }, 0)).status, 200);
    const reward = await saveLevels(mod, { noXpRoles: [ADMIN_ROLE], rewards: [{ level: 1, role: ADMIN_ROLE }] }, 1);
    assert.deepEqual([reward.status, (await reward.json()).role], [403, ADMIN_ROLE], 'a role kept from experience is not made a reward by a manager');
    assert.equal((await saveLevels(mod, { noXpRoles: [ADMIN_ROLE], cooldownSeconds: 90 }, 1)).status, 200, 'left where it was, it is not asked about');
    // a reward the owner set high, moved to the first level by a manager, is new where it now stands
    assert.equal((await saveLevels(owner, { noXpRoles: [], rewards: [{ level: 50, role: ADMIN_ROLE }] }, 2)).status, 200);
    const lowered = await saveLevels(mod, { noXpRoles: [], rewards: [{ level: 1, role: ADMIN_ROLE }] }, 3);
    assert.deepEqual([lowered.status, (await lowered.json()).role], [403, ADMIN_ROLE], 'a reward moved to a lower level is asked about');
  } finally {
    bot.restore();
  }
});

test('panel: a mention of everyone set in the settings needs Discord\'s Mention Everyone, as it does in Discord; one the owner set is kept', async () => {
  const bot = await standBot();
  await bot.dispatcher.dispatch('GUILD_CREATE', guildWithRanks());
  try {
    const owner = await signIn(bot, OWNER);
    const mod = await signIn(bot, MOD);
    const core = { panelGrants: [{ role: MOD_ROLE, level: 'manager' }], problemsChannel: '', accent: '#8a5a2b' };
    await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/core`, { method: 'PUT', body: JSON.stringify({ config: core, rev: 0 }) }));
    const base = (await (await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/announce`))).json()).config;
    const item = { name: 'rules', channels: [], message: { content: 'Read the rules.', embeds: [] }, mode: 'new', ping: 'none', role: '', repeat: 'never' };
    const save = (who, ping, rev, extra = {}) =>
      bot.call(panel(who, `/v1/panel/g/${GUILD}/m/announce`, { method: 'PUT', body: JSON.stringify({ config: { ...base, messages: [{ ...item, ...extra, ping }] }, rev, enabled: true }) }));
    const loud = await save(mod, 'everyone', 0);
    assert.deepEqual([loud.status, (await loud.json()).error], [403, 'everyone'], 'a manager by grant holds no Mention Everyone');
    assert.equal((await save(owner, 'everyone', 0)).status, 200);
    assert.equal((await save(mod, 'everyone', 1, { message: { content: 'Read the rules again.', embeds: [] } })).status, 200, 'one the owner set is kept');
  } finally {
    bot.restore();
  }
});

test('panel: a channel from another server is refused on a save and in an act, and one saved before is never read back', async () => {
  const bot = await standBot();
  const THEIRS = '800000000000000031';
  try {
    const owner = await signIn(bot, OWNER);
    const welcome = (await (await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/welcome`))).json()).config;
    const save = (config) => bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/welcome`, { method: 'PUT', body: JSON.stringify({ config: { ...welcome, ...config }, rev: 0, enabled: true }) }));
    const refused = await save({ joinChannel: THEIRS });
    assert.equal(refused.status, 403);
    assert.deepEqual([(await refused.clone().json()).error, (await refused.json()).channel], ['channel', THEIRS]);
    assert.equal((await save({ joinChannel: '900000000000000030' })).status, 200, 'the server\'s own channel is fine');
    // an act's channel input is held to the same rule
    const polls = (await (await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/polls`))).json()).config;
    await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/polls`, { method: 'PUT', body: JSON.stringify({ config: polls, rev: 0, enabled: true }) }));
    const act = await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/polls/a/start`, { method: 'POST', body: JSON.stringify({ input: { channel: THEIRS, question: 'Which?', answers: 'A\nB', hours: 24, many: false } }) }));
    assert.equal(act.status, 403);
    assert.equal((await act.json()).error, 'channel');
    // a config written straight into the store, as one saved before this rule was: the other server's channel is gone
    bot.db._raw.prepare("UPDATE guild_config SET config = json_set(config, '$.joinChannel', ?) WHERE guild_id = ? AND module = 'welcome'").run(THEIRS, GUILD);
    const read = await (await bot.call(panel(owner, `/v1/panel/g/${GUILD}/m/welcome`))).json();
    assert.equal(read.config.joinChannel, '');
  } finally {
    bot.restore();
  }
});

test('panel: only the bot\'s owners restart the Gateway, and it is audited', async () => {
  const bot = await standBot();
  try {
    const mod = await signIn(bot, MOD);
    const refused = await bot.call(panel(mod, '/v1/panel/gateway', { method: 'POST', body: '{"action":"restart"}' }));
    assert.equal(refused.status, 403);
    const owner = await signIn(bot, OWNER);
    const ok = await bot.call(panel(owner, '/v1/panel/gateway', { method: 'POST', body: '{"action":"restart"}' }));
    assert.equal(ok.status, 200);
    assert.equal(bot.gw.asked.at(-1).path, '/restart');
    const log = await (await bot.call(panel(owner, `/v1/panel/g/${GUILD}/audit`))).json();
    assert.equal(log.entries[0].action, 'gateway.restart');
  } finally {
    bot.restore();
  }
});

test('panel: logout ends the session', async () => {
  const bot = await standBot();
  try {
    const t = await signIn(bot, MOD);
    assert.equal((await bot.call(panel(t, '/v1/auth/logout', { method: 'POST' }))).status, 200);
    assert.equal((await bot.call(panel(t, '/v1/panel/me'))).status, 401);
  } finally {
    bot.restore();
  }
});

test('dispatch: the snapshot follows roles, channels, members and the bot leaving', async () => {
  const bot = await standBot();
  try {
    const d = bot.dispatcher;
    await d.dispatch('GUILD_ROLE_CREATE', { guild_id: GUILD, role: { id: '900000000000000040', name: 'New', permissions: '0' } });
    await d.dispatch('CHANNEL_CREATE', { guild_id: GUILD, id: '900000000000000041', name: 'news', type: 5 });
    await d.dispatch('CHANNEL_CREATE', { guild_id: GUILD, id: '900000000000000042', name: 'a thread', type: 11 });
    await d.dispatch('GUILD_MEMBER_ADD', { guild_id: GUILD, user: { id: '5' } });
    await d.flush();   // the Gateway's alarm writes the counts that moved
    await d.dispatch('GUILD_DELETE', { id: GUILD, unavailable: true });
    const fresh = createDispatcher({ db: bot.db, now: () => Date.now() });
    await fresh.dispatch('GUILD_ROLE_DELETE', { guild_id: GUILD, role_id: MOD_ROLE });
    const row = bot.db._raw.prepare('SELECT * FROM guild_snapshot').get();
    const roles = JSON.parse(row.roles).map((r) => r.name);
    const channels = JSON.parse(row.channels).map((c) => c.name);
    assert.deepEqual(roles.sort(), ['@everyone', 'New']);
    assert.deepEqual(channels.sort(), ['general', 'mod-log', 'news']);
    assert.equal(row.member_count, 4);
    assert.equal(row.present, 1, 'an outage is not the bot leaving');
    await fresh.dispatch('GUILD_DELETE', { id: GUILD });
    assert.equal(bot.db._raw.prepare('SELECT present FROM guild_snapshot').get().present, 0);
  } finally {
    bot.restore();
  }
});

test('dispatch: a join or a leave moves the count in memory, written at most once a minute and by the alarm\'s flush', async () => {
  const bot = await standBot();
  try {
    const clock = { now: Date.now() };
    const d = createDispatcher({ db: bot.db, now: () => clock.now });
    await d.dispatch('GUILD_CREATE', guildCreate());
    const stored = () => bot.db._raw.prepare('SELECT member_count FROM guild_snapshot').get().member_count;
    for (let i = 0; i < 5; i++) await d.dispatch('GUILD_MEMBER_ADD', { guild_id: GUILD, user: { id: String(100 + i) } });
    assert.equal(stored(), 3, 'five joins within the minute wrote nothing');
    assert.equal((await d.snapshot(GUILD)).memberCount, 8, 'the count in memory is current');
    await d.flush();
    assert.equal(stored(), 8);
    clock.now += 61_000;
    await d.dispatch('GUILD_MEMBER_REMOVE', { guild_id: GUILD, user: { id: '100' } });
    assert.equal(stored(), 7, 'a minute on, the next change is written at once');
  } finally {
    bot.restore();
  }
});

test('clock: each minute makes sure of the Gateway; minute 17 sweeps old sign-ins', async () => {
  const bot = await standBot();
  try {
    bot.db._raw.prepare("INSERT INTO oauth_states (state_hash, verifier, return_to, created_at) VALUES ('h', 'v', '/panel/', 1)").run();
    await tick(bot.env, Date.UTC(2026, 10, 15, 10, 16));
    assert.equal(bot.gw.asked.at(-1).path, '/ensure');
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM oauth_states').get().n, 1);
    await tick(bot.env, Date.UTC(2026, 10, 15, 10, 17));
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM oauth_states').get().n, 0);
  } finally {
    bot.restore();
  }
});

test('panel: while Discord is away, roles read a little while ago stand in; older ones do not, and the panel says Discord is away', async () => {
  const { levelIn, MEMBER_TTL_MS, MEMBER_STALE_MS } = await import('../../server-bot/src/botPanel.js');
  const { botDb } = await import('../botRig.mjs');
  resetMembers();
  let up = true;
  const ctx = {
    nowMs: 1_000_000,
    env: {},
    db: botDb(),
    rest: { get: async () => (up ? { ok: true, json: { roles: [] } } : { ok: false, down: true }) },
  };
  const snap = { guildId: '900000000000000301', ownerId: '900000000000000302', roles: [] };
  assert.equal(await levelIn(ctx, snap, '900000000000000303'), 'none');
  up = false;
  ctx.nowMs += MEMBER_TTL_MS + 1;
  assert.equal(await levelIn(ctx, snap, '900000000000000303'), 'none', 'a minute old: still stands');
  ctx.nowMs += MEMBER_STALE_MS;
  assert.equal(await levelIn(ctx, snap, '900000000000000303'), 'down', 'too old to trust: Discord is away');
});
