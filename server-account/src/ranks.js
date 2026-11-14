// @ts-check
// The ranks, counted and granted each hour (pdaClock.js). The market's silver sold to other players is counted a window
// of sales at a time into rank_tally; activity is players.played_s. A tier reached is kept for good: it is told in the
// market channel, the tier's Discord role is given to a linked player, and the board pinned there is redrawn. Tiers
// found while the count is still catching up on old sales are kept quietly, so the first hours do not flood the channel.
import { RANK_TRACKS, RANK_TRACK_KEYS, RANK_TIER_COLOURS, rankThresholds } from '../../src/net/rankLaw.js';
import { discordApi, botOn } from './pdaDiscordApi.js';
import { stateOf, keepState, serverOf } from './pdaTerminal.js';
import { body, container, text, divider, md, ACCENT } from './pdaUi.js';
import { fnvHex } from './pdaPng.js';
import { displayName } from './accounts.js';
import { isBanned } from './sanctions.js';

/** Each track's tier titles as Discord says them: the tier roles' names, and the words of the posts and the board. The
 *  server speaks English; the game words its titles itself (ui/playerBadge.js TITLE_TEXT). */
export const RANK_TITLES = Object.freeze({
  activity: Object.freeze(['Wayfarer', 'Pathfinder', 'Living Legend']),
  market: Object.freeze(['Peddler', 'Trader', 'Market Magnate']),
});
/** A tier's title on a track, or '' for none. @param {import('../../src/net/rankLaw.js').RankTrack} track @param {number} tier */
export const rankTitle = (track, tier) => (tier >= 1 && tier <= 3 ? RANK_TITLES[track][tier - 1] : '');

/** A window of sales counted at once, s: while catching up on old sales, an hour counts at most this much of them. */
export const RANK_WINDOW_S = 7 * 86400;
/** Sales younger than this wait for the next hour, so a sale written in the hour's own second is never missed. */
export const RANK_SETTLE_S = 120;
/** The count is live while it stands within this of now, s: tiers found then are told. */
export const RANK_LIVE_S = 3 * 3600;
/** Tier-ups found in an hour, each track: one statement however many. */
export const RANK_FOUND_MAX = 2000;
/** Tier-ups told in one post. */
export const RANK_TOLD_MAX = 10;
/** Members given a role in an hour: each is one or two calls to Discord, and a refusal (a rate limit) waits an hour. */
export const RANK_ROLES_MAX = 50;
/** Names each list on the board shows. */
export const RANK_BOARD_TOP = 10;

const SNOWFLAKE_RE = /^\d{5,25}$/;
/** Discord's codes: a member not in the server, a role deleted. */
const UNKNOWN_MEMBER = 10007;
const UNKNOWN_ROLE = 10011;

/** Silver sold to other players in a window of time, a row a sale: silver sales, buy orders filled, auctions sold. */
const SOLD = `SELECT seller AS p, total AS s FROM market_sales WHERE at > ?1 AND at <= ?2 AND currency = 'marks'
  UNION ALL SELECT filler, units * price FROM market_fills WHERE at > ?1 AND at <= ?2
  UNION ALL SELECT seller, high FROM market_auctions WHERE state = 'sold' AND high IS NOT NULL AND closed_at > ?1 AND closed_at <= ?2`;
/** The first of those sales, where counting starts. */
const FIRST_SOLD = `SELECT MIN(t) AS t FROM (SELECT MIN(at) AS t FROM market_sales WHERE currency = 'marks'
  UNION ALL SELECT MIN(at) FROM market_fills UNION ALL SELECT MIN(closed_at) FROM market_auctions WHERE state = 'sold')`;

/** Whether tier-ups are posted in the market channel: only while DISCORD_RANK_TOLD is 'on'. Off, a tier found is kept
 *  as told and the channel holds the pinned board alone. @param {any} env */
export const rankToldOn = (env) => String(env?.DISCORD_RANK_TOLD ?? '').trim() === 'on';
/** The channel the board and the tier-ups go to, or null. @param {any} env */
export const marketChannel = (env) => {
  const channel = String(env?.DISCORD_MARKET_CHANNEL ?? '').trim();
  return SNOWFLAKE_RE.test(channel) ? channel : null;
};
/** Each track's thresholds in its points: activity's hours as seconds played, the market's silver. @param {any} env */
export const rankThresholdsOf = (env) => ({
  activity: rankThresholds('activity', env?.RANK_ACTIVITY_HOURS).map((hours) => hours * 3600),
  market: rankThresholds('market', env?.RANK_MARKET_SILVER),
});
const num = (/** @type {number} */ n) => Math.floor(n).toLocaleString('en-US');
/** A track's points as a board says them. @param {string} track @param {number} points */
export const pointsWords = (track, points) =>
  track === 'activity' ? `${num(points / 3600)} hours played` : `${num(points)} silver sold`;

/**
 * Silver sold, counted: the next window of sales into rank_tally, the mark moved in the same transaction and only from
 * where this hour read it, so a window is never counted twice. Answers whether the count is within RANK_LIVE_S of now:
 * live, so tiers found are told. @param {{ db: any, nowS: number }} ctx
 */
export async function countSales(ctx) {
  const until = ctx.nowS - RANK_SETTLE_S;
  let from = (await ctx.db.prepare("SELECT value FROM rank_state WHERE key = 'count'").first())?.value;
  if (from === undefined || from === null) {
    const first = (await ctx.db.prepare(FIRST_SOLD).first())?.t;
    from = first === null || first === undefined ? until : Math.min(Number(first) - 1, until); // no sales yet: count from now
    await ctx.db.prepare("INSERT OR IGNORE INTO rank_state (key, value) VALUES ('count', ?1)").bind(from).run();
  }
  from = Number(from);
  const to = Math.min(until, from + RANK_WINDOW_S);
  if (to > from)
    await ctx.db.batch([
      ctx.db.prepare("UPDATE rank_state SET value = ?1 WHERE key = 'count' AND value = ?2").bind(to, from),
      ctx.db
        .prepare(
          `INSERT INTO rank_tally (player_id, track, points) SELECT p, 'market', SUM(s) FROM (${SOLD})
           WHERE changes() = 1 AND p IN (SELECT id FROM players) GROUP BY p HAVING SUM(s) > 0
           ON CONFLICT (player_id, track) DO UPDATE SET points = points + excluded.points`,
        )
        .bind(from, to),
    ]);
  return to >= until - RANK_LIVE_S;
}

/** Each track's tier-ups as one statement: every registered account past its next tier, up to RANK_FOUND_MAX, raised to
 *  the highest tier its points reach and never lowered. One statement however many there are, so a backlog never
 *  spends the hour the roles and the board are given in. ?1-?3 the thresholds, ?5 the hour, ?6 told. */
const FOUND = Object.freeze({
  activity: `INSERT INTO rank_tiers (player_id, track, tier, at, told)
    SELECT p.id, 'activity', CASE WHEN p.played_s >= ?3 THEN 3 WHEN p.played_s >= ?2 THEN 2 ELSE 1 END, ?5, ?6
    FROM players p LEFT JOIN rank_tiers t ON t.player_id = p.id AND t.track = 'activity'
    WHERE p.handle IS NOT NULL AND p.played_s >= ?1 AND COALESCE(t.tier, 0) < 3
      AND p.played_s >= CASE COALESCE(t.tier, 0) WHEN 0 THEN ?1 WHEN 1 THEN ?2 ELSE ?3 END
    LIMIT ?4
    ON CONFLICT (player_id, track) DO UPDATE SET tier = excluded.tier, at = excluded.at, told = excluded.told
    WHERE excluded.tier > rank_tiers.tier`,
  market: `INSERT INTO rank_tiers (player_id, track, tier, at, told)
    SELECT r.player_id, 'market', CASE WHEN r.points >= ?3 THEN 3 WHEN r.points >= ?2 THEN 2 ELSE 1 END, ?5, ?6
    FROM rank_tally r JOIN players p ON p.id = r.player_id
    LEFT JOIN rank_tiers t ON t.player_id = r.player_id AND t.track = 'market'
    WHERE r.track = 'market' AND p.handle IS NOT NULL AND r.points >= ?1 AND COALESCE(t.tier, 0) < 3
      AND r.points >= CASE COALESCE(t.tier, 0) WHEN 0 THEN ?1 WHEN 1 THEN ?2 ELSE ?3 END
    LIMIT ?4
    ON CONFLICT (player_id, track) DO UPDATE SET tier = excluded.tier, at = excluded.at, told = excluded.told
    WHERE excluded.tier > rank_tiers.tier`,
});

/** The account row's own word of its tiers (rankLaw.js rankTiersOf), written beside rank_tiers for every account whose
 *  tiers changed this hour: the titles and glyphs a tier grants are read off the row the token's mint already reads. */
const TIERS_ON_ROW = `UPDATE players SET rank_tiers = (
  SELECT group_concat(word, ' ') FROM (
    SELECT substr(track, 1, 1) || tier AS word FROM rank_tiers WHERE player_id = players.id ORDER BY track
  )
) WHERE id IN (SELECT player_id FROM rank_tiers WHERE at = ?1)`;

/**
 * Tiers reached, kept: each account past its next tier holds the highest it has reached, never less. Found while the
 * count is catching up, it is kept as told, so it is not announced. Answers how many changed.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {boolean} live
 */
export async function findTiers(ctx, env, live) {
  const thresholds = rankThresholdsOf(env);
  const found = RANK_TRACK_KEYS.map((track) => {
    const line = thresholds[track];
    return ctx.db.prepare(FOUND[track]).bind(line[0], line[1], line[2], RANK_FOUND_MAX, ctx.nowS, live ? 0 : 1);
  });
  const out = await ctx.db.batch([...found, ctx.db.prepare(TIERS_ON_ROW).bind(ctx.nowS)]);
  return out.slice(0, found.length).reduce((sum, /** @type {any} */ result) => sum + Number(result?.meta?.changes ?? 0), 0);
}

/**
 * Tier-ups told in the market channel, a few to a post, the oldest first. A banned account's is kept as told, unsaid.
 * Answers how many were told. @param {{ db: any, nowS: number }} ctx @param {any} env @param {any} fetchFn
 */
export async function tellTiers(ctx, env, fetchFn) {
  const channel = marketChannel(env);
  if (!channel || !botOn(env) || !rankToldOn(env)) return 0;
  const rows =
    (
      await ctx.db
        .prepare(
          `SELECT t.player_id AS rank_pid, t.track AS rank_track, t.tier AS rank_tier, p.* FROM rank_tiers t
           JOIN players p ON p.id = t.player_id WHERE t.told = 0 ORDER BY t.at LIMIT ?1`,
        )
        .bind(RANK_TOLD_MAX)
        .all()
    ).results ?? [];
  if (!rows.length) return 0;
  const thresholds = rankThresholdsOf(env);
  const shown = rows.filter((/** @type {any} */ row) => !isBanned(row, ctx.nowS));
  if (shown.length) {
    const lines = shown.map((/** @type {any} */ row) => {
      const track = /** @type {import('../../src/net/rankLaw.js').RankTrack} */ (row.rank_track);
      const need = thresholds[track][row.rank_tier - 1];
      return `**${md(displayName(row), 40)}** reached **${rankTitle(track, row.rank_tier)}** (${pointsWords(track, need)}).`;
    });
    const sent = await discordApi(
      env,
      fetchFn,
      'POST',
      `/channels/${channel}/messages`,
      body([container([text(`### New ranks\n${lines.join('\n')}`)], ACCENT.GOOD)]),
    );
    if (!sent.ok && sent.down) return 0; // told next hour
  }
  await ctx.db.batch(
    rows.map((/** @type {any} */ row) =>
      ctx.db.prepare('UPDATE rank_tiers SET told = 1 WHERE player_id = ?1 AND track = ?2').bind(row.rank_pid, row.rank_track),
    ),
  );
  return shown.length;
}

const roleKey = (/** @type {string} */ track, /** @type {number} */ tier) => `rank_role:${track}:${tier}`;

/**
 * The tier roles' ids in the server: each kept one, else the server's role of that name, else one made (no
 * permissions, never mentionable, in the tier's colour). Null when the server or Discord cannot be read.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {any} fetchFn
 */
export async function rankRoleIds(ctx, env, fetchFn) {
  const guild = await serverOf(ctx, env, fetchFn);
  if (!guild) return null;
  const ids = new Map();
  /** @type {any[]|null} */
  let roles = null;
  for (const track of RANK_TRACK_KEYS)
    for (let tier = 1; tier <= 3; tier++) {
      const key = roleKey(track, tier);
      const kept = await stateOf(ctx.db, key);
      if (kept && SNOWFLAKE_RE.test(kept)) {
        ids.set(key, kept);
        continue;
      }
      if (!roles) {
        const list = await discordApi(env, fetchFn, 'GET', `/guilds/${guild}/roles`);
        if (!list.ok) throw new Error(`Discord refused the server's roles (${list.status} ${list.code})`);
        roles = Array.isArray(list.json) ? list.json : [];
      }
      const name = rankTitle(track, tier);
      let id = String(roles.find((role) => role?.name === name)?.id ?? '');
      if (!SNOWFLAKE_RE.test(id)) {
        const made = await discordApi(env, fetchFn, 'POST', `/guilds/${guild}/roles`, {
          name,
          color: RANK_TIER_COLOURS[tier - 1],
          hoist: false,
          mentionable: false,
          permissions: '0',
        });
        id = String(made.ok ? (made.json?.id ?? '') : '');
        if (!SNOWFLAKE_RE.test(id))
          throw new Error(`Discord refused to make the ${name} role (${made.ok ? 'no id' : `${made.status} ${made.code}`})`);
      }
      await keepState(ctx.db, key, id, ctx.nowS);
      ids.set(key, id);
    }
  return { guild, ids };
}

/**
 * Each linked player's highest tier role on each track, given once: the lower one the bot gave before is taken back,
 * and so is one on a track where the account holds no tier now. A player not in the server is kept as given, so the
 * bot does not ask every hour. Answers how many were given or taken back.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {any} fetchFn
 */
export async function giveRoles(ctx, env, fetchFn) {
  if (!botOn(env)) return 0;
  const rows =
    (
      await ctx.db
        .prepare(
          `SELECT l.discord_id AS d, t.track AS track, t.tier AS tier, row.tier AS had FROM rank_tiers t
           JOIN discord_links l ON l.player_id = t.player_id
           LEFT JOIN rank_roles row ON row.discord_id = l.discord_id AND row.track = t.track
           WHERE row.tier IS NULL OR row.tier <> t.tier
           UNION ALL
           SELECT row.discord_id, row.track, 0, row.tier FROM rank_roles row
           JOIN discord_links l ON l.discord_id = row.discord_id
           LEFT JOIN rank_tiers t ON t.player_id = l.player_id AND t.track = row.track
           WHERE t.tier IS NULL LIMIT ?1`,
        )
        .bind(RANK_ROLES_MAX)
        .all()
    ).results ?? [];
  if (!rows.length) return 0;
  const roles = await rankRoleIds(ctx, env, fetchFn);
  if (!roles) return 0;
  let n = 0;
  for (const row of /** @type {any[]} */ (rows)) {
    const member = `/guilds/${roles.guild}/members/${row.d}/roles`;
    if (row.tier === 0) {
      // the account holds no tier on the track now: the role the bot gave is taken back
      const off = await discordApi(env, fetchFn, 'DELETE', `${member}/${roles.ids.get(roleKey(row.track, row.had))}`);
      if (!off.ok && off.code !== UNKNOWN_MEMBER && off.code !== UNKNOWN_ROLE) break;
      await ctx.db.prepare('DELETE FROM rank_roles WHERE discord_id = ?1 AND track = ?2').bind(row.d, row.track).run();
      n++;
      continue;
    }
    const put = await discordApi(env, fetchFn, 'PUT', `${member}/${roles.ids.get(roleKey(row.track, row.tier))}`);
    if (!put.ok && put.code === UNKNOWN_ROLE) {
      await ctx.db.prepare('DELETE FROM discord_state WHERE key = ?1').bind(roleKey(row.track, row.tier)).run(); // made again next hour
      break;
    }
    if (!put.ok && put.code !== UNKNOWN_MEMBER) break; // Discord away, or the bot lacks Manage Roles: next hour
    if (put.ok && row.had && row.had !== row.tier)
      await discordApi(env, fetchFn, 'DELETE', `${member}/${roles.ids.get(roleKey(row.track, row.had))}`);
    await ctx.db
      .prepare(
        `INSERT INTO rank_roles (discord_id, track, tier, at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (discord_id, track) DO UPDATE SET tier = excluded.tier, at = excluded.at`,
      )
      .bind(row.d, row.track, row.tier, ctx.nowS)
      .run();
    n++;
  }
  return n;
}

/** The board's lists: each track's top registered accounts, banned ones left out. @param {{ db: any, nowS: number }} ctx */
export async function boardLists(ctx) {
  const take = RANK_BOARD_TOP * 2;
  const market =
    (
      await ctx.db
        .prepare(
          `SELECT r.points AS rank_points, COALESCE(t.tier, 0) AS rank_tier, p.* FROM rank_tally r
           JOIN players p ON p.id = r.player_id LEFT JOIN rank_tiers t ON t.player_id = r.player_id AND t.track = 'market'
           WHERE r.track = 'market' AND r.points > 0 AND p.handle IS NOT NULL ORDER BY r.points DESC LIMIT ?1`,
        )
        .bind(take)
        .all()
    ).results ?? [];
  const activity =
    (
      await ctx.db
        .prepare(
          `SELECT p.played_s AS rank_points, COALESCE(t.tier, 0) AS rank_tier, p.* FROM players p
           LEFT JOIN rank_tiers t ON t.player_id = p.id AND t.track = 'activity'
           WHERE p.handle IS NOT NULL AND p.played_s > 0 ORDER BY p.played_s DESC LIMIT ?1`,
        )
        .bind(take)
        .all()
    ).results ?? [];
  const keep = (/** @type {any[]} */ rows) => rows.filter((row) => !isBanned(row, ctx.nowS)).slice(0, RANK_BOARD_TOP);
  return { market: keep(market), activity: keep(activity) };
}

/** The board's card. @param {{ market: any[], activity: any[] }} lists */
export function boardCard(lists) {
  const list = (/** @type {import('../../src/net/rankLaw.js').RankTrack} */ track, /** @type {any[]} */ rows) => {
    const lines = rows.map(
      (row, i) =>
        `${i + 1}. **${md(displayName(row), 40)}** · ${pointsWords(track, Number(row.rank_points))}${row.rank_tier ? ` · ${rankTitle(track, row.rank_tier)}` : ''}`,
    );
    return text(`**${RANK_TRACKS[track].name}** · ${RANK_TRACKS[track].unit}\n${lines.length ? lines.join('\n') : '-# No one yet.'}`);
  };
  return [
    container(
      [
        text('### DFO Online ranks'),
        list('market', lists.market),
        divider(),
        list('activity', lists.activity),
        text('-# Tiers are kept for good. Counted each hour.'),
      ],
      ACCENT.PDA,
    ),
  ];
}

/**
 * The board pinned in the market channel: posted and pinned once, then edited when its lists change. Answers 1 when it
 * was posted or edited. @param {{ db: any, nowS: number }} ctx @param {any} env @param {any} fetchFn
 */
export async function keepBoard(ctx, env, fetchFn) {
  const channel = marketChannel(env);
  if (!channel || !botOn(env)) return 0;
  const card = body(boardCard(await boardLists(ctx)));
  const hash = fnvHex(JSON.stringify(card.components));
  const [kept, keptHash] = [await stateOf(ctx.db, 'rank_board'), await stateOf(ctx.db, 'rank_board_hash')];
  const [at, msg] = String(kept ?? '').split('/');
  if (msg && at === channel) {
    if (keptHash === hash) return 0;
    const edited = await discordApi(env, fetchFn, 'PATCH', `/channels/${channel}/messages/${msg}`, card);
    if (edited.ok) {
      await keepState(ctx.db, 'rank_board_hash', hash, ctx.nowS);
      return 1;
    }
    if (edited.status !== 404) return 0;
  }
  const posted = await discordApi(env, fetchFn, 'POST', `/channels/${channel}/messages`, card);
  const id = posted.ok ? String(posted.json?.id ?? '') : '';
  if (!SNOWFLAKE_RE.test(id)) return 0;
  await keepState(ctx.db, 'rank_board', `${channel}/${id}`, ctx.nowS);
  await keepState(ctx.db, 'rank_board_hash', hash, ctx.nowS);
  await discordApi(env, fetchFn, 'PUT', `/channels/${channel}/pins/${id}`);
  return 1;
}

/**
 * The ranks' firing: roles given, tiers found, tiers told and the board kept, each step on its own, so one the database
 * or Discord refuses never keeps the others from running. Roles come first, before the firing's heaviest read, for the
 * tiers found by the firings before. A step's failure is kept in discord_state ('rank_error', its step and words) and
 * the firing still fails, so the clock's metrics count it.
 * @param {{ db: any, nowS: number, budget?: () => boolean }} ctx @param {any} env @param {any} fetchFn
 */
export async function rankHour(ctx, env, fetchFn) {
  const more = () => typeof ctx.budget !== 'function' || ctx.budget();
  /** @type {Array<[string, () => Promise<number>]>} */
  const steps = [
    ['roles', () => giveRoles(ctx, env, fetchFn)],
    ['tiers', async () => findTiers(ctx, env, (await countSales(ctx)) && rankToldOn(env))],
    ['told', () => tellTiers(ctx, env, fetchFn)],
    ['board', () => keepBoard(ctx, env, fetchFn)],
  ];
  let n = 0;
  const failed = [];
  for (const [name, step] of steps) {
    if (!more()) break;
    try {
      n += Number(await step()) || 0;
    } catch (e) {
      failed.push(`${name}: ${String(/** @type {any} */ (e)?.message ?? e).slice(0, 240)}`);
    }
  }
  if (!failed.length) return n;
  await keepState(ctx.db, 'rank_error', failed.join(' | '), ctx.nowS).catch(() => {});
  throw new Error(`[ranks] ${failed.join(' | ')}`);
}
