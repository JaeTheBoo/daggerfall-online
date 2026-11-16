import { test } from 'node:test';
import assert from 'node:assert/strict';

import { draw, endGiveaway, giveawaysModule, startGiveaway } from '../../server-bot/src/botGiveaways.js';
import { pollsModule, postPoll, suggestModule } from '../../server-bot/src/botPolls.js';
import { ticketOverwrites, ticketsModule } from '../../server-bot/src/botTickets.js';
import { birthdaysModule, birthdaysOn, dayNumber } from '../../server-bot/src/botBirthdays.js';
import { statsModule } from '../../server-bot/src/botStats.js';
import { feedItems, feedText, feedUrl, socialsModule, FEED_BYTES_MAX, FEED_ITEMS_MAX } from '../../server-bot/src/botSocials.js';
import { GUILD, MEMBER, MOD, MOD_ROLE, OWNER, TARGET, TEXT_CHANNEL, guildWithRanks, interactionFrom, standGateway } from '../botRig.mjs';

const OTHER = '900000000000000013';
const author = (id) => ({ id, username: `user${id.slice(-2)}` });
const configOf = async (bot, moduleId) => (await bot.ctx.config(GUILD, moduleId)).config;
const enter = (bot, id, userId, roles = []) =>
  giveawaysModule.component(bot.ctx, interactionFrom(userId, { type: 3, roles, customId: `bot:giveaways:enter:${id}` }), ['enter', String(id)], {});

test('giveaways: a draw is the count asked for, with no one twice, from the pool alone', () => {
  const pool = ['a', 'b', 'c', 'd', 'e'];
  for (let k = 0; k < 50; k++) {
    const won = draw(pool, 3);
    assert.equal(new Set(won).size, 3);
    assert.ok(won.every((who) => pool.includes(who)));
  }
  assert.deepEqual(draw(['a'], 5), ['a'], 'never more winners than entries');
  assert.deepEqual(draw(pool, 2, () => 0), ['a', 'e'], 'a picked entry is replaced by the last, so none repeats');
});

test('giveaways: entering toggles, a role can be required, and the clock ends it with the winners told', async () => {
  const bot = await standGateway({ giveaways: { channel: TEXT_CHANNEL } });
  try {
    const started = await startGiveaway(bot.ctx, GUILD, { prize: 'A dragon', durationS: 3600, winners: 1, channelId: TEXT_CHANNEL, role: MOD_ROLE, hostId: OWNER });
    assert.match(started.message, /Giveaway 1 runs for 1 hour/);
    const card = bot.posts(TEXT_CHANNEL)[0];
    assert.equal(card.components[0].components[0].custom_id, 'bot:giveaways:enter:1');
    assert.match((await enter(bot, 1, TARGET)).data.content, /Only <@&/);
    assert.match((await enter(bot, 1, MOD, [MOD_ROLE])).data.content, /You are in/);
    assert.match((await enter(bot, 1, MOD, [MOD_ROLE])).data.content, /You left/);
    await enter(bot, 1, MOD, [MOD_ROLE]);
    await giveawaysModule.minute(bot.ctx);
    assert.equal(bot.db._raw.prepare('SELECT ended FROM giveaways').get().ended, 0, 'not yet');
    bot.clock.now += 3_601_000;
    await giveawaysModule.minute(bot.ctx);
    const told = bot.posts(TEXT_CHANNEL).at(-1);
    assert.equal(told.content, `<@${MOD}> won **A dragon**!`);
    assert.deepEqual(told.allowed_mentions, { users: [MOD] });
    assert.deepEqual(bot.discord.state.edits.at(-1).components, [], 'the ended card has no button');
    assert.equal((await endGiveaway(bot.ctx, GUILD, 1, false)).ok, false, 'ended once');
  } finally {
    bot.restore();
  }
});

test('giveaways: a reroll leaves out the last winners when enough entered', async () => {
  const bot = await standGateway({ giveaways: { channel: TEXT_CHANNEL } });
  try {
    await startGiveaway(bot.ctx, GUILD, { prize: 'Gold', durationS: 60, winners: 1, channelId: TEXT_CHANNEL, role: '', hostId: OWNER });
    await enter(bot, 1, TARGET);
    await enter(bot, 1, OTHER);
    await endGiveaway(bot.ctx, GUILD, 1, false);
    const first = JSON.parse(bot.db._raw.prepare('SELECT winner_ids FROM giveaways').get().winner_ids)[0];
    await endGiveaway(bot.ctx, GUILD, 1, true);
    const second = JSON.parse(bot.db._raw.prepare('SELECT winner_ids FROM giveaways').get().winner_ids)[0];
    assert.notEqual(second, first);
  } finally {
    bot.restore();
  }
});

test('polls: Discord\'s own poll, two to ten answers, Manage Messages to start one', async () => {
  const bot = await standGateway({ polls: {} });
  try {
    assert.equal((await postPoll(bot.ctx, TEXT_CHANNEL, { question: 'Best city?', answers: 'Daggerfall', hours: 2, many: false })).ok, false);
    const done = await postPoll(bot.ctx, TEXT_CHANNEL, { question: 'Best city?', answers: 'Daggerfall; Wayrest | Sentinel', hours: 2, many: true });
    assert.equal(done.ok, true);
    const poll = bot.posts(TEXT_CHANNEL)[0].poll;
    assert.deepEqual(poll.answers.map((a) => a.poll_media.text), ['Daggerfall', 'Wayrest', 'Sentinel']);
    assert.deepEqual([poll.duration, poll.allow_multiselect], [2, true]);
    const refused = await pollsModule.command(bot.ctx, interactionFrom(MEMBER, { name: 'poll' }), {});
    assert.match(refused.data.content, /Manage Messages/);
  } finally {
    bot.restore();
  }
});

test('suggestions: a card with two votes; only staff mark it, and the card says who did', async () => {
  const bot = await standGateway({ suggest: { channel: TEXT_CHANNEL } });
  try {
    const config = await configOf(bot, 'suggest');
    await suggestModule.command(bot.ctx, interactionFrom(TARGET, { name: 'suggest', options: [{ type: 3, name: 'idea', value: 'More horses' }] }), config);
    assert.equal(bot.posts(TEXT_CHANNEL)[0].embeds[0].description, 'More horses');
    assert.deepEqual(bot.discord.state.reactions, ['👍', '👎']);
    const press = (userId, perms) => ({ ...interactionFrom(userId, { type: 3, perms, customId: 'bot:suggest:taken' }), message: { embeds: [{ title: 'Suggestion', description: 'More horses' }] } });
    assert.match((await suggestModule.component(bot.ctx, press(TARGET, '0'), ['taken'], config)).data.content, /Only staff/);
    const marked = await suggestModule.component(bot.ctx, press(MOD, String(1n << 13n)), ['taken'], config);
    assert.equal(marked.type, 7);
    assert.equal(marked.data.embeds[0].fields[0].value, 'Taken by user10.');
    assert.equal(marked.data.embeds[0].description, 'More horses');
  } finally {
    bot.restore();
  }
});

test('starboard: shown at the threshold without the author\'s own star, kept counted, and taken down below it', async () => {
  const STARS = '900000000000000070';
  const bot = await standGateway({ starboard: { channel: STARS, threshold: 2 } });
  try {
    let count = 2;
    let users = [{ id: TARGET }, { id: MOD }];
    bot.discord.state.extra = [
      ['GET', /^\/channels\/\d+\/messages\/100000000000000001$/, () => new Response(JSON.stringify({ id: '100000000000000001', channel_id: TEXT_CHANNEL, author: author(TARGET), content: 'a fine screenshot', timestamp: new Date().toISOString(), reactions: [{ emoji: { name: '⭐' }, count }] }))],
      ['GET', /\/reactions\//, () => new Response(JSON.stringify(users))],
    ];
    const react = () => bot.send('MESSAGE_REACTION_ADD', { guild_id: GUILD, channel_id: TEXT_CHANNEL, message_id: '100000000000000001', user_id: MOD, emoji: { name: '⭐' } });
    await react();
    assert.equal(bot.posts(STARS).length, 0, 'two stars, one the author\'s own, is one');
    count = 3;
    users = [{ id: TARGET }, { id: MOD }, { id: OTHER }];
    await react();
    assert.match(bot.posts(STARS)[0].content, /\*\*2\*\*/);
    count = 4;
    users.push({ id: OWNER });
    await react();
    assert.match(bot.discord.state.edits.at(-1).content, /\*\*3\*\*/);
    assert.equal(bot.posts(STARS).length, 1, 'the same post is edited');
    count = 1;
    users = [{ id: OTHER }];
    await bot.send('MESSAGE_REACTION_REMOVE', { guild_id: GUILD, channel_id: TEXT_CHANNEL, message_id: '100000000000000001', user_id: MOD, emoji: { name: '⭐' } });
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM starboard_posts').get().n, 0);
  } finally {
    bot.restore();
  }
});

test('tickets: a private channel for the member and staff, one at a time, closed by them with a transcript', async () => {
  const LOGS = '900000000000000071';
  const bot = await standGateway({ tickets: { staffRoles: [MOD_ROLE], logChannel: LOGS, maxOpen: 1 } });
  try {
    const over = ticketOverwrites(GUILD, TARGET, [MOD_ROLE], '900000000000000098');
    assert.deepEqual(over.map((o) => [o.id, o.allow === '0' ? 'deny' : 'allow']), [[GUILD, 'deny'], [TARGET, 'allow'], [MOD_ROLE, 'allow'], ['900000000000000098', 'allow']]);
    const config = await configOf(bot, 'tickets');
    const pending = [];
    bot.ctx.later = (work) => pending.push(work);
    const open = (userId) => ticketsModule.component(bot.ctx, interactionFrom(userId, { type: 3, customId: 'bot:tickets:open' }), ['open'], config);
    await open(TARGET);
    await Promise.all(pending.splice(0));
    const [ticket] = bot.db._raw.prepare('SELECT * FROM tickets').all();
    assert.equal(bot.discord.state.channels.get(ticket.channel_id).name, 'ticket-1');
    assert.match(bot.discord.state.edits.at(-1).content, /Your ticket is open/);
    await open(TARGET);
    await Promise.all(pending.splice(0));
    assert.match(bot.discord.state.edits.at(-1).content, /open already/);
    const close = (userId, roles = []) => ticketsModule.component(bot.ctx, interactionFrom(userId, { type: 3, roles, customId: 'bot:tickets:close', channelId: ticket.channel_id }), ['close'], config);
    await close(OTHER);
    await Promise.all(pending.splice(0));
    assert.match(bot.discord.state.edits.at(-1).content, /Only the member who opened it/);
    await close(MOD, [MOD_ROLE]);
    await Promise.all(pending.splice(0));
    assert.ok(bot.discord.state.calls.some((c) => c.method === 'POST' && c.path === `/channels/${LOGS}/messages`), 'a transcript was posted');
    assert.ok(bot.discord.state.gone.includes(ticket.channel_id));
    assert.equal(bot.db._raw.prepare('SELECT closed_by FROM tickets').get().closed_by, MOD);
  } finally {
    bot.restore();
  }
});

test('birthdays: set and checked, wished at the hour with the day\'s role, the role taken back next day; 29 February kept on the 28th', async () => {
  assert.deepEqual(birthdaysOn(new Date(Date.UTC(2027, 1, 28))), [[2, 28], [2, 29]]);
  assert.deepEqual(birthdaysOn(new Date(Date.UTC(2028, 1, 28))), [[2, 28]]);
  const CAKE = '900000000000000044';
  const bot = await standGateway({ birthdays: { channel: TEXT_CHANNEL, role: CAKE, hour: 9 } });
  try {
    const set = (month, day) => birthdaysModule.command(bot.ctx, interactionFrom(TARGET, { name: 'birthday', options: [{ type: 1, name: 'set', options: [{ type: 4, name: 'month', value: month }, { type: 4, name: 'day', value: day }] }] }), {});
    assert.match((await set(2, 30)).data.content, /not a day/);
    assert.match((await set(11, 18)).data.content, /18 November/);
    bot.clock.now = Date.UTC(2026, 10, 18, 8, 0);
    await birthdaysModule.minute(bot.ctx);
    assert.equal(bot.posts(TEXT_CHANNEL).length, 0, 'before the hour');
    bot.clock.now = Date.UTC(2026, 10, 18, 9, 1);
    await birthdaysModule.minute(bot.ctx);
    await birthdaysModule.minute(bot.ctx);
    assert.equal(bot.posts(TEXT_CHANNEL).length, 1, 'wished once');
    assert.equal(bot.posts(TEXT_CHANNEL)[0].embeds[0].description, `Happy birthday, <@${TARGET}>!`);
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, [CAKE]);
    assert.equal(bot.db._raw.prepare('SELECT role_on FROM birthdays').get().role_on, dayNumber(new Date(Date.UTC(2026, 10, 18))));
    bot.clock.now = Date.UTC(2026, 10, 19, 0, 1);
    await birthdaysModule.minute(bot.ctx);
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, []);
  } finally {
    bot.restore();
  }
});

test('birthdays: an empty message is not sent - no bare mention - and the day\'s role is still given', async () => {
  const CAKE = '900000000000000044';
  const bot = await standGateway({ birthdays: { channel: TEXT_CHANNEL, role: CAKE, hour: 9, pingMember: true, message: { content: '', embeds: [] } } });
  try {
    await birthdaysModule.command(bot.ctx, interactionFrom(TARGET, { name: 'birthday', options: [{ type: 1, name: 'set', options: [{ type: 4, name: 'month', value: 11 }, { type: 4, name: 'day', value: 18 }] }] }), {});
    bot.clock.now = Date.UTC(2026, 10, 18, 9, 1);
    await birthdaysModule.minute(bot.ctx);
    assert.equal(bot.posts(TEXT_CHANNEL).length, 0);
    assert.deepEqual(bot.discord.state.members.get(TARGET).roles, [CAKE]);
  } finally {
    bot.restore();
  }
});

test('voice rooms: joining the hub makes a room and moves the member in; the room goes when it empties', async () => {
  const HUB = '900000000000000080';
  const bot = await standGateway({ tempvoice: { hub: HUB, limit: 4 } });
  try {
    const voice = (channel) => bot.send('VOICE_STATE_UPDATE', { guild_id: GUILD, user_id: TARGET, channel_id: channel, member: { user: author(TARGET), roles: [] } });
    await voice(HUB);
    const room = bot.db._raw.prepare('SELECT * FROM temp_voice').get();
    assert.equal(bot.discord.state.channels.get(room.channel_id).name, "user12's room");
    assert.equal(bot.discord.state.channels.get(room.channel_id).user_limit, 4);
    assert.ok(bot.discord.state.calls.some((c) => c.method === 'PATCH' && c.body.channel_id === room.channel_id), 'moved in');
    await voice(room.channel_id);
    await voice(null);
    assert.ok(bot.discord.state.gone.includes(room.channel_id));
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM temp_voice').get().n, 0);
  } finally {
    bot.restore();
  }
});

test('voice rooms: a room no one could be moved into goes at once, and one left empty while the bot was away goes on its return', async () => {
  const HUB = '900000000000000080';
  const bot = await standGateway({ tempvoice: { hub: HUB } });
  try {
    const voice = (user, channel) => bot.send('VOICE_STATE_UPDATE', { guild_id: GUILD, user_id: user, channel_id: channel, member: { user: author(user), roles: [] } });
    bot.discord.state.extra = [['PATCH', /^\/guilds\/\d+\/members\/\d+$/, () => new Response(JSON.stringify({ code: 50013 }), { status: 403 })]];
    await voice(TARGET, HUB);
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM temp_voice').get().n, 0, 'not moved: no room kept');
    assert.equal(bot.discord.state.gone.length, 1);
    bot.discord.state.extra = [];
    await voice(MOD, HUB);
    const room = bot.db._raw.prepare('SELECT * FROM temp_voice').get();
    await voice(MOD, room.channel_id);
    // the bot is away; the member leaves; the server arrives again with no one in voice
    await bot.send('GUILD_CREATE', { ...guildWithRanks(), voice_states: [] });
    assert.ok(bot.discord.state.gone.includes(room.channel_id));
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM temp_voice').get().n, 0);
    assert.deepEqual(bot.cache.inVoice(GUILD), [], 'and the cache holds no one who left meanwhile');
  } finally {
    bot.restore();
  }
});

test('invites: the invite whose count rose is the one a new member used', async () => {
  const REPORTS = '900000000000000072';
  const bot = await standGateway({ invites: { channel: REPORTS } });
  try {
    let invites = [{ code: 'abc', uses: 3, inviter: { id: MOD } }, { code: 'xyz', uses: 1, inviter: { id: OWNER } }];
    bot.discord.state.extra = [['GET', /^\/guilds\/\d+\/invites$/, () => new Response(JSON.stringify(invites))]];
    await bot.send('GUILD_CREATE', { id: GUILD, name: 'DFO Online', owner_id: OWNER, roles: [], channels: [{ id: REPORTS, name: 'joins', type: 0, position: 0 }] });
    invites = [{ code: 'abc', uses: 4, inviter: { id: MOD } }, { code: 'xyz', uses: 1, inviter: { id: OWNER } }];
    await bot.send('GUILD_MEMBER_ADD', { guild_id: GUILD, user: author(TARGET), roles: [] });
    const row = bot.db._raw.prepare('SELECT * FROM invite_joins').get();
    assert.deepEqual([row.user_id, row.inviter_id, row.code], [TARGET, MOD, 'abc']);
    assert.match(bot.posts(REPORTS)[0].embeds[0].description, /used abc, made by/);
  } finally {
    bot.restore();
  }
});

test('stat channels: renamed every ten minutes, and only when the name changed', async () => {
  const COUNTER = '900000000000000081';
  const bot = await standGateway({ stats: { counters: [{ channel: COUNTER, name: 'Members: {members}' }] } });
  try {
    bot.clock.now = Date.UTC(2026, 10, 18, 12, 4);
    await statsModule.minute(bot.ctx);
    assert.equal(bot.discord.state.calls.filter((c) => c.path === `/channels/${COUNTER}`).length, 0);
    bot.clock.now = Date.UTC(2026, 10, 18, 12, 3);
    await statsModule.minute(bot.ctx);
    assert.deepEqual(bot.discord.state.calls.find((c) => c.path === `/channels/${COUNTER}`).body, { name: 'Members: 3' });
  } finally {
    bot.restore();
  }
});

const ATOM = `<feed><entry><id>yt:video:3</id><title>Patch &amp; notes</title><link rel="alternate" href="https://www.youtube.com/watch?v=3"/></entry>
<entry><id>yt:video:2</id><title>Two</title><link href="https://www.youtube.com/watch?v=2"/></entry></feed>`;

test('feeds: a feed of a million unclosed tags is read in one pass, and no more than FEED_ITEMS_MAX items are looked at', () => {
  const open = '<entry><title>'.repeat(200_000);
  const started = performance.now();
  assert.deepEqual(feedItems(`<feed>${open}</feed>`), []);
  assert.deepEqual(feedItems('<rss>' + '<item><title>'.repeat(200_000)), []);
  assert.ok(performance.now() - started < 2000, 'linear, not a pass for each tag');
  const many = `<rss>${Array.from({ length: 80 }, (_, i) => `<item><guid>g${i}</guid><title>T${i}</title></item>`).join('')}</rss>`;
  assert.equal(feedItems(many).length, FEED_ITEMS_MAX);
  assert.deepEqual(feedItems('<feed><entryway>x</entryway><entry id="e"><id>e1</id><link rel="alternate" href="https://x.dev/1"/></entry></feed>'), [{ id: 'e1', title: '', link: 'https://x.dev/1' }], 'a tag is its own name, not one that begins with it');
});

test('feeds: a feed that runs on is read to FEED_BYTES_MAX and no further, its stream let go', async () => {
  let pulled = 0;
  let cancelled = false;
  const body = new ReadableStream({
    pull(c) {
      pulled += 1;
      if (pulled > 100) return c.close();
      c.enqueue(new TextEncoder().encode('x'.repeat(64 * 1024)));
    },
    cancel() {
      cancelled = true;
    },
  });
  const text = await feedText(new Response(body));
  assert.equal(text.length, FEED_BYTES_MAX);
  assert.ok(pulled < 20 && cancelled, 'it stopped asking once it had enough');
  assert.equal(await feedText(new Response('<rss/>')), '<rss/>');
});

test('feeds: Atom and RSS read; the first read marks the place, later reads post what is new with its mention', async () => {
  assert.deepEqual(feedItems(ATOM)[0], { id: 'yt:video:3', title: 'Patch & notes', link: 'https://www.youtube.com/watch?v=3' });
  assert.deepEqual(feedItems('<rss><channel><item><title>A</title><link>https://x.dev/a</link><guid>a1</guid></item></channel></rss>'), [{ id: 'a1', title: 'A', link: 'https://x.dev/a' }]);
  assert.equal(feedUrl({ kind: 'youtube', source: 'not-a-channel' }), '');
  assert.equal(feedUrl({ kind: 'rss', source: 'http://insecure.example/feed' }), '');
  const NEWS = '900000000000000073';
  const CHANNEL_ID = `UC${'a'.repeat(22)}`;
  const bot = await standGateway({ socials: { feeds: [{ kind: 'youtube', source: CHANNEL_ID, channel: NEWS, message: 'New: {title}\n{link}', role: MOD_ROLE }] } });
  try {
    let xml = ATOM;
    bot.discord.state.extra = [['GET', /^\/feeds\/videos\.xml$/, () => new Response(xml)]];
    bot.clock.now = Date.UTC(2026, 10, 18, 12, 7);
    await socialsModule.minute(bot.ctx);
    assert.equal(bot.posts(NEWS).length, 0, 'the first read only marks the place');
    xml = ATOM.replace('<feed>', '<feed><entry><id>yt:video:4</id><title>Four</title><link href="https://www.youtube.com/watch?v=4"/></entry>');
    bot.clock.now = Date.UTC(2026, 10, 18, 12, 17);
    await socialsModule.minute(bot.ctx);
    const [post] = bot.posts(NEWS);
    assert.equal(post.content, `<@&${MOD_ROLE}> New: Four\nhttps://www.youtube.com/watch?v=4`);
    assert.deepEqual(post.allowed_mentions, { roles: [MOD_ROLE] });
    await socialsModule.minute(bot.ctx);
    assert.equal(bot.posts(NEWS).length, 1, 'told once');
    xml = xml.replace('<feed>', '<feed><entry><id>yt:video:5</id><title>[Free](https://phish.example) # now</title><link href="https://www.youtube.com/watch?v=5"/></entry>');
    bot.clock.now = Date.UTC(2026, 10, 18, 12, 27);
    await socialsModule.minute(bot.ctx);
    assert.equal(bot.posts(NEWS).at(-1).content, `<@&${MOD_ROLE}> New: \\[Free\\]\\(https://phish.example\\) \\# now\nhttps://www.youtube.com/watch?v=5`, 'a feed\'s title is shown as typed, never as a link');
  } finally {
    bot.restore();
  }
});

test('races: two draws of one giveaway at once draw once, and a double press opens one ticket', async () => {
  const bot = await standGateway({ giveaways: { channel: TEXT_CHANNEL }, tickets: { maxOpen: 1 } });
  try {
    await startGiveaway(bot.ctx, GUILD, { prize: 'Gold', durationS: 60, winners: 1, channelId: TEXT_CHANNEL, role: '', hostId: OWNER });
    await enter(bot, 1, TARGET);
    const both = await Promise.all([endGiveaway(bot.ctx, GUILD, 1, false), endGiveaway(bot.ctx, GUILD, 1, false)]);
    assert.deepEqual(both.map((r) => r.ok).sort(), [false, true]);
    assert.equal(bot.posts(TEXT_CHANNEL).filter((p) => /won/.test(p.content ?? '')).length, 1, 'the winners are told once');
    const config = await configOf(bot, 'tickets');
    const pending = [];
    bot.ctx.later = (work) => pending.push(work);
    const open = () => ticketsModule.component(bot.ctx, interactionFrom(TARGET, { type: 3, customId: 'bot:tickets:open' }), ['open'], config);
    await Promise.all([open(), open()]);
    await Promise.all(pending.splice(0));
    assert.equal(bot.db._raw.prepare('SELECT COUNT(*) AS n FROM tickets').get().n, 1);
  } finally {
    bot.restore();
  }
});

test('mentions: winners, birthdays and level-ups ping the member only while the server\'s setting says so', async () => {
  const bot = await standGateway({ giveaways: { channel: TEXT_CHANNEL, pingWinners: false }, birthdays: { channel: TEXT_CHANNEL, pingMember: false } });
  try {
    await startGiveaway(bot.ctx, GUILD, { prize: 'Gold', durationS: 60, winners: 1, channelId: TEXT_CHANNEL, role: '', hostId: OWNER });
    await enter(bot, 1, TARGET);
    await endGiveaway(bot.ctx, GUILD, 1, false);
    const told = bot.posts(TEXT_CHANNEL).at(-1);
    assert.match(told.content, /won \*\*Gold\*\*/);
    assert.deepEqual(told.allowed_mentions, { users: [] }, 'named, not pinged');
    await birthdaysModule.command(bot.ctx, interactionFrom(TARGET, { name: 'birthday', options: [{ type: 1, name: 'set', options: [{ type: 4, name: 'month', value: 11 }, { type: 4, name: 'day', value: 18 }] }] }), {});
    bot.clock.now = Date.UTC(2026, 10, 18, 9, 1);
    await birthdaysModule.minute(bot.ctx);
    const wished = bot.posts(TEXT_CHANNEL).at(-1);
    assert.equal(wished.embeds[0].description, `Happy birthday, <@${TARGET}>!`);
    assert.deepEqual([wished.content, wished.allowed_mentions], [undefined, { users: [] }], 'wished, not pinged');
  } finally {
    bot.restore();
  }
});
