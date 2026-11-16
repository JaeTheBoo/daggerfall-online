// @ts-check
// What the bot does with each Gateway event. The snapshot of every server (its name, roles and channels) is kept
// here, so the panel can offer channel and role pickers without asking Discord. So is the cache of what Discord does
// not resend: before an update or a deletion reaches the modules, the event carries `previous`, the message, member
// or voice seat as it was. Modules register handlers by event name; one that throws never stops the others.

import { channelOf, emojisOf, readSnapshot, roleOf, snapshotOfGuild, writeSnapshot } from './botStore.js';
import { createConfigCache } from './botKit.js';

/** A member as the cache keeps it. @param {any} member */
const memberOf = (member) => ({
  nick: String(member.nick ?? ''),
  roles: (Array.isArray(member.roles) ? member.roles : []).map(String),
});
/** Thread channel types: they come and go constantly and are never a setting's target. */
const THREADS = new Set([10, 11, 12]);
/** How long a module's settings are trusted without a save from the panel, ms. */
export const CONFIG_TTL_MS = 5 * 60_000;

/** How often a server's member count alone is written: joins and leaves change it in memory, and it is written at most
 *  this often (and by the Gateway's alarm, flush), never once a join. */
export const COUNT_WRITE_MS = 60_000;

/**
 * @typedef {{ db: any, now: () => number, log?: (line: string) => void, cache?: import('./botCache.js').Cache }} DispatchDeps
 * @typedef {(type: string, data: any) => Promise<void> | void} Handler
 */

/** @param {DispatchDeps} deps @param {Record<string, Handler[]>} [handlers] */
export function createDispatcher(deps, handlers = {}) {
  const log = deps.log ?? ((line) => console.warn(line));
  /** @type {Map<string, import('./botStore.js').Snapshot>} */
  const snaps = new Map();
  const nowS = () => Math.floor(deps.now() / 1000);
  const configs = createConfigCache(deps.db, deps.now, CONFIG_TTL_MS);
  /** @type {Record<string, Handler[]>} */
  const added = { ...handlers };

  // After an eviction the memory is empty and a resumed session sends no GUILD_CREATE, so the stored copy is the base.
  /** @param {string} id */
  async function snapshotFor(id) {
    const hit = snaps.get(id);
    if (hit) return hit;
    const stored = await readSnapshot(deps.db, id);
    if (stored) snaps.set(id, stored);
    return stored;
  }

  /** When each server's snapshot was last written, ms, and the servers whose count has moved since. */
  const written = new Map();
  const dirty = new Set();

  /** @param {import('./botStore.js').Snapshot} snap */
  async function save(snap) {
    snap.updatedAt = nowS();
    snaps.set(snap.guildId, snap);
    written.set(snap.guildId, deps.now());
    dirty.delete(snap.guildId);
    await writeSnapshot(deps.db, snap);
  }

  /** A change to the member count alone: kept in memory, written at most once a COUNT_WRITE_MS. @param {import('./botStore.js').Snapshot} snap */
  async function saveCount(snap) {
    snaps.set(snap.guildId, snap);
    if (deps.now() - (written.get(snap.guildId) ?? 0) >= COUNT_WRITE_MS) await save(snap);
    else dirty.add(snap.guildId);
  }

  /** @type {Record<string, (d: any) => Promise<void>>} */
  const keep = {
    async GUILD_CREATE(data) {
      if (data?.unavailable) return;
      await save(snapshotOfGuild(data, nowS()));
      const guildId = String(data.id);
      // The server arrives with everyone in voice now: whoever the cache holds beyond that left while the bot was away,
      // and everyone's time counts from now, so none is paid for an outage.
      const states = (Array.isArray(data.voice_states) ? data.voice_states : []).filter((state) => state.channel_id);
      const present = new Set(states.map((state) => String(state.user_id)));
      for (const held of deps.cache?.inVoice(guildId) ?? []) {
        if (!present.has(held.userId)) deps.cache?.dropVoice(guildId, held.userId);
      }
      for (const state of states)
        deps.cache?.putVoice(guildId, String(state.user_id), String(state.channel_id), deps.now());
      for (const member of Array.isArray(data.members) ? data.members : []) {
        if (member.user?.id) deps.cache?.putMember(guildId, String(member.user.id), memberOf(member));
      }
    },
    async GUILD_UPDATE(data) {
      const snap = await snapshotFor(String(data?.id));
      if (!snap) return;
      snap.name = String(data.name ?? snap.name);
      snap.icon = data.icon ? String(data.icon) : null;
      snap.ownerId = String(data.owner_id ?? snap.ownerId);
      if (Array.isArray(data.roles)) snap.roles = data.roles.map(roleOf);
      if (Array.isArray(data.emojis)) snap.emojis = emojisOf(data.emojis);
      await save(snap);
    },
    async GUILD_DELETE(data) {
      // `unavailable` means a Discord outage, not that the bot left.
      if (data?.unavailable) return;
      const snap = await snapshotFor(String(data?.id));
      if (!snap) return;
      snap.present = false;
      await save(snap);
    },
    async GUILD_EMOJIS_UPDATE(data) {
      const snap = await snapshotFor(String(data?.guild_id));
      if (!snap) return;
      snap.emojis = emojisOf(data.emojis);
      await save(snap);
    },
    async GUILD_ROLE_CREATE(data) {
      const snap = await snapshotFor(String(data?.guild_id));
      if (!snap || !data.role) return;
      snap.roles = [...snap.roles.filter((role) => role.id !== String(data.role.id)), roleOf(data.role)];
      await save(snap);
    },
    async GUILD_ROLE_UPDATE(data) {
      await keep.GUILD_ROLE_CREATE(data);
    },
    async GUILD_ROLE_DELETE(data) {
      const snap = await snapshotFor(String(data?.guild_id));
      if (!snap) return;
      snap.roles = snap.roles.filter((role) => role.id !== String(data.role_id));
      await save(snap);
    },
    async CHANNEL_CREATE(data) {
      if (!data?.guild_id || THREADS.has(Number(data.type))) return;
      const snap = await snapshotFor(String(data.guild_id));
      if (!snap) return;
      snap.channels = [...snap.channels.filter((channel) => channel.id !== String(data.id)), channelOf(data)];
      await save(snap);
    },
    async CHANNEL_UPDATE(data) {
      await keep.CHANNEL_CREATE(data);
    },
    async CHANNEL_DELETE(data) {
      if (!data?.guild_id) return;
      const snap = await snapshotFor(String(data.guild_id));
      if (!snap) return;
      snap.channels = snap.channels.filter((channel) => channel.id !== String(data.id));
      await save(snap);
    },
    async GUILD_MEMBER_ADD(data) {
      if (data?.user?.id) deps.cache?.putMember(String(data.guild_id), String(data.user.id), memberOf(data));
      const snap = await snapshotFor(String(data?.guild_id));
      if (!snap) return;
      snap.memberCount++;
      await saveCount(snap);
    },
    async GUILD_MEMBER_UPDATE(data) {
      if (!data?.user?.id) return;
      data.previous = deps.cache?.getMember(String(data.guild_id), String(data.user.id)) ?? null;
      deps.cache?.putMember(String(data.guild_id), String(data.user.id), memberOf(data));
    },
    async GUILD_MEMBER_REMOVE(data) {
      if (data?.user?.id) {
        data.previous = deps.cache?.getMember(String(data.guild_id), String(data.user.id)) ?? null;
        deps.cache?.dropMember(String(data.guild_id), String(data.user.id));
      }
      const snap = await snapshotFor(String(data?.guild_id));
      if (!snap) return;
      snap.memberCount = Math.max(0, snap.memberCount - 1);
      await saveCount(snap);
    },
    async VOICE_STATE_UPDATE(data) {
      if (!data?.guild_id || !data.user_id) return;
      const guildId = String(data.guild_id);
      const userId = String(data.user_id);
      const before = deps.cache?.getVoice(guildId, userId) ?? null;
      data.previous = before;
      if (!data.channel_id) deps.cache?.dropVoice(guildId, userId);
      else if (before?.channelId !== String(data.channel_id))
        deps.cache?.putVoice(guildId, userId, String(data.channel_id), deps.now());
    },
    // A message's words are kept only where the logs module is on: chat is not stored where no one asked for it.
    async MESSAGE_CREATE(data) {
      if (!data?.guild_id || !deps.cache || data.webhook_id) return;
      const logs = await configs.get(String(data.guild_id), 'logs');
      if (!logs?.enabled) return;
      deps.cache.putMessage({
        id: String(data.id),
        guildId: String(data.guild_id),
        channelId: String(data.channel_id),
        authorId: String(data.author?.id ?? ''),
        author: String(data.author?.global_name || data.author?.username || ''),
        content: String(data.content ?? ''),
        files: (Array.isArray(data.attachments) ? data.attachments : []).map((file) =>
          String(file.url ?? file.filename ?? ''),
        ),
        at: deps.now(),
      });
    },
    async MESSAGE_UPDATE(data) {
      if (!data?.id || !deps.cache) return;
      data.previous = deps.cache.getMessage(String(data.id));
      if (data.previous && typeof data.content === 'string') deps.cache.editMessage(String(data.id), data.content);
    },
    async MESSAGE_DELETE(data) {
      if (!data?.id || !deps.cache) return;
      data.previous = deps.cache.getMessage(String(data.id));
      deps.cache.dropMessage(String(data.id));
    },
    async MESSAGE_DELETE_BULK(data) {
      if (!Array.isArray(data?.ids) || !deps.cache) return;
      data.previous = data.ids.map((/** @type {string} */ id) => deps.cache?.getMessage(String(id))).filter(Boolean);
      for (const id of data.ids) deps.cache.dropMessage(String(id));
    },
  };

  return {
    /** Write the counts that moved since their last write. */
    async flush() {
      for (const id of [...dirty]) {
        const snap = snaps.get(id);
        if (snap) await save(snap);
        else dirty.delete(id);
      }
    },
    /** @param {string} type @param {any} data */
    async dispatch(type, data) {
      try {
        await keep[type]?.(data);
      } catch (e) {
        log(`[bot] keeping the snapshot on ${type} failed: ${/** @type {any} */ (e)?.message ?? e}`);
      }
      for (const handler of added[type] ?? []) {
        try {
          await handler(type, data);
        } catch (e) {
          log(`[bot] a ${type} handler failed: ${/** @type {any} */ (e)?.message ?? e}`);
        }
      }
    },
    /**
     * A module's settings in a server, read once and kept until the panel saves them or they grow old.
     * @param {string} guildId @param {string} moduleId
     */
    async config(guildId, moduleId) {
      return configs.get(guildId, moduleId);
    },
    /** The panel saved a module: its next read comes from the database. @param {string} guildId @param {string} moduleId */
    forget(guildId, moduleId) {
      configs.forget(guildId, moduleId);
    },
    /** A server's snapshot, from memory when the Gateway has it. @param {string} guildId */
    snapshot(guildId) {
      return snapshotFor(guildId);
    },
    /** Add handlers by event name, after the ones already there. @param {Record<string, Handler[]>} more */
    use(more) {
      for (const [type, list] of Object.entries(more)) added[type] = [...(added[type] ?? []), ...list];
    },
  };
}
