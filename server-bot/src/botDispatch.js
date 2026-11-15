// @ts-check
// What the bot does with each Gateway event. The snapshot of every server (its name, roles and channels) is kept
// here, so the panel can offer channel and role pickers without asking Discord. Feature modules register their own
// handlers by event name; one that throws is logged and never stops the others.

import { channelOf, readConfig, readSnapshot, roleOf, snapshotOfGuild, writeSnapshot } from './botStore.js';

/** Thread channel types: they come and go constantly and are never a setting's target. */
const THREADS = new Set([10, 11, 12]);
/** How long a module's settings are trusted without a save from the panel, ms. */
export const CONFIG_TTL_MS = 5 * 60_000;

/**
 * @typedef {{ db: any, now: () => number, log?: (line: string) => void }} DispatchDeps
 * @typedef {(type: string, data: any) => Promise<void> | void} Handler
 */

/** @param {DispatchDeps} deps @param {Record<string, Handler[]>} [handlers] */
export function createDispatcher(deps, handlers = {}) {
  const log = deps.log ?? ((line) => console.warn(line));
  /** @type {Map<string, import('./botStore.js').Snapshot>} */
  const snaps = new Map();
  const nowS = () => Math.floor(deps.now() / 1000);
  /** @type {Map<string, { value: any, at: number }>} */
  const configs = new Map();

  // After an eviction the memory is empty and a resumed session sends no GUILD_CREATE, so the stored copy is the base.
  /** @param {string} id */
  async function snapshotFor(id) {
    const hit = snaps.get(id);
    if (hit) return hit;
    const stored = await readSnapshot(deps.db, id);
    if (stored) snaps.set(id, stored);
    return stored;
  }

  /** @param {import('./botStore.js').Snapshot} snap */
  async function save(snap) {
    snap.updatedAt = nowS();
    snaps.set(snap.guildId, snap);
    await writeSnapshot(deps.db, snap);
  }

  /** @type {Record<string, (d: any) => Promise<void>>} */
  const keep = {
    async GUILD_CREATE(data) {
      if (data?.unavailable) return;
      await save(snapshotOfGuild(data, nowS()));
    },
    async GUILD_UPDATE(data) {
      const snap = await snapshotFor(String(data?.id));
      if (!snap) return;
      snap.name = String(data.name ?? snap.name);
      snap.icon = data.icon ? String(data.icon) : null;
      snap.ownerId = String(data.owner_id ?? snap.ownerId);
      if (Array.isArray(data.roles)) snap.roles = data.roles.map(roleOf);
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
      const snap = await snapshotFor(String(data?.guild_id));
      if (!snap) return;
      snap.memberCount++;
      await save(snap);
    },
    async GUILD_MEMBER_REMOVE(data) {
      const snap = await snapshotFor(String(data?.guild_id));
      if (!snap) return;
      snap.memberCount = Math.max(0, snap.memberCount - 1);
      await save(snap);
    },
  };

  return {
    /** @param {string} type @param {any} data */
    async dispatch(type, data) {
      try {
        await keep[type]?.(data);
      } catch (e) {
        log(`[bot] keeping the snapshot on ${type} failed: ${/** @type {any} */ (e)?.message ?? e}`);
      }
      for (const handler of handlers[type] ?? []) {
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
      const key = `${guildId}:${moduleId}`;
      const hit = configs.get(key);
      if (hit && deps.now() - hit.at < CONFIG_TTL_MS) return hit.value;
      const value = await readConfig(deps.db, guildId, moduleId);
      configs.set(key, { value, at: deps.now() });
      return value;
    },
    /** The panel saved a module: its next read comes from the database. @param {string} guildId @param {string} moduleId */
    forget(guildId, moduleId) {
      configs.delete(`${guildId}:${moduleId}`);
    },
  };
}
