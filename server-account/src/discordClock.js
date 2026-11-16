// @ts-check
// What the bot says by the clock: each release's news in the news channel, once, and the week's Reckoning as a
// scheduled event of the server. Each step is bounded, runs only while its switch is on, and never tries again a
// post Discord refused. A refusal of the bot itself (401, 403, or a channel or server that is not there, 404) is no
// post's fault: the step stops, says so once, marks nothing, and tries again. Nothing here reads a player.
import { discordAsBot, botRefused, botRefusedSaid } from './discordSite.js';
import { siteUrl } from './siteSwitches.js';
import { switchOn, switchWarning, settingSet } from './siteSwitches.js';
import { seatWeekOf, seatWeekStartMs, SEAT_RECKONING_MS } from '../../src/net/townSeatLaw.js';

/** The posts of news one step sends, and the most characters of notes a post carries. */
export const NEWS_A_STEP = 2;
export const NEWS_TEXT_MAX = 1800;
/** How old a release's news may be and still be posted, seconds. Older news is the site's to show, not the channel's. */
export const NEWS_FRESH_S = 2 * 86400;
/** How far ahead an event is put on the server's calendar, seconds. */
export const EVENT_AHEAD_S = 6 * 86400;

const SNOWFLAKE_RE = /^\d{5,25}$/;
const botOn = (/** @type {any} */ env) => settingSet(env, 'DISCORD_BOT_TOKEN');
/** Whether the news is posted: the switch, a channel and the bot. @param {any} env */
export function discordNewsOn(env) {
  if (!switchOn(env, 'DISCORD_NEWS')) return false;
  if (SNOWFLAKE_RE.test(String(env?.DISCORD_NEWS_CHANNEL ?? '')) && botOn(env)) return true;
  switchWarning('DISCORD_NEWS', 'it needs DISCORD_NEWS_CHANNEL (a channel\'s id) and the DISCORD_BOT_TOKEN secret');
  return false;
}
/** Whether events are put on the calendar: the switch, the server and the bot. @param {any} env */
export function discordEventsOn(env) {
  if (!switchOn(env, 'DISCORD_EVENTS')) return false;
  if (SNOWFLAKE_RE.test(String(env?.DISCORD_GUILD_ID ?? '')) && botOn(env)) return true;
  switchWarning('DISCORD_EVENTS', 'it needs DISCORD_GUILD_ID (the server\'s id) and the DISCORD_BOT_TOKEN secret');
  return false;
}

/** A post of news as the channel reads it: the release's own title and notes, cut to fit, and where to read the rest. */
export function newsPost(/** @type {any} */ row, /** @type {string|null} */ site) {
  const notes = String(row.notes ?? '').trim();
  const cut = notes.length > NEWS_TEXT_MAX ? `${notes.slice(0, NEWS_TEXT_MAX).replace(/\s+\S*$/, '')}\n...` : notes;
  return {
    embeds: [{ title: String(row.title ?? '').slice(0, 250), description: cut, ...(site ? { url: `${site}/news/` } : {}), timestamp: new Date(row.at * 1000).toISOString() }],
    allowed_mentions: { parse: [] },
  };
}

/**
 * Post the news the channel has not been told. Answers how many were posted. Only news newer than NEWS_FRESH_S is
 * posted, so a channel switched on late hears the newest release alone. A row is claimed (`told` 2) before its post,
 * so two steps at once post it once. A post Discord refuses is marked told; one it could not take, or one refused
 * while Discord refuses the bot itself, is given back. Older rows are marked told unsent only in a step in which
 * Discord answered a post: no news is given up while nobody could hear it.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {(url: string, init?: any) => Promise<any>} [fetchFn]
 */
export async function discordNewsStep(ctx, env, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  if (!discordNewsOn(env)) return 0;
  const fresh = ctx.nowS - NEWS_FRESH_S;
  const rows = (await ctx.db.prepare('SELECT id, at, title, notes FROM site_news WHERE told = 0 AND at >= ? ORDER BY at LIMIT ?').bind(fresh, NEWS_A_STEP).all())?.results ?? [];
  let posted = 0;
  let heard = false;
  const giveBack = (/** @type {string} */ id) => ctx.db.prepare('UPDATE site_news SET told = 0 WHERE id = ? AND told = 2').bind(id).run();
  for (const row of rows) {
    if (!(await ctx.db.prepare('UPDATE site_news SET told = 2 WHERE id = ? AND told = 0 RETURNING id').bind(row.id).first())) continue;
    const said = await discordAsBot(env, fetchFn, 'POST', `/channels/${env.DISCORD_NEWS_CHANNEL}/messages`, newsPost(row, siteUrl(env)));
    if (botRefused(said.status)) {
      botRefusedSaid('DISCORD_NEWS', said.status);
      await giveBack(row.id);
      return posted;
    }
    if (said.status === 0 || said.status === 429 || said.status >= 500) {
      await giveBack(row.id);
      break;
    }
    heard = true;
    await ctx.db.prepare('UPDATE site_news SET told = 1 WHERE id = ?').bind(row.id).run();
    if (said.status < 300) posted += 1;
    else console.warn('[discord] a post of news was refused:', said.status);
  }
  if (heard) await ctx.db.prepare('UPDATE site_news SET told = 1 WHERE told = 0 AND at < ?').bind(fresh).run();
  return posted;
}

/** The week's Reckoning as an event: its key, and when it starts and ends, in seconds. @param {number} nowS */
export function reckoningEvent(nowS) {
  const week = seatWeekOf(nowS * 1000);
  const ends = Math.floor(seatWeekStartMs(week + 1) / 1000);
  const starts = ends - Math.floor(SEAT_RECKONING_MS / 1000);
  // inside this week's Reckoning, the one to put on the calendar is next week's
  if (starts > nowS) return { key: `reckoning:${week}`, starts, ends };
  const next = Math.floor(seatWeekStartMs(week + 2) / 1000);
  return { key: `reckoning:${week + 1}`, starts: next - Math.floor(SEAT_RECKONING_MS / 1000), ends: next };
}

/**
 * Put the next Reckoning on the server's calendar, once. Answers 1 when an event was made. Its key is kept before it
 * is asked for, so two steps at once ask once. An event Discord refuses is kept as refused and not tried again; one
 * it could not take is tried next step, and so is one it refused the bot itself over, which is said once.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {(url: string, init?: any) => Promise<any>} [fetchFn]
 */
export async function discordEventsStep(ctx, env, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  if (!discordEventsOn(env)) return 0;
  const event = reckoningEvent(ctx.nowS);
  if (event.starts - ctx.nowS > EVENT_AHEAD_S) return 0;
  const claimed = await ctx.db
    .prepare('INSERT OR IGNORE INTO discord_events (key, discord_id, starts_at, made_at) VALUES (?, NULL, ?, ?)')
    .bind(event.key, event.starts, ctx.nowS)
    .run();
  if (!claimed?.meta?.changes) return 0;
  const said = await discordAsBot(env, fetchFn, 'POST', `/guilds/${env.DISCORD_GUILD_ID}/scheduled-events`, {
    name: 'The Reckoning',
    description: 'Pledges lock in every town until the Turning, when Charters change hands.',
    privacy_level: 2,
    entity_type: 3,
    entity_metadata: { location: 'DFO Online' },
    scheduled_start_time: new Date(event.starts * 1000).toISOString(),
    scheduled_end_time: new Date(event.ends * 1000).toISOString(),
  });
  if (botRefused(said.status)) botRefusedSaid('DISCORD_EVENTS', said.status);
  if (said.status === 0 || said.status === 429 || said.status >= 500 || botRefused(said.status)) {
    await ctx.db.prepare('DELETE FROM discord_events WHERE key = ? AND discord_id IS NULL').bind(event.key).run();
    return 0;
  }
  const made = said.status < 300 && typeof said.data?.id === 'string' ? said.data.id : null;
  if (!made) console.warn('[discord] an event was refused:', said.status);
  else await ctx.db.prepare('UPDATE discord_events SET discord_id = ? WHERE key = ?').bind(made, event.key).run();
  return made ? 1 : 0;
}

/** Forget the events that are over, a page at a time. @param {any} db @param {number} nowS @param {number} page */
export async function sweepDiscordEvents(db, nowS, page) {
  const gone = await db.prepare('DELETE FROM discord_events WHERE key IN (SELECT key FROM discord_events WHERE starts_at < ? LIMIT ?)').bind(nowS - 14 * 86400, page).run();
  return gone?.meta?.changes ?? 0;
}
