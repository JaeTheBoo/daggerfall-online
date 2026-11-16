// @ts-check
// Feeds: new YouTube videos and posts from RSS or Atom feeds, read every ten minutes. The first read of a feed only
// marks where it stands, so turning it on never floods a channel with the past; after that each new item is posted,
// oldest first, a few at most a read.

import { escapeText, fillSlots, postTo } from './botKit.js';
import { USER_AGENT } from './botRest.js';

export const FEEDS_MINUTE = 7;
/** The most new items one read posts from a feed. */
export const NEW_A_READ = 5;
export const FEED_TIMEOUT_MS = 8_000;

/** @param {string} text */
const unescapeXml = (text) =>
  text
    .replace(/<!\[CDATA\[([\s\S]*?)\]\]>/g, '$1')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;|&apos;/g, "'")
    .replace(/&amp;/g, '&')
    .trim();

/** The most of a feed the bot reads, and the most items it looks at: a feed past them is read only so far. */
export const FEED_BYTES_MAX = 512 * 1024;
export const FEED_ITEMS_MAX = 50;
/** The most of one value (an id, a title, a link) the bot reads. */
const VALUE_MAX = 4000;

/**
 * Where each `<tag ...>...</tag>` in `xml` starts and ends, the inside's bounds with it, at most `max`. Read by index,
 * forward only, so a feed of unclosed tags costs one pass and never a pass for each.
 * @param {string} xml @param {string} lower the same, lower-cased @param {string} tag @param {number} max
 */
function spans(xml, lower, tag, max) {
  const out = [];
  const open = `<${tag}`;
  const close = `</${tag}>`;
  let at = 0;
  while (out.length < max) {
    const start = lower.indexOf(open, at);
    if (start < 0) break;
    const after = lower[start + open.length];
    if (after !== '>' && !/\s/.test(after ?? '')) {
      at = start + open.length;
      continue;
    }
    const inner = lower.indexOf('>', start);
    const end = inner < 0 ? -1 : lower.indexOf(close, inner);
    if (end < 0) break;
    out.push({ start, inner: inner + 1, end, whole: end + close.length });
    at = end + close.length;
  }
  return out;
}

/** The first value of a tag inside a piece of XML. @param {string} xml @param {string} tag */
const tagText = (xml, tag) => {
  const [span] = spans(xml, xml.toLowerCase(), tag, 1);
  return span ? unescapeXml(xml.slice(span.inner, Math.min(span.end, span.inner + VALUE_MAX))) : '';
};

/** An Atom entry's link: the first `<link>`'s href. @param {string} entry */
const hrefOf = (entry) => {
  const start = entry.toLowerCase().indexOf('<link');
  if (start < 0) return '';
  const end = entry.indexOf('>', start);
  return (
    /href="([^"]+)"/i.exec(entry.slice(start, end < 0 ? start + VALUE_MAX : Math.min(end, start + VALUE_MAX)))?.[1] ??
    ''
  );
};

/**
 * A feed's items, newest first as feeds list them: Atom entries or RSS items, at most FEED_ITEMS_MAX.
 * @param {string} xml @returns {Array<{ id: string, title: string, link: string }>}
 */
export function feedItems(xml) {
  const lower = xml.toLowerCase();
  const atom = spans(xml, lower, 'entry', FEED_ITEMS_MAX).map((span) => {
    const entry = xml.slice(span.start, span.whole);
    const link = hrefOf(entry);
    return { id: tagText(entry, 'id') || link, title: tagText(entry, 'title'), link: unescapeXml(link) };
  });
  if (atom.length) return atom;
  return spans(xml, lower, 'item', FEED_ITEMS_MAX).map((span) => {
    const item = xml.slice(span.start, span.whole);
    const link = tagText(item, 'link');
    return { id: tagText(item, 'guid') || link, title: tagText(item, 'title'), link };
  });
}

/** A response's text, at most FEED_BYTES_MAX of it: a feed that runs on is read so far and no further. @param {Response} res */
export async function feedText(res) {
  if (!res.body) return (await res.text()).slice(0, FEED_BYTES_MAX);
  const reader = res.body.getReader();
  const parts = [];
  let size = 0;
  while (size < FEED_BYTES_MAX) {
    const { done, value } = await reader.read();
    if (done) break;
    parts.push(value);
    size += value.length;
  }
  await reader.cancel().catch(() => {});
  const bytes = new Uint8Array(Math.min(size, FEED_BYTES_MAX));
  let at = 0;
  for (const part of parts) {
    const take = part.subarray(0, bytes.length - at);
    bytes.set(take, at);
    at += take.length;
    if (at >= bytes.length) break;
  }
  return new TextDecoder().decode(bytes);
}

/** Where a feed is read from. @param {any} feed */
export function feedUrl(feed) {
  if (feed.kind === 'youtube')
    return /^UC[\w-]{20,24}$/.test(feed.source)
      ? `https://www.youtube.com/feeds/videos.xml?channel_id=${feed.source}`
      : '';
  return /^https:\/\/\S+$/.test(feed.source) ? feed.source : '';
}

/** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} feed */
async function readFeed(ctx, guildId, feed) {
  const url = feedUrl(feed);
  if (!url || !feed.channel) return;
  let xml = '';
  try {
    const res = await fetch(url, {
      headers: { 'user-agent': USER_AGENT },
      signal: AbortSignal.timeout(FEED_TIMEOUT_MS),
    });
    if (!res.ok) return;
    xml = await feedText(res);
  } catch {
    return;
  }
  const items = feedItems(xml).filter((item) => item.id);
  if (!items.length) return;
  const key = url.slice(0, 300);
  const seen = await ctx.db
    .prepare('SELECT last_id FROM social_seen WHERE guild_id = ? AND feed = ?')
    .bind(guildId, key)
    .first();
  const mark = () =>
    ctx.db
      .prepare('INSERT OR REPLACE INTO social_seen (guild_id, feed, last_id, checked_at) VALUES (?, ?, ?, ?)')
      .bind(guildId, key, items[0].id, Math.floor(ctx.now() / 1000))
      .run();
  if (!seen) return mark();
  const at = items.findIndex((item) => item.id === seen.last_id);
  const fresh = (at < 0 ? items.slice(0, 1) : items.slice(0, at)).slice(0, NEW_A_READ).reverse();
  for (const item of fresh) {
    // a feed's title is someone else's words: its markdown is shown as typed, never read as links or headings
    const link = String(item.link ?? '').replace(/\s+/g, '');
    const words = fillSlots(feed.message, { title: escapeText(item.title), link }).slice(0, 1900);
    await postTo(ctx.rest, feed.channel, {
      content: feed.role ? `<@&${feed.role}> ${words}` : words,
      allowed_mentions: feed.role ? { roles: [feed.role] } : { parse: [] },
    });
  }
  if (fresh.length) await mark();
}

/** @param {import('./botKit.js').BotCtx} ctx */
async function minute(ctx) {
  if (new Date(ctx.now()).getUTCMinutes() % 10 !== FEEDS_MINUTE) return;
  const servers = await ctx.db
    .prepare("SELECT guild_id FROM guild_config WHERE module = 'socials' AND enabled = 1")
    .all();
  for (const server of servers.results ?? []) {
    const guildId = String(server.guild_id);
    const config = (await ctx.config(guildId, 'socials'))?.config;
    for (const feed of config?.feeds ?? []) await readFeed(ctx, guildId, feed);
  }
}

/** @type {import('./botRegistry.js').ServerModule} */
export const socialsModule = { id: 'socials', minute };
