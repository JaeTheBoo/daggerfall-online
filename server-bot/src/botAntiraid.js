// @ts-check
// The raid guard. Joins are counted in the Gateway object's memory; enough inside the window starts raid mode, kept in
// the database so a restart does not end it. In raid mode, each new member is reported, timed out or kicked, and the
// server's verification level can be raised and given back when the clock ends raid mode. Very new accounts can be
// dealt with at any time.

import { durationWords, embed, postTo, snowflakeTime, userLabel } from './botKit.js';

/** Discord's verification level that asks for a verified phone. */
export const VERIFY_HIGH = 3;
/** How long a new account's time-out lasts. */
export const YOUNG_TIMEOUT_S = 86_400;

/** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId */
async function raidOf(ctx, guildId) {
  return ctx.db.prepare('SELECT * FROM raid_mode WHERE guild_id = ?').bind(guildId).first();
}

/**
 * Start raid mode, or lengthen it if it is on. Answers words for whoever started it.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} config @param {number} minutes
 * @param {string} why
 */
export async function startRaid(ctx, guildId, config, minutes, why) {
  const nowS = Math.floor(ctx.now() / 1000);
  const untilS = nowS + minutes * 60;
  // The row is claimed first: of two starts at once (a panel press beside a burst of joins), one starts raid mode
  // and the other lengthens it, and neither fails.
  const claimed = await ctx.db
    .prepare(
      'INSERT INTO raid_mode (guild_id, started_at, until_s, prior_level) VALUES (?, ?, ?, -1) ON CONFLICT(guild_id) DO NOTHING RETURNING guild_id',
    )
    .bind(guildId, nowS, untilS)
    .first();
  if (!claimed) {
    await ctx.db
      .prepare('UPDATE raid_mode SET until_s = MAX(until_s, ?) WHERE guild_id = ?')
      .bind(untilS, guildId)
      .run();
    return { ok: true, message: 'Raid mode was already on; it now lasts longer.' };
  }
  let prior = -1;
  if (config.raiseVerification) {
    const guild = await ctx.rest.get(`/guilds/${guildId}`);
    const level = Number(guild.json?.verification_level);
    if (guild.ok && level < VERIFY_HIGH) {
      const raised = await ctx.rest.patch(
        `/guilds/${guildId}`,
        { verification_level: VERIFY_HIGH },
        { reason: 'Raid mode' },
      );
      if (raised.ok) prior = level;
    }
  }
  if (prior >= 0)
    await ctx.db.prepare('UPDATE raid_mode SET prior_level = ? WHERE guild_id = ?').bind(prior, guildId).run();
  await postTo(ctx.rest, config.alertChannel, {
    embeds: [
      embed({
        title: 'Raid mode on',
        color: 0xb91309,
        description: `${why} For ${durationWords(minutes * 60)}, members who join are ${config.raidAction === 'alert' ? 'reported' : config.raidAction === 'kick' ? 'kicked' : 'timed out'}.`,
        timestamp: ctx.now(),
      }),
    ],
  });
  return { ok: true, message: `Raid mode is on for ${durationWords(minutes * 60)}.` };
}

/** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} config @param {string} why */
export async function endRaid(ctx, guildId, config, why) {
  const on = await raidOf(ctx, guildId);
  if (!on) return { ok: false, message: 'Raid mode is not on.' };
  if (Number(on.prior_level) >= 0) {
    await ctx.rest.patch(
      `/guilds/${guildId}`,
      { verification_level: Number(on.prior_level) },
      { reason: 'Raid mode ended' },
    );
  }
  await ctx.db.prepare('DELETE FROM raid_mode WHERE guild_id = ?').bind(guildId).run();
  await postTo(ctx.rest, config?.alertChannel, {
    embeds: [embed({ title: 'Raid mode off', color: 0x2c7341, description: why, timestamp: ctx.now() })],
  });
  return { ok: true, message: 'Raid mode is off.' };
}

/**
 * Deal with one member: report, time out for `timeoutS`, or kick.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} user @param {string} how
 * @param {number} timeoutS @param {string} reason
 */
async function deal(ctx, guildId, user, how, timeoutS, reason) {
  if (how === 'kick') return ctx.rest.del(`/guilds/${guildId}/members/${user.id}`, { reason });
  if (how === 'timeout') {
    const until = new Date(ctx.now() + timeoutS * 1000).toISOString();
    return ctx.rest.patch(`/guilds/${guildId}/members/${user.id}`, { communication_disabled_until: until }, { reason });
  }
  return { ok: true };
}

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async GUILD_MEMBER_ADD(ctx, data, config) {
    if (data.user?.bot) return;
    const guildId = String(data.guild_id);
    const now = ctx.now();
    const memory = ctx.memory ?? new Map();
    const key = `antiraid:${guildId}`;
    const joins = /** @type {number[]} */ (memory.get(key) ?? []).filter((at) => now - at <= config.joinSeconds * 1000);
    joins.push(now);
    memory.set(key, joins);
    let raid = await raidOf(ctx, guildId);
    if (!raid && joins.length >= config.joinCount) {
      await startRaid(
        ctx,
        guildId,
        config,
        config.raidMinutes,
        `${joins.length} members joined within ${durationWords(config.joinSeconds)}.`,
      );
      raid = await raidOf(ctx, guildId);
    }
    if (raid) {
      const left = Math.max(60, Number(raid.until_s) - Math.floor(now / 1000));
      await deal(ctx, guildId, data.user, config.raidAction, left, 'Raid mode');
      return;
    }
    const ageMs = now - snowflakeTime(String(data.user.id));
    if (config.minAccountDays > 0 && ageMs < config.minAccountDays * 86_400_000) {
      await deal(ctx, guildId, data.user, config.youngAction, YOUNG_TIMEOUT_S, 'A very new account');
      await postTo(ctx.rest, config.alertChannel, {
        embeds: [
          embed({
            title: 'New account joined',
            color: 0xd9a33c,
            description: `${userLabel(data.user)}: the account is ${durationWords(ageMs / 1000)} old.`,
            timestamp: now,
          }),
        ],
      });
    }
  },
};

/** End the raids whose time is up. @param {import('./botKit.js').BotCtx} ctx */
async function minute(ctx) {
  const due = await ctx.db
    .prepare('SELECT guild_id FROM raid_mode WHERE until_s <= ? LIMIT 25')
    .bind(Math.floor(ctx.now() / 1000))
    .all();
  for (const row of due.results ?? []) {
    const found = await ctx.config(String(row.guild_id), 'antiraid');
    await endRaid(ctx, String(row.guild_id), found?.config, 'Its time is up.');
  }
}

/** @type {import('./botRegistry.js').ServerModule} */
export const antiraidModule = {
  id: 'antiraid',
  events,
  minute,
  actions: {
    start: (ctx, guildId, input, actor, config) =>
      startRaid(ctx, guildId, config, Number(input.minutes), `Started by ${actor.name}.`),
    end: (ctx, guildId, input, actor, config) => endRaid(ctx, guildId, config, `Ended by ${actor.name}.`),
  },
};
