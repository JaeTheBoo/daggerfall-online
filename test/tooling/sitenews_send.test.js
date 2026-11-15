// The operator's tool that writes a release's patch notes to the website's news.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { postOf, postSql, notesOf, updateOf, NEWS_TAG_RE, NEWS_TITLE_MAX } from '../../tools/siteNews.mjs';
import { NO_NOTES_TEXT, NOTES_MAX, composeReleaseNotes, patchNotesOf } from '../../scripts/desktopRelease.mjs';
import { d1 } from '../accountDb.mjs';
import { siteNews } from '../../server-account/src/siteFeeds.js';
import { newsParts } from '../../src/site/newsText.js';

const release = (over = {}) => ({
  tagName: 'app-v0.1.412',
  name: 'Update 0.3.12',
  publishedAt: '2026-11-14T13:30:00Z',
  body: "# Patch Notes: The old launcher\n\n## Launcher\n\n- The launcher has its old design again.\n- It's **quieter**.\n\n## What's Changed\n* a merged change by @someone\n\n**Full Changelog**: https://example.invalid",
  ...over,
});

test('SITE-NEWS a release makes one post: its tag, its publish time, its update, its notes without the generated list', () => {
  const post = postOf(release());
  assert.deepEqual(post, {
    id: 'app-v0.1.412',
    at: Math.floor(Date.parse('2026-11-14T13:30:00Z') / 1000),
    update: '0.3.12',
    title: 'The old launcher',
    notes: "# Patch Notes: The old launcher\n\n## Launcher\n\n- The launcher has its old design again.\n- It's **quieter**.",
  });
  assert.equal(postOf(release({ body: '' })).notes, NO_NOTES_TEXT);
  assert.equal(postOf(release({ body: '' })).title, 'Update 0.3.12', 'no title of its own: the update it is');
  assert.equal(postOf(release({ body: '', name: 'app-v0.1.412' })).title, 'app-v0.1.412');
  assert.equal(postOf(release({ body: `# Patch Notes: ${'x'.repeat(300)}\n\n- a` })).title.length, NEWS_TITLE_MAX);
  assert.equal(updateOf('Update 1.2.3'), '1.2.3');
  assert.equal(updateOf('app-v0.1.2'), null);
  assert.ok(NEWS_TAG_RE.test('app-v0.1.2') && !NEWS_TAG_RE.test('v0.1.2') && !NEWS_TAG_RE.test("app-v0.1.2'; DROP"));
});

test('SITE-NEWS a release that is not the game\'s, or not published, is refused', () => {
  assert.throws(() => postOf(release({ tagName: 'nightly' })), /not a game release's tag/);
  assert.throws(() => postOf(release({ publishedAt: null })), /no publish time/);
  assert.throws(() => postOf(release({ publishedAt: 'soon' })), /no publish time/);
});

test('SITE-NEWS the notes are cut at a line, never past the most a release carries', () => {
  const long = `# Patch Notes\n\n${'- a line of notes\n'.repeat(8000)}`;
  const notes = notesOf(long);
  assert.ok(notes.length <= NOTES_MAX);
  assert.ok(notes.endsWith('- a line of notes'), 'cut at a line');
  assert.equal(notesOf('one\r\ntwo'), 'one\ntwo');
});

test('SITE-NEWS the statement stores the post, a second send replaces its words, and a quote cannot leave its string', async () => {
  const db = d1();
  const run = (sql) => db._raw.prepare(sql).all();
  assert.deepEqual(run(postSql(postOf(release()))).map((row) => ({ ...row })), [{ id: 'app-v0.1.412' }]);
  db._raw.prepare('UPDATE site_news SET told = 1').run();
  const again = postOf(release({ body: "# Patch Notes: It's fixed\n\n- '); DROP TABLE site_news; --" }));
  run(postSql(again));
  const rows = db._raw.prepare('SELECT id, title, notes, told, update_no FROM site_news').all().map((row) => ({ ...row }));
  assert.deepEqual(rows, [{ id: 'app-v0.1.412', title: "It's fixed", notes: "# Patch Notes: It's fixed\n\n- '); DROP TABLE site_news; --", told: 1, update_no: '0.3.12' }]);
  run(postSql(postOf(release({ tagName: 'app-v0.1.413', name: 'app-v0.1.413', publishedAt: '2026-11-15T00:00:00Z' }))));
  const { posts } = await siteNews(db);
  assert.deepEqual(posts.map((post) => [post.id, post.update]), [['app-v0.1.413', null], ['app-v0.1.412', '0.3.12']]);
});

test('SITE-NEWS the notes the release job composes are the notes the site reads', () => {
  const description = '## Patch notes: A better door\n\n### Sign-in\n\n- You can sign in on the **website**.\n\n## What changed\n\nNot notes.';
  const body = composeReleaseNotes([{ text: patchNotesOf(description) }]);
  const post = postOf(release({ body }));
  assert.equal(post.title, 'A better door');
  assert.deepEqual(newsParts(post.notes), [
    { kind: 'title', text: 'A better door' },
    { kind: 'head', text: 'Sign-in' },
    { kind: 'item', text: 'You can sign in on the **website**.' },
  ]);
});

test('SITE-NEWS the workflow runs the tool, never a statement of its own', () => {
  const flow = readFileSync(new URL('../../.github/workflows/site-news.yml', import.meta.url), 'utf8');
  assert.match(flow, /node tools\/siteNews\.mjs --sql "\$RUNNER_TEMP\/release\.json" > "\$RUNNER_TEMP\/post\.sql"/);
  assert.doesNotMatch(flow, /INSERT INTO/i);
  assert.doesNotMatch(flow, /\$\{\{ inputs\.tag \}\}[^\n]*\n\s+run:/, 'an input is never pasted into a run line');
  assert.match(flow, /workflows: \["release-desktop", "release-notes"\]/);
  for (const name of ['release-desktop', 'release-notes'])
    assert.match(readFileSync(new URL(`../../.github/workflows/${name}.yml`, import.meta.url), 'utf8'), new RegExp(`^name: ${name}$`, 'm'));
});
