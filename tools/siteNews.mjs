#!/usr/bin/env node
// The website's news, written by the operator. No route writes a post (server-account/src/siteFeeds.js only reads),
// so a post is written here, through .github/workflows/site-news.yml: one row a release, its patch notes as the
// release prints them. A release sent again replaces its own row, so notes fixed after a release are fixed here too.
//
//   node tools/siteNews.mjs --post <release.json>   the post as it will be stored, as JSON
//   node tools/siteNews.mjs --sql <release.json>    the statement that stores it
//
// `release.json` is GitHub's own answer for one release (`gh release view --json tagName,name,body,publishedAt`).
// Every word reaches the statement through sqlText, quotes doubled.
import { readFileSync } from 'node:fs';
import { isMain } from './lib/isMain.mjs';
import { sqlText } from './sendServerPost.mjs';
import { GENERATED_LIST_RE, NOTES_MAX, NO_NOTES_TEXT } from '../scripts/desktopRelease.mjs';
import { newsParts } from '../src/site/newsText.js';

/** A release's tag, as the desktop release cuts one. */
export const NEWS_TAG_RE = /^app-v\d+\.\d+\.\d+$/;
/** The longest title a post keeps. */
export const NEWS_TITLE_MAX = 120;

/** The player's update number a release is named for ("Update 0.3.12"), or null. @param {unknown} name */
export function updateOf(name) {
  return /^Update (\d+\.\d+\.\d+)$/.exec(String(name ?? '').trim())?.[1] ?? null;
}

/** A release's notes without GitHub's generated list of merged changes, cut to the most a post keeps. @param {unknown} body */
export function notesOf(body) {
  const text = String(body ?? '').replace(/\r\n?/g, '\n');
  const cut = GENERATED_LIST_RE.exec(text);
  const notes = (cut ? text.slice(0, cut.index) : text).trim();
  if (notes.length <= NOTES_MAX) return notes;
  return notes.slice(0, notes.lastIndexOf('\n', NOTES_MAX) + 1 || NOTES_MAX).trim();
}

/**
 * The post a release makes: `{ id, at, update, title, notes }`. Its title is its notes' first title, else the
 * release's own name. A release that is not one of the game's, is not yet published, or says nothing, throws.
 * @param {{ tagName?: unknown, name?: unknown, body?: unknown, publishedAt?: unknown }} release
 */
export function postOf(release) {
  const id = String(release?.tagName ?? '');
  if (!NEWS_TAG_RE.test(id)) throw new Error(`not a game release's tag: "${id}"`);
  const at = Math.floor(Date.parse(String(release?.publishedAt ?? '')) / 1000);
  if (!Number.isSafeInteger(at) || at <= 0) throw new Error(`${id} has no publish time`);
  const notes = notesOf(release?.body) || NO_NOTES_TEXT;
  const update = updateOf(release?.name);
  const first = newsParts(notes).find((part) => part.kind === 'title')?.text ?? '';
  const title = (first || (update ? `Update ${update}` : id)).slice(0, NEWS_TITLE_MAX);
  return { id, at, update, title, notes };
}

/** The statement that stores a post: a new row, or the release's own row with its words replaced. */
export function postSql(post) {
  const update = post.update ? sqlText(post.update) : 'NULL';
  return `INSERT INTO site_news (id, at, update_no, title, notes) VALUES (${sqlText(post.id)}, ${post.at}, ${update}, ${sqlText(post.title)}, ${sqlText(post.notes)})
  ON CONFLICT(id) DO UPDATE SET at = excluded.at, update_no = excluded.update_no, title = excluded.title, notes = excluded.notes
  RETURNING id;`;
}

if (isMain(import.meta.url)) {
  const [mode, file] = process.argv.slice(2);
  if ((mode !== '--post' && mode !== '--sql') || !file) {
    console.error('usage: node tools/siteNews.mjs --post|--sql <release.json>');
    process.exit(2);
  }
  const post = postOf(JSON.parse(readFileSync(file, 'utf8')));
  process.stdout.write(mode === '--sql' ? `${postSql(post)}\n` : `${JSON.stringify(post, null, 2)}\n`);
}
