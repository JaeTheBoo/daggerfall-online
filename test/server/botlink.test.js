import { test } from 'node:test';
import assert from 'node:assert/strict';

import { handle, tick } from '../../server-bot/src/botWorker.js';
import { LINK_TICKET_TTL_S } from '../../server-bot/src/botLink.js';
import { LINK_STATE_TTL_S } from '../../server-account/src/discordOauth.js';
import { standService } from '../accountDb.mjs';
import { botDb, botEnv, exec, fakeDiscord, fakeGatewayNs } from '../botRig.mjs';

const DISCORD_USER = '900000000000000555';

/**
 * The account service and the bot side by side, the bot reaching the service through its binding, and one fake
 * Discord both of them ask: the bot to sign the person in, the service to ask whose token it is.
 */
async function standLink() {
  const s = await standService({ BOT_URL: 'https://bot.test' });
  const discord = fakeDiscord({
    'GET /api/v10/users/@me': (call) =>
      call.headers.authorization === 'Bearer acc-token-0000000000' ? [200, { id: DISCORD_USER, username: 'ann_d', global_name: 'Ann D' }] : [401, {}],
  });
  const real = globalThis.fetch;
  globalThis.fetch = discord.fetchFn;
  const env = botEnv({
    BOT_DB: botDb(),
    GATEWAY: fakeGatewayNs().ns,
    ACCOUNTS: { fetch: async (request) => s.fetch(request.url, { method: request.method, headers: request.headers, body: await request.text() }) },
  });
  const x = exec();
  const bot = async (request) => {
    const res = await handle(request, env, x, { fetchFn: discord.fetchFn });
    await x.settle();
    return res;
  };
  /** The game asks for a link, the person signs in with Discord, and the bot shows its confirm page. */
  const toConfirm = async (who) => {
    const started = await s.call('/v1/discord/link/bot', { password: 'a good long one' }, who.secret);
    assert.equal(started.status, 200, JSON.stringify(started.body));
    const go = await bot(new Request(started.body.url));
    const state = new URL(go.headers.get('location')).searchParams.get('state');
    const confirm = await bot(new Request(`https://bot.test/v1/auth/discord/callback?code=goodcode00000&state=${state}`));
    const text = await confirm.text();
    return { confirm, text, ticket: /name="ticket" value="([^"]+)"/.exec(text)?.[1] ?? '' };
  };
  const press = (ticket) =>
    bot(new Request('https://bot.test/v1/link/confirm', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: `ticket=${ticket}` }));
  return { s, discord, env, bot, toConfirm, press, restore: () => (globalThis.fetch = real) };
}

test('discord link: the launcher starts it with the password, Discord signs the person in, the page names both accounts, and Link makes it', async () => {
  const link = await standLink();
  try {
    const ann = await link.s.registered('Ann');
    const { confirm, text, ticket } = await link.toConfirm(ann);
    assert.equal(confirm.status, 200);
    assert.match(confirm.headers.get('content-security-policy'), /default-src 'none'/);
    assert.match(text, /Link the Discord account Ann D to the DFO Online account Ann\?/);
    assert.ok(ticket, 'the page carries its one-use ticket');
    assert.equal(link.s.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0, 'nothing is linked before Link is pressed');
    const done = await link.press(ticket);
    assert.match(await done.text(), /Your Discord ann_d is linked to Ann/);
    const row = link.s.env.DB._raw.prepare('SELECT discord_id, player_id FROM discord_links').get();
    assert.deepEqual([row.discord_id, row.player_id], [DISCORD_USER, ann.id]);
    assert.ok(link.discord.calls.some((c) => c.path === '/api/v10/oauth2/token/revoke'), 'Discord\'s token is revoked once used');
    assert.equal(link.env.BOT_DB._raw.prepare('SELECT COUNT(*) AS n FROM link_tickets').get().n, 0);
    const again = await link.press(ticket);
    assert.equal(again.status, 400, 'a ticket works once');
  } finally {
    link.restore();
  }
});

test('discord link: the bot\'s link keeps the website\'s rules - no password opens nothing, and a Discord account another player holds is not taken', async () => {
  const link = await standLink();
  try {
    const ann = await link.s.registered('Ann');
    assert.equal((await link.s.call('/v1/discord/link/bot', {}, ann.secret)).status, 403, 'no password');
    assert.equal((await link.s.call('/v1/discord/link/bot', { password: 'not it' }, ann.secret)).status, 403, 'a wrong one');
    // the same Discord user already holds another account
    const bo = await link.s.registered('Bors');
    link.s.env.DB._raw
      .prepare('INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES (?, ?, ?, 1)')
      .run(DISCORD_USER, bo.id, 'ann_d');
    const { ticket } = await link.toConfirm(ann);
    const done = await link.press(ticket);
    assert.equal(done.status, 400);
    assert.match(await done.text(), /linked to another DFO account/);
    const held = link.s.env.DB._raw.prepare('SELECT player_id FROM discord_links WHERE discord_id = ?').all(DISCORD_USER);
    assert.deepEqual(held.map((r) => r.player_id), [bo.id], 'the link stays where it was');
  } finally {
    link.restore();
  }
});

test('discord link: a guest cannot start one; a stale or forged state links nothing', async () => {
  const link = await standLink();
  try {
    const guest = await link.s.guest();
    assert.equal((await link.s.call('/v1/discord/link/bot', { password: 'a good long one' }, guest.secret)).status, 403);
    const ann = await link.s.registered('Ann');
    const started = await link.s.call('/v1/discord/link/bot', { password: 'a good long one' }, ann.secret);
    assert.ok(started.body.expiresAt - Math.floor(Date.now() / 1000) <= LINK_STATE_TTL_S);
    const forged = await link.s.call('/v1/discord/link/finish', { state: 'x'.repeat(60), accessToken: 'acc-token-0000000000' });
    assert.equal(forged.body.error, 'state');
    const wrongToken = await link.s.call('/v1/discord/link/finish', { state: new URL(started.body.url).searchParams.get('state'), accessToken: 'someone-elses-token' });
    assert.equal(wrongToken.body.error, 'discord', 'the service asks Discord whose token it is');
    assert.equal(link.s.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0);
  } finally {
    link.restore();
  }
});

test('discord link: a refused sign-in says why on a page, and a link nobody confirms is dropped with its token revoked', async () => {
  const link = await standLink();
  try {
    const ann = await link.s.registered('Ann');
    const started = await link.s.call('/v1/discord/link/bot', { password: 'a good long one' }, ann.secret);
    const go = await link.bot(new Request(started.body.url));
    const state = new URL(go.headers.get('location')).searchParams.get('state');
    const denied = await link.bot(new Request(`https://bot.test/v1/auth/discord/callback?error=access_denied&state=${state}`));
    assert.equal(denied.status, 400, 'a link answers with a page, not the panel');
    assert.match(await denied.text(), /You did not allow the sign-in on Discord/);
    const bad = await link.bot(new Request('https://bot.test/v1/link/discord?state=short'));
    assert.match(await bad.text(), /This link has run out/);

    const { ticket } = await link.toConfirm(ann);
    assert.ok(ticket);
    const revokes = () => link.discord.calls.filter((c) => c.path === '/api/v10/oauth2/token/revoke').length;
    const before = revokes();
    await tick(link.env, Date.now() + (LINK_TICKET_TTL_S + 1) * 1000);
    assert.equal(link.env.BOT_DB._raw.prepare('SELECT COUNT(*) AS n FROM link_tickets').get().n, 0);
    assert.equal(revokes(), before + 1, 'the token it held is revoked');
    assert.equal((await link.press(ticket)).status, 400);
  } finally {
    link.restore();
  }
});

test('discord link: a start lives only as long as the session that began it, so a new password or a sign-out ends it', async () => {
  const link = await standLink();
  try {
    const ann = await link.s.registered('Ann');
    const other = (await link.s.call('/v1/auth/login', { handle: 'Ann', password: 'a good long one', label: 'other' })).body;
    assert.ok(other?.secret, 'a second device signs in');
    const stateFrom = async (secret, password) => new URL((await link.s.call('/v1/discord/link/bot', { password }, secret)).body.url).searchParams.get('state');
    const finish = (state) => link.s.call('/v1/discord/link/finish', { state, accessToken: 'acc-token-0000000000' });
    // begun on the first device; the owner changes the password on the second, which signs the first out
    const taken = await stateFrom(ann.secret, 'a good long one');
    assert.equal((await link.s.call('/v1/discord/link/peek', { state: taken })).body.name, 'Ann');
    assert.equal((await link.s.call('/v1/account/password', { oldPassword: 'a good long one', password: 'a newer long one' }, other.secret)).status, 200);
    assert.equal((await link.s.call('/v1/discord/link/peek', { state: taken })).body.error, 'state');
    assert.equal((await finish(taken)).body.error, 'state');
    // begun on the second device, which then signs out
    const left = await stateFrom(other.secret, 'a newer long one');
    assert.equal((await link.s.call('/v1/auth/logout', { all: false }, other.secret)).status, 200);
    assert.equal((await finish(left)).body.error, 'state');
    assert.equal(link.s.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0, 'nothing was linked');
  } finally {
    link.restore();
  }
});

test('discord link: a session that ends while Discord answers links nothing: the spend asks for the session again', async () => {
  const link = await standLink();
  try {
    const ann = await link.s.registered('Ann');
    const state = new URL((await link.s.call('/v1/discord/link/bot', { password: 'a good long one' }, ann.secret)).body.url).searchParams.get('state');
    const answer = globalThis.fetch;
    globalThis.fetch = async (url, init) => {
      // the owner signs out everywhere while the service asks Discord whose the token is
      if (String(url).endsWith('/users/@me')) link.s.env.DB._raw.prepare('DELETE FROM sessions WHERE player_id = ?').run(ann.id);
      return answer(url, init);
    };
    const done = await link.s.call('/v1/discord/link/finish', { state, accessToken: 'acc-token-0000000000' });
    globalThis.fetch = answer;
    assert.equal(done.body.error, 'state');
    assert.equal(link.s.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0);
  } finally {
    link.restore();
  }
});

test('discord link: a state links once, a new start ends the last, and only the bot may peek or finish', async () => {
  const link = await standLink();
  try {
    const ann = await link.s.registered('Ann');
    const stateOf = async () => new URL((await link.s.call('/v1/discord/link/bot', { password: 'a good long one' }, ann.secret)).body.url).searchParams.get('state');
    const first = await stateOf();
    const second = await stateOf();
    assert.equal((await link.s.call('/v1/discord/link/peek', { state: first })).body.error, 'state', 'a new start ends the last');
    assert.equal((await link.s.call('/v1/discord/link/peek', { state: second })).body.name, 'Ann');
    // from the internet, with the address Cloudflare sets on every such request: refused before the state is read
    const fromOutside = (path) =>
      link.s.fetch(`https://accounts.invalid${path}`, { method: 'POST', headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.9' }, body: JSON.stringify({ state: second, accessToken: 'acc-token-0000000000' }) });
    for (const path of ['/v1/discord/link/peek', '/v1/discord/link/finish']) {
      const res = await fromOutside(path);
      assert.deepEqual([res.status, (await res.json()).error], [403, 'bot-only'], path);
    }
    const done = await link.s.call('/v1/discord/link/finish', { state: second, accessToken: 'acc-token-0000000000' });
    assert.equal(done.body.ok, true);
    const again = await link.s.call('/v1/discord/link/finish', { state: second, accessToken: 'acc-token-0000000000' });
    assert.equal(again.body.error, 'state', 'spent');
    assert.equal(link.s.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_oauth_links').get().n, 0);
  } finally {
    link.restore();
  }
});
