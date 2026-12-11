// @ts-check
// The patch notes file a page carries for players: the newest updates' notes, read from the pull requests that made
// them, one entry per update. It is written into each page built for players and never committed: the box's page
// (infra/realm/realm-page.sh) and the desktop release's game (release-desktop.yml). The game reads it beside its own
// page (src/systems/patchNotesReader.js). Each note's markdown is cut into blocks of plain text here, so the game only draws.
// One request lists the recent pull requests with their descriptions, so it needs no token: the repository is public.
//   node scripts/patchNotesFeed.mjs <out-file> [--keep <file>]
// With no answer from GitHub it writes <file> again (the page served now) when there is one, else a file with no notes.
import { copyFileSync, existsSync, mkdirSync, renameSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { execFileSync } from 'node:child_process';
import { NOTES_MAX, notedPullRequest, patchNoteSections, pullRequestOfSubject } from './desktopRelease.mjs';
import { updateNumber } from './updateNumber.mjs';
import {
  LIST_DEPTH_MAX,
  PATCH_NOTES_FORMAT,
  PATCH_NOTES_MAX_BYTES,
  isUpdateNumber,
} from '../src/systems/patchNotesFormat.js';
import { isMain } from '../tools/lib/isMain.mjs';

/** @typedef {import('../src/systems/patchNotesFormat.js').TextRun} TextRun */
/** @typedef {import('../src/systems/patchNotesFormat.js').NoteBlock} NoteBlock */
/** @typedef {import('../src/systems/patchNotesFormat.js').NoteList} NoteList */
/** @typedef {import('../src/systems/patchNotesFormat.js').ListItem} ListItem */
/** @typedef {import('../src/systems/patchNotesFormat.js').PatchNotesUpdate} PatchNotesUpdate */
/** @typedef {{ format: number, updates: PatchNotesUpdate[] }} PatchNotesFile */

/** The repository whose pull requests hold the notes, when the workflow does not name its own. */
export const SOURCE_REPOSITORY = 'JaeTheBoo/daggerfall-online';

/** The most updates the file keeps, newest first: enough for a player who stayed away a while. */
export const FEED_UPDATES_MAX = 20;

/** The most first-parent commits searched for them. */
export const FEED_COMMITS_MAX = 80;

/** The newest pull requests one request lists, the most GitHub's API gives at once. Newest by when they were opened:
 *  merged ones are edited later, and newest by edit leaves recent merges out. */
export const PULLS_LISTED = 100;

/** The most pull requests asked for one at a time, when the list did not hold them. */
export const SINGLE_ASKS_MAX = 10;

/** How long one request to GitHub may take. */
export const ASK_TIMEOUT_MS = 15000;

const git = (/** @type {string[]} */ args) =>
  execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();

/** A file that holds no notes. @returns {PatchNotesFile} */
export const emptyFeed = () => ({ format: PATCH_NOTES_FORMAT, updates: [] });

/**
 * A line of markdown as plain text in pieces, strong where it was bold. Links and pictures keep their words, code keeps
 * its text, and the other marks go.
 * @param {string} line
 * @returns {TextRun[]}
 */
export function inlineRuns(line) {
  const plain = line
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/`([^`]*)`/g, '$1')
    .replace(/<[^>]*>/g, '')
    .replace(/__(\S(?:.*?\S)?)__/g, '**$1**');
  const parts = plain.split('**');
  // an unpaired ** is text, not the start of bold
  if (parts.length % 2 === 0) parts.splice(-2, 2, `${parts.at(-2)}**${parts.at(-1)}`);
  /** @type {TextRun[]} */
  const runs = [];
  parts.forEach((part, index) => {
    const text = part
      .replace(/(^|[^\w*])\*(\S(?:[^*]*\S)?)\*(?=$|[^\w*])/g, '$1$2')
      .replace(/\\([\\`*_{}[\]()#+\-.!])/g, '$1');
    if (text) runs.push(index % 2 === 1 ? { text, strong: true } : { text });
  });
  return runs;
}

const HEADING_LINE_RE = /^ {0,3}#{1,6}\s+(.*?)(?:\s+#+)?\s*$/;
const LIST_LINE_RE = /^(\s*)(?:[-*+]|(\d+)[.)])\s+(.*)$/;
const FENCE_LINE_RE = /^ {0,3}(?:`{3,}|~{3,})/;

/**
 * A note's markdown as blocks: headings, paragraphs, and lists nested by their indent. A line indented under an item
 * goes on with that item. A code fence's lines are paragraphs of their own text.
 * @param {string} body
 * @returns {NoteBlock[]}
 */
export function noteBlocks(body) {
  /** @type {NoteBlock[]} */
  const blocks = [];
  /** @type {string[] | null} */
  let paragraph = null;
  /** @type {Array<{ indent: number, list: NoteList }>} the open lists, outermost first */
  let openLists = [];
  /** @type {Map<ListItem, string>} each item's markdown, so a line that goes on with it is read again with it */
  const itemSource = new Map();
  let inFence = false;
  const endParagraph = () => {
    if (paragraph) {
      const runs = inlineRuns(paragraph.join(' '));
      if (runs.length > 0) blocks.push({ kind: 'paragraph', runs });
    }
    paragraph = null;
  };
  const endBlock = () => {
    endParagraph();
    openLists = [];
  };
  for (const raw of body.replace(/\r\n?/g, '\n').split('\n')) {
    const line = raw.replace(/\t/g, '  ');
    if (FENCE_LINE_RE.test(line)) {
      endBlock();
      inFence = !inFence;
      continue;
    }
    if (inFence) {
      if (line.trim()) blocks.push({ kind: 'paragraph', runs: [{ text: line.trim() }] });
      continue;
    }
    if (!line.trim()) {
      endBlock();
      continue;
    }
    const heading = HEADING_LINE_RE.exec(line);
    if (heading) {
      endBlock();
      const runs = inlineRuns(heading[1]);
      if (runs.length > 0) blocks.push({ kind: 'heading', runs });
      continue;
    }
    const listLine = LIST_LINE_RE.exec(line);
    if (listLine) {
      endParagraph();
      const indent = listLine[1].length;
      while (openLists.length > 0 && openLists[openLists.length - 1].indent > indent) openLists.pop();
      const innermost = openLists[openLists.length - 1];
      if (!innermost || (indent > innermost.indent && openLists.length < LIST_DEPTH_MAX)) {
        const ordered = listLine[2] !== undefined;
        /** @type {NoteList} */
        const list = innermost ? { ordered, items: [] } : /** @type {any} */ ({ kind: 'list', ordered, items: [] });
        if (innermost) innermost.list.items[innermost.list.items.length - 1].list = list;
        else blocks.push(/** @type {NoteBlock} */ (list));
        openLists.push({ indent, list });
      }
      /** @type {ListItem} */
      const item = { runs: inlineRuns(listLine[3]), list: null };
      itemSource.set(item, listLine[3]);
      openLists[openLists.length - 1].list.items.push(item);
      continue;
    }
    if (openLists.length > 0 && /^\s/.test(line)) {
      const deepest = openLists[openLists.length - 1].list;
      const item = deepest.items[deepest.items.length - 1];
      const source = `${itemSource.get(item)} ${line.trim()}`;
      itemSource.set(item, source);
      item.runs = inlineRuns(source);
      continue;
    }
    openLists = [];
    paragraph ??= [];
    paragraph.push(line.trim());
  }
  endBlock();
  return blocks;
}

/**
 * A note's blocks without a first heading that only says its title again, as a note's first part often does.
 * @param {string} title
 * @param {NoteBlock[]} blocks
 * @returns {NoteBlock[]}
 */
export function withoutTitleAgain(title, blocks) {
  const first = blocks[0];
  if (first?.kind !== 'heading') return blocks;
  const words = first.runs.map((run) => run.text).join('').trim().toLowerCase();
  return words === title.trim().toLowerCase() ? blocks.slice(1) : blocks;
}

/**
 * A reader of GitHub's API: the JSON a path answers, or null for a 404. A token is sent when one is given.
 * @param {{ fetchFile?: typeof fetch, token?: string }} [how]
 * @returns {(path: string) => Promise<any>}
 */
export function gitHubReader({ fetchFile = globalThis.fetch, token = process.env.GH_TOKEN || process.env.GITHUB_TOKEN } = {}) {
  return async (path) => {
    /** @type {Record<string, string>} */
    const headers = { Accept: 'application/vnd.github+json', 'User-Agent': 'daggerfall-online-patch-notes' };
    if (token) headers.Authorization = `Bearer ${token}`;
    const answer = await fetchFile(`https://api.github.com/${path}`, { headers, signal: AbortSignal.timeout(ASK_TIMEOUT_MS) });
    if (answer.status === 404) return null;
    if (!answer.ok) throw new Error(`GitHub answered ${answer.status} for ${path}`);
    return answer.json();
  };
}

/**
 * The newest first-parent commits at HEAD, newest first: each one's id, day (UTC) and subject.
 * @param {(args: string[]) => string} run
 * @param {number} count
 * @returns {Array<{ commit: string, day: string, subject: string }>}
 */
export function firstParentCommits(run, count) {
  const listed = run(['log', '--first-parent', `-n${count}`, '--format=%H%x09%cI%x09%s', 'HEAD']);
  return listed
    .split('\n')
    .filter(Boolean)
    .map((line) => {
      const [commit, when, ...subject] = line.split('\t');
      return { commit, day: new Date(when).toISOString().slice(0, 10), subject: subject.join('\t') };
    });
}

/**
 * The patch notes file at HEAD: for each of the newest first-parent commits that merged a pull request, its update
 * number (HEAD's, less one for each commit back) and the pull request's notes, when it has any and is a maintainer's
 * (notedPullRequest). It keeps at most FEED_UPDATES_MAX updates and PATCH_NOTES_MAX_BYTES of file.
 * @param {{ run?: (args: string[]) => string, ask?: (path: string) => Promise<any>, head?: string | null,
 *   repo?: string, log?: (line: string) => void }} [from]
 * @returns {Promise<PatchNotesFile>}
 */
export async function patchNotesFeed({
  run = git,
  ask = gitHubReader(),
  head = updateNumber(),
  repo = process.env.GITHUB_REPOSITORY || SOURCE_REPOSITORY,
  log = console.error,
} = {}) {
  if (!isUpdateNumber(head)) {
    log('patch notes: this checkout has no update number, so no notes are numbered');
    return emptyFeed();
  }
  const line = head.split('.').slice(0, 2).join('.');
  const headPatch = Number(head.split('.')[2]);
  const merges = firstParentCommits(run, Math.min(FEED_COMMITS_MAX, headPatch))
    .map((commit, back) => ({ ...commit, update: `${line}.${headPatch - back}`, pr: pullRequestOfSubject(commit.subject) }))
    .filter((commit) => commit.pr !== null);
  if (merges.length === 0) return emptyFeed();
  const listed = await ask(`repos/${repo}/pulls?state=closed&sort=created&direction=desc&per_page=${PULLS_LISTED}`);
  const byNumber = new Map((Array.isArray(listed) ? listed : []).map((pull) => [pull.number, pull]));
  /** @type {PatchNotesUpdate[]} */
  const updates = [];
  let singleAsks = 0;
  for (const merge of merges) {
    if (updates.length >= FEED_UPDATES_MAX) break;
    const pr = /** @type {number} */ (merge.pr);
    let pull = byNumber.get(pr);
    if (!pull && singleAsks < SINGLE_ASKS_MAX) {
      singleAsks++;
      pull = await ask(`repos/${repo}/pulls/${pr}`);
    }
    if (!pull) {
      log(`patch notes: #${pr} is past this build's requests, so its notes are left out`);
      continue;
    }
    if (!notedPullRequest(pr, pull, { repo, log })) continue;
    const notes = patchNoteSections(String(pull.body ?? '').slice(0, NOTES_MAX))
      .map((section) => ({ title: section.title, blocks: withoutTitleAgain(section.title, noteBlocks(section.body)) }))
      .filter((note) => note.blocks.length > 0);
    if (notes.length === 0) continue;
    const entry = { update: merge.update, date: merge.day, notes };
    const size = Buffer.byteLength(JSON.stringify({ format: PATCH_NOTES_FORMAT, updates: [...updates, entry] }));
    if (size > PATCH_NOTES_MAX_BYTES) break;
    updates.push(entry);
  }
  return { format: PATCH_NOTES_FORMAT, updates };
}

/** @param {string} file @param {string} text */
function writeWhole(file, text) {
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(`${file}.tmp`, text);
  renameSync(`${file}.tmp`, file);
}

/**
 * Writes the patch notes file to `out`. With no answer from GitHub it writes `keep` again when there is one, else a file
 * with no notes. Says which it did.
 * @param {string} out
 * @param {{ keep?: string | null, build?: () => Promise<PatchNotesFile>, log?: (line: string) => void }} [how]
 * @returns {Promise<'written' | 'kept' | 'empty'>}
 */
export async function writePatchNotesFile(out, { keep = null, build = () => patchNotesFeed(), log = console.error } = {}) {
  let feed = null;
  try {
    feed = await build();
  } catch (error) {
    log(`patch notes: GitHub did not answer (${error instanceof Error ? error.message : error})`);
  }
  if (feed) {
    writeWhole(out, `${JSON.stringify(feed)}\n`);
    log(`patch notes: ${feed.updates.length} updates written to ${out}`);
    return 'written';
  }
  if (keep && existsSync(keep)) {
    mkdirSync(dirname(out), { recursive: true });
    copyFileSync(keep, out);
    log(`patch notes: the served page's notes kept (${keep})`);
    return 'kept';
  }
  writeWhole(out, `${JSON.stringify(emptyFeed())}\n`);
  log('patch notes: none this build');
  return 'empty';
}

if (isMain(import.meta.url)) {
  const [out, keepFlag, keepFile] = process.argv.slice(2);
  if (!out || (keepFlag !== undefined && (keepFlag !== '--keep' || !keepFile))) {
    console.error('usage: node scripts/patchNotesFeed.mjs <out-file> [--keep <file>]');
    process.exit(2);
  }
  await writePatchNotesFile(out, { keep: keepFile ?? null });
}
