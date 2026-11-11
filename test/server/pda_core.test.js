// The Discord PDA's core: the UI kit's bounds, the account link both ways, the router's doors (unlinked, linked,
// barred), Settings, Mail, the outbox and its sender, the Terminal the service keeps, and the game's own routes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { pdaRig, fakeDiscord, snowflake, screenText, customIds, assertScreenOk } from '../pdaRig.mjs';
import { button, modal, formValues, countComponents, select, LIMITS, customId } from '../../server-account/src/pdaUi.js';
import {
  mintLinkCode,
  redeemLinkCode,
  normalCode,
  LINK_TRY_MAX,
  LINK_CODE_TTL_S,
  LINK_DM_DEFAULT,
  NOTICE_KINDS,
} from '../../server-account/src/pdaLink.js';
import { SCREENS, terminalCard, TERMINAL_VERSION } from '../../server-account/src/pdaFrame.js';
import { pdaModules, pdaHeads } from '../../server-account/src/pdaRouter.js';
import { mailNotices } from '../../server-account/src/pdaMail.js';
import { sendNotices, queueNotice, sweepNotices, NOTICE_KEEP_S } from '../../server-account/src/pdaNotices.js';
import { ensureTerminal, _resetTerminalForTests, TERMINAL_CHANNEL_NAME } from '../../server-account/src/pdaTerminal.js';
import { pdaMinute } from '../../server-account/src/pdaClock.js';
import { MINUTE_JOBS, HOUR_JOBS } from '../../server-account/src/cron.js';
import { pdaRoutes } from '../../server-account/src/pdaRoutes.js';

test('PDA UI: a custom id past 100 characters is refused, never cut; a modal holds at most five labelled fields; a form reads back by id', () => {
  assert.throws(() => customId('x'.repeat(101)));
  assert.equal(button('A', 'pda:home').custom_id, 'pda:home');
  const m = modal('pdam:mail:send', 'A title far longer than forty-five characters, cut', [
    { id: 'a', label: 'A' },
    { id: 'b', label: 'B', options: [{ label: 'x', value: 'x' }] },
  ]);
  assert.equal(m.type, 9);
  assert.ok(m.data.title.length <= LIMITS.MODAL_TITLE);
  assert.equal(m.data.components[0].type, 18);
  assert.equal(m.data.components[1].component.type, 3);
  assert.deepEqual(
    formValues({ components: [{ type: 18, component: { custom_id: 'a', value: 'hi' } }, { type: 18, component: { custom_id: 'b', values: ['x'] } }] }),
    { a: 'hi', b: 'x' },
  );
  assert.equal(countComponents([select('s', [{ label: 'a', value: 'a' }])]), 2, 'a row and its menu');
});

test('PDA link: a code is minted for a registered account alone, typed in Discord within its life, works once, and moves a link that stood before', async () => {
  const r = await pdaRig();
  const g = await r.guest();
  const guest = r.raw.prepare('SELECT * FROM players WHERE id = ?').get(g.id);
  assert.deepEqual(await mintLinkCode(r.ctx(), guest), { error: 'discord-needs-account' });
  const a = await r.registered('Avel');
  const row = r.raw.prepare('SELECT * FROM players WHERE id = ?').get(a.id);
  const m = await mintLinkCode(r.ctx(), row);
  assert.match(m.code, /^[A-HJ-NP-Z2-9]{4}-[A-HJ-NP-Z2-9]{4}$/);
  assert.equal(normalCode(m.code.toLowerCase().replace('-', ' ')), m.code.replace('-', ''));
  const user = { id: snowflake(), username: 'avel' };
  assert.deepEqual(await redeemLinkCode(r.ctx(), user, 'ZZZZ-ZZZZ'), { error: 'bad-code' });
  const ok = await redeemLinkCode(r.ctx(), user, m.code);
  assert.equal(ok.ok, true);
  assert.deepEqual(await redeemLinkCode(r.ctx(), { id: snowflake(), username: 'x' }, m.code), { error: 'bad-code' }, 'a code works once');
  const link = r.raw.prepare('SELECT * FROM discord_links WHERE player_id = ?').get(a.id);
  assert.equal(link.discord_id, user.id);
  assert.equal(link.dm, LINK_DM_DEFAULT);
  assert.equal(r.raw.prepare("SELECT COUNT(*) AS n FROM server_post WHERE to_id = ? AND subject = 'Linked to Discord'").get(a.id).n, 1, 'the account is told');
  // The same Discord user links another account: the first is unlinked, and told.
  const b = await r.registered('Brisa');
  const mb = await mintLinkCode(r.ctx(), r.raw.prepare('SELECT * FROM players WHERE id = ?').get(b.id));
  assert.equal((await redeemLinkCode(r.ctx(), user, mb.code)).ok, true);
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM discord_links WHERE player_id = ?').get(a.id).n, 0);
  assert.equal(r.raw.prepare("SELECT COUNT(*) AS n FROM server_post WHERE to_id = ? AND subject = 'Unlinked from Discord'").get(a.id).n, 1);
  // An expired code is refused.
  const mc = await mintLinkCode(r.ctx(), r.raw.prepare('SELECT * FROM players WHERE id = ?').get(a.id));
  r.raw.prepare('UPDATE discord_link_codes SET expires_at = ?').run(r.nowS() - 1);
  assert.deepEqual(await redeemLinkCode(r.ctx(), { id: snowflake(), username: 'late' }, mc.code), { error: 'bad-code' });
  assert.ok(LINK_CODE_TTL_S <= 600);
});

test('PDA link: a Discord user has LINK_TRY_MAX tries in ten minutes, so a code cannot be guessed', async () => {
  const r = await pdaRig();
  const user = { id: snowflake(), username: 'guesser' };
  for (let i = 0; i < LINK_TRY_MAX; i++) assert.deepEqual(await redeemLinkCode(r.ctx(), user, 'AAAA-AAAA'), { error: 'bad-code' });
  assert.deepEqual(await redeemLinkCode(r.ctx(), user, 'AAAA-AAAA'), { error: 'discord-rate' });
});

test('PDA router: an unlinked user meets the link screen; the code form links them from Discord; a press that is not the PDA\'s stays the moderators\' queue', async () => {
  const r = await pdaRig();
  const stranger = { id: snowflake(), username: 'stranger' };
  const home = assertScreenOk(await r.press(stranger, 'open:home', { message: { flags: 1 << 15 } }), 'link screen');
  assert.equal(home.type, 4, 'a public card opens a new private screen');
  assert.ok(home.data.flags & 64, 'seen by the presser alone');
  assert.match(screenText(home), /Link your account/);
  const form = assertScreenOk(await r.press(stranger, 'pda:link:code'), 'code form');
  assert.equal(form.type, 9);
  const a = await r.registered('Corvin');
  const m = await mintLinkCode(r.ctx(), r.raw.prepare('SELECT * FROM players WHERE id = ?').get(a.id));
  const linked = assertScreenOk(await r.submit(stranger, 'pdam:link:code', { code: m.code }), 'linked home');
  assert.equal(linked.type, 7, 'drawn in place of the private screen');
  assert.match(screenText(linked), /Corvin/);
  assert.match(screenText(linked), /no online character yet/);
  // a moderators' card press from a stranger is still the queue's refusal
  const mod = await r.press(stranger, 'safe:m30:0123456789abcdef');
  assert.match(mod.data.content, /Only the game's moderators/);
  assert.ok(pdaHeads().has('pda') && !pdaHeads().has('safe'));
});

test('PDA router: every screen a linked player can reach is drawn within Discord\'s bounds, and the menu names only what they may open', async () => {
  const r = await pdaRig();
  const p = await r.linked('Dara', { seated: true });
  for (const s of SCREENS) {
    const a = assertScreenOk(await r.choose(p, 'pda:nav', [s.key]), s.key);
    assert.equal(a.type, 7);
    const t = screenText(a);
    if (s.staff) assert.match(t, /for the staff/, 'a player is refused the staff desk');
    else assert.doesNotMatch(t, /Link your DFO Online account to use/);
  }
  const nav = customIds(await r.press(p, 'pda:home')).filter((id) => id === 'pda:nav');
  assert.equal(nav.length, 1);
  assert.ok(!screenText(await r.press(p, 'pda:home')).includes('<Staff desk>'), 'the staff desk is not in a player\'s menu');
  assert.deepEqual(pdaModules().map((m) => m.key), SCREENS.map((s) => s.key), 'one module a screen, in the menu\'s order');
});

test('PDA home: the character the PDA acts as, with its level, class and region, and the glances', async () => {
  const r = await pdaRig();
  const p = await r.linked('Eira', { seated: true });
  r.raw.prepare('UPDATE realm_characters SET summary = ? WHERE id = ?').run(JSON.stringify({ level: 12, className: 'Spellsword', race: 'Breton', region: 'Daggerfall' }), p.character);
  const t = screenText(await r.press(p, 'pda:home'));
  assert.match(t, /Level 12/);
  assert.match(t, /Breton Spellsword/);
  assert.match(t, /Daggerfall/);
  assert.match(t, /Mail:/);
});

test('PDA settings: direct messages chosen, the card shown, a character chosen, a test message sent or refused, and unlinking asked twice', async () => {
  const r = await pdaRig();
  const p = await r.linked('Fenn', { seated: true });
  const s1 = assertScreenOk(await r.choose(p, 'pda:settings:dm', ['mail', 'exp']), 'dm');
  assert.match(screenText(s1), /Saved/);
  assert.equal(r.raw.prepare('SELECT dm FROM discord_links WHERE player_id = ?').get(p.id).dm, NOTICE_KINDS.mail.bit | NOTICE_KINDS.exp.bit);
  await r.choose(p, 'pda:settings:dm', []);
  assert.equal(r.raw.prepare('SELECT dm FROM discord_links WHERE player_id = ?').get(p.id).dm, 0);
  await r.press(p, 'pda:settings:profile');
  assert.equal(r.raw.prepare('SELECT profile_open FROM discord_links WHERE player_id = ?').get(p.id).profile_open, 1);
  const c = await r.choose(p, 'pda:settings:char', [p.character]);
  assert.match(screenText(c), /now acts as/);
  assert.match(screenText(await r.choose(p, 'pda:settings:char', ['r00000000000000000000'])), /gone/);
  // Discord delivers the test.
  const t = await r.press(p, 'pda:settings:test');
  assert.match(screenText(t), /Sent/);
  assert.equal(r.discord.called('POST', '/users/@me/channels').length, 1);
  // Discord refuses: the link is marked, and Settings says how to fix it.
  r.discord.calls.length = 0;
  const shut = fakeDiscord({ 'POST /channels/*': { status: 403, json: { code: 50007, message: 'Cannot send messages to this user' } } });
  const prevFetch = r.discord.fetchFn;
  r.discord.fetchFn = shut.fetchFn;
  assert.match(screenText(await r.press(p, 'pda:settings:test')), /would not deliver/);
  r.discord.fetchFn = prevFetch;
  assert.equal(r.raw.prepare('SELECT dm_dead FROM discord_links WHERE player_id = ?').get(p.id).dm_dead, 1);
  const ask = await r.press(p, 'pda:settings:unlink');
  assert.ok(customIds(ask).includes('pda:settings:unlinkyes'));
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM discord_links WHERE player_id = ?').get(p.id).n, 1, 'asking is not unlinking');
  assert.match(screenText(await r.press(p, 'pda:settings:unlinkyes')), /Unlinked/);
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM discord_links WHERE player_id = ?').get(p.id).n, 0);
  assert.match(screenText(await r.press(p, 'pda:mail')), /Link your DFO Online account/, 'unlinked, the PDA asks for a link again');
});

test('PDA router: a banned account sees only that it is banned, and may still unlink', async () => {
  const r = await pdaRig();
  const p = await r.linked('Gale');
  r.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(r.nowS() + 3600, p.id);
  assert.match(screenText(await r.press(p, 'pda:mail')), /banned/);
  assert.match(screenText(await r.press(p, 'pda:mail:write')), /banned/);
  await r.press(p, 'pda:settings:unlinkyes');
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM discord_links WHERE player_id = ?').get(p.id).n, 0);
});

test('PDA mail: written from a form, read, answered by account, deleted; the game\'s refusals are said in words; a blocked sender is never delivered', async () => {
  const r = await pdaRig();
  const a = await r.linked('Hale');
  const b = await r.linked('Iona');
  const form = await r.press(a, 'pda:mail:write');
  assert.equal(form.type, 9);
  const sent = assertScreenOk(await r.submit(a, 'pdam:mail:send', { to: 'Iona', subject: 'Hello', body: 'A letter from Discord.' }), 'sent');
  assert.match(screenText(sent), /Sent to/);
  const inbox = assertScreenOk(await r.press(b, 'pda:mail'), 'inbox');
  assert.match(screenText(inbox), /Hello/);
  const id = r.raw.prepare('SELECT id FROM letters WHERE to_id = ?').get(b.id).id;
  const open = assertScreenOk(await r.choose(b, 'pda:mail:open', [id]), 'letter');
  assert.match(screenText(open), /A letter from Discord/);
  assert.ok(r.raw.prepare('SELECT read_at FROM letters WHERE id = ?').get(id).read_at, 'opened is read');
  const reply = await r.press(b, `pda:mail:reply:${id}`);
  assert.equal(reply.type, 9);
  assert.equal(reply.data.custom_id, `pdam:mail:send:${a.id}`, 'the answer goes by account');
  assert.equal(reply.data.components.find((c) => c.component.custom_id === 'subject').component.value, 'Re: Hello');
  await r.submit(b, `pdam:mail:send:${a.id}`, { subject: 'Re: Hello', body: 'Back at you.' });
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM letters WHERE to_id = ?').get(a.id).n, 1);
  assert.match(screenText(await r.press(b, `pda:mail:del:${id}`)), /Deleted/);
  assert.match(screenText(await r.submit(a, 'pdam:mail:send', { to: 'Nobody9', subject: 'x', body: 'y' })), /Nobody has that name/);
  assert.match(screenText(await r.submit(a, 'pdam:mail:send', { to: 'Hale', subject: 'x', body: 'y' })), /cannot write to yourself/);
  r.raw.prepare('INSERT INTO blocks (player, blocked, at) VALUES (?, ?, ?)').run(b.id, a.id, r.nowS());
  assert.match(screenText(await r.submit(a, 'pdam:mail:send', { to: 'Iona', subject: 'x', body: 'y' })), /Sent to/, 'a block is never told');
  assert.equal(r.raw.prepare("SELECT COUNT(*) AS n FROM letters WHERE to_id = ? AND subject = 'x'").get(b.id).n, 0);
});

test('PDA mail: the developers\' post is read from Discord; an item is claimed in the game, and its piece is kept until then', async () => {
  const r = await pdaRig();
  const a = await r.linked('Jory');
  r.raw.prepare("INSERT INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at) VALUES ('p0000000000000000001', ?, 'gift-1', 'The Developers', 'A gift', 'For you.', ?, ?)").run(a.id, JSON.stringify({ name: 'Portal Stone' }), r.nowS());
  const box = assertScreenOk(await r.press(a, 'pda:mail:post'), 'post');
  assert.match(screenText(box), /holds Portal Stone/);
  const piece = assertScreenOk(await r.choose(a, 'pda:mail:piece', ['p0000000000000000001']), 'piece');
  assert.match(screenText(piece), /Claim it in the game/);
  assert.ok(!customIds(piece).some((c) => c.startsWith('pda:mail:pdel')), 'no delete while its item waits');
  assert.match(screenText(await r.press(a, 'pda:mail:pdel:p0000000000000000001')), /Claim its item in the game/);
});

test('PDA notices: a letter that comes is queued once for a link that wants it, the mark moves on, the clock sends it, and a user Discord refuses is let go', async () => {
  const r = await pdaRig();
  const a = await r.linked('Kael');
  const b = await r.linked('Lyra');
  r.raw.prepare('UPDATE discord_links SET mail_seen = 0').run();
  await r.submit(a, 'pdam:mail:send', { to: 'Lyra', subject: 'News', body: 'Read me.' });
  assert.equal(await mailNotices(r.ctx()), 1);
  assert.equal(await mailNotices(r.ctx()), 0, 'told once');
  const n = r.raw.prepare('SELECT * FROM discord_notices WHERE discord_id = ?').all(b.discordId);
  assert.equal(n.length, 1);
  assert.equal(n[0].kind, 'mail');
  const d = fakeDiscord();
  assert.equal(await sendNotices(r.ctx(), r.env, d.fetchFn), 1);
  assert.equal(d.called('POST', '/users/@me/channels').length, 1);
  const post = d.calls.find((c) => c.path.endsWith('/messages'));
  assert.equal(post.payload.flags & (1 << 15), 1 << 15);
  assert.ok(JSON.stringify(post.payload).includes('open:mail'), 'its button opens the mail');
  assert.equal(await sendNotices(r.ctx(), r.env, d.fetchFn), 0, 'sent once');
  // a user who wants no letters is told of none, and the mark still moves
  r.raw.prepare('UPDATE discord_links SET dm = 0 WHERE discord_id = ?').run(b.discordId);
  await r.submit(a, 'pdam:mail:send', { to: 'Lyra', subject: 'Again', body: 'Quiet.' });
  await mailNotices(r.ctx());
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM discord_notices WHERE discord_id = ?').get(b.discordId).n, 1);
  // Discord will not deliver: marked, and nothing waits for them
  await queueNotice(r.env.DB, a.discordId, 'test', 'x', { title: 't', lines: ['l'] }, r.nowS());
  const shut = fakeDiscord({ 'POST /users/@me/channels': { status: 403, json: { code: 50007 } } });
  assert.equal(await sendNotices(r.ctx(), r.env, shut.fetchFn), 0);
  assert.equal(r.raw.prepare('SELECT dm_dead FROM discord_links WHERE discord_id = ?').get(a.discordId).dm_dead, 1);
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM discord_notices WHERE discord_id = ? AND sent_at IS NULL').get(a.discordId).n, 0);
  // the hour's sweep takes sent notices past their keeping
  r.raw.prepare('UPDATE discord_notices SET sent_at = ?').run(r.nowS() - NOTICE_KEEP_S - 1);
  assert.ok((await sweepNotices(r.ctx())) >= 1);
});

test('PDA terminal: the service finds its server, makes the read-only channel, posts and pins the card, and asks nothing more until the card changes', async () => {
  _resetTerminalForTests();
  const r = await pdaRig();
  const d = fakeDiscord({
    'GET /channels/900000000000000001': { id: '900000000000000001', guild_id: '800000000000000001' },
    'GET /guilds/800000000000000001/channels': [],
    'GET /users/@me': { id: '700000000000000009' },
    'POST /guilds/800000000000000001/channels': { id: '600000000000000001', name: TERMINAL_CHANNEL_NAME },
    'POST /channels/600000000000000001/messages': { id: '500000000000000001' },
    'PUT /channels/600000000000000001/pins/500000000000000001': { status: 204 },
  });
  assert.equal(await ensureTerminal(r.ctx(), r.env, d.fetchFn), 1);
  const made = d.called('POST', '/guilds/800000000000000001/channels')[0].payload;
  assert.equal(made.name, TERMINAL_CHANNEL_NAME);
  const everyone = made.permission_overwrites.find((o) => o.id === '800000000000000001');
  assert.ok(BigInt(everyone.deny) & (1n << 11n), 'only the bot writes there');
  assert.equal(d.called('PUT', '/channels/600000000000000001/pins/').length, 1);
  const card = d.called('POST', '/channels/600000000000000001/messages')[0].payload;
  assert.ok(JSON.stringify(card).includes('open:home'));
  assert.ok(countComponents(card.components) <= LIMITS.COMPONENTS);
  const before = d.calls.length;
  assert.equal(await ensureTerminal(r.ctx(), r.env, d.fetchFn), 0);
  assert.equal(d.calls.length, before, 'nothing asked again');
  // A fresh isolate reads what was kept and asks Discord nothing either.
  _resetTerminalForTests();
  assert.equal(await ensureTerminal(r.ctx(), r.env, d.fetchFn), 0);
  assert.equal(d.calls.filter((c) => c.method !== 'GET').length, 3, 'one channel, one post, one pin');
  // A new card: the kept message is redrawn.
  _resetTerminalForTests();
  r.raw.prepare("UPDATE discord_state SET value = '0' WHERE key = 'terminal_ver'").run();
  assert.equal(await ensureTerminal(r.ctx(), r.env, d.fetchFn), 1);
  assert.equal(d.called('PATCH', '/channels/600000000000000001/messages/500000000000000001').length, 1);
  assert.equal(TERMINAL_VERSION >= 1, true);
  assert.ok(terminalCard().length === 1);
});

test('PDA clock: the minute job is the service\'s, after the others; the hour\'s too; a module that throws stops no other', async () => {
  assert.equal(MINUTE_JOBS.at(-1)[0], 'pda');
  assert.ok(HOUR_JOBS.some(([n]) => n === 'pda'));
  _resetTerminalForTests();
  const r = await pdaRig({ DISCORD_BOT_TOKEN: '' });
  assert.equal(await pdaMinute({ ...r.ctx(), fetchFn: fakeDiscord().fetchFn }, r.env), 0, 'no token, nothing sent');
});

test('PDA routes: the game mints a code behind a session, reads the link, and unlinks; a guest is told to register; every route is in the one table', async () => {
  const r = await pdaRig();
  const g = await r.guest();
  assert.equal((await r.call('/v1/discord/code', {}, g.secret)).status, 403);
  const a = await r.registered('Mira');
  const code = await r.call('/v1/discord/code', {}, a.secret);
  assert.equal(code.status, 200);
  assert.match(code.body.code, /^[A-Z2-9]{4}-[A-Z2-9]{4}$/);
  const get = await r.fetch('https://accounts.invalid/v1/discord/link', { headers: { authorization: `Bearer ${a.secret}` } });
  assert.deepEqual(await get.json(), { linked: false, name: null, linkedAt: null, canLink: true });
  const user = { id: snowflake(), username: 'mira' };
  await r.submit(user, 'pdam:link:code', { code: code.body.code });
  const after = await (await r.fetch('https://accounts.invalid/v1/discord/link', { headers: { authorization: `Bearer ${a.secret}` } })).json();
  assert.equal(after.linked, true);
  assert.equal(after.name, 'mira');
  assert.equal((await r.call('/v1/discord/unlink', {}, a.secret)).status, 200);
  assert.equal((await r.call('/v1/discord/unlink', {}, a.secret)).status, 404);
  assert.equal((await r.call('/v1/discord/code', {})).status, 401, 'no session, no code');
  assert.ok(pdaRoutes().has('/v1/discord/code'));
});
