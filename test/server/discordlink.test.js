// The one Discord link: the account service redirects to DISCORD_INVITE_URL, the site and the legal pages link to
// that redirect, and the launcher reads the same setting with its built-in invite behind it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { standService } from '../accountDb.mjs';
import { discordLinkAnswer, DISCORD_LINK_PATH, DISCORD_URL_PATH } from '../../server-account/src/discordLink.js';
import { ROUTES, OPEN_ROUTES } from '../../server-account/src/service.js';
import { DEFAULT_ACCOUNT_SERVICE } from '../../src/net/accountClient.js';

const require = createRequire(import.meta.url);
const { liveDiscordInvite, ACCOUNT_SERVICE, DISCORD_URL_ROUTE, DISCORD_INVITE_SHAPE } = require('../../app/lib/discordInvite.cjs');

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const INVITE = 'https://discord.com/invite/dfo-online';
const BUILT_IN = 'https://discord.com/invite/built-in';
const SITE_LINK = `${DEFAULT_ACCOUNT_SERVICE}${DISCORD_LINK_PATH}`;

test('the service redirects its Discord link to the invite it holds, and answers the launcher with it as JSON', () => {
  const env = { DISCORD_INVITE_URL: INVITE };
  const redirect = discordLinkAnswer(DISCORD_LINK_PATH, 'GET', env, '*');
  assert.equal(redirect.status, 302);
  assert.equal(redirect.headers.get('location'), INVITE);
  assert.equal(redirect.headers.get('cache-control'), 'no-store', 'a browser asks again, so a new invite is followed at once');
  assert.equal(discordLinkAnswer(DISCORD_LINK_PATH, 'HEAD', env, '*').status, 302);
  return discordLinkAnswer(DISCORD_URL_PATH, 'GET', env, '*').json().then((answer) => assert.deepEqual(answer, { url: INVITE }));
});

test('no invite set, a bad one, or the wrong method is refused, and any other path is not this module\'s', async () => {
  for (const env of [{}, { DISCORD_INVITE_URL: '' }, { DISCORD_INVITE_URL: 'javascript:alert(1)' }, { DISCORD_INVITE_URL: 'http://discord.gg/x' }]) {
    for (const path of [DISCORD_LINK_PATH, DISCORD_URL_PATH]) {
      const refusal = discordLinkAnswer(path, 'GET', env, '*');
      assert.equal(refusal.status, 404, `${path} with ${JSON.stringify(env)}`);
      assert.deepEqual(await refusal.json(), { error: 'no-invite' });
    }
  }
  assert.equal(discordLinkAnswer(DISCORD_LINK_PATH, 'POST', { DISCORD_INVITE_URL: INVITE }, '*').status, 405);
  assert.equal(discordLinkAnswer('/v1/health', 'GET', { DISCORD_INVITE_URL: INVITE }, '*'), null);
  assert.equal(discordLinkAnswer('/v1/discord/interactions', 'POST', { DISCORD_INVITE_URL: INVITE }, '*'), null, 'the bot\'s door is not the link');
});

test('the Worker answers the link with no credential and while it is held for maintenance', async () => {
  for (const extra of [{}, { MAINTENANCE: '1' }]) {
    const service = await standService({ DISCORD_INVITE_URL: INVITE, ...extra });
    const redirect = await service.fetch(`https://accounts.invalid${DISCORD_LINK_PATH}`, { redirect: 'manual', headers: { 'cf-connecting-ip': '203.0.113.9' } });
    assert.equal(redirect.status, 302, JSON.stringify(extra));
    assert.equal(redirect.headers.get('location'), INVITE);
    const launcherRead = await service.fetch(`https://accounts.invalid${DISCORD_URL_PATH}`, { headers: { 'cf-connecting-ip': '203.0.113.9' } });
    assert.deepEqual(await launcherRead.json(), { url: INVITE });
  }
  assert.ok(ROUTES.has(DISCORD_LINK_PATH) && ROUTES.has(DISCORD_URL_PATH), 'named with every path the service serves');
  assert.ok(!OPEN_ROUTES.has(DISCORD_LINK_PATH), 'answered above the ladder, as the public keys are');
});

test('every Discord link a player sees points at the service, and the launcher\'s built-in invite is the setting\'s', () => {
  assert.equal(ACCOUNT_SERVICE, DEFAULT_ACCOUNT_SERVICE, 'the launcher asks the service the game uses');
  assert.equal(DISCORD_URL_ROUTE, `${DEFAULT_ACCOUNT_SERVICE}${DISCORD_URL_PATH}`);
  assert.ok(read('index.html').includes(`<a class="plaque" href="${SITE_LINK}" rel="noopener">Discord</a>`), 'the site\'s plaque');
  for (const page of ['terms/index.html', 'privacy/index.html']) {
    assert.equal(read(page).split(`<a href="${SITE_LINK}" rel="noopener">`).length - 1, 2, `${page}: both contacts`);
  }
  const setting = /^DISCORD_INVITE_URL = "([^"]+)"$/m.exec(read('server-account/wrangler.toml'))?.[1];
  assert.equal(setting, INVITE);
  assert.ok(read('app/main.cjs').includes(`  discord: '${setting}',`), 'a launcher that cannot reach the service opens the same invite');
  assert.match(setting, DISCORD_INVITE_SHAPE, 'and the launcher accepts the setting itself');
});

test('the launcher opens the service\'s invite, and its built-in one when the service gives no Discord invite', async () => {
  const answering = (status, body) => async (url, init) => {
    assert.equal(url, DISCORD_URL_ROUTE);
    assert.ok(init.signal instanceof AbortSignal, 'a click never waits on the service forever');
    return new Response(JSON.stringify(body), { status });
  };
  assert.equal(await liveDiscordInvite(answering(200, { url: INVITE }), BUILT_IN), INVITE);
  assert.equal(await liveDiscordInvite(answering(200, { url: 'https://discord.gg/abc-123' }), BUILT_IN), 'https://discord.gg/abc-123');
  const refused = [
    'https://evil.example/invite/x', 'https://discord.com.evil.example/invite/x', 'http://discord.com/invite/x',
    'file:///C:/Windows/System32/calc.exe', 'javascript:alert(1)', 'https://discord.com/invite/x?y=1', 7, null,
  ];
  for (const url of refused) assert.equal(await liveDiscordInvite(answering(200, { url }), BUILT_IN), BUILT_IN, String(url));
  assert.equal(await liveDiscordInvite(answering(404, { error: 'no-invite' }), BUILT_IN), BUILT_IN, 'no invite set');
  assert.equal(await liveDiscordInvite(answering(200, null), BUILT_IN), BUILT_IN, 'an empty answer');
  assert.equal(await liveDiscordInvite(async () => new Response('not json'), BUILT_IN), BUILT_IN, 'an answer that is not JSON');
  assert.equal(await liveDiscordInvite(async () => { throw new TypeError('fetch failed'); }, BUILT_IN), BUILT_IN, 'a service that is down');
});
