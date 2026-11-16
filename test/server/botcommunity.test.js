import { test } from 'node:test';
import assert from 'node:assert/strict';

import { welcomeModule } from '../../server-bot/src/botWelcome.js';
import { levelOf, levelsModule, publicBoard, rewardRoles, xpToNext } from '../../server-bot/src/botLevels.js';
import { applyChoice, menuMessage, roleMenusModule } from '../../server-bot/src/botRoleMenus.js';
import { emojiOf } from '../../server-bot/src/botKit.js';
import { tagsModule } from '../../server-bot/src/botTags.js';
import { announceModule, announcement, channelsOf, lastDue } from '../../server-bot/src/botAnnounce.js';
import { blankEmbed } from '../../src/bot/messageLaw.js';
import { GUILD, MOD_ROLE, TARGET, TEXT_CHANNEL, interactionFrom, standGateway } from '../botRig.mjs';

const WELCOME = '900000000000000033';
const NEWS = '900000000000000034';
const words = (content) => ({ content, embeds: [] });
const ROLE_A = '900000000000000041';
const ROLE_B = '900000000000000042';
const ROLE_C = '900000000000000043';
const author = (id, extra = {}) => ({ id, username: `user${id.slice(-2)}`, ...extra });
const join = (bot, id, extra = {}) => {
  bot.discord.state.members.set(id, { roles: [] });
  return bot.send('GUILD_MEMBER_ADD', { guild_id: GUILD, user: author(id), roles: [], ...extra });
};

test('welcome: a join is greeted, pinging only the newcomer, told by DM, and given its roles', async () => {
  const bot = await standGateway({ welcome: { joinChannel: WELCOME, leaveChannel: WELCOME, dmMessage: words('Read the rules, {name}.'), joinRoles: [ROLE_A], botRoles: [ROLE_B] } });
  try {
    await join(bot, TARGET);
    const [hello] = bot.posts(WELCOME);
    assert.match(hello.content, new RegExp(`Welcome <@${TARGET}> to DFO Online! You are member 4\\.`));
    assert.deepEqual(hello.allowed_mentions, { users: [TARGET] });
    assert.equal(bot.discord.state.dms[0].content, 'Read the rules, user12.');
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, [ROLE_A]);
    await join(bot, '900000000000000150', { user: author('900000000000000150', { bot: true }) });
    assert.deepEqual(bot.discord.state.members.get('900000000000000150').roles, [ROLE_B], 'a bot gets the bots\' roles');
    await bot.send('GUILD_MEMBER_REMOVE', { guild_id: GUILD, user: author(TARGET) });
    assert.equal(bot.posts(WELCOME).at(-1).content, 'user12 left the server.');
  } finally {
    bot.restore();
  }
});

test('welcome: a card of embeds with the member\'s avatar; a name\'s markdown shown as typed; an empty message posts nothing', async () => {
  const card = blankEmbed({ authorName: '{name}', authorIcon: '{avatar}', title: 'Welcome, {name}', thumbnail: '{avatar}', footer: '{server} - member {count}', timestamp: true });
  const bot = await standGateway({ welcome: { joinChannel: WELCOME, leaveChannel: WELCOME, joinMessage: { content: '', embeds: [card, blankEmbed({ description: 'Read <#900000000000000033>.' })] }, leaveMessage: words('') } });
  try {
    bot.clock.now = Date.UTC(2026, 10, 15, 12);
    bot.discord.state.members.set(TARGET, { roles: [] });
    await bot.send('GUILD_MEMBER_ADD', { guild_id: GUILD, user: author(TARGET, { username: 'dark_elf*', avatar: 'abc123' }), roles: [] });
    const [hello] = bot.posts(WELCOME);
    assert.equal(hello.content, undefined, 'no words, only the cards');
    const avatar = `https://cdn.discordapp.com/avatars/${TARGET}/abc123.png?size=256`;
    assert.deepEqual(hello.embeds[0], {
      color: 0x8a5a2b,
      author: { name: 'dark_elf*', icon_url: avatar },
      title: 'Welcome, dark\\_elf\\*',
      thumbnail: { url: avatar },
      footer: { text: 'DFO Online - member 4' },
      timestamp: '2026-11-15T12:00:00.000Z',
    }, 'markdown is escaped in the title, which Discord reads it in, and not in the author or footer, which it does not');
    assert.equal(hello.embeds[1].description, 'Read <#900000000000000033>.');
    await bot.send('GUILD_MEMBER_REMOVE', { guild_id: GUILD, user: author(TARGET) });
    assert.equal(bot.posts(WELCOME).length, 1, 'an empty goodbye is not sent');
    const config = (await bot.ctx.config(GUILD, 'welcome')).config;
    const actor = { id: '900000000000000160', name: 'Mac', avatar: null, roles: [], perms: 0n, owner: true };
    let reads = 0;
    const counting = { ...bot.ctx, snapshot: (guildId) => (reads++, bot.ctx.snapshot(guildId)) };
    assert.deepEqual(await welcomeModule.actions.test(counting, GUILD, {}, actor, config), { ok: true, message: 'A test welcome was posted.' });
    assert.equal(reads, 1, 'the test builds the welcome once');
    assert.match(bot.posts(WELCOME).at(-1).embeds[0].thumbnail.url, /^https:\/\/cdn\.discordapp\.com\/embed\/avatars\/[0-5]\.png$/, 'no avatar: Discord\'s default');
    const before = bot.posts(WELCOME).length;
    await welcomeModule.events.GUILD_MEMBER_ADD(bot.ctx, { guild_id: GUILD, user: author('900000000000000161') }, { ...config, joinMessage: words(' ') });
    assert.equal(bot.posts(WELCOME).length, before, 'an empty welcome is not posted');
    bot.discord.state.closed.add(WELCOME);
    assert.equal((await welcomeModule.actions.test(bot.ctx, GUILD, {}, actor, config)).message, 'The bot could not post in that channel.');
    const empty = { ...config, joinMessage: words(' ') };
    assert.equal((await welcomeModule.actions.test(bot.ctx, GUILD, {}, actor, empty)).message, 'The welcome message is empty.');
  } finally {
    bot.restore();
  }
});

test('welcome: roles wait for the rules screening, or for the delay, then the clock gives them', async () => {
  const bot = await standGateway({ welcome: { joinRoles: [ROLE_A], delayMinutes: 10 } });
  try {
    await join(bot, TARGET, { pending: true });
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, []);
    await bot.send('GUILD_MEMBER_UPDATE', { guild_id: GUILD, user: author(TARGET), roles: [], pending: false });
    await welcomeModule.minute(bot.ctx);
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, [], 'the delay starts when the screening is passed');
    bot.clock.now += 11 * 60_000;
    await welcomeModule.minute(bot.ctx);
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, [ROLE_A]);
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM welcome_pending').get().n, 0);
  } finally {
    bot.restore();
  }
});

test('levels: the curve, the level a total reaches, and which rewards are held', () => {
  assert.deepEqual([0, 1, 2, 10].map(xpToNext), [100, 155, 220, 1100]);
  assert.deepEqual(levelOf(0), { level: 0, into: 0, need: 100 });
  assert.deepEqual(levelOf(255), { level: 2, into: 0, need: 220 });
  const rewards = [{ level: 5, role: ROLE_A }, { level: 10, role: ROLE_B }, { level: 20, role: ROLE_C }];
  assert.deepEqual(rewardRoles(rewards, 12, true), { hold: [ROLE_A, ROLE_B], take: [ROLE_C] });
  assert.deepEqual(rewardRoles(rewards, 12, false), { hold: [ROLE_B], take: [ROLE_A, ROLE_C] });
  assert.deepEqual(rewardRoles(rewards, 1, true), { hold: [], take: [ROLE_A, ROLE_B, ROLE_C] });
});

const LEVELS_ON = { xpMin: 60, xpMax: 60, cooldownSeconds: 60, rewards: [{ level: 1, role: ROLE_A }], announce: 'same' };
const chat = (bot, id, content = 'hello', channel = TEXT_CHANNEL) =>
  bot.send('MESSAGE_CREATE', { id, guild_id: GUILD, channel_id: channel, author: author(TARGET), member: { roles: [] }, content });

test('levels: a message earns once a cooldown; a level-up is said where it happened and rewarded', async () => {
  const bot = await standGateway({ levels: LEVELS_ON });
  try {
    await chat(bot, '100000000000000001');
    await chat(bot, '100000000000000002');
    assert.equal(bot.db._raw.prepare('SELECT xp FROM levels').get().xp, 60, 'the second message was inside the cooldown');
    bot.clock.now += 61_000;
    await chat(bot, '100000000000000003');
    const row = bot.db._raw.prepare('SELECT xp, level, messages FROM levels').get();
    assert.deepEqual({ ...row }, { xp: 120, level: 1, messages: 2 });
    const said = bot.posts(TEXT_CHANNEL).at(-1);
    assert.equal(said.content, `<@${TARGET}> reached level 1!`);
    assert.deepEqual(said.allowed_mentions, { users: [TARGET] });
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, [ROLE_A]);
  } finally {
    bot.restore();
  }
});

test('levels: with mentions off in the settings, a level-up names the member and pings no one', async () => {
  const bot = await standGateway({ levels: { ...LEVELS_ON, levelUpPing: false } });
  try {
    await chat(bot, '100000000000000001');
    bot.clock.now += 61_000;
    await chat(bot, '100000000000000002');
    const said = bot.posts(TEXT_CHANNEL).at(-1);
    assert.equal(said.content, `<@${TARGET}> reached level 1!`);
    assert.deepEqual(said.allowed_mentions, { users: [] });
  } finally {
    bot.restore();
  }
});

test('levels: voice earns by the minute up to a cap; a no-experience channel earns nothing', async () => {
  const bot = await standGateway({ levels: { ...LEVELS_ON, voiceXp: 5, noXpChannels: ['900000000000000079'] } });
  try {
    await chat(bot, '100000000000000001', 'hi', '900000000000000079');
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM levels').get().n, 0);
    const voice = (channel) => bot.send('VOICE_STATE_UPDATE', { guild_id: GUILD, user_id: TARGET, channel_id: channel, member: { user: author(TARGET), roles: [] } });
    await voice('900000000000000060');
    bot.clock.now += 10 * 60_000 + 5_000;
    await voice(null);
    assert.deepEqual({ ...bot.db._raw.prepare('SELECT xp, voice_minutes FROM levels').get() }, { xp: 50, voice_minutes: 10 });
  } finally {
    bot.restore();
  }
});

test('levels: /rank and /leaderboard answer; the public board carries no user id and can be closed; the panel gives and takes', async () => {
  const bot = await standGateway({ levels: LEVELS_ON });
  try {
    await chat(bot, '100000000000000001');
    const config = (await bot.ctx.config(GUILD, 'levels')).config;
    const rank = await levelsModule.command(bot.ctx, interactionFrom(TARGET, { name: 'rank' }), config);
    assert.equal(rank.data.embeds[0].title, 'user12: level 0');
    assert.equal(rank.data.embeds[0].fields[0].value, '#1');
    const board = await levelsModule.command(bot.ctx, interactionFrom(TARGET, { name: 'leaderboard' }), config);
    assert.match(board.data.embeds[0].description, /\*\*1\.\*\* user12: level 0 \(60 xp\)/);
    const open = await publicBoard(bot.ctx, GUILD, 0);
    assert.deepEqual(Object.keys(open.rows[0]).sort(), ['level', 'name', 'rank', 'xp'], 'no avatar: its address holds the user id');
    assert.ok(!JSON.stringify(open).includes(TARGET));
    for (const offset of [Infinity, -5, 1.5, NaN, 1e300]) assert.equal((await publicBoard(bot.ctx, GUILD, offset)).rows[0].rank, 1, String(offset));
    assert.deepEqual((await publicBoard(bot.ctx, GUILD, 5)).rows, [], 'past the last row, nothing');
    const giver = { mayGive: () => null };
    await levelsModule.actions.give(bot.ctx, GUILD, { user: TARGET, amount: -1000 }, {}, config);
    assert.equal(bot.db._raw.prepare('SELECT xp FROM levels').get().xp, 0, 'taking stops at nothing');
    // a level that hands out a reward role is given only by someone who could give that role in Discord
    const rewarded = { ...config, rewards: [{ level: 2, role: '900000000000000077' }] };
    const asked = [];
    const shut = await levelsModule.actions.give(bot.ctx, GUILD, { user: TARGET, amount: 500 }, { mayGive: (ids) => (asked.push(ids), { role: ids[0], why: 'above' }) }, rewarded);
    assert.equal(shut.ok, false);
    assert.deepEqual(asked, [['900000000000000077']]);
    assert.equal(bot.db._raw.prepare('SELECT xp FROM levels').get().xp, 0, 'nothing given');
    assert.equal((await levelsModule.actions.give(bot.ctx, GUILD, { user: TARGET, amount: 500 }, {}, rewarded)).ok, false, 'with no way to ask, no');
    await levelsModule.actions.give(bot.ctx, GUILD, { user: TARGET, amount: 500 }, giver, config);
    assert.equal(bot.db._raw.prepare('SELECT level FROM levels').get().level, 3, '500 is past 100 + 155 + 220');
    assert.equal(bot.posts(TEXT_CHANNEL).filter((p) => /level 3/.test(p.content ?? '')).length, 0, 'a panel grant is not announced');
    const closed = await standGateway({ levels: { ...LEVELS_ON, publicBoard: false } });
    try {
      assert.equal(await publicBoard(closed.ctx, GUILD, 0), null);
    } finally {
      closed.restore();
    }
  } finally {
    bot.restore();
  }
});

const MENU = { name: 'colours', channel: TEXT_CHANNEL, title: 'Colours', description: '', style: 'buttons', mode: 'toggle', options: [{ role: ROLE_A, label: 'Red', emoji: '🔴' }, { role: ROLE_B, label: '', emoji: '<:blue:900000000000000099>' }] };

test('role menus: the message each style is posted as', () => {
  const names = new Map([[ROLE_B, 'Blue']]);
  const buttons = menuMessage(MENU, names, '#336699');
  assert.deepEqual(buttons.components[0].components.map((b) => [b.custom_id, b.label]), [[`bot:rolemenus:colours:${ROLE_A}`, 'Red'], [`bot:rolemenus:colours:${ROLE_B}`, 'Blue']]);
  assert.deepEqual(buttons.components[0].components[1].emoji, { id: '900000000000000099', name: 'blue', animated: false });
  const list = menuMessage({ ...MENU, style: 'select', mode: 'unique' }, names, '#336699');
  assert.equal(list.components[0].components[0].max_values, 1);
  const reactions = menuMessage({ ...MENU, style: 'reactions' }, names, '#336699');
  assert.deepEqual(reactions.components, []);
  assert.match(reactions.embeds[0].description, /🔴 Red/);
  assert.equal(emojiOf(''), null);
});

test('role menus: a press toggles, one-at-a-time takes the others, kept roles stay, and only offered roles are touched', async () => {
  const bot = await standGateway({});
  try {
    const member = () => bot.discord.state.members.get(TARGET).roles;
    await applyChoice(bot.ctx, GUILD, TARGET, [], MENU, [ROLE_A], 'press');
    assert.deepEqual(member(), [ROLE_A]);
    await applyChoice(bot.ctx, GUILD, TARGET, member(), MENU, [ROLE_A], 'press');
    assert.deepEqual(member(), []);
    bot.discord.state.members.get(TARGET).roles = [ROLE_A];
    await applyChoice(bot.ctx, GUILD, TARGET, member(), { ...MENU, mode: 'unique' }, [ROLE_B], 'press');
    assert.deepEqual(member(), [ROLE_B]);
    await applyChoice(bot.ctx, GUILD, TARGET, member(), { ...MENU, mode: 'keep' }, [ROLE_B], 'press');
    assert.deepEqual(member(), [ROLE_B], 'a kept role is not taken back');
    await applyChoice(bot.ctx, GUILD, TARGET, member(), MENU, [MOD_ROLE], 'press');
    assert.deepEqual(member(), [ROLE_B], 'a role the menu does not offer is never given');
    await applyChoice(bot.ctx, GUILD, TARGET, member(), MENU, [ROLE_A], 'pick');
    assert.deepEqual(member(), [ROLE_A], 'a pick sets the menu\'s roles to the ones picked');
  } finally {
    bot.restore();
  }
});

test('role menus: publishing posts, then edits; a reactions menu reacts and answers reactions', async () => {
  const bot = await standGateway({ rolemenus: { menus: [{ ...MENU, style: 'reactions' }] } });
  try {
    const config = (await bot.ctx.config(GUILD, 'rolemenus')).config;
    assert.equal((await roleMenusModule.actions.publish(bot.ctx, GUILD, { name: 'colours' }, {}, config)).message, 'The menu was posted.');
    assert.deepEqual(bot.discord.state.reactions, ['🔴', 'blue:900000000000000099']);
    assert.equal((await roleMenusModule.actions.publish(bot.ctx, GUILD, { name: 'colours' }, {}, config)).message, 'The menu was updated.');
    assert.equal(bot.posts(TEXT_CHANNEL).length, 1, 'publishing again edits the same message');
    const messageId = bot.db._raw.prepare('SELECT message_id FROM rolemenu_posts').get().message_id;
    await bot.send('MESSAGE_REACTION_ADD', { guild_id: GUILD, message_id: messageId, user_id: TARGET, emoji: { name: 'blue', id: '900000000000000099' } });
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, [ROLE_B]);
    await bot.send('MESSAGE_REACTION_REMOVE', { guild_id: GUILD, message_id: messageId, user_id: TARGET, emoji: { name: 'blue', id: '900000000000000099' } });
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, []);
    const pressed = await roleMenusModule.component(bot.ctx, interactionFrom(TARGET, { type: 3, customId: `bot:rolemenus:colours:${ROLE_A}` }), ['colours', ROLE_A], config);
    assert.equal(pressed.data.content, `Given: <@&${ROLE_A}>.`);
    assert.equal(pressed.data.flags, 64);
  } finally {
    bot.restore();
  }
});

const TAGS_ON = {
  prefix: '!',
  tags: [
    { name: 'rules', reply: words('Be kind, {name}.'), roles: [] },
    { name: 'staff', reply: { content: '', embeds: [blankEmbed({ description: 'Staff only.' })] }, roles: [MOD_ROLE] },
    { name: 'blank', reply: words(''), roles: [] },
  ],
};

test('tags: the prefix calls a tag up as a reply; a tag kept to roles answers only them; /tag offers names as typed', async () => {
  const bot = await standGateway({ tags: TAGS_ON });
  try {
    const say = (content, roles = []) => bot.send('MESSAGE_CREATE', { id: '100000000000000001', guild_id: GUILD, channel_id: TEXT_CHANNEL, author: author(TARGET), member: { roles }, content });
    await say('!rules please');
    assert.equal(bot.posts(TEXT_CHANNEL)[0].content, 'Be kind, user12.');
    assert.equal(bot.posts(TEXT_CHANNEL)[0].message_reference.message_id, '100000000000000001');
    await say('!staff');
    assert.equal(bot.posts(TEXT_CHANNEL).length, 1);
    await say('!staff', [MOD_ROLE]);
    assert.equal(bot.posts(TEXT_CHANNEL)[1].embeds[0].description, 'Staff only.');
    const config = (await bot.ctx.config(GUILD, 'tags')).config;
    const typing = { ...interactionFrom(TARGET, { name: 'tag', options: [{ type: 3, name: 'name', value: 'ru', focused: true }] }), type: 4 };
    assert.deepEqual((await tagsModule.command(bot.ctx, typing, config)).data.choices, [{ name: 'rules', value: 'rules' }]);
    const asked = await tagsModule.command(bot.ctx, interactionFrom(TARGET, { name: 'tag', options: [{ type: 3, name: 'name', value: 'rules' }] }), config);
    assert.equal(asked.data.content, 'Be kind, user12.');
    await say('!blank');
    assert.equal(bot.posts(TEXT_CHANNEL).length, 2, 'a tag with nothing to say posts nothing');
    const blank = await tagsModule.command(bot.ctx, interactionFrom(TARGET, { name: 'tag', options: [{ type: 3, name: 'name', value: 'blank' }] }), config);
    assert.equal(blank.data.content, 'That tag has no answer yet.');
  } finally {
    bot.restore();
  }
});

test('announcements: when each schedule falls due, in UTC', () => {
  const now = Date.UTC(2026, 10, 18, 12, 30); // a Wednesday
  assert.equal(lastDue({ repeat: 'daily', at: '12:00' }, now), Date.UTC(2026, 10, 18, 12, 0));
  assert.equal(lastDue({ repeat: 'daily', at: '13:00' }, now), Date.UTC(2026, 10, 17, 13, 0));
  assert.equal(lastDue({ repeat: 'hourly', at: '00:45' }, now), Date.UTC(2026, 10, 18, 11, 45));
  assert.equal(lastDue({ repeat: 'weekly', at: '09:00', weekday: '1' }, now), Date.UTC(2026, 10, 16, 9, 0));
  assert.equal(lastDue({ repeat: 'once', at: '2026-11-18 12:15' }, now), Date.UTC(2026, 10, 18, 12, 15));
  assert.equal(lastDue({ repeat: 'once', at: '12:15' }, now), 0, 'once needs a date');
  assert.equal(lastDue({ repeat: 'never', at: '12:00' }, now), 0);
});

const NEWS_ITEM = {
  name: 'news',
  channels: [TEXT_CHANNEL, NEWS, TEXT_CHANNEL],
  message: { content: 'Patch day', embeds: [blankEmbed({ title: 'v2', color: '#336699', thumbnail: '{server_icon}', footer: '{server}' }), blankEmbed({ title: 'Fixes', fields: [{ name: 'Bugs', value: 'Fewer', inline: true }] })] },
  ping: 'role',
  role: ROLE_A,
  repeat: 'daily',
  at: '12:00',
  weekday: '1',
};

test('announcements: words and embeds, the server filled in, and only the named mention allowed', () => {
  const snap = { guildId: GUILD, name: 'DFO_Online', icon: 'ic0n' };
  const message = announcement(NEWS_ITEM, snap, Date.UTC(2026, 10, 18));
  assert.equal(message.content, `<@&${ROLE_A}> Patch day`);
  assert.deepEqual(message.allowed_mentions, { roles: [ROLE_A] });
  assert.deepEqual(message.embeds.map((e) => e.title), ['v2', 'Fixes']);
  assert.deepEqual(message.embeds[0].thumbnail, { url: `https://cdn.discordapp.com/icons/${GUILD}/ic0n.png?size=256` });
  assert.deepEqual(message.embeds[0].footer, { text: 'DFO_Online' });
  assert.deepEqual(announcement({ ...NEWS_ITEM, ping: 'none' }, snap, 0).allowed_mentions, { parse: [] });
  assert.equal(announcement({ ...NEWS_ITEM, ping: 'everyone', message: words('') }, snap, 0), null, 'a mention alone says nothing');
  const cards = announcement({ ...NEWS_ITEM, ping: 'none', message: { content: '', embeds: NEWS_ITEM.message.embeds } }, snap, 0);
  assert.equal('content' in cards, false, 'embeds alone carry no empty words');
  assert.deepEqual(channelsOf(NEWS_ITEM), [TEXT_CHANNEL, NEWS], 'each channel once');
});

test('announcements: each falls due once in every channel it names, a stale one is skipped, and a refusing channel is told', async () => {
  const bot = await standGateway({ announce: { messages: [NEWS_ITEM] } });
  try {
    let reads = 0;
    const counting = { ...bot.ctx, snapshot: (guildId) => (reads++, bot.ctx.snapshot(guildId)) };
    bot.clock.now = Date.UTC(2026, 10, 18, 11, 0);
    await announceModule.minute(counting);
    assert.equal(reads, 0, 'nothing is built while nothing is due');
    bot.clock.now = Date.UTC(2026, 10, 18, 12, 5);
    await announceModule.minute(counting);
    await announceModule.minute(counting);
    assert.deepEqual([bot.posts(TEXT_CHANNEL).length, bot.posts(NEWS).length], [1, 1], 'sent once for the day, in each');
    assert.equal(reads, 1, 'built when due, and not again once sent');
    assert.deepEqual(bot.posts(NEWS)[0].embeds.map((e) => e.title), ['v2', 'Fixes']);
    bot.clock.now = Date.UTC(2026, 10, 19, 13, 0);
    await announceModule.minute(bot.ctx);
    assert.equal(bot.posts(TEXT_CHANNEL).length, 1, 'an hour late is skipped');
    const config = (await bot.ctx.config(GUILD, 'announce')).config;
    const send = (name) => announceModule.actions.send(bot.ctx, GUILD, { name }, {}, config);
    assert.deepEqual(await send('news'), { ok: true, message: 'Sent in 2 channels.' });
    assert.equal((await send('none')).ok, false);
    bot.discord.state.closed.add(NEWS);
    assert.deepEqual(await send('news'), { ok: false, message: 'Sent in 1 of 2 channels. The bot could not post in the rest.' });
    bot.discord.state.closed.add(TEXT_CHANNEL);
    assert.deepEqual(await send('news'), { ok: false, message: 'The bot could not post in those channels.' });
    const quiet = { messages: [{ ...NEWS_ITEM, message: words('') }] };
    assert.deepEqual(await announceModule.actions.send(bot.ctx, GUILD, { name: 'news' }, {}, quiet), { ok: false, message: 'It has nothing to say yet.' });
    const nowhere = { messages: [{ ...NEWS_ITEM, channels: [] }] };
    assert.deepEqual(await announceModule.actions.send(bot.ctx, GUILD, { name: 'news' }, {}, nowhere), { ok: false, message: 'Choose its channels first.' });
  } finally {
    bot.restore();
  }
});

test('announcements: one saved for another server\'s channel is never sent - the bot reads only this server\'s channels back', async () => {
  const THEIRS = '800000000000000031';
  const item = { name: 'spam', channels: [TEXT_CHANNEL], message: words('Free gold'), ping: 'everyone', role: '', repeat: 'hourly', at: '12:05', weekday: '1' };
  const bot = await standGateway({ announce: { messages: [item] } });
  try {
    // written straight into the store, as a save could have before the panel refused another server's channel
    bot.db._raw.prepare("UPDATE guild_config SET config = json_set(config, '$.messages[0].channels[0]', ?) WHERE module = 'announce'").run(THEIRS);
    bot.dispatcher.forget(GUILD, 'announce');
    bot.clock.now = Date.UTC(2026, 10, 18, 12, 6);
    await announceModule.minute(bot.ctx);
    assert.equal(bot.posts(THEIRS).length, 0);
    assert.deepEqual((await bot.ctx.config(GUILD, 'announce')).config.messages[0].channels, []);
  } finally {
    bot.restore();
  }
});
