// @ts-check
// The patch notes file a built page carries (scripts/patchNotesFeed.mjs): a note's markdown cut into plain-text
// blocks, each update numbered by its first-parent commit, the pull requests read in one list with a few asked singly,
// the limits held, the file kept or emptied when GitHub does not answer, and the game's reader taking what it writes.
// The two writers, the box's page build and the desktop release, are pinned by their source.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  FEED_UPDATES_MAX,
  SINGLE_ASKS_MAX,
  emptyFeed,
  inlineRuns,
  noteBlocks,
  patchNotesFeed,
  withoutTitleAgain,
  writePatchNotesFile,
} from '../../scripts/patchNotesFeed.mjs';
import { NOTES_MAX } from '../../scripts/desktopRelease.mjs';
import { LIST_DEPTH_MAX, PATCH_NOTES_FORMAT, readPatchNotes } from '../../src/systems/patchNotesFormat.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const readRepo = (/** @type {string} */ repoPath) => readFileSync(join(ROOT, repoPath), 'utf8');

test('PATCHNOTES-1: a line keeps its words and its bold, and loses the other marks', () => {
  assert.deepEqual(inlineRuns('The **Shield** spell'), [{ text: 'The ' }, { text: 'Shield', strong: true }, { text: ' spell' }]);
  assert.deepEqual(inlineRuns('See [the map](https://x.example) and `code`'), [{ text: 'See the map and code' }]);
  assert.deepEqual(inlineRuns('A __strong__ word'), [{ text: 'A ' }, { text: 'strong', strong: true }, { text: ' word' }]);
  assert.deepEqual(inlineRuns('An *aside* here'), [{ text: 'An aside here' }]);
  assert.deepEqual(inlineRuns('Five ** apart'), [{ text: 'Five ** apart' }], 'an unpaired ** is text');
  assert.deepEqual(inlineRuns('2 \\* 3 <br> ok'), [{ text: '2 * 3  ok' }]);
  assert.deepEqual(inlineRuns('![a picture](x.png)'), [{ text: 'a picture' }]);
});

test('PATCHNOTES-2: a note is headings, paragraphs and lists nested by their indent', () => {
  const blocks = noteBlocks([
    '### Fixes',
    'One line',
    'and the next.',
    '',
    '- First',
    '  - Under it',
    '    goes on here',
    '- Second',
    '',
    '1. Step one',
    '2. Step two',
    '',
    '```',
    '# not a heading',
    '```',
  ].join('\n'));
  assert.deepEqual(blocks, [
    { kind: 'heading', runs: [{ text: 'Fixes' }] },
    { kind: 'paragraph', runs: [{ text: 'One line and the next.' }] },
    {
      kind: 'list',
      ordered: false,
      items: [
        { runs: [{ text: 'First' }], list: { ordered: false, items: [{ runs: [{ text: 'Under it goes on here' }], list: null }] } },
        { runs: [{ text: 'Second' }], list: null },
      ],
    },
    { kind: 'list', ordered: true, items: [{ runs: [{ text: 'Step one' }], list: null }, { runs: [{ text: 'Step two' }], list: null }] },
    { kind: 'paragraph', runs: [{ text: '# not a heading' }] },
  ]);
  const deep = noteBlocks(Array.from({ length: LIST_DEPTH_MAX + 2 }, (_, depth) => `${'  '.repeat(depth)}- level ${depth + 1}`).join('\n'));
  let depth = 0;
  for (let list = /** @type {any} */ (deep[0]); list; list = list.items.at(-1).list) depth++;
  assert.equal(depth, LIST_DEPTH_MAX, 'an item past the deepest list joins it');
  assert.equal(JSON.stringify(deep).match(/level \d/g)?.length, LIST_DEPTH_MAX + 2, 'and no item is lost');
});

test('PATCHNOTES-3: a note\'s first heading goes only when it says the title again', () => {
  const blocks = noteBlocks('### Shield spell\n\n- A line');
  assert.equal(withoutTitleAgain('Shield Spell', blocks).length, 1);
  assert.equal(withoutTitleAgain('Shields', blocks).length, 2);
  assert.equal(withoutTitleAgain('', noteBlocks('- A line')).length, 1);
});

/**
 * A pull request as GitHub lists it.
 * @param {number} number @param {string} body @param {Record<string, unknown>} [more]
 */
const pull = (number, body, more = {}) => ({ number, body, merged_at: '2026-12-10T00:00:00Z', author_association: 'OWNER', ...more });

/**
 * A fake git log over first-parent subjects, newest first.
 * @param {string[]} subjects
 */
function fakeLog(subjects) {
  /** @type {string[][]} */
  const asked = [];
  const run = (/** @type {string[]} */ args) => {
    asked.push(args);
    const count = Number(/^-n(\d+)$/.exec(args.find((arg) => arg.startsWith('-n')) ?? '')?.[1]);
    return subjects
      .slice(0, count)
      .map((subject, index) => `${String(index).padStart(40, '0')}\t2026-12-1${index % 10}T01:30:00+02:00\t${subject}`)
      .join('\n');
  };
  return { run, asked };
}

/**
 * A fake GitHub: the list answers `listed`, a single ask answers from `single`.
 * @param {any[]} listed @param {Record<number, any>} [single]
 */
function fakeGitHub(listed, single = {}) {
  /** @type {string[]} */
  const paths = [];
  const ask = async (/** @type {string} */ path) => {
    paths.push(path);
    if (path.includes('/pulls?')) return listed;
    const number = Number(path.split('/').at(-1));
    return single[number] ?? null;
  };
  return { ask, paths };
}

const notes = (/** @type {string} */ title) => `## What changed\n\nCode.\n\n## Patch notes: ${title}\n\n- ${title} is better.\n`;

test('PATCHNOTES-4: each update is numbered by its first-parent commit and carries its pull request\'s notes', async () => {
  const { run, asked } = fakeLog([
    'Merge pull request #12 from a/b',
    'A commit pushed straight to main',
    'Merge pull request #11 from a/c',
    'Merge pull request #10 from a/d',
    'Merge pull request #9 from a/e',
    'Squashed fix (#8)',
  ]);
  const { ask, paths } = fakeGitHub(
    [pull(12, notes('Shields')), pull(11, notes('Not merged'), { merged_at: null }), pull(10, notes('Outside'), { author_association: 'CONTRIBUTOR' }), pull(9, 'No notes here.')],
    { 8: pull(8, notes('Asked alone')) },
  );
  const lines = /** @type {string[]} */ ([]);
  const feed = await patchNotesFeed({ run, ask, head: '0.2.40', repo: 'owner/repo', log: (line) => lines.push(line) });
  assert.equal(feed.format, PATCH_NOTES_FORMAT);
  assert.deepEqual(feed.updates.map((entry) => [entry.update, entry.notes[0].title]), [['0.2.40', 'Shields'], ['0.2.35', 'Asked alone']]);
  assert.equal(feed.updates[0].date, '2026-12-09', 'the merge\'s day in UTC, the day before its own clock\'s');
  assert.deepEqual(feed.updates[0].notes[0].blocks, [{ kind: 'list', ordered: false, items: [{ runs: [{ text: 'Shields is better.' }], list: null }] }]);
  assert.deepEqual(paths, ['repos/owner/repo/pulls?state=closed&sort=created&direction=desc&per_page=100', 'repos/owner/repo/pulls/8']);
  assert.ok(lines.some((line) => line.includes('#11 is no merged pull request')));
  assert.ok(lines.some((line) => line.includes('#10 was opened by')));
  assert.ok(asked[0].includes('--first-parent'));
  assert.deepEqual(readPatchNotes(JSON.parse(JSON.stringify(feed))), feed.updates, 'the game reads what the feed writes');
});

test('PATCHNOTES-5: the feed counts no further back than update 1, asks few pull requests alone, and keeps its limits', async () => {
  const subjects = Array.from({ length: 60 }, (_, index) => `Merge pull request #${100 - index} from a/b`);
  const listed = subjects.map((_, index) => pull(100 - index, notes(`Note ${index}`)));
  const short = await patchNotesFeed({ run: fakeLog(subjects).run, ask: fakeGitHub(listed).ask, head: '1.0.3', log: () => {} });
  assert.deepEqual(short.updates.map((entry) => entry.update), ['1.0.3', '1.0.2', '1.0.1']);
  const { ask, paths } = fakeGitHub([], Object.fromEntries(subjects.map((_, index) => [100 - index, pull(100 - index, notes(`Note ${index}`))])));
  const fewAsked = await patchNotesFeed({ run: fakeLog(subjects).run, ask, head: '1.0.60', log: () => {} });
  assert.equal(paths.length, 1 + SINGLE_ASKS_MAX);
  assert.equal(fewAsked.updates.length, SINGLE_ASKS_MAX);
  const full = await patchNotesFeed({ run: fakeLog(subjects).run, ask: fakeGitHub(listed).ask, head: '1.0.60', log: () => {} });
  assert.equal(full.updates.length, FEED_UPDATES_MAX);
  const huge = subjects.map((_, index) => pull(100 - index, `## Patch notes: Big\n\n${'word '.repeat(40000)}`));
  const capped = await patchNotesFeed({ run: fakeLog(subjects).run, ask: fakeGitHub(huge).ask, head: '1.0.60', log: () => {} });
  assert.ok(capped.updates.length > 0 && capped.updates.length < FEED_UPDATES_MAX);
  assert.ok(Buffer.byteLength(JSON.stringify(capped)) <= 512 * 1024);
  assert.ok(capped.updates.every((entry) => JSON.stringify(entry.notes).length < NOTES_MAX + 1024), 'each note is cut at the release\'s cap');
  const unnumbered = await patchNotesFeed({ run: fakeLog(subjects).run, ask: fakeGitHub(listed).ask, head: null, log: () => {} });
  assert.deepEqual(unnumbered, emptyFeed());
});

test('PATCHNOTES-6: with no answer from GitHub the page served now keeps its notes, else the file holds none', async () => {
  const folder = mkdtempSync(join(tmpdir(), 'patch-notes-'));
  const out = join(folder, 'play', 'patch-notes.json');
  const served = join(folder, 'served.json');
  const quiet = { log: () => {} };
  assert.equal(await writePatchNotesFile(out, { ...quiet, build: async () => ({ format: PATCH_NOTES_FORMAT, updates: [] }) }), 'written');
  writeFileSync(served, '{"format":1,"updates":["served"]}\n');
  const noAnswer = async () => {
    throw new Error('GitHub answered 503');
  };
  assert.equal(await writePatchNotesFile(out, { ...quiet, keep: served, build: noAnswer }), 'kept');
  assert.equal(readFileSync(out, 'utf8'), '{"format":1,"updates":["served"]}\n');
  assert.equal(await writePatchNotesFile(out, { ...quiet, keep: join(folder, 'none.json'), build: noAnswer }), 'empty');
  assert.deepEqual(JSON.parse(readFileSync(out, 'utf8')), emptyFeed());
});

test('PATCHNOTES-7: the box writes the notes into each page it builds, and keeps the served notes when GitHub does not answer', () => {
  const page = readRepo('infra/realm/realm-page.sh');
  assert.match(page, /sudo -u dfo -H env APP="\$APP" BUILD="\$BUILD" WWW="\$WWW" bash -euo pipefail <<'AS_DFO'/);
  assert.match(
    page,
    /npm run build 2>&1 \| tail -n 15\n(?:#[^\n]*\n)+node scripts\/patchNotesFeed\.mjs dist\/play\/patch-notes\.json --keep "\$WWW\/play\/patch-notes\.json" \|\| echo "[^"]+"\n/,
  );
});

test('PATCHNOTES-8: the desktop release writes the notes once and every leg\'s game carries them beside its page', () => {
  const workflow = readRepo('.github/workflows/release-desktop.yml');
  const version = workflow.slice(workflow.indexOf('\n  version:'), workflow.indexOf('\n  gate:'));
  assert.match(version, /permissions:\n {6}contents: read\n {6}pull-requests: read/);
  assert.match(version, /- name: Write the patch notes\n {8}if: steps\.client\.outputs\.moved == 'true'\n {8}env:\n {10}GH_TOKEN: \$\{\{ github\.token \}\}\n {8}run: node scripts\/patchNotesFeed\.mjs patch-notes\/patch-notes\.json/);
  assert.match(version, /- name: Hand the patch notes on\n {8}if: steps\.client\.outputs\.moved == 'true'\n {8}uses: actions\/upload-artifact@v4\n {8}with:\n {10}name: patch-notes\n {10}path: patch-notes\/patch-notes\.json/);
  const build = workflow.slice(workflow.indexOf('\n  build:'), workflow.indexOf('\n  sign:') > 0 ? workflow.indexOf('\n  sign:') : undefined);
  const notesAt = build.indexOf("- name: The patch notes beside the game's page");
  assert.ok(notesAt > build.indexOf('- name: Build the site'), 'after the game is built');
  assert.ok(notesAt < build.indexOf('- name: Index the bundled game'), 'before its files are indexed');
  assert.match(build.slice(notesAt), /^- name: The patch notes beside the game's page\n {8}uses: actions\/download-artifact@v4\n {8}with:\n {10}name: patch-notes\n {10}path: dist\/play\n/);
});
