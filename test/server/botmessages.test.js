// The bot's message tools: server emoji for the picker, a test sent from the panel, pictures uploaded and served,
// welcome cards signed and drawn, the game's {character} and {rank}, and announcements that edit their last post.
import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';

import { resetStarts } from '../../server-bot/src/botAuth.js';
import { resetMembers } from '../../server-bot/src/botPanel.js';
import { CARD_H, CARD_W, cardUrl, cardWords, drawCard, resetCards } from '../../server-bot/src/botCard.js';
import { decodePng } from '../../server-bot/src/botPng.js';
import { MEDIA_FILES_MAX, kindOf } from '../../server-bot/src/botMedia.js';
import { NO_RANK, resetGames, slotsFor } from '../../server-bot/src/botSlots.js';
import { TESTS_A_MINUTE } from '../../server-bot/src/botPanelMessages.js';
import { announceModule } from '../../server-bot/src/botAnnounce.js';
import { welcomeModule } from '../../server-bot/src/botWelcome.js';
import { canvas, encodeRgba } from '../../server-account/src/journalArt.js';
import { blankEmbed } from '../../src/bot/messageLaw.js';
import { decode as decodeForTest } from '../pngDecode.mjs';
import {
  GUILD,
  MOD,
  OWNER,
  TARGET,
  TEXT_CHANNEL,
  fakeAccounts,
  fakeBucket,
  guildCreate,
  panelRequest,
  signInPanel,
  standGateway,
  standWorker,
} from '../botRig.mjs';

beforeEach(() => {
  resetStarts();
  resetMembers();
  resetGames();
  resetCards();
});

const GENERAL = '900000000000000030';
const words = (content) => ({ content, embeds: [], buttons: [] });
const postsTo = (bot, channel) => bot.discord.calls.filter((c) => c.method === 'POST' && c.path === `/api/v10/channels/${channel}/messages`);
/** A posting Discord: channel posts and DMs answer with an id; a channel in `closed` refuses. */
const posting = (closed = []) => ({
  'POST /api/v10/users/@me/channels': () => [200, { id: '700000000000000001' }],
  'POST /api/v10/channels/700000000000000001/messages': () => [200, { id: '700000000000000002' }],
  [`POST /api/v10/channels/${GENERAL}/messages`]: () => (closed.includes(GENERAL) ? [403, { code: 50013 }] : [200, { id: '700000000000000003' }]),
});

test('emoji: the server\'s own come with GUILD_CREATE and follow GUILD_EMOJIS_UPDATE; the panel gets the usable ones', async () => {
  const bot = await standWorker({ routes: posting() });
  try {
    await bot.dispatcher.dispatch('GUILD_CREATE', guildCreate({ emojis: [{ id: '900000000000000077', name: 'dfo', animated: false }, { id: '900000000000000078', name: 'gone', available: false }, { name: '😀' }] }));
    const token = await signInPanel(bot, OWNER);
    const overview = async () => (await (await bot.call(panelRequest(token, `/v1/panel/g/${GUILD}`))).json()).emojis;
    assert.deepEqual(await overview(), [{ id: '900000000000000077', name: 'dfo', animated: false }]);
    await bot.dispatcher.dispatch('GUILD_EMOJIS_UPDATE', { guild_id: GUILD, emojis: [{ id: '900000000000000079', name: 'spin', animated: true }] });
    assert.deepEqual(await overview(), [{ id: '900000000000000079', name: 'spin', animated: true }]);
  } finally {
    bot.restore();
  }
});

test('test send: to the person by DM or to a text channel of this server, filled with their name, pinging no one, audited, a few a minute', async () => {
  const bot = await standWorker({ routes: posting() });
  try {
    const token = await signInPanel(bot, OWNER);
    const send = async (body, who = token) => bot.call(panelRequest(who, `/v1/panel/g/${GUILD}/test-message`, { method: 'POST', body: JSON.stringify({ module: 'welcome', ...body }) }));
    const dm = await send({ message: words('Hello {name} of {server} @everyone'), to: 'me' });
    assert.equal(dm.status, 200);
    assert.equal((await dm.json()).message, 'A test was sent to you by direct message.');
    const sent = JSON.parse(bot.discord.calls.find((c) => c.path === '/api/v10/channels/700000000000000001/messages').body);
    assert.equal(sent.content, 'Hello Someone of DFO Online @everyone');
    assert.deepEqual(sent.allowed_mentions, { parse: [] }, 'a test pings no one');
    const posted = await send({ message: words('In the channel'), to: GENERAL });
    assert.equal((await posted.json()).message, 'A test was posted in #general.');
    assert.equal(postsTo(bot, GENERAL).length, 1);
    assert.equal((await send({ message: words('x'), to: '800000000000000001' })).status, 403, 'another server\'s channel is refused');
    assert.equal((await send({ message: words('  '), to: 'me' })).status, 400, 'an empty message is not sent');
    assert.equal((await send({ message: { content: 'x'.repeat(2001), embeds: [], buttons: [] }, to: 'me' })).status, 400);
    const audited = bot.db._raw.prepare("SELECT COUNT(*) AS n FROM audit_log WHERE action = 'message.test'").get().n;
    assert.equal(audited, 2);
    for (let i = audited; i < TESTS_A_MINUTE; i++) await send({ message: words('again'), to: 'me' });
    const slow = await send({ message: words('one too many'), to: 'me' });
    assert.equal(slow.status, 429);
    const moderator = await signInPanel(bot, MOD);
    assert.equal((await send({ message: words('x'), to: 'me' }, moderator)).status, 403, 'a moderator cannot change the welcome, so cannot test it');
  } finally {
    bot.restore();
  }
});

test('test send: a channel that refuses the bot is said so', async () => {
  const bot = await standWorker({ routes: posting([GENERAL]) });
  try {
    const token = await signInPanel(bot, OWNER);
    const answer = await bot.call(panelRequest(token, `/v1/panel/g/${GUILD}/test-message`, { method: 'POST', body: JSON.stringify({ module: 'welcome', message: words('x'), to: GENERAL }) }));
    assert.equal(answer.status, 502);
    assert.equal((await answer.json()).message, 'The bot could not post in #general.');
  } finally {
    bot.restore();
  }
});

/** A small PNG made by the drawing kit. */
const tinyPng = async (w = 4, h = 4) => {
  const picture = canvas(w, h);
  picture.d.fill(200);
  for (let i = 3; i < picture.d.length; i += 4) picture.d[i] = 255;
  return encodeRgba(picture);
};

test('pictures: a manager uploads a real picture, sniffed by its bytes; it is served with its own type to anyone, listed, and removed', async () => {
  const bucket = fakeBucket();
  const bot = await standWorker({ routes: posting(), env: { BOT_MEDIA: bucket } });
  try {
    const owner = await signInPanel(bot, OWNER);
    const upload = (bytes, who = owner, type = 'image/png') =>
      bot.call(panelRequest(who, `/v1/panel/g/${GUILD}/media`, { method: 'POST', body: bytes, headers: { 'content-type': type } }));
    const png = await tinyPng();
    const done = await upload(png);
    assert.equal(done.status, 200);
    const { url } = await done.json();
    assert.match(url, /^https:\/\/daggerfall-bot\.example\.workers\.dev\/v1\/media\/[a-f0-9]{32}\.png$/);
    const served = await bot.call(new Request(url));
    assert.equal(served.headers.get('content-type'), 'image/png');
    assert.equal(served.headers.get('x-content-type-options'), 'nosniff');
    assert.deepEqual(new Uint8Array(await served.arrayBuffer()), png);
    assert.equal((await upload(new TextEncoder().encode('<svg onload=alert(1)></svg>'), owner, 'image/png')).status, 415, 'a claimed type is not believed');
    assert.equal((await upload(new Uint8Array(8 * 1024 * 1024 + 1))).status, 413);
    const listed = await (await bot.call(panelRequest(owner, `/v1/panel/g/${GUILD}/media`))).json();
    assert.deepEqual(listed.files.map((file) => file.url), [url]);
    const moderator = await signInPanel(bot, MOD);
    assert.equal((await upload(png, moderator)).status, 403, 'only managers upload');
    const id = url.match(/([a-f0-9]{32})/)[1];
    assert.equal((await bot.call(panelRequest(moderator, `/v1/panel/g/${GUILD}/media/${id}`, { method: 'DELETE' }))).status, 403);
    assert.equal((await bot.call(panelRequest(owner, `/v1/panel/g/${GUILD}/media/${id}`, { method: 'DELETE' }))).status, 200);
    assert.equal((await bot.call(new Request(url))).status, 404);
    assert.equal(bot.db._raw.prepare("SELECT COUNT(*) AS n FROM audit_log WHERE action LIKE 'media.%'").get().n, 2);
    assert.equal((await bot.call(new Request('https://bot.test/v1/media/../../etc.png'))).status, 404);
  } finally {
    bot.restore();
  }
});

test('pictures: a server is held to its number of files; with no bucket, uploads say they are not set up', async () => {
  const bot = await standWorker({ routes: posting(), env: { BOT_MEDIA: fakeBucket() } });
  try {
    const owner = await signInPanel(bot, OWNER);
    for (let i = 0; i < MEDIA_FILES_MAX; i++)
      bot.db._raw.prepare('INSERT INTO media (id, guild_id, type, bytes, by_user, at) VALUES (?, ?, ?, ?, ?, ?)').run(String(i).padStart(32, '0'), GUILD, 'image/png', 10, OWNER, 1);
    const full = await bot.call(panelRequest(owner, `/v1/panel/g/${GUILD}/media`, { method: 'POST', body: await tinyPng(), headers: { 'content-type': 'image/png' } }));
    assert.equal(full.status, 409);
  } finally {
    bot.restore();
  }
  const bare = await standWorker({ routes: posting() });
  try {
    const owner = await signInPanel(bare, OWNER);
    assert.equal((await bare.call(panelRequest(owner, `/v1/panel/g/${GUILD}/media`))).status, 503);
  } finally {
    bare.restore();
  }
  assert.equal(kindOf(new Uint8Array([0xff, 0xd8, 0xff, 0xe0, 0, 0, 0, 0, 0, 0, 0, 0])).ext, 'jpg');
  assert.equal(kindOf(new TextEncoder().encode('RIFF1234WEBPVP8 ')).ext, 'webp');
  assert.equal(kindOf(new TextEncoder().encode('GIF89a000000')).ext, 'gif');
  assert.equal(kindOf(new Uint8Array(4)), null);
});

test('cards: an address is signed with the bot\'s own key; a changed word or another key is refused', () => {
  const env = { BOT_URL: 'https://bot.example', DISCORD_BOT_TOKEN: 'token-a' };
  const url = new URL(cardUrl(env, { t: 'Welcome', n: 'Ann', u: 'Member #4', a: 'https://cdn.discordapp.com/avatars/1/a.png', c: '#d9a33c', b: '#1b1d22' }));
  const [p, s] = [url.searchParams.get('p'), url.searchParams.get('s')];
  assert.equal(cardWords(env, p, s).n, 'Ann');
  assert.equal(cardWords({ ...env, DISCORD_BOT_TOKEN: 'token-b' }, p, s), null);
  assert.equal(cardWords(env, p.slice(0, -2) + 'AA', s), null);
  const elsewhere = new URL(cardUrl(env, { n: 'Ann', a: 'https://evil.example/a.png', c: 'red' }));
  const read = cardWords(env, elsewhere.searchParams.get('p'), elsewhere.searchParams.get('s'));
  assert.equal(read.a, '', 'the card fetches avatars from Discord alone');
  assert.equal(read.c, '#d9a33c');
  assert.equal(cardUrl({ ...env, BOT_URL: 'http://bot.example' }, { n: 'Ann' }), '', 'only an https address of the bot\'s own');
  assert.equal(cardUrl({ BOT_URL: 'https://bot.example' }, { n: 'Ann' }), '', 'no key, no card');
});

test('cards: drawn as a PNG of the card\'s size, the avatar read from Discord; a bad avatar draws the initial', async () => {
  const avatar = await tinyPng(16, 16);
  assert.deepEqual((await decodePng(avatar)).w, 16, 'the reader reads what the kit writes');
  const asked = [];
  const fetchFn = async (url) => (asked.push(url), new Response(avatar));
  const bytes = await drawCard({ t: 'Welcome', n: 'Ann', u: 'Member #4 of DFO Online', a: 'https://cdn.discordapp.com/avatars/1/a.webp?size=256', c: '#d9a33c', b: '#1b1d22' }, fetchFn);
  const read = decodeForTest(bytes);
  assert.deepEqual([read.w, read.h], [CARD_W, CARD_H]);
  assert.deepEqual(read.at(168, 160), [200, 200, 200], 'the avatar fills the ring');
  assert.deepEqual(asked, ['https://cdn.discordapp.com/avatars/1/a.png?size=256'], 'asked for as a PNG');
  const plain = await drawCard({ t: '', n: '漢字', u: '', a: 'https://cdn.discordapp.com/x.png', c: '#d9a33c', b: '#1b1d22' }, async () => new Response('not a png'));
  assert.equal(decodeForTest(plain).w, CARD_W, 'a name in another script and an unreadable avatar still draw a card');
  assert.equal(await decodePng(new Uint8Array([1, 2, 3])), null);
});

test('cards: the Worker serves a signed card for a year and refuses one it did not sign', async () => {
  const bot = await standWorker({ routes: { ...posting(), 'GET /avatars/1/a.png': () => new Response(new Uint8Array(0), { status: 404 }) } });
  try {
    const url = cardUrl(bot.env, { t: 'Welcome', n: 'Ann', u: 'x', a: '', c: '#d9a33c', b: '#1b1d22' });
    const served = await bot.call(new Request(url));
    assert.equal(served.status, 200);
    assert.equal(served.headers.get('content-type'), 'image/png');
    assert.match(served.headers.get('cache-control'), /immutable/);
    const forged = new URL(url);
    forged.searchParams.set('s', 'AAAAAAAAAAAAAAAAAAAAAA');
    assert.equal((await bot.call(new Request(forged))).status, 404);
  } finally {
    bot.restore();
  }
});

test('game placeholders: asked of the account service only when a message names them, kept a while, and plain when unlinked', async () => {
  const answers = { [TARGET]: { linked: true, character: 'Aldric_the_Bold', rank: 'Pathfinder' } };
  const accounts = fakeAccounts(() => {
    const body = JSON.parse(accounts.got.at(-1).body);
    return new Response(JSON.stringify(answers[body.discordId] ?? { linked: false }));
  });
  const bot = await standGateway({});
  try {
    const ctx = { ...bot.ctx, env: { ...bot.ctx.env, ACCOUNTS: accounts.binding } };
    const user = { id: TARGET, username: 'ann' };
    const plain = await slotsFor(ctx, GUILD, user, words('Hi {name}'));
    assert.equal(accounts.got.length, 0, 'not asked when unused');
    assert.equal('rank' in plain, false);
    const filled = await slotsFor(ctx, GUILD, user, words('{character} the {rank}'));
    assert.deepEqual([filled.character, filled.rank], ['Aldric_the_Bold', 'Pathfinder']);
    assert.deepEqual(JSON.parse(accounts.got[0].body), { guildId: GUILD, discordId: TARGET });
    await slotsFor(ctx, GUILD, user, words('{rank}'));
    assert.equal(accounts.got.length, 1, 'kept a while');
    const other = await slotsFor(ctx, GUILD, { id: MOD, global_name: 'Mod' }, words('{character} {rank}'));
    assert.deepEqual([other.character, other.rank], ['Mod', NO_RANK], 'unlinked: the member\'s name, and no rank');
  } finally {
    bot.restore();
  }
});

test('welcome: {welcome_card} becomes a signed card address of this member, in the server\'s card settings', async () => {
  const card = { title: 'Hail', subtitle: 'Number {count}', accent: '#336699', background: '#000000' };
  const joinMessage = { content: '', embeds: [blankEmbed({ title: 'Welcome', image: '{welcome_card}' })], buttons: [] };
  const bot = await standGateway({ welcome: { joinChannel: TEXT_CHANNEL, joinMessage, card } });
  try {
    bot.discord.state.members.set(TARGET, { roles: [] });
    await bot.send('GUILD_MEMBER_ADD', { guild_id: GUILD, user: { id: TARGET, username: 'ann', avatar: 'abc' }, roles: [] });
    const [post] = bot.posts(TEXT_CHANNEL);
    const url = new URL(post.embeds[0].image.url);
    assert.equal(url.origin + url.pathname, 'https://daggerfall-bot.example.workers.dev/v1/card/welcome.png');
    const read = cardWords(bot.ctx.env, url.searchParams.get('p'), url.searchParams.get('s'));
    assert.deepEqual(read, { t: 'Hail', n: 'ann', u: 'Number 4', a: `https://cdn.discordapp.com/avatars/${TARGET}/abc.png?size=256`, c: '#336699', b: '#000000' });
    assert.ok(welcomeModule);
  } finally {
    bot.restore();
  }
});

test('announcements: set to edit, the second send changes the first post in place; a post deleted in Discord is posted afresh', async () => {
  const item = { name: 'rules', channels: [TEXT_CHANNEL], message: words('Rule one'), ping: 'none', role: '', repeat: 'once', at: '', weekday: '1', mode: 'edit' };
  const bot = await standGateway({ announce: { messages: [item] } });
  try {
    const send = (config) => announceModule.actions.send(bot.ctx, GUILD, { name: 'rules' }, {}, config);
    assert.deepEqual(await send({ messages: [item] }), { ok: true, message: 'Sent.' });
    const [first] = bot.posts(TEXT_CHANNEL);
    assert.deepEqual(await send({ messages: [{ ...item, message: words('Rule one, and two') }] }), { ok: true, message: 'Updated.' });
    assert.equal(bot.posts(TEXT_CHANNEL).length, 1, 'no second post');
    const edit = bot.discord.state.edits.at(-1);
    assert.deepEqual([edit.id, edit.content, edit.components], [first.id, 'Rule one, and two', []], 'an edit clears what the message no longer has');
    bot.discord.state.deleted.push(first.id);
    assert.deepEqual(await send({ messages: [item] }), { ok: true, message: 'Sent.' });
    assert.equal(bot.posts(TEXT_CHANNEL).length, 2);
    const kept = bot.db._raw.prepare('SELECT message_id FROM announce_posts').get().message_id;
    assert.equal(kept, bot.posts(TEXT_CHANNEL)[1].id, 'the new post is the one edited next');
    assert.deepEqual(await send({ messages: [{ ...item, mode: 'new' }] }), { ok: true, message: 'Sent.' });
    assert.equal(bot.posts(TEXT_CHANNEL).length, 3, 'set to post, it posts');
  } finally {
    bot.restore();
  }
});
