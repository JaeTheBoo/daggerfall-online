// @ts-check
// What the bot says by the clock: each release's news in the news channel, once, and the week's Reckoning as a
// scheduled event of the server. Each step is bounded, runs only while its switch is on, and never tries again what
// Discord refused. Nothing here reads a player.
import { discordAsBot, siteUrl } from './discordSite.js';
import { seatWeekOf, seatWeekStartMs, SEAT_RECKONING_MS } from '../../src/net/townSeatLaw.js';

/** The posts of news one step sends, and the most characters of notes a post carries. */
export const NEWS_A_STEP = 2;
export const NEWS_TEXT_MAX = 1800;
/** How far ahead an event is put on the server's calendar, seconds. */
export const EVENT_AHEAD_S = 6 * 86400;

const SNOWFLAKE_RE = /^\d{5,25}$/;
const botOn = (/** @type {any} */ env) => typeof env?.DISCORD_BOT_TOKEN === 'string' && env.DISCORD_BOT_TOKEN.length > 0;
/** Whether the news is posted: the switch, a channel and the bot. @param {any} env */
export const discordNewsOn = (env) => env?.DISCORD_NEWS === 'on' && SNOWFLAKE_RE.test(String(env?.DISCORD_NEWS_CHANNEL ?? '')) && botOn(env);
/** Whether events are put on the calendar: the switch, the server and the bot. @param {any} env */
export const discordEventsOn = (env) => env?.DISCORD_EVENTS === 'on' && SNOWFLAKE_RE.test(String(env?.DISCORD_GUILD_ID ?? '')) && botOn(env);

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
 * Post the news the channel has not been told. Answers how many were posted. A post Discord refuses is marked told,
 * so it is not sent again; one Discord could not take waits for the next step.
 * @param {{ db: any }} ctx @param {any} env @param {(url: string, init?: any) => Promise<any>} [fetchFn]
 */
export async function discordNewsStep(ctx, env, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  if (!discordNewsOn(env)) return 0;
  const rows = (await ctx.db.prepare('SELECT id, at, title, notes FROM site_news WHERE told = 0 ORDER BY at LIMIT ?').bind(NEWS_A_STEP).all())?.results ?? [];
  let posted = 0;
  for (const row of rows) {
    const said = await discordAsBot(env, fetchFn, 'POST', `/channels/${env.DISCORD_NEWS_CHANNEL}/messages`, newsPost(row, siteUrl(env)));
    if (said.status === 0 || said.status === 429 || said.status >= 500) break;
    await ctx.db.prepare('UPDATE site_news SET told = 1 WHERE id = ?').bind(row.id).run();
    if (said.status < 300) posted += 1;
    else console.warn('[discord] a post of news was refused:', said.status);
  }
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
 * Put the next Reckoning on the server's calendar, once. Answers 1 when an event was made.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {(url: string, init?: any) => Promise<any>} [fetchFn]
 */
export async function discordEventsStep(ctx, env, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  if (!discordEventsOn(env)) return 0;
  const event = reckoningEvent(ctx.nowS);
  if (event.starts - ctx.nowS > EVENT_AHEAD_S) return 0;
  if (await ctx.db.prepare('SELECT 1 AS one FROM discord_events WHERE key = ?').bind(event.key).first()) return 0;
  const said = await discordAsBot(env, fetchFn, 'POST', `/guilds/${env.DISCORD_GUILD_ID}/scheduled-events`, {
    name: 'The Reckoning',
    description: 'Pledges lock in every town until the Turning, when Charters change hands.',
    privacy_level: 2,
    entity_type: 3,
    entity_metadata: { location: 'DFO Online' },
    scheduled_start_time: new Date(event.starts * 1000).toISOString(),
    scheduled_end_time: new Date(event.ends * 1000).toISOString(),
  });
  if (said.status === 0 || said.status === 429 || said.status >= 500) return 0;
  const made = said.status < 300 && typeof said.data?.id === 'string' ? said.data.id : null;
  if (!made) console.warn('[discord] an event was refused:', said.status);
  await ctx.db.prepare('INSERT OR IGNORE INTO discord_events (key, discord_id, starts_at, made_at) VALUES (?, ?, ?, ?)').bind(event.key, made, event.starts, ctx.nowS).run();
  return made ? 1 : 0;
}

/** Forget the events that are over, a page at a time. @param {any} db @param {number} nowS @param {number} page */
export async function sweepDiscordEvents(db, nowS, page) {
  const gone = await db.prepare('DELETE FROM discord_events WHERE key IN (SELECT key FROM discord_events WHERE starts_at < ? LIMIT ?)').bind(nowS - 14 * 86400, page).run();
  return gone?.meta?.changes ?? 0;
}
