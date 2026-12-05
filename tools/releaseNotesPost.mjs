#!/usr/bin/env node
// The Release Notes post: once a deploy of main passes, a webhook in #release-notes posts as "Release Notes". Its first
// line says which parts players now run new (the relay, the server, the client), then come the player notes of each
// pull request the deploy brought, as the launcher's news shows them (scripts/desktopRelease.mjs patchNotesOf). A post
// covers every merge since the last deploy run whose post passed, so a run that failed or stopped before its post
// leaves its merges to the next post, and a post that passed is never made again. The bot finds the channel by its name
// and makes the webhook there the first time, so nobody makes it by hand.
//   node tools/releaseNotesPost.mjs                    posts what HEAD brings (DISCORD_BOT_TOKEN; gh reads GitHub)
//   node tools/releaseNotesPost.mjs --print [<from>]   prints the messages instead; <from> stands in for the last post
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { isMain } from './lib/isMain.mjs';
import { knownCommit, partModules, partsMoved, pathsChangedSince } from '../infra/realm/deployParts.mjs';
import { EVERY_SERVICE_READS, SERVICES, commitFiles, patternTest, serviceFingerprint } from '../infra/realm/runningCode.mjs';
import { composeReleaseNotes, githubApi, pullRequestNotesSince } from '../scripts/desktopRelease.mjs';
import { DISCORD_USER_AGENT } from '../server-account/src/discord.js';
import { HERALD_CONTENT_MAX, heraldWebhook } from '../src/net/herald/heraldCard.js';

/** The name the webhook posts under, whatever the webhook itself is called in Discord. */
export const RELEASE_NOTES_NAME = 'Release Notes';

/** The channel the post goes to, by its name in Discord. */
export const RELEASE_NOTES_CHANNEL = 'release-notes';

/** The kinds of channel a webhook posts in: a text channel and an announcement channel. */
export const POSTABLE_CHANNEL_TYPES = Object.freeze([0, 5]);

/** A webhook that takes posts, as against one that follows another channel. */
export const INCOMING_WEBHOOK_TYPE = 1;

const DISCORD_API = 'https://discord.com/api/v10';

/** The workflow whose runs deploy main, and the job in it that posts. */
export const DEPLOY_WORKFLOW = 'deploy.yml';
export const POST_JOB = 'announce';

/** How many of the newest deploy runs are searched for the last post. */
export const RUNS_SEARCHED = 30;

/** The most messages one post sends. Past it, the notes are cut and the last message says so. */
export const MESSAGES_MAX = 10;

/** What the last message says when the notes were cut. */
export const NOTES_CUT_TEXT = '_More notes did not fit in this post._';

/**
 * The settings file each service's realm config is made from (infra/realm/realmConfigs.mjs). The box restarts a
 * service when its settings change, so a change to one of these updates that service.
 */
export const SERVICE_SETTINGS = Object.freeze({
  relay: Object.freeze(['server/wrangler.toml']),
  accounts: Object.freeze(['server-account/wrangler.toml']),
  gs: Object.freeze([]),
});

/** The parts a post can name, in the order its first line names them, with the box's services behind each. */
export const POST_PARTS = Object.freeze([
  Object.freeze({ key: 'relay', name: 'Relay', services: Object.freeze(['relay']) }),
  Object.freeze({ key: 'server', name: 'Server', services: Object.freeze(['accounts', 'gs']) }),
  Object.freeze({ key: 'client', name: 'Client', services: Object.freeze([]) }),
]);

/**
 * @typedef {{ files: Set<string>, dataTests: Array<(path: string) => boolean>, settings: readonly string[],
 *   unknown: boolean }} ServiceReach what one service runs at a commit, and whether its imports could not be followed
 */

/**
 * What each of the box's services runs at a commit (infra/realm/runningCode.mjs).
 * @param {{ files: Map<string, string>, read: (file: string) => string | null }} commit what the commit holds, and a
 *   file's text from the checkout (null when the checkout has no such file)
 * @returns {Record<string, ServiceReach>}
 */
export function serviceReach(commit) {
  /** @type {Record<string, ServiceReach>} */
  const reach = {};
  for (const [serviceName, service] of Object.entries(SERVICES)) {
    const { held, missing, dynamic } = serviceFingerprint(service, commit);
    reach[serviceName] = {
      files: new Set([...held, ...missing]),
      dataTests: service.data.map(patternTest),
      settings: SERVICE_SETTINGS[serviceName] ?? [],
      unknown: dynamic.length > 0,
    };
  }
  return reach;
}

/**
 * Whether a changed path updates one service: a file it runs or reads, a lock file, or its settings. A service whose
 * imports cannot be followed moves with any change, as the box restarts it.
 * @param {string} path @param {ServiceReach} reach
 */
export function pathUpdatesService(path, reach) {
  return (
    reach.unknown ||
    reach.files.has(path) ||
    reach.dataTests.some((matches) => matches(path)) ||
    reach.settings.includes(path) ||
    EVERY_SERVICE_READS.includes(path)
  );
}

/**
 * Which parts the changed paths update. The client is the deploy's own client part (infra/realm/deployParts.mjs). The
 * relay and the server are the box's services whose files changed.
 * @param {string[]} changedPaths
 * @param {{ clientPaths: string[], services: Record<string, ServiceReach> }} reach the changed paths that move the
 *   client, and what each service runs
 * @returns {{ relay: boolean, server: boolean, client: boolean }}
 */
export function partsUpdated(changedPaths, { clientPaths, services }) {
  const serviceMoved = (serviceName) => changedPaths.some((path) => pathUpdatesService(path, services[serviceName]));
  const partMoved = (key) => POST_PARTS.find((part) => part.key === key).services.some(serviceMoved);
  return { relay: partMoved('relay'), server: partMoved('server'), client: clientPaths.length > 0 };
}

/**
 * The post's first line: the parts updated, in POST_PARTS order. '' when none was.
 * @param {{ relay: boolean, server: boolean, client: boolean }} parts
 */
export function updatedLine(parts) {
  const names = POST_PARTS.filter((part) => parts[part.key]).map((part) => part.name);
  return names.length > 0 ? `**Updated:** ${names.join(', ')}` : '';
}

/**
 * The whole post: the updated line, then each pull request's notes, or the release's "no notes" text.
 * @param {{ relay: boolean, server: boolean, client: boolean }} parts @param {Array<{ text: string }>} notes
 */
export function composePost(parts, notes) {
  const notesText = composeReleaseNotes(notes).trim();
  const firstLine = updatedLine(parts);
  return firstLine ? `${firstLine}\n\n${notesText}` : notesText;
}

/** Whether a block is headings alone, which reads with the block after it. @param {string} block */
const onlyHeadings = (block) => block.split('\n').every((line) => /^ {0,3}#{1,6}(?:[ \t]|$)/.test(line));

/**
 * A long text cut into pieces of at most `maxLength` characters. It cuts between paragraphs where it can, then between
 * lines, then inside a line. A heading stays with the paragraph after it.
 * @param {string} text @param {number} [maxLength]
 * @returns {string[]}
 */
export function splitPost(text, maxLength = HERALD_CONTENT_MAX) {
  const blocks = [];
  for (const block of text.replace(/\r\n?/g, '\n').trim().split(/\n{2,}/)) {
    const previous = blocks.length - 1;
    if (previous >= 0 && onlyHeadings(blocks[previous])) blocks[previous] = `${blocks[previous]}\n\n${block}`;
    else blocks.push(block);
  }
  const pieces = [];
  let current = '';
  const add = (part, joiner) => {
    if (current && current.length + joiner.length + part.length <= maxLength) {
      current += joiner + part;
      return;
    }
    if (current) pieces.push(current);
    current = part;
  };
  for (const block of blocks) {
    if (block.length <= maxLength) {
      add(block, '\n\n');
      continue;
    }
    // a block longer than a message starts one, so its heading never ends the message before
    if (current) pieces.push(current);
    current = '';
    let joiner = '\n\n';
    for (const line of block.split('\n')) {
      for (let start = 0; start < Math.max(line.length, 1); start += maxLength) add(line.slice(start, start + maxLength), joiner);
      joiner = '\n';
    }
  }
  if (current) pieces.push(current);
  return pieces;
}

/**
 * The messages one post sends: at most MESSAGES_MAX, the last one saying so when the notes were cut.
 * @param {string} text @param {number} [maxLength]
 */
export function postMessages(text, maxLength = HERALD_CONTENT_MAX) {
  const pieces = splitPost(text, maxLength);
  if (pieces.length <= MESSAGES_MAX) return pieces;
  const kept = pieces.slice(0, MESSAGES_MAX);
  const last = kept[MESSAGES_MAX - 1];
  const room = maxLength - NOTES_CUT_TEXT.length - 2;
  kept[MESSAGES_MAX - 1] = `${last.length > room ? last.slice(0, room) : last}\n\n${NOTES_CUT_TEXT}`;
  return kept;
}

/**
 * The commit the last post covered up to: the newest deploy run of main, other than this one, whose post job passed.
 * With none among the newest RUNS_SEARCHED, the newest run that passed, as the deploy's own parts are measured.
 * @param {{ api: (path: string) => any, repository: string, runId?: string }} where
 * @returns {{ commit: string | null, said: string }}
 */
export function lastPostedCommit({ api, repository, runId = '' }) {
  const listing = api(`repos/${repository}/actions/workflows/${DEPLOY_WORKFLOW}/runs?branch=main&per_page=${RUNS_SEARCHED}`);
  const runs = (listing?.workflow_runs ?? []).filter((run) => String(run.id) !== String(runId) && run.status === 'completed');
  for (const run of runs) {
    const jobs = api(`repos/${repository}/actions/runs/${run.id}/jobs?per_page=100`)?.jobs ?? [];
    if (jobs.some((job) => job.name === POST_JOB && job.conclusion === 'success')) {
      return { commit: run.head_sha, said: `run ${run.id} posted last, at ${run.head_sha}` };
    }
  }
  const passed = runs.find((run) => run.conclusion === 'success');
  if (passed) return { commit: passed.head_sha, said: `no run of the newest ${RUNS_SEARCHED} posted: the newest run that passed, ${passed.id}, at ${passed.head_sha}` };
  return { commit: null, said: `none of the newest ${RUNS_SEARCHED} deploy runs passed` };
}

/** How long one request to Discord may take, and the longest wait it may ask for before a message is asked again. */
export const REQUEST_TIMEOUT_MILLISECONDS = 30_000;
export const RETRY_WAIT_MAX_MILLISECONDS = 60_000;

/** Waits `milliseconds`. @param {number} milliseconds */
const pause = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds));

/**
 * Sends each message through the webhook, in order. Discord's "too many requests" is waited out and asked again, up
 * to `triesMax` times a message. Any other refusal or a request past its time throws, and the messages after it are
 * not sent.
 * @param {string} webhook a Discord webhook's URL (heraldWebhook)
 * @param {string[]} messages
 * @param {{ send?: typeof fetch, wait?: (milliseconds: number) => Promise<void>, triesMax?: number }} [options]
 */
export async function sendMessages(webhook, messages, { send = fetch, wait = pause, triesMax = 5 } = {}) {
  for (const [index, content] of messages.entries()) {
    for (let attempt = 1; ; attempt++) {
      const response = await send(`${webhook}?wait=true`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ username: RELEASE_NOTES_NAME, content, allowed_mentions: { parse: [] } }),
        signal: AbortSignal.timeout(REQUEST_TIMEOUT_MILLISECONDS),
      });
      if (response.ok) break;
      if (response.status === 429 && attempt < triesMax) {
        const answer = await response.json().catch(() => ({}));
        const askedMilliseconds = Math.ceil((Number(answer?.retry_after) || 1) * 1000);
        await wait(Math.min(askedMilliseconds, RETRY_WAIT_MAX_MILLISECONDS));
        continue;
      }
      const said = await response.text().catch(() => '');
      throw new Error(`Discord refused message ${index + 1} of ${messages.length} (HTTP ${response.status}): ${said.slice(0, 300)}`);
    }
  }
}

/**
 * @typedef {(path: string, method?: string, body?: unknown) => Promise<{ status: number, json: any, text: string }>}
 *   BotCall one call to Discord's API as the bot
 */

/**
 * Calls Discord's API as the bot. The token goes in the header alone, never in a path or a log line.
 * @param {string} botToken @param {typeof fetch} [send]
 * @returns {BotCall}
 */
export function botCaller(botToken, send = fetch) {
  return async (path, method = 'GET', body = undefined) => {
    const headers = { authorization: `Bot ${botToken}`, 'user-agent': DISCORD_USER_AGENT };
    const response = await send(`${DISCORD_API}${path}`, {
      method,
      headers: body === undefined ? headers : { ...headers, 'content-type': 'application/json' },
      ...(body === undefined ? {} : { body: JSON.stringify(body) }),
      signal: AbortSignal.timeout(REQUEST_TIMEOUT_MILLISECONDS),
    });
    const text = await response.text();
    let json = null;
    try {
      json = text ? JSON.parse(text) : null;
    } catch {
      json = null;
    }
    return { status: response.status, json, text };
  };
}

/**
 * The webhook the post goes through: the "Release Notes" webhook of the one #release-notes channel in the bot's
 * servers, made there when the channel has none. The bot needs View Channel and Manage Webhooks in that channel.
 * @param {BotCall} call
 * @returns {Promise<{ webhook: string, webhookToken: string, where: string, made: boolean }>}
 */
export async function releaseNotesWebhook(call) {
  const answer = async (what, path, method = 'GET', body = undefined) => {
    const reply = await call(path, method, body);
    if (reply.status === 403) {
      throw new Error(`${what}: Discord refused it (403). Give the bot's role View Channel and Manage Webhooks in #${RELEASE_NOTES_CHANNEL}`);
    }
    if (reply.status < 200 || reply.status >= 300) throw new Error(`${what}: Discord said ${reply.status}: ${reply.text.slice(0, 300)}`);
    return reply.json;
  };
  const found = [];
  for (const server of (await answer("reading the bot's servers", '/users/@me/guilds?limit=200')) ?? []) {
    for (const channel of (await answer(`reading the channels of ${server.name}`, `/guilds/${server.id}/channels`)) ?? []) {
      if (channel.name === RELEASE_NOTES_CHANNEL && POSTABLE_CHANNEL_TYPES.includes(channel.type)) found.push({ channel, server });
    }
  }
  if (found.length === 0) throw new Error(`the bot is in no server with a text channel named #${RELEASE_NOTES_CHANNEL}`);
  if (found.length > 1) {
    const places = found.map(({ channel, server }) => `${server.name} (${channel.id})`).join(', ');
    throw new Error(`#${RELEASE_NOTES_CHANNEL} is in more than one place the bot sees, so none is chosen: ${places}`);
  }
  const [{ channel, server }] = found;
  const where = `#${RELEASE_NOTES_CHANNEL} in ${server.name}`;
  const webhooks = (await answer(`reading the webhooks of ${where}`, `/channels/${channel.id}/webhooks`)) ?? [];
  let hook = webhooks.find((candidate) => candidate.type === INCOMING_WEBHOOK_TYPE && candidate.name === RELEASE_NOTES_NAME && candidate.token);
  const made = !hook;
  if (made) hook = await answer(`making the ${RELEASE_NOTES_NAME} webhook in ${where}`, `/channels/${channel.id}/webhooks`, 'POST', { name: RELEASE_NOTES_NAME });
  const webhook = heraldWebhook(`https://discord.com/api/webhooks/${hook?.id}/${hook?.token}`);
  if (!webhook) throw new Error(`Discord named no webhook the post can use in ${where}`);
  return { webhook, webhookToken: hook.token, where, made };
}

/** A file's text from the checkout in the working folder, or null. @param {string} file */
const readCheckout = (file) => (existsSync(file) ? readFileSync(file, 'utf8') : null);

/** The repository the pull requests and runs are read from: the workflow's own, or the checkout's on GitHub. */
function repositoryName() {
  if (process.env.GITHUB_REPOSITORY) return process.env.GITHUB_REPOSITORY;
  return execFileSync('gh', ['repo', 'view', '--json', 'nameWithOwner', '--jq', '.nameWithOwner'], { encoding: 'utf8' }).trim();
}

/** @param {string[]} argv */
async function main(argv) {
  const printOnly = argv[0] === '--print';
  const botToken = process.env.DISCORD_BOT_TOKEN ?? '';
  if (!printOnly && !botToken) {
    console.log('DISCORD_BOT_TOKEN is not set: nothing posted');
    return 0;
  }
  const repository = repositoryName();
  const last =
    printOnly && argv[1] !== undefined
      ? { commit: argv[1], said: `from ${argv[1]}, as given` }
      : lastPostedCommit({ api: githubApi, repository, runId: process.env.GITHUB_RUN_ID });
  console.log(last.said);
  const from = knownCommit(last.commit ?? '');
  if (from === null) {
    console.log(`::warning::no commit this clone holds to measure from (${last.commit ?? 'none'}): nothing posted`);
    return 0;
  }
  const changedPaths = pathsChangedSince(from);
  const commit = { files: commitFiles(), read: readCheckout };
  const parts = partsUpdated(changedPaths, {
    clientPaths: partsMoved(changedPaths, partModules(commit)).client,
    services: serviceReach(commit),
  });
  console.log(`since ${from}, ${changedPaths.length} files changed: ${updatedLine(parts) || 'no part players run'}`);
  if (!updatedLine(parts)) {
    console.log('nothing players run is new: nothing posted');
    return 0;
  }
  const messages = postMessages(composePost(parts, pullRequestNotesSince(from, { repo: repository })));
  if (printOnly) {
    console.log(messages.join('\n\n----- the next message -----\n\n'));
    return 0;
  }
  const { webhook, webhookToken, where, made } = await releaseNotesWebhook(botCaller(botToken));
  // the webhook's token posts in the channel as the token does: never in the run's log
  if (process.env.GITHUB_ACTIONS === 'true') console.log(`::add-mask::${webhookToken}`);
  console.log(made ? `made the ${RELEASE_NOTES_NAME} webhook in ${where}` : `the ${RELEASE_NOTES_NAME} webhook in ${where}`);
  await sendMessages(webhook, messages);
  console.log(`posted ${messages.length} message${messages.length === 1 ? '' : 's'} as ${RELEASE_NOTES_NAME} in ${where}`);
  return 0;
}

if (isMain(import.meta.url)) {
  main(process.argv.slice(2)).then(
    (code) => process.exit(code),
    (error) => {
      console.error(`::error::the release notes were not posted: ${error?.message ?? error}`);
      process.exit(1);
    },
  );
}
