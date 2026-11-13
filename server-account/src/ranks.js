// @ts-check
// The ranks, counted and granted each hour (pdaClock.js). The market's silver sold to other players is counted a window
// of sales at a time into rank_tally; activity is players.played_s. A tier reached is kept for good: it is told in the
// market channel, the tier's Discord role is given to a linked player, and the board pinned there is redrawn. Tiers
// found while the count is still catching up on old sales are kept quietly, so the first hours do not flood the channel.
import { RANK_TRACKS, RANK_TRACK_KEYS, RANK_TIER_COLOURS, rankThresholds, tierOf, rankTitle } from '../../src/net/rankLaw.js';
import { discordApi, botOn } from './pdaDiscordApi.js';
import { stateOf, keepState, serverOf } from './pdaTerminal.js';
import { body, container, text, divider, md, ACCENT } from './pdaUi.js';
import { fnvHex } from './pdaPng.js';
import { displayName } from './accounts.js';
import { isBanned } from './sanctions.js';

/** A window of sales counted at once, s: while catching up on old sales, an hour counts at most this much of them. */
export const RANK_WINDOW_S = 7 * 86400;
/** Sales younger than this wait for the next hour, so a sale written in the hour's own second is never missed. */
export const RANK_SETTLE_S = 120;
/** The count is live once every table is counted to within this of now, s. */
export const RANK_LIVE_S = 3 * 3600;
/** Tier-ups found in an hour, each track. */
export const RANK_FOUND_MAX = 200;
/** Tier-ups told in one post. */
export const RANK_TOLD_MAX = 10;
/** Members given a role in an hour: each is one or two calls to Discord. */
export const RANK_ROLES_MAX = 10;
/** Names each list on the board shows. */
export const RANK_BOARD_TOP = 10;

const SNOWFLAKE_RE = /^\d{5,25}$/;
/** Discord's codes: a member not in the server, a role deleted. */
const UNKNOWN_MEMBER = 10007;
const UNKNOWN_ROLE = 10011;

/** Silver sold to other players: each table's first row, and its sales in a window of time by seller. */
export const RANK_SALES = Object.freeze([
  Object.freeze({
    key: 'sales',
    first: "SELECT MIN(at) AS t FROM market_sales WHERE currency = 'marks'",
    sum: "SELECT seller AS p, SUM(total) AS s FROM market_sales WHERE at > ?1 AND at <= ?2 AND currency = 'marks' GROUP BY seller",
  }),
  Object.freeze({
    key: 'fills',
    first: 'SELECT MIN(at) AS t FROM market_fills',
    sum: 'SELECT filler AS p, SUM(units * price) AS s FROM market_fills WHERE at > ?1 AND at <= ?2 GROUP BY filler',
  }),
  Object.freeze({
    key: 'auctions',
    first: "SELECT MIN(closed_at) AS t FROM market_auctions WHERE state = 'sold'",
    sum: "SELECT seller AS p, SUM(high) AS s FROM market_auctions WHERE state = 'sold' AND high IS NOT NULL AND closed_at > ?1 AND closed_at <= ?2 GROUP BY seller",
  }),
]);

/** The channel the board and the tier-ups go to, or null. @param {any} env */
export const marketChannel = (env) => {
  const c = String(env?.DISCORD_MARKET_CHANNEL ?? '').trim();
  return SNOWFLAKE_RE.test(c) ? c : null;
};
/** Each track's thresholds in its points: activity's hours as seconds played, the market's silver. @param {any} env */
export const rankThresholdsOf = (env) => ({
  activity: rankThresholds('activity', env?.RANK_ACTIVITY_HOURS).map((h) => h * 3600),
  market: rankThresholds('market', env?.RANK_MARKET_SILVER),
});
const num = (/** @type {number} */ n) => Math.floor(n).toLocaleString('en-US');
/** A track's points as a board says them. @param {string} track @param {number} points */
export const pointsWords = (track, points) =>
  track === 'activity' ? `${num(points / 3600)} hours played` : `${num(points)} silver sold`;

const markOf = async (/** @type {any} */ db, /** @type {string} */ key) => {
  const v = (await db.prepare('SELECT value FROM rank_state WHERE key = ?1').bind(key).first())?.value;
  return v === undefined || v === null ? null : Number(v);
};

/**
 * Silver sold, counted: each table's next window into rank_tally, its mark moved in the same transaction and only
 * from where this hour read it, so a window is never counted twice. Answers whether every table is counted to within
 * RANK_LIVE_S of now. @param {{ db: any, nowS: number }} ctx
 */
export async function countSales(ctx) {
  const until = ctx.nowS - RANK_SETTLE_S;
  let live = true;
  for (const src of RANK_SALES) {
    const key = `count:${src.key}`;
    let from = await markOf(ctx.db, key);
    if (from === null) {
      const t = (await ctx.db.prepare(src.first).first())?.t;
      const first = t === null || t === undefined ? until : Math.min(Number(t) - 1, until); // no sales yet: count from now
      await ctx.db.prepare('INSERT OR IGNORE INTO rank_state (key, value) VALUES (?1, ?2)').bind(key, first).run();
      from = /** @type {number} */ (await markOf(ctx.db, key));
    }
    const to = Math.min(until, from + RANK_WINDOW_S);
    if (to > from)
      await ctx.db.batch([
        ctx.db.prepare('UPDATE rank_state SET value = ?2 WHERE key = ?1 AND value = ?3').bind(key, to, from),
        ctx.db
          .prepare(
            `INSERT INTO rank_tally (player_id, track, points) SELECT p, 'market', s FROM (${src.sum})
             WHERE changes() = 1 AND s > 0 AND p IN (SELECT id FROM players)
             ON CONFLICT (player_id, track) DO UPDATE SET points = points + excluded.points`,
          )
          .bind(from, to),
      ]);
    if (to < until - RANK_LIVE_S) live = false;
  }
  return live;
}

/** Accounts past their next tier on a track: registered ones, their points and the tier they hold. */
const PAST_NEXT = Object.freeze({
  activity: `SELECT p.id AS id, p.played_s AS pts FROM players p
    LEFT JOIN rank_tiers t ON t.player_id = p.id AND t.track = 'activity'
    WHERE p.handle IS NOT NULL AND p.played_s >= ?1 AND COALESCE(t.tier, 0) < 3
      AND p.played_s >= CASE COALESCE(t.tier, 0) WHEN 0 THEN ?1 WHEN 1 THEN ?2 ELSE ?3 END
    LIMIT ?4`,
  market: `SELECT r.player_id AS id, r.points AS pts FROM rank_tally r
    JOIN players p ON p.id = r.player_id
    LEFT JOIN rank_tiers t ON t.player_id = r.player_id AND t.track = 'market'
    WHERE r.track = 'market' AND p.handle IS NOT NULL AND r.points >= ?1 AND COALESCE(t.tier, 0) < 3
      AND r.points >= CASE COALESCE(t.tier, 0) WHEN 0 THEN ?1 WHEN 1 THEN ?2 ELSE ?3 END
    LIMIT ?4`,
});

/**
 * Tiers reached, kept: each account past its next tier holds the highest it has reached, never less. Found while the
 * count is catching up, it is kept as told, so it is not announced. Answers how many changed.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {boolean} live
 */
export async function findTiers(ctx, env, live) {
  const th = rankThresholdsOf(env);
  let n = 0;
  for (const track of RANK_TRACK_KEYS) {
    const t = th[track];
    const rows = (await ctx.db.prepare(PAST_NEXT[track]).bind(t[0], t[1], t[2], RANK_FOUND_MAX).all()).results ?? [];
    if (!rows.length) continue;
    await ctx.db.batch(
      rows.map((/** @type {any} */ r) =>
        ctx.db
          .prepare(
            `INSERT INTO rank_tiers (player_id, track, tier, at, told) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (player_id, track) DO UPDATE SET tier = excluded.tier, at = excluded.at, told = excluded.told
             WHERE excluded.tier > rank_tiers.tier`,
          )
          .bind(r.id, track, tierOf(Number(r.pts), t), ctx.nowS, live ? 0 : 1),
      ),
    );
    n += rows.length;
  }
  return n;
}

/**
 * Tier-ups told in the market channel, a few to a post, the oldest first. A banned account's is kept as told, unsaid.
 * Answers how many were told. @param {{ db: any, nowS: number }} ctx @param {any} env @param {any} fetchFn
 */
export async function tellTiers(ctx, env, fetchFn) {
  const channel = marketChannel(env);
  if (!channel || !botOn(env)) return 0;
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
  const th = rankThresholdsOf(env);
  const shown = rows.filter((/** @type {any} */ r) => !isBanned(r, ctx.nowS));
  if (shown.length) {
    const lines = shown.map((/** @type {any} */ r) => {
      const track = /** @type {import('../../src/net/rankLaw.js').RankTrack} */ (r.rank_track);
      const need = th[track][r.rank_tier - 1];
      return `**${md(displayName(r), 40)}** reached **${rankTitle(track, r.rank_tier)}** (${pointsWords(track, need)}).`;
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
    rows.map((/** @type {any} */ r) =>
      ctx.db.prepare('UPDATE rank_tiers SET told = 1 WHERE player_id = ?1 AND track = ?2').bind(r.rank_pid, r.rank_track),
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
        if (!list.ok) return null;
        roles = Array.isArray(list.json) ? list.json : [];
      }
      const name = rankTitle(track, tier);
      let id = String(roles.find((r) => r?.name === name)?.id ?? '');
      if (!SNOWFLAKE_RE.test(id)) {
        const made = await discordApi(env, fetchFn, 'POST', `/guilds/${guild}/roles`, {
          name,
          color: RANK_TIER_COLOURS[tier - 1],
          hoist: false,
          mentionable: false,
          permissions: '0',
        });
        id = String(made.ok ? (made.json?.id ?? '') : '');
        if (!SNOWFLAKE_RE.test(id)) return null;
      }
      await keepState(ctx.db, key, id, ctx.nowS);
      ids.set(key, id);
    }
  return { guild, ids };
}

/**
 * Each linked player's highest tier role on each track, given once: the lower one the bot gave before is taken back.
 * A player not in the server is kept as given, so the bot does not ask every hour. Answers how many were given.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {any} fetchFn
 */
export async function giveRoles(ctx, env, fetchFn) {
  if (!botOn(env)) return 0;
  const rows =
    (
      await ctx.db
        .prepare(
          `SELECT l.discord_id AS d, t.track AS track, t.tier AS tier, r.tier AS had FROM rank_tiers t
           JOIN discord_links l ON l.player_id = t.player_id
           LEFT JOIN rank_roles r ON r.discord_id = l.discord_id AND r.track = t.track
           WHERE r.tier IS NULL OR r.tier <> t.tier LIMIT ?1`,
        )
        .bind(RANK_ROLES_MAX)
        .all()
    ).results ?? [];
  if (!rows.length) return 0;
  const roles = await rankRoleIds(ctx, env, fetchFn);
  if (!roles) return 0;
  let n = 0;
  for (const r of /** @type {any[]} */ (rows)) {
    const member = `/guilds/${roles.guild}/members/${r.d}/roles`;
    const put = await discordApi(env, fetchFn, 'PUT', `${member}/${roles.ids.get(roleKey(r.track, r.tier))}`);
    if (!put.ok && put.code === UNKNOWN_ROLE) {
      await ctx.db.prepare('DELETE FROM discord_state WHERE key = ?1').bind(roleKey(r.track, r.tier)).run(); // made again next hour
      break;
    }
    if (!put.ok && put.code !== UNKNOWN_MEMBER) break; // Discord away, or the bot lacks Manage Roles: next hour
    if (put.ok && r.had && r.had !== r.tier)
      await discordApi(env, fetchFn, 'DELETE', `${member}/${roles.ids.get(roleKey(r.track, r.had))}`);
    await ctx.db
      .prepare(
        `INSERT INTO rank_roles (discord_id, track, tier, at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (discord_id, track) DO UPDATE SET tier = excluded.tier, at = excluded.at`,
      )
      .bind(r.d, r.track, r.tier, ctx.nowS)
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
  const keep = (/** @type {any[]} */ rows) => rows.filter((r) => !isBanned(r, ctx.nowS)).slice(0, RANK_BOARD_TOP);
  return { market: keep(market), activity: keep(activity) };
}

/** The board's card. @param {{ market: any[], activity: any[] }} lists */
export function boardCard(lists) {
  const list = (/** @type {import('../../src/net/rankLaw.js').RankTrack} */ track, /** @type {any[]} */ rows) => {
    const lines = rows.map(
      (r, i) =>
        `${i + 1}. **${md(displayName(r), 40)}** · ${pointsWords(track, Number(r.rank_points))}${r.rank_tier ? ` · ${rankTitle(track, r.rank_tier)}` : ''}`,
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
    const r = await discordApi(env, fetchFn, 'PATCH', `/channels/${channel}/messages/${msg}`, card);
    if (r.ok) {
      await keepState(ctx.db, 'rank_board_hash', hash, ctx.nowS);
      return 1;
    }
    if (r.status !== 404) return 0;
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
 * The hour's ranks: sales counted, tiers found, told, roles given and the board kept, each while the firing's share of
 * statements lasts. @param {{ db: any, nowS: number, budget?: () => boolean }} ctx @param {any} env @param {any} fetchFn
 */
export async function rankHour(ctx, env, fetchFn) {
  const more = () => typeof ctx.budget !== 'function' || ctx.budget();
  const caughtUp = await countSales(ctx);
  if (caughtUp && (await markOf(ctx.db, 'live')) === null)
    await ctx.db.prepare("INSERT OR IGNORE INTO rank_state (key, value) VALUES ('live', ?1)").bind(ctx.nowS).run();
  const live = (await markOf(ctx.db, 'live')) !== null;
  let n = await findTiers(ctx, env, live);
  if (more()) n += await tellTiers(ctx, env, fetchFn);
  if (more()) n += await giveRoles(ctx, env, fetchFn);
  if (more()) n += await keepBoard(ctx, env, fetchFn);
  return n;
}
