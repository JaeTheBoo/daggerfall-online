// @ts-check
// Stat channels: channel names that show live numbers. Discord lets a channel be renamed twice in ten minutes, so the
// clock updates every ten minutes, and only a name that changed.

import { fillTemplate } from './botKit.js';

/** The minute of each ten when the counters are updated. */
export const STATS_MINUTE = 3;

/** The numbers a counter can show, from the server's snapshot. @param {import('./botStore.js').Snapshot} snap */
export const statsOf = (snap) => ({
  members: snap.memberCount,
  roles: Math.max(0, snap.roles.length - 1),
  channels: snap.channels.length,
});

/** @param {import('./botKit.js').BotCtx} ctx */
async function minute(ctx) {
  if (new Date(ctx.now()).getUTCMinutes() % 10 !== STATS_MINUTE) return;
  const servers = await ctx.db
    .prepare("SELECT guild_id FROM guild_config WHERE module = 'stats' AND enabled = 1")
    .all();
  for (const server of servers.results ?? []) {
    const guildId = String(server.guild_id);
    const config = (await ctx.config(guildId, 'stats'))?.config;
    const snap = await ctx.snapshot(guildId);
    if (!config || !snap) continue;
    const numbers = statsOf(snap);
    for (const counter of config.counters ?? []) {
      if (!counter.channel) continue;
      const name = fillTemplate(counter.name, numbers).slice(0, 100);
      const current = snap.channels.find((channel) => channel.id === counter.channel)?.name;
      if (current !== name) await ctx.rest.patch(`/channels/${counter.channel}`, { name }, { reason: 'Stat channel' });
    }
  }
}

/** @type {import('./botRegistry.js').ServerModule} */
export const statsModule = { id: 'stats', minute };
