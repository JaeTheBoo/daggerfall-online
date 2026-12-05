// The Release Notes post (tools/releaseNotesPost.mjs): after a deploy of main passes, Discord hears which parts players
// now run new and the player notes the launcher shows. These hold which changed path names which part, the post's
// words and how they are cut to Discord's length, where the last post is found, which channel and webhook it goes
// through, how a message is sent, and when the deploy's job runs. A post must never fail the deploy, and a post that
// passed must never be made again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import {
  INCOMING_WEBHOOK_TYPE,
  MESSAGES_MAX,
  NOTES_CUT_TEXT,
  POST_JOB,
  RELEASE_NOTES_CHANNEL,
  RELEASE_NOTES_NAME,
  RETRY_WAIT_MAX_MILLISECONDS,
  RUNS_SEARCHED,
  SERVICE_SETTINGS,
  botCaller,
  composePost,
  lastPostedCommit,
  partsUpdated,
  postMessages,
  releaseNotesWebhook,
  sendMessages,
  serviceReach,
  splitPost,
  updatedLine,
} from '../../tools/releaseNotesPost.mjs';
import { partsOfPath } from '../../infra/realm/deployParts.mjs';
import { commitFiles, patternTest } from '../../infra/realm/runningCode.mjs';
import { composeReleaseNotes, NO_NOTES_TEXT, patchNotesOf } from '../../scripts/desktopRelease.mjs';
import { DISCORD_USER_AGENT } from '../../server-account/src/discord.js';
import { HERALD_CONTENT_MAX } from '../../src/net/herald/heraldCard.js';
import { jobIf, jobNeeds, runsIf } from '../workflowIf.mjs';

const ROOT = fileURLToPath(new URL('../../', import.meta.url));
const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const DEPLOY = read('.github/workflows/deploy.yml');
const WEBHOOK = 'https://discord.com/api/webhooks/123456789012345678/abcDEF_-token';
const passed = { result: 'success' };
const skipped = { result: 'skipped' };

/** What one service runs, made up for a case. */
const madeUpReach = ({ files = [], data = [], settings = [], unknown = false } = {}) => ({
  files: new Set(files),
  dataTests: data.map(patternTest),
  settings,
  unknown,
});

/** The three services as a case sees them: each runs its own folder's files and the module they share. */
const madeUpServices = (overrides = {}) => ({
  relay: madeUpReach({ files: ['server/src/index.js', 'src/net/wire.js'], settings: SERVICE_SETTINGS.relay }),
  accounts: madeUpReach({ files: ['server-account/src/index.js', 'server-account/src/discord.js', 'src/net/wire.js'], data: ['server-account/migrations/'], settings: SERVICE_SETTINGS.accounts }),
  gs: madeUpReach({ files: ['game-server/src/gameServer.js'], data: ['game-server/', 'server/wrangler.toml'] }),
  ...overrides,
});

/** The parts one changed path updates, in the post's own words. @param {string} path */
const partsWord = (path, { clientPaths = [], services = madeUpServices() } = {}) =>
  updatedLine(partsUpdated([path], { clientPaths, services })) || 'nothing';

// ── WHICH PARTS A CHANGE UPDATES ────────────────────────────────────

test('a changed path updates the relay or the server when one of their services runs or reads it, and the client when the deploy moved it (mutants: the server read for the relay; the settings or the lock files left out)', () => {
  const expected = {
    'server/src/index.js': '**Updated:** Relay',
    'server/wrangler.toml': '**Updated:** Relay, Server',
    'server-account/src/discord.js': '**Updated:** Server',
    'server-account/wrangler.toml': '**Updated:** Server',
    'server-account/migrations/0300_a_table_gone.sql': '**Updated:** Server',
    'game-server/src/gameServer.js': '**Updated:** Server',
    'src/net/wire.js': '**Updated:** Relay, Server',
    'package-lock.json': '**Updated:** Relay, Server',
    'server/package-lock.json': '**Updated:** Relay, Server',
    'infra/realm/realm-stack.sh': 'nothing',
    'bible/Home.md': 'nothing',
    'src/ui/enhanced/enhancedMenu.js': 'nothing',
  };
  for (const [path, words] of Object.entries(expected)) assert.equal(partsWord(path), words, path);
  assert.equal(partsWord('src/ui/enhanced/enhancedMenu.js', { clientPaths: ['src/ui/enhanced/enhancedMenu.js'] }), '**Updated:** Client', 'the client is the deploy\'s own word');
  const unknownGameServer = madeUpServices({ gs: madeUpReach({ unknown: true }) });
  assert.equal(partsWord('bible/Home.md', { services: unknownGameServer }), '**Updated:** Server', 'a service whose imports cannot be followed moves with any change, as the box restarts it');
  assert.deepEqual(partsUpdated([], { clientPaths: [], services: madeUpServices() }), { relay: false, server: false, client: false });
});

test('on this checkout each service runs its own entry, the account service its migrations, and this tool deploys nothing', () => {
  const commit = { files: commitFiles('HEAD', ROOT), read: (file) => (existsSync(join(ROOT, file)) ? readFileSync(join(ROOT, file), 'utf8') : null) };
  const services = serviceReach(commit);
  assert.deepEqual(Object.keys(services).sort(), ['accounts', 'gs', 'relay']);
  for (const [serviceName, reach] of Object.entries(services)) assert.equal(reach.unknown, false, `${serviceName}'s imports can be followed`);
  assert.ok(services.relay.files.has('server/src/index.js'));
  assert.ok(services.accounts.files.has('server-account/src/index.js'));
  assert.ok([...services.gs.files].some((path) => path.startsWith('game-server/src/')));
  const updates = (path) => partsUpdated([path], { clientPaths: [], services });
  assert.deepEqual(updates('server/src/index.js'), { relay: true, server: false, client: false });
  assert.deepEqual(updates('server-account/src/discord.js'), { relay: false, server: true, client: false });
  assert.deepEqual(updates('server-account/migrations/0001_init.sql'), { relay: false, server: true, client: false });
  assert.deepEqual(updates('tools/releaseNotesPost.mjs'), { relay: false, server: false, client: false });
  const noModules = { client: new Set(), server: new Set(), serverUnknown: [] };
  assert.deepEqual(partsOfPath('tools/releaseNotesPost.mjs', noModules), { client: false, server: false }, 'nor does the deploy move a part for it');
});

// ── THE POST'S WORDS ────────────────────────────────────────────────

test('the first line names the parts updated as Relay, Server, Client in that order, and none when none was', () => {
  assert.equal(updatedLine({ relay: true, server: true, client: true }), '**Updated:** Relay, Server, Client');
  assert.equal(updatedLine({ client: true, server: false, relay: true }), '**Updated:** Relay, Client');
  assert.equal(updatedLine({ relay: false, server: true, client: false }), '**Updated:** Server');
  assert.equal(updatedLine({ relay: false, server: false, client: false }), '');
});

test('the post is the first line, then the notes exactly as the release and the launcher carry them, or the release\'s "no notes" text', () => {
  const description = '## Summary\n\nInternal words.\n\n## Patch notes: Pearls\n\n- Fishing finds the **Black Pearl**.\n\n## Test plan\n\n- [x] ran it';
  const notes = [{ text: patchNotesOf(description) }, { text: '# Patch Notes: Gates\n\n- Gates open at night.' }];
  const post = composePost({ relay: true, server: false, client: true }, notes);
  assert.equal(post, '**Updated:** Relay, Client\n\n# Patch Notes: Pearls\n\n- Fishing finds the **Black Pearl**.\n\n# Patch Notes: Gates\n\n- Gates open at night.');
  assert.ok(post.endsWith(composeReleaseNotes(notes).trim()), 'the release\'s own body');
  assert.ok(!post.includes('Internal words') && !post.includes('Test plan'), 'only the description\'s patch notes');
  assert.equal(composePost({ relay: false, server: true, client: false }, []), `**Updated:** Server\n\n${NO_NOTES_TEXT}`);
});

// ── CUT TO DISCORD'S LENGTH ─────────────────────────────────────────

test('a post is cut between paragraphs, then lines, then inside a line, never past the length, and a heading stays with its paragraph (mutants: a piece past the length; a heading left at the foot of a message)', () => {
  assert.deepEqual(splitPost('One paragraph.', 50), ['One paragraph.']);
  assert.deepEqual(splitPost(`${'a'.repeat(30)}\n\n${'b'.repeat(15)}\n\n${'c'.repeat(30)}`, 50), [`${'a'.repeat(30)}\n\n${'b'.repeat(15)}`, 'c'.repeat(30)]);
  assert.deepEqual(splitPost(`${'p'.repeat(30)}\n\n# Heading\n\n${'q'.repeat(30)}`, 50), ['p'.repeat(30), `# Heading\n\n${'q'.repeat(30)}`]);
  const lines = Array.from({ length: 9 }, (_, index) => `- line ${index} ${'x'.repeat(10)}`);
  const pieces = splitPost(lines.join('\n'), 50);
  assert.ok(pieces.length > 1);
  assert.equal(pieces.join('\n'), lines.join('\n'), 'cut at line ends only');
  assert.deepEqual(splitPost('z'.repeat(120), 50).map((piece) => piece.length), [50, 50, 20]);
  const longUnderHeading = splitPost(`Intro.\n\n# Heading\n\n${'r'.repeat(30)}\n${'s'.repeat(30)}`, 50);
  assert.deepEqual(longUnderHeading, ['Intro.', `# Heading\n\n${'r'.repeat(30)}`, 's'.repeat(30)], 'a heading over a paragraph longer than a message opens the next message');
  assert.deepEqual(splitPost('a\r\n\r\nb', 50), ['a\n\nb'], 'a description GitHub hands back with CRLF');
  const mixed = `**Updated:** Client\n\n${Array.from({ length: 40 }, (_, index) => `# Patch Notes: ${index}\n\n${'w '.repeat(index * 7)}\n- ${'v'.repeat(index * 11)}`).join('\n\n')}`;
  for (const piece of splitPost(mixed, 200)) {
    assert.ok(piece.length > 0 && piece.length <= 200, `${piece.length} characters`);
    assert.ok(!/(^|\n)#[^\n]*$/.test(piece), 'no message ends on a heading');
  }
  assert.ok(splitPost(mixed).every((piece) => piece.length <= HERALD_CONTENT_MAX), 'Discord\'s own bound by default');
});

test('a post sends at most MESSAGES_MAX messages, and the last one says the notes were cut', () => {
  const long = Array.from({ length: 40 }, (_, index) => `Paragraph ${index} ${'y'.repeat(60)}`).join('\n\n');
  const messages = postMessages(long, 100);
  assert.equal(messages.length, MESSAGES_MAX);
  assert.ok(messages.every((message) => message.length <= 100));
  assert.ok(messages.at(-1).endsWith(`\n\n${NOTES_CUT_TEXT}`));
  assert.ok(!messages.slice(0, -1).some((message) => message.includes(NOTES_CUT_TEXT)));
  assert.deepEqual(postMessages('Short.', 100), ['Short.'], 'a short post is one message, as it is');
});

// ── WHERE THE LAST POST WAS ─────────────────────────────────────────

/** An api over made-up runs: each run `{ id, sha, status, conclusion, post }`, `post` its post job's conclusion. */
function madeUpApi(runs) {
  const asked = [];
  const api = (path) => {
    asked.push(path);
    if (path.includes('/actions/workflows/')) {
      return { workflow_runs: runs.map(({ id, sha, status = 'completed', conclusion }) => ({ id, head_sha: sha, status, conclusion })) };
    }
    const id = Number(/\/actions\/runs\/(\d+)\/jobs/.exec(path)[1]);
    const run = runs.find((candidate) => candidate.id === id);
    return { jobs: [{ name: 'box', conclusion: 'success' }, ...(run.post ? [{ name: POST_JOB, conclusion: run.post }] : [])] };
  };
  return { api, asked };
}

test('the last post is the newest finished deploy run, not this one, whose post job passed, even in a run that failed later; with none, the newest run that passed (mutants: this run counted; a failed or skipped post counted)', () => {
  const where = (runs) => lastPostedCommit({ ...madeUpApi(runs), repository: 'owner/game', runId: '90' });
  const thisRun = { id: 90, sha: 'this', status: 'in_progress', conclusion: null, post: null };
  const found = where([
    thisRun,
    { id: 89, sha: 'running', status: 'in_progress', conclusion: null, post: 'success' },
    { id: 88, sha: 'post-failed', conclusion: 'success', post: 'failure' },
    { id: 87, sha: 'nothing-moved', conclusion: 'success', post: 'skipped' },
    { id: 86, sha: 'failed-after-its-post', conclusion: 'failure', post: 'success' },
    { id: 85, sha: 'older', conclusion: 'success', post: 'success' },
  ]);
  assert.equal(found.commit, 'failed-after-its-post');
  assert.match(found.said, /run 86 posted last/);
  const neverPosted = where([thisRun, { id: 70, sha: 'red', conclusion: 'failure' }, { id: 69, sha: 'green', conclusion: 'success' }]);
  assert.equal(neverPosted.commit, 'green', 'before any post: the deploy\'s own measure');
  assert.match(neverPosted.said, /the newest run that passed, 69/);
  assert.equal(where([thisRun, { id: 70, sha: 'red', conclusion: 'failure' }]).commit, null);
  const { api, asked } = madeUpApi([thisRun, { id: 85, sha: 'older', conclusion: 'success', post: 'success' }]);
  lastPostedCommit({ api, repository: 'owner/game', runId: '90' });
  assert.deepEqual(asked, [`repos/owner/game/actions/workflows/deploy.yml/runs?branch=main&per_page=${RUNS_SEARCHED}`, 'repos/owner/game/actions/runs/85/jobs?per_page=100'], 'this run\'s jobs are never read');
});

// ── SENDING ─────────────────────────────────────────────────────────

/** A send that answers each request in turn with the statuses given, and records what it was asked. */
function madeUpSend(statuses, { retryAfterSeconds = 1.5 } = {}) {
  const requests = [];
  const send = async (url, init) => {
    requests.push({ url, ...init, body: JSON.parse(init.body) });
    const status = statuses[Math.min(requests.length - 1, statuses.length - 1)];
    const answer = status === 429 ? { retry_after: retryAfterSeconds } : { id: '1' };
    return { ok: status < 300, status, json: async () => answer, text: async () => JSON.stringify(answer) };
  };
  return { send, requests };
}

test('each message goes to the webhook as Release Notes, in order, pinging nobody; too many requests is waited out (mutants: a ping let through; the wait ignored)', async () => {
  const { send, requests } = madeUpSend([200, 429, 200]);
  const waits = [];
  await sendMessages(WEBHOOK, ['first', 'second'], { send, wait: async (milliseconds) => waits.push(milliseconds) });
  assert.deepEqual(requests.map((request) => request.body.content), ['first', 'second', 'second']);
  for (const request of requests) {
    assert.equal(request.url, `${WEBHOOK}?wait=true`);
    assert.equal(request.method, 'POST');
    assert.equal(request.headers['content-type'], 'application/json');
    assert.equal(request.body.username, RELEASE_NOTES_NAME);
    assert.deepEqual(request.body.allowed_mentions, { parse: [] }, 'an @everyone in the notes pings nobody');
    assert.ok(request.signal instanceof AbortSignal, 'a request that hangs ends, and the deploy run with it');
  }
  assert.equal(RELEASE_NOTES_NAME, 'Release Notes');
  assert.deepEqual(waits, [1500], 'Discord\'s retry_after, in milliseconds');
  const longWait = madeUpSend([429, 200], { retryAfterSeconds: 3600 });
  const longWaits = [];
  await sendMessages(WEBHOOK, ['only'], { send: longWait.send, wait: async (milliseconds) => longWaits.push(milliseconds) });
  assert.deepEqual(longWaits, [RETRY_WAIT_MAX_MILLISECONDS], 'an hour asked is a minute waited');
});

test('a message Discord refuses stops the post with a reason, and the messages after it are not sent', async () => {
  const refused = madeUpSend([200, 400]);
  await assert.rejects(sendMessages(WEBHOOK, ['first', 'second', 'third'], { send: refused.send, wait: async () => {} }), /message 2 of 3 \(HTTP 400\)/);
  assert.deepEqual(refused.requests.map((request) => request.body.content), ['first', 'second']);
  const busy = madeUpSend([429]);
  await assert.rejects(sendMessages(WEBHOOK, ['only'], { send: busy.send, wait: async () => {}, triesMax: 3 }), /HTTP 429/);
  assert.equal(busy.requests.length, 3, 'asked again until the tries run out');
});

test('the command posts nothing and passes without the bot\'s token', () => {
  const unset = spawnSync(process.execPath, ['tools/releaseNotesPost.mjs'], {
    cwd: ROOT,
    encoding: 'utf8',
    env: { ...process.env, DISCORD_BOT_TOKEN: '', GITHUB_REPOSITORY: 'owner/game' },
  });
  assert.equal(unset.status, 0, unset.stderr);
  assert.equal(unset.stdout.trim(), 'DISCORD_BOT_TOKEN is not set: nothing posted');
});

// ── THE CHANNEL AND ITS WEBHOOK ─────────────────────────────────────

/**
 * Discord as the bot sees it, made up for a case: `servers` each `{ id, name, channels }`, and each channel's webhooks
 * by its id. Every call is recorded; a path in `refused` answers 403.
 */
function madeUpDiscord({ servers, webhooks = {}, refused = [] }) {
  const calls = [];
  const call = async (path, method = 'GET', body = undefined) => {
    calls.push({ path, method, body });
    const reply = (status, json) => ({ status, json, text: JSON.stringify(json) });
    if (refused.includes(path)) return reply(403, { message: 'Missing Permissions' });
    if (path.startsWith('/users/@me/guilds')) return reply(200, servers.map(({ id, name }) => ({ id, name })));
    const serverChannels = /^\/guilds\/(\d+)\/channels$/.exec(path);
    if (serverChannels) return reply(200, servers.find((server) => server.id === serverChannels[1]).channels);
    const channelWebhooks = /^\/channels\/(\d+)\/webhooks$/.exec(path);
    if (channelWebhooks && method === 'GET') return reply(200, webhooks[channelWebhooks[1]] ?? []);
    if (channelWebhooks && method === 'POST') return reply(200, { id: '777000000000000001', type: 1, name: body.name, token: 'made-token' });
    return reply(404, { message: 'Unknown' });
  };
  return { call, calls };
}

const TEXT = 0;
const ANNOUNCEMENT = 5;
const VOICE = 2;
const releaseNotesChannel = (id, type = TEXT) => ({ id, name: RELEASE_NOTES_CHANNEL, type });

test('the post goes to the one #release-notes text or announcement channel in the bot\'s servers, through its Release Notes webhook (mutants: another channel taken; a follower webhook used; the webhook made again)', async () => {
  const discord = madeUpDiscord({
    servers: [
      { id: '100', name: 'Staff', channels: [{ id: '101', name: 'mod-queue', type: TEXT }, releaseNotesChannel('102', VOICE)] },
      { id: '200', name: 'Daggerfall Online', channels: [{ id: '201', name: 'general', type: TEXT }, releaseNotesChannel('202', ANNOUNCEMENT)] },
    ],
    webhooks: {
      202: [
        { id: '300000000000000001', type: 2, name: RELEASE_NOTES_NAME },
        { id: '300000000000000002', type: INCOMING_WEBHOOK_TYPE, name: 'Something else', token: 'other' },
        { id: '300000000000000003', type: INCOMING_WEBHOOK_TYPE, name: RELEASE_NOTES_NAME, token: 'kept-token' },
      ],
    },
  });
  const found = await releaseNotesWebhook(discord.call);
  assert.deepEqual(found, {
    webhook: 'https://discord.com/api/webhooks/300000000000000003/kept-token',
    webhookToken: 'kept-token',
    where: '#release-notes in Daggerfall Online',
    made: false,
  });
  assert.ok(!discord.calls.some((call) => call.method !== 'GET'), 'nothing made when the webhook is there');
});

test('the first post makes the Release Notes webhook in #release-notes', async () => {
  const discord = madeUpDiscord({ servers: [{ id: '200', name: 'Daggerfall Online', channels: [releaseNotesChannel('202')] }] });
  const found = await releaseNotesWebhook(discord.call);
  assert.equal(found.made, true);
  assert.equal(found.webhook, 'https://discord.com/api/webhooks/777000000000000001/made-token');
  assert.deepEqual(discord.calls.at(-1), { path: '/channels/202/webhooks', method: 'POST', body: { name: RELEASE_NOTES_NAME } });
});

test('no #release-notes, two of them, or a bot without Manage Webhooks there stops the post and says why', async () => {
  const none = madeUpDiscord({ servers: [{ id: '200', name: 'Daggerfall Online', channels: [{ id: '201', name: 'general', type: TEXT }] }] });
  await assert.rejects(releaseNotesWebhook(none.call), /the bot is in no server with a text channel named #release-notes/);
  const two = madeUpDiscord({
    servers: [
      { id: '100', name: 'Staff', channels: [releaseNotesChannel('102')] },
      { id: '200', name: 'Daggerfall Online', channels: [releaseNotesChannel('202')] },
    ],
  });
  await assert.rejects(releaseNotesWebhook(two.call), /more than one place the bot sees, so none is chosen: Staff \(102\), Daggerfall Online \(202\)/);
  const refused = madeUpDiscord({ servers: [{ id: '200', name: 'Daggerfall Online', channels: [releaseNotesChannel('202')] }], refused: ['/channels/202/webhooks'] });
  await assert.rejects(releaseNotesWebhook(refused.call), /Give the bot's role View Channel and Manage Webhooks in #release-notes/);
});

test('the bot calls Discord with its token in the header alone, as the bot\'s own client, and a body as JSON', async () => {
  const requests = [];
  const send = async (url, init) => {
    requests.push({ url, ...init });
    return { status: 200, text: async () => '{"id":"1"}' };
  };
  const call = botCaller('the-bot-token', send);
  assert.deepEqual(await call('/users/@me/guilds?limit=200'), { status: 200, json: { id: '1' }, text: '{"id":"1"}' });
  await call('/channels/202/webhooks', 'POST', { name: RELEASE_NOTES_NAME });
  assert.equal(requests[0].url, 'https://discord.com/api/v10/users/@me/guilds?limit=200');
  assert.equal(requests[0].method, 'GET');
  assert.deepEqual(requests[0].headers, { authorization: 'Bot the-bot-token', 'user-agent': DISCORD_USER_AGENT });
  assert.equal(requests[0].body, undefined);
  assert.equal(requests[1].headers['content-type'], 'application/json');
  assert.equal(requests[1].body, JSON.stringify({ name: RELEASE_NOTES_NAME }));
  assert.ok(requests.every((request) => !request.url.includes('the-bot-token') && request.signal instanceof AbortSignal));
});

// ── DEPLOY.YML ──────────────────────────────────────────────────────

test('deploy.yml: the post runs once the box and, when the client moved, the site are live, never fails the deploy, and reads with a token that writes nothing (mutants: a post before the site; a failed post failing the run)', () => {
  assert.deepEqual(jobNeeds(DEPLOY, 'announce'), ['main', 'parts', 'box', 'deploy']);
  const job = DEPLOY.slice(DEPLOY.indexOf(`\n  ${POST_JOB}:\n`));
  assert.ok(job.length > 1, 'the job the last post is found by');
  assert.ok(!/\n {4}name:/.test(job), 'its name is its id, which lastPostedCommit looks for');
  assert.ok(job.includes('\n    continue-on-error: true\n'), 'a post that fails leaves the run green, so the desktop release follows');
  assert.ok(job.includes('    permissions:\n      contents: read\n      actions: read'), 'the runs');
  assert.ok(job.includes('      pull-requests: read'), 'the notes');
  assert.ok(!/: write\b/.test(job), 'nothing written');
  assert.match(job, /ref: \$\{\{ needs\.main\.outputs\.sha \}\}\n {10}fetch-depth: 0 /, 'the pinned commit, with the history to compare it with');
  assert.ok(job.includes('        env:\n          GH_TOKEN: ${{ github.token }}\n          DISCORD_BOT_TOKEN: ${{ secrets.DISCORD_BOT_TOKEN }}\n        run: node tools/releaseNotesPost.mjs\n'), 'the bot\'s token reaches the post\'s step alone');
  assert.equal(job.split('secrets.').length, 2, 'and no other secret');
  assert.ok(job.includes('        run: node tools/releaseNotesPost.mjs\n'));
  const posts = ({ box = passed, deploy = passed, client = 'true', cancelled = false } = {}) =>
    runsIf(jobIf(DEPLOY, 'announce'), { needs: { main: passed, parts: { result: 'success', outputs: { client } }, box, deploy }, cancelled });
  assert.equal(posts(), true, 'the box and the site are live');
  assert.equal(posts({ deploy: skipped, client: 'false' }), true, 'the server alone: no site to wait for');
  assert.equal(posts({ deploy: skipped, client: 'true' }), false, 'the client moved and no site was published');
  assert.equal(posts({ deploy: { result: 'failure' } }), false);
  assert.equal(posts({ box: { result: 'failure' } }), false);
  assert.equal(posts({ box: skipped, deploy: skipped, client: 'false' }), false, 'nothing deployed');
  assert.equal(posts({ cancelled: true }), false);
});
