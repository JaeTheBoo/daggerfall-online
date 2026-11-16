import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { graph } from '../importGraph.mjs';
import { APP_FLAG, botSetup, intentsHeld } from '../../tools/botSetup.mjs';
import { ALL_COMMANDS } from '../../server-bot/src/botCommands.js';
import worker, { BotGateway } from '../../server-bot/src/botWorker.js';

const rd = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const WF = '.github/workflows/bot-deploy.yml';

/** The path filter's entries, read as the deploy reads them. */
function pathsOf(wf) {
  const block = /paths:\s*\n((?:\s*(?:#[^\n]*|-\s*"[^"]+")\n)+)/.exec(wf)?.[1] ?? '';
  return [...block.matchAll(/-\s*"([^"]+)"/g)].map((m) => m[1]);
}
/** @param {string[]} listed @param {string} file */
const covered = (listed, file) =>
  listed.some((p) => (p.endsWith('/**') ? file.startsWith(p.slice(0, -2)) : p === file));

test('bot deploy: the path filter holds every file the Worker and its setup step read, so a change to any of them deploys', () => {
  const listed = pathsOf(rd(WF));
  assert.ok(listed.includes('server-bot/**') && listed.includes(WF));
  for (const entry of ['server-bot/src/botWorker.js', 'tools/botSetup.mjs']) {
    for (const f of graph(entry)) assert.ok(covered(listed, f), `${f} (read from ${entry}) would not deploy the bot`);
  }
  assert.ok(!graph('tools/botSetup.mjs').some((f) => f === 'server-account/src/discord.js'), 'the setup reads two constants, not the account service');
});

test('bot deploy: the live bot names only live sites as the panel\'s origins, never this machine', () => {
  const origins = /^PANEL_ORIGINS = "([^"]*)"/m.exec(rd('server-bot/wrangler.toml'))?.[1].split(',') ?? [];
  assert.ok(origins.length > 0);
  for (const origin of origins) assert.match(origin, /^https:\/\/[a-z0-9.-]+$/, origin);
});

test('bot deploy: the config names the Worker, the Gateway class, the database sentinel, the account binding and the same public key', () => {
  const toml = rd('server-bot/wrangler.toml');
  const wf = rd(WF);
  assert.match(toml, /^main = "src\/botWorker\.js"$/m);
  assert.match(toml, /class_name = "BotGateway"/);
  assert.match(toml, /new_sqlite_classes = \["BotGateway"\]/);
  assert.equal(typeof BotGateway, 'function', 'the Worker exports the Durable Object class the config names');
  assert.equal(typeof worker.fetch, 'function');
  assert.equal(typeof worker.scheduled, 'function');
  const sentinel = /database_id = "([^"]+)"/.exec(toml)[1];
  assert.ok(wf.includes(`sentinel='${sentinel}'`), 'the deploy replaces the sentinel the config carries');
  assert.match(toml, /\[\[services\]\]\nbinding = "ACCOUNTS"\nservice = "daggerfall-accounts"/);
  const key = (t) => /^DISCORD_PUBLIC_KEY\s*=\s*"([^"]+)"/m.exec(t)?.[1];
  assert.equal(key(toml), key(rd('server-account/wrangler.toml')), 'one application, one key');
  assert.match(toml, /^crons = \["\* \* \* \* \*"\]$/m);
  // the panel runs on the game's site and on the website: each may call the bot, and only over HTTPS but on this machine
  const origins = /^PANEL_ORIGINS = "([^"]+)"$/m.exec(toml)[1].split(',');
  for (const site of ['https://daggerfalljs.dev', 'https://daggerfallonline.com', 'https://www.daggerfallonline.com']) assert.ok(origins.includes(site), site);
  for (const origin of origins) assert.match(origin, /^(https:\/\/[a-z0-9.-]+|http:\/\/localhost:\d+)$/, origin);
  assert.ok(origins.includes(new URL(/^PANEL_URL = "([^"]+)"$/m.exec(toml)[1]).origin), 'the panel\'s own address is one of them');
});

test('bot deploy: Discord\'s step runs last, the token an env var never on a command line, skipped and said when unset, red when Discord refuses', () => {
  const wf = rd(WF);
  const steps = wf.split(/\n      - name: /).slice(1);
  const step = steps.at(-1);
  assert.match(step, /^Point Discord at the bot, where the repository has the bot's token\n/);
  const run = step.slice(step.indexOf('run: |'));
  assert.match(step, /env:\n\s+DISCORD_BOT_TOKEN: \$\{\{ secrets\.DISCORD_BOT_TOKEN \}\}\n/);
  assert.doesNotMatch(run, /secrets\.|DISCORD_BOT_TOKEN="|DISCORD_CLIENT_SECRET="|echo[^\n]*\$\{?DISCORD_(BOT_TOKEN|CLIENT_SECRET)\b(?!\})/);
  assert.match(run, /DISCORD_INTERACTIONS_URL="\$base\/v1\/discord\/interactions"[^\n]*node tools\/botSetup\.mjs 2> "\$err"/);
  assert.match(run, /if \[ -z "\$\{DISCORD_BOT_TOKEN\}" \] \|\| \[ -z "\$channel" \] \|\| \[ -z "\$key" \]; then[\s\S]*?exit 0\n\s+fi/);
  assert.match(run, /Not finished:[\s\S]*?::error::Discord's setup did not finish[^\n]*\n\s+exit 1/);
  const secrets = steps.find((s) => s.startsWith('Put the bot\'s secrets'));
  assert.match(secrets, /jq -n 'env \| \{DISCORD_BOT_TOKEN, DISCORD_CLIENT_SECRET\}/, 'secrets go through jq into secret bulk');
  assert.ok(steps.findIndex((s) => s.startsWith('Deploy\n')) < steps.findIndex((s) => s.startsWith('Verify /health')));
  // no step names a secret in an argument, where any process on the runner can read it: curl reads it on its input
  assert.doesNotMatch(wf, /-H "authorization: [^"]*\$\{?DISCORD_/);
  const app = steps.find((s) => s.startsWith('Read the application\'s id'));
  assert.match(app, /printf 'authorization: Bot %s\\n' "\$\{DISCORD_BOT_TOKEN\}" \| curl [^\n]*-H @-/);
});

/** A fake Discord for the setup: the application, the moderators' channel, the server's roles, the bot's member. */
function setupDiscord({ flags = 0, endpoint = '' } = {}) {
  const asked = [];
  const app = { id: '111111111111111111', verify_key: 'ab'.repeat(32), bot: { id: '444444444444444444' }, interactions_endpoint_url: endpoint, flags };
  const fetchFn = async (url, init = {}) => {
    const path = new URL(url).pathname.replace('/api/v10', '');
    const method = init.method ?? 'GET';
    asked.push({ method, path, body: init.body ? JSON.parse(init.body) : null, auth: init.headers?.authorization });
    const ok = (j) => new Response(JSON.stringify(j));
    if (path === '/applications/@me' && method === 'GET') return ok(app);
    if (path === '/applications/@me' && method === 'PATCH') {
      Object.assign(app, JSON.parse(init.body));
      return ok(app);
    }
    if (path === '/channels/333333333333333333') return ok({ id: '333333333333333333', guild_id: '222222222222222222', permission_overwrites: [] });
    if (path.endsWith('/commands') && method === 'PUT') return ok(JSON.parse(init.body));
    if (path === '/guilds/222222222222222222/roles') return ok([{ id: '222222222222222222', permissions: String((1n << 10n) | (1n << 11n) | (1n << 14n)) }]);
    if (path === '/guilds/222222222222222222/members/444444444444444444') return ok({ roles: [] });
    return new Response('{}', { status: 404 });
  };
  return { asked, app, fetchFn };
}

const SETUP = {
  token: 'tok',
  channel: '333333333333333333',
  publicKey: 'ab'.repeat(32),
  url: 'https://daggerfall-bot.example.workers.dev/v1/discord/interactions',
  base: 'https://daggerfall-bot.example.workers.dev',
  wait: async () => {},
};

test('bot setup: points Discord at the bot, writes the game\'s and the bot\'s commands, and turns on both intents', async () => {
  const d = setupDiscord();
  const out = await botSetup({ ...SETUP, secretSet: true, fetchFn: d.fetchFn });
  assert.equal(out.error, null);
  assert.equal(d.app.interactions_endpoint_url, SETUP.url);
  const put = d.asked.find((a) => a.method === 'PUT');
  assert.deepEqual(put.body.map((c) => c.name), ALL_COMMANDS.map((c) => c.name));
  assert.ok(intentsHeld(d.app.flags));
  assert.equal(d.app.flags & (APP_FLAG.GUILD_MEMBERS_LIMITED | APP_FLAG.MESSAGE_CONTENT_LIMITED), APP_FLAG.GUILD_MEMBERS_LIMITED | APP_FLAG.MESSAGE_CONTENT_LIMITED);
  assert.ok(out.lines.some((l) => l.includes('turned on now')));
  assert.ok(out.lines.some((l) => l.includes(`${SETUP.base}/v1/auth/discord/callback`)), 'the redirect to add is named');
  for (const line of out.lines) assert.doesNotMatch(line, /tok\b/);
});

test('bot setup: intents already held are left alone; no client secret says sign-in is off', async () => {
  const d = setupDiscord({ flags: APP_FLAG.GUILD_MEMBERS | APP_FLAG.MESSAGE_CONTENT, endpoint: SETUP.url });
  const out = await botSetup({ ...SETUP, secretSet: false, fetchFn: d.fetchFn });
  assert.equal(d.asked.filter((a) => a.method === 'PATCH').length, 0, 'nothing to change');
  assert.ok(out.lines.some((l) => l.includes('already on')));
  assert.ok(out.lines.some((l) => l.includes('DISCORD_CLIENT_SECRET')));
});

test('bot setup: Discord refusing the intents is red and says where to turn them on', async () => {
  const d = setupDiscord();
  const real = d.fetchFn;
  const fetchFn = async (url, init = {}) =>
    init.method === 'PATCH' && JSON.parse(init.body).flags !== undefined ? new Response('{"message":"no"}', { status: 403 }) : real(url, init);
  await assert.rejects(botSetup({ ...SETUP, secretSet: true, fetchFn }), /Privileged Gateway Intents/);
});
