import { test } from 'node:test';
import assert from 'node:assert/strict';

import { handle } from '../../server-bot/src/botWorker.js';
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
      call.headers.authorization === 'Bearer acc-token' ? [200, { id: DISCORD_USER, username: 'ann_d', global_name: 'Ann D' }] : [401, {}],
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
    const started = await s.call('/v1/discord/link/start', {}, who.secret);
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

test('discord link: the game starts it, Discord signs the person in, the page names both accounts, and Link makes it', async () => {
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

test('discord link: a guest cannot start one; a stale or forged state links nothing', async () => {
  const link = await standLink();
  try {
    const guest = await link.s.guest();
    assert.equal((await link.s.call('/v1/discord/link/start', {}, guest.secret)).status, 403);
    const ann = await link.s.registered('Ann');
    const started = await link.s.call('/v1/discord/link/start', {}, ann.secret);
    assert.ok(started.body.expiresAt - Math.floor(Date.now() / 1000) <= LINK_STATE_TTL_S);
    const forged = await link.s.call('/v1/discord/link/finish', { state: 'x'.repeat(60), accessToken: 'acc-token' });
    assert.equal(forged.body.error, 'state');
    const wrongToken = await link.s.call('/v1/discord/link/finish', { state: new URL(started.body.url).searchParams.get('state'), accessToken: 'someone-elses' });
    assert.equal(wrongToken.body.error, 'discord', 'the service asks Discord whose token it is');
    assert.equal(link.s.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM discord_links').get().n, 0);
  } finally {
    link.restore();
  }
});
