// @ts-check
// Voice rooms: joining the hub channel makes the member a voice room of their own, which they may rename and manage,
// and moves them into it. When the last member leaves, the room is deleted. Who sits where is the Gateway's cache.

import { escapeText, fillTemplate } from './botKit.js';

const ROOM_OWNER_BITS = (1n << 4n) | (1n << 20n) | (1n << 24n);
const VOICE = 2;

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async VOICE_STATE_UPDATE(ctx, data, config) {
    const guildId = String(data.guild_id);
    const userId = String(data.user_id);
    const left = data.previous?.channelId ?? '';
    const joined = data.channel_id ? String(data.channel_id) : '';
    if (left && left !== joined) {
      const room = await ctx.db.prepare('SELECT channel_id FROM temp_voice WHERE channel_id = ?').bind(left).first();
      const someone = (ctx.cache?.inVoice(guildId) ?? []).some((seat) => seat.channelId === left);
      if (room && !someone) {
        await ctx.rest.del(`/channels/${left}`, { reason: 'Voice room empty' });
        await ctx.db.prepare('DELETE FROM temp_voice WHERE channel_id = ?').bind(left).run();
      }
    }
    if (!config.hub || joined !== config.hub) return;
    const user = data.member?.user ?? { id: userId };
    const name = fillTemplate(config.name, {
      name: escapeText(String(data.member?.nick || user.global_name || user.username || 'Member')),
    }).slice(0, 100);
    const made = await ctx.rest.post(
      `/guilds/${guildId}/channels`,
      {
        name,
        type: VOICE,
        ...(config.category ? { parent_id: config.category } : {}),
        ...(config.limit ? { user_limit: config.limit } : {}),
        permission_overwrites: [{ id: userId, type: 1, allow: String(ROOM_OWNER_BITS), deny: '0' }],
      },
      { reason: 'Voice room' },
    );
    if (!made.ok) return;
    const roomId = String(made.json.id);
    await ctx.db
      .prepare('INSERT INTO temp_voice (channel_id, guild_id, owner_id, made_at) VALUES (?, ?, ?, ?)')
      .bind(roomId, guildId, userId, Math.floor(ctx.now() / 1000))
      .run();
    await ctx.rest.patch(`/guilds/${guildId}/members/${userId}`, { channel_id: roomId }, { reason: 'Voice room' });
  },
};

/** @type {import('./botRegistry.js').ServerModule} */
export const tempVoiceModule = { id: 'tempvoice', events };
