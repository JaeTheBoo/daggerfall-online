import { test } from 'node:test';
import assert from 'node:assert/strict';

import { createDispatcher } from '../../server-bot/src/botDispatch.js';
import { createCache } from '../../server-bot/src/botCache.js';
import { createRest } from '../../server-bot/src/botRest.js';
import { moduleHandlers } from '../../server-bot/src/botRegistry.js';
import { writeConfig } from '../../server-bot/src/botStore.js';
import { breaks, syncRules, wantedRules } from '../../server-bot/src/botAutomod.js';
import { antiraidModule } from '../../server-bot/src/botAntiraid.js';
import { validate } from '../../src/bot/botConfigLaw.js';
import { moduleOf } from '../../src/bot/botModules.js';
import { GUILD, LOG_CHANNEL, MOD, MOD_ROLE, OWNER, TARGET, TEXT_CHANNEL, botDb, botEnv, fakeSql, guildDiscord, guildWithRanks } from '../botRig.mjs';

const ALERTS = '900000000000000032';

/** The Gateway's side of the bot with the given modules on: a dispatcher, its cache, a context, a fake Discord. */
async function standGateway(settings) {
  const db = botDb();
  const discord = guildDiscord();
  const real = globalThis.fetch;
  globalThis.fetch = discord.fetchFn;
  const clock = { now: Date.now() };
  const cache = createCache(fakeSql());
  const dispatcher = createDispatcher({ db, now: () => clock.now, cache });
  for (const [moduleId, config] of Object.entries(settings)) {
    const checked = validate(moduleOf(moduleId).schema, config);
    assert.equal(checked.ok, true, JSON.stringify(checked.errors));
    await writeConfig(db, { guildId: GUILD, moduleId, config: checked.value, enabled: true, rev: 0, by: OWNER, nowS: 1 });
  }
  const ctx = {
    env: botEnv({ BOT_DB: db }),
    db,
    rest: createRest({ token: 'bot-token-for-tests' }),
    now: () => clock.now,
    log: () => {},
    config: (guildId, moduleId) => dispatcher.config(guildId, moduleId),
    snapshot: (guildId) => dispatcher.snapshot(guildId),
    later: () => {},
    cache,
    memory: new Map(),
  };
  dispatcher.use(moduleHandlers(ctx));
  await dispatcher.dispatch('GUILD_CREATE', guildWithRanks());
  const posts = (channel) => discord.state.posts.filter((p) => p.channel === channel);
  return { db, discord, clock, cache, ctx, dispatcher, posts, send: (type, data) => dispatcher.dispatch(type, data), restore: () => (globalThis.fetch = real) };
}

const author = (id, extra = {}) => ({ id, username: `user${id.slice(-2)}`, ...extra });
const message = (id, content, extra = {}) => ({ id, guild_id: GUILD, channel_id: TEXT_CHANNEL, author: author(TARGET), member: { roles: [] }, content, attachments: [], ...extra });

test('logs: an edit shows the words before and after; a deletion shows the words and files the message had', async () => {
  const bot = await standGateway({ logs: { messageChannel: LOG_CHANNEL } });
  try {
    await bot.send('MESSAGE_CREATE', message('100000000000000001', 'first words', { attachments: [{ url: 'https://cdn/x.png' }] }));
    await bot.send('MESSAGE_UPDATE', { id: '100000000000000001', guild_id: GUILD, channel_id: TEXT_CHANNEL, content: 'second words', author: author(TARGET) });
    const [edit] = bot.posts(LOG_CHANNEL);
    assert.equal(edit.embeds[0].title, 'Message edited');
    assert.deepEqual(edit.embeds[0].fields.map((f) => f.value), ['first words', 'second words']);
    await bot.send('MESSAGE_DELETE', { id: '100000000000000001', guild_id: GUILD, channel_id: TEXT_CHANNEL });
    const gone = bot.posts(LOG_CHANNEL)[1].embeds[0];
    assert.equal(gone.title, 'Message deleted');
    assert.deepEqual(gone.fields.map((f) => f.value), ['second words', 'https://cdn/x.png']);
    assert.equal(bot.cache.getMessage('100000000000000001'), null, 'a deleted message leaves the cache');
    await bot.send('MESSAGE_DELETE', { id: '100000000000000009', guild_id: GUILD, channel_id: TEXT_CHANNEL });
    assert.match(bot.posts(LOG_CHANNEL)[2].embeds[0].description, /did not see this message/);
  } finally {
    bot.restore();
  }
});

test('logs: words are kept only where logs are on, and an ignored channel is never logged', async () => {
  const off = await standGateway({});
  try {
    await off.send('MESSAGE_CREATE', message('100000000000000001', 'private'));
    assert.equal(off.cache.getMessage('100000000000000001'), null);
  } finally {
    off.restore();
  }
  const bot = await standGateway({ logs: { messageChannel: LOG_CHANNEL, ignoreChannels: [TEXT_CHANNEL] } });
  try {
    await bot.send('MESSAGE_CREATE', message('100000000000000001', 'a'));
    await bot.send('MESSAGE_UPDATE', { id: '100000000000000001', guild_id: GUILD, channel_id: TEXT_CHANNEL, content: 'b', author: author(TARGET) });
    await bot.send('MESSAGE_DELETE', { id: '100000000000000001', guild_id: GUILD, channel_id: TEXT_CHANNEL });
    assert.deepEqual(bot.posts(LOG_CHANNEL), []);
  } finally {
    bot.restore();
  }
});

test('logs: joins with account age, role and nickname changes, leaves with roles, and voice moves', async () => {
  const bot = await standGateway({ logs: { memberChannel: LOG_CHANNEL, voiceChannel: ALERTS } });
  try {
    await bot.send('GUILD_MEMBER_ADD', { guild_id: GUILD, user: author(TARGET), roles: [] });
    assert.equal(bot.posts(LOG_CHANNEL)[0].embeds[0].title, 'Member joined');
    assert.equal(bot.posts(LOG_CHANNEL)[0].embeds[0].fields[0].name, 'Account age');
    await bot.send('GUILD_MEMBER_UPDATE', { guild_id: GUILD, user: author(TARGET), roles: [MOD_ROLE], nick: 'Newname' });
    const changed = bot.posts(LOG_CHANNEL)[1].embeds[0];
    assert.deepEqual(changed.fields.map((f) => f.name), ['Nickname', 'Roles given']);
    await bot.send('GUILD_MEMBER_REMOVE', { guild_id: GUILD, user: author(TARGET) });
    assert.equal(bot.posts(LOG_CHANNEL)[2].embeds[0].fields[0].value, `<@&${MOD_ROLE}>`);
    const voice = (channel) => bot.send('VOICE_STATE_UPDATE', { guild_id: GUILD, user_id: TARGET, channel_id: channel, member: { user: author(TARGET) } });
    await voice('900000000000000060');
    await voice('900000000000000061');
    await voice(null);
    assert.deepEqual(
      bot.posts(ALERTS).map((p) => p.embeds[0].description.replace(/user12 \(\d+\) /, '')),
      ['joined <#900000000000000060>.', 'moved from <#900000000000000060> to <#900000000000000061>.', 'left <#900000000000000061>.'],
    );
  } finally {
    bot.restore();
  }
});

const AUTOMOD_ON = { invites: 'warn', links: 'delete', allowedSites: ['daggerfalljs.dev'], caps: 'delete', emoji: 'delete', flood: 'timeout', repeats: 'delete', alertChannel: ALERTS };

test('auto-mod: each filter finds what it is for, and lets the rest through', () => {
  const config = validate(moduleOf('automod').schema, AUTOMOD_ON).value;
  const now = 1_000_000;
  assert.equal(breaks(config, 'join discord.gg/abcd now', [], now)?.filter, 'invites');
  assert.equal(breaks(config, 'see https://evil.example/x', [], now)?.filter, 'links');
  assert.equal(breaks(config, 'see https://play.daggerfalljs.dev/x', [], now), null, 'a subdomain of an allowed site passes');
  assert.equal(breaks(config, 'WHY IS EVERYONE SHOUTING HERE', [], now)?.filter, 'caps');
  assert.equal(breaks(config, 'OK FINE', [], now), null, 'a short shout is not counted');
  assert.equal(breaks(config, '🎉'.repeat(10), [], now)?.filter, 'emoji');
  const flood = Array.from({ length: 6 }, (_, k) => ({ at: now - k * 500, words: `m${k}` }));
  assert.equal(breaks(config, 'one more', flood, now)?.filter, 'flood');
  const repeats = [1, 2, 3].map((k) => ({ at: now - k * 5000, words: 'buy gold' }));
  assert.equal(breaks(config, 'Buy gold', repeats, now)?.filter, 'repeats');
  assert.equal(breaks(config, 'an ordinary message', [], now), null);
});

test('auto-mod: a broken rule deletes the message, warns through moderation as a case, and says so in the alerts', async () => {
  const bot = await standGateway({ automod: AUTOMOD_ON, moderation: { logChannel: LOG_CHANNEL } });
  try {
    await bot.send('MESSAGE_CREATE', message('100000000000000001', 'free nitro at discord.gg/scam'));
    assert.deepEqual(bot.discord.state.deleted, ['100000000000000001']);
    const [row] = bot.db._raw.prepare('SELECT * FROM mod_cases').all();
    assert.deepEqual([row.action, row.user_id, row.mod_name, row.reason], ['warn', TARGET, 'Auto-mod', 'Auto-mod: an invite link']);
    assert.match(bot.posts(ALERTS)[0].embeds[0].description, /an invite link/);
    assert.equal(bot.posts(LOG_CHANNEL)[0].embeds[0].title, 'Case 1 | Warning');
  } finally {
    bot.restore();
  }
});

test('auto-mod: moderators, exempt roles and exempt channels are left alone', async () => {
  const bot = await standGateway({ automod: { ...AUTOMOD_ON, exemptRoles: ['900000000000000077'], exemptChannels: ['900000000000000078'] } });
  try {
    await bot.send('MESSAGE_CREATE', message('100000000000000001', 'discord.gg/a', { author: author(MOD), member: { roles: [MOD_ROLE] } }));
    await bot.send('MESSAGE_CREATE', message('100000000000000002', 'discord.gg/a', { member: { roles: ['900000000000000077'] } }));
    await bot.send('MESSAGE_CREATE', message('100000000000000003', 'discord.gg/a', { channel_id: '900000000000000078' }));
    await bot.send('MESSAGE_CREATE', message('100000000000000004', 'discord.gg/a', { author: author(TARGET, { bot: true }) }));
    assert.deepEqual(bot.discord.state.deleted, []);
  } finally {
    bot.restore();
  }
});

test('auto-mod: a flood times the member out through moderation', async () => {
  const bot = await standGateway({ automod: AUTOMOD_ON });
  try {
    for (let k = 0; k < 7; k++) {
      bot.clock.now += 300;
      await bot.send('MESSAGE_CREATE', message(`10000000000000001${k}`, `message ${k}`));
    }
    assert.ok(bot.discord.state.timeouts.has(TARGET));
    assert.equal(bot.db._raw.prepare('SELECT action FROM mod_cases').get().action, 'timeout');
  } finally {
    bot.restore();
  }
});

test('auto-mod: saving keeps the "DFO:" rules in step and leaves rules made by hand alone', async () => {
  const bot = await standGateway({});
  try {
    const rules = [
      { id: '1', name: 'DFO: Spam', trigger_type: 3 },
      { id: '2', name: 'Hand-made rule', trigger_type: 1 },
    ];
    const asked = [];
    bot.discord.state.extra = [
      ['GET', /\/auto-moderation\/rules$/, () => new Response(JSON.stringify(rules))],
      ['POST', /\/auto-moderation\/rules$/, (m, body) => (asked.push(['make', body.name]), new Response(JSON.stringify({ id: '9', ...body })))],
      ['PATCH', /\/auto-moderation\/rules\/(\d+)$/, (m, body) => (asked.push(['change', body.name]), new Response(JSON.stringify(body)))],
      ['DELETE', /\/auto-moderation\/rules\/(\d+)$/, (m) => (asked.push(['delete', m[1]]), new Response(null, { status: 204 }))],
    ];
    const config = validate(moduleOf('automod').schema, { words: ['badword'], profanity: true, slurs: false, spam: false, mentionLimit: 5, alertChannel: ALERTS }).value;
    const note = await syncRules(bot.ctx, GUILD, config, true);
    assert.deepEqual(asked, [['make', 'DFO: Blocked words'], ['make', 'DFO: Word lists'], ['make', 'DFO: Mentions'], ['delete', '1']]);
    assert.match(note, /3 DFO rules/);
    const mentions = wantedRules(config, true).get('DFO: Mentions');
    assert.deepEqual(mentions.actions.map((a) => a.type), [1, 2, 3], 'block, alert, time out');
    assert.equal(wantedRules(config, false).size, 0, 'a module turned off asks for no rules');
  } finally {
    bot.restore();
  }
});

test('raid guard: a wave of joins starts raid mode, raises verification, deals with the joiners, and the clock ends it', async () => {
  const bot = await standGateway({ antiraid: { joinCount: 3, joinSeconds: 30, raidMinutes: 10, raidAction: 'kick', alertChannel: ALERTS } });
  try {
    let level = 1;
    bot.discord.state.extra = [
      ['GET', /^\/guilds\/\d+$/, () => new Response(JSON.stringify({ id: GUILD, verification_level: level }))],
      ['PATCH', /^\/guilds\/\d+$/, (m, body) => ((level = body.verification_level), new Response('{}'))],
    ];
    const join = async (id) => {
      bot.discord.state.members.set(id, { roles: [] });
      bot.clock.now += 1000;
      await bot.send('GUILD_MEMBER_ADD', { guild_id: GUILD, user: author(id), roles: [] });
    };
    await join('900000000000000101');
    await join('900000000000000102');
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM raid_mode').get().n, 0);
    await join('900000000000000103');
    assert.equal(level, 3, 'verification raised');
    assert.equal(bot.discord.state.members.has('900000000000000103'), false, 'the joiner who made it a raid is kicked');
    await join('900000000000000104');
    assert.equal(bot.discord.state.members.has('900000000000000104'), false);
    assert.equal(bot.posts(ALERTS)[0].embeds[0].title, 'Raid mode on');
    bot.clock.now += 11 * 60_000;
    await antiraidModule.minute(bot.ctx);
    assert.equal(level, 1, 'verification given back');
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM raid_mode').get().n, 0);
  } finally {
    bot.restore();
  }
});

test('raid guard: a very new account is dealt with as set; the panel starts and ends raid mode', async () => {
  const bot = await standGateway({ antiraid: { minAccountDays: 7, youngAction: 'timeout', raiseVerification: false, alertChannel: ALERTS } });
  try {
    const newId = String((BigInt(Date.now() - 1420070400000 - 3_600_000) << 22n));
    bot.discord.state.members.set(newId, { roles: [] });
    await bot.send('GUILD_MEMBER_ADD', { guild_id: GUILD, user: author(newId), roles: [] });
    assert.ok(bot.discord.state.timeouts.has(newId));
    assert.match(bot.posts(ALERTS)[0].embeds[0].description, /1 hour old/);
    const config = (await bot.ctx.config(GUILD, 'antiraid')).config;
    const started = await antiraidModule.actions.start(bot.ctx, GUILD, { minutes: 5 }, { name: 'Owner' }, config);
    assert.match(started.message, /on for 5 minutes/);
    const ended = await antiraidModule.actions.end(bot.ctx, GUILD, {}, { name: 'Owner' }, config);
    assert.equal(ended.message, 'Raid mode is off.');
  } finally {
    bot.restore();
  }
});
