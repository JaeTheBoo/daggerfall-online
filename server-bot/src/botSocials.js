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

/** The first value of a tag inside a piece of XML. @param {string} xml @param {string} tag */
const tagText = (xml, tag) =>
  unescapeXml(new RegExp(`<${tag}(?:\\s[^>]*)?>([\\s\\S]*?)</${tag}>`, 'i').exec(xml)?.[1] ?? '');

/**
 * A feed's items, newest first as feeds list them: Atom entries or RSS items.
 * @param {string} xml @returns {Array<{ id: string, title: string, link: string }>}
 */
export function feedItems(xml) {
  const atom = [...xml.matchAll(/<entry[\s>][\s\S]*?<\/entry>/gi)].map((match) => {
    const entry = match[0];
    const link = /<link[^>]*href="([^"]+)"/i.exec(entry)?.[1] ?? '';
    return { id: tagText(entry, 'id') || link, title: tagText(entry, 'title'), link: unescapeXml(link) };
  });
  if (atom.length) return atom;
  return [...xml.matchAll(/<item[\s>][\s\S]*?<\/item>/gi)].map((match) => {
    const item = match[0];
    const link = tagText(item, 'link');
    return { id: tagText(item, 'guid') || link, title: tagText(item, 'title'), link };
  });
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
    xml = await res.text();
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
