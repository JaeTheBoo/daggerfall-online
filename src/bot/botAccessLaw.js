// @ts-check
// Who may do what in the bot's panel. A member's level comes from their own Discord permissions in the server, so
// the panel never grants more than Discord already does, plus any roles the owners granted panel access to.

/** Discord's permission bits the panel reads. Permissions are 64-bit, so they are BigInts. */
export const PERM = Object.freeze({
  KICK_MEMBERS: 1n << 1n,
  BAN_MEMBERS: 1n << 2n,
  ADMINISTRATOR: 1n << 3n,
  MANAGE_CHANNELS: 1n << 4n,
  MANAGE_GUILD: 1n << 5n,
  VIEW_AUDIT_LOG: 1n << 7n,
  VIEW_CHANNEL: 1n << 10n,
  SEND_MESSAGES: 1n << 11n,
  MANAGE_MESSAGES: 1n << 13n,
  EMBED_LINKS: 1n << 14n,
  ATTACH_FILES: 1n << 15n,
  READ_MESSAGE_HISTORY: 1n << 16n,
  MENTION_EVERYONE: 1n << 17n,
  ADD_REACTIONS: 1n << 6n,
  MOVE_MEMBERS: 1n << 24n,
  MANAGE_NICKNAMES: 1n << 27n,
  MANAGE_ROLES: 1n << 28n,
  MANAGE_WEBHOOKS: 1n << 29n,
  MANAGE_GUILD_EXPRESSIONS: 1n << 30n,
  MANAGE_THREADS: 1n << 34n,
  MODERATE_MEMBERS: 1n << 40n,
  ALL: (1n << 53n) - 1n,
});

/** The panel's levels, lowest first. Each includes every level below it. */
export const LEVELS = Object.freeze(['none', 'viewer', 'moderator', 'manager', 'owner']);
/** @typedef {'none' | 'viewer' | 'moderator' | 'manager' | 'owner'} Level */

/** @param {Level} have @param {Level} need */
export const atLeast = (have, need) => LEVELS.indexOf(have) >= LEVELS.indexOf(need);

/** @param {unknown} value */
const bits = (value) => {
  try {
    return typeof value === 'string' || typeof value === 'number' ? BigInt(value) : 0n;
  } catch {
    return 0n;
  }
};

/**
 * A member's permissions in the server, as Discord computes them before channel overwrites: the @everyone role's
 * (whose id is the server's) and each of the member's roles', and everything for an administrator or the owner.
 * @param {{ id: string, owner_id: string, roles: ReadonlyArray<{ id: string, permissions: string }> }} guild
 * @param {{ user_id: string, roles: ReadonlyArray<string> }} member
 */
export function basePermissions(guild, member) {
  if (member.user_id === guild.owner_id) return PERM.ALL;
  const byId = new Map(guild.roles.map((role) => [role.id, bits(role.permissions)]));
  let perms = byId.get(guild.id) ?? 0n;
  for (const id of member.roles) perms |= byId.get(id) ?? 0n;
  return (perms & PERM.ADMINISTRATOR) !== 0n ? PERM.ALL : perms;
}

const MOD_BITS = PERM.KICK_MEMBERS | PERM.BAN_MEMBERS | PERM.MODERATE_MEMBERS | PERM.MANAGE_MESSAGES;

/**
 * A member's panel level.
 * @param {{ id: string, owner_id: string, roles: ReadonlyArray<{ id: string, permissions: string }> }} guild
 * @param {{ user_id: string, roles: ReadonlyArray<string> }} member
 * @param {{ owners?: ReadonlyArray<string>, grants?: ReadonlyArray<{ role: string, level: string }> }} [extra]
 *   `owners` the user ids the deploy names as the bot's owners; `grants` the panel's role grants.
 * @returns {Level}
 */
export function levelOf(guild, member, extra = {}) {
  if (member.user_id === guild.owner_id || (extra.owners ?? []).includes(member.user_id)) return 'owner';
  const perms = basePermissions(guild, member);
  /** @type {Level} */
  let level = 'none';
  if ((perms & (PERM.ADMINISTRATOR | PERM.MANAGE_GUILD)) !== 0n) level = 'manager';
  else if ((perms & MOD_BITS) !== 0n) level = 'moderator';
  else if ((perms & PERM.VIEW_AUDIT_LOG) !== 0n) level = 'viewer';
  // A grant can raise a member to manager at most: owner stays the server owner's and the deploy's to give.
  for (const grant of extra.grants ?? []) {
    if (!member.roles.includes(grant.role) || grant.level === 'owner' || !LEVELS.includes(grant.level)) continue;
    if (!atLeast(level, /** @type {Level} */ (grant.level))) level = /** @type {Level} */ (grant.level);
  }
  return level;
}

/** @param {bigint} have @param {bigint} need */
export const hasAll = (have, need) => (have & need) === need;

/** Why a role may not be named in a module's settings, in the person's words. */
export const ROLE_REFUSALS = Object.freeze({
  missing: 'A role named here is not in the server.',
  managed: 'A role named here belongs to Discord or an app, so no one can be given it.',
  permission: 'You need Manage Roles to name a role here.',
  above: 'You can name only roles below your highest role.',
});

/**
 * Discord's own rule for giving a role, held for every role a person names in the bot's settings: the role is the
 * server's own and can be given, the person holds Manage Roles, and it sits below their highest role. The server's
 * owner, and the bot's owners (`owner`), are held only to the first. Answers the first role refused and why, or null.
 * @param {{ id: string, owner_id: string, roles: ReadonlyArray<{ id: string, permissions: string, position: number, managed: boolean }> }} guild
 * @param {{ user_id: string, roles: ReadonlyArray<string> }} member @param {ReadonlyArray<string>} roleIds
 * @param {{ owner?: boolean }} [opts] @returns {{ role: string, why: keyof typeof ROLE_REFUSALS } | null}
 */
export function roleRefusal(guild, member, roleIds, { owner = false } = {}) {
  const byId = new Map(guild.roles.map((role) => [role.id, role]));
  for (const id of roleIds) {
    const role = byId.get(id);
    if (!role) return { role: id, why: 'missing' };
    if (role.managed || id === guild.id) return { role: id, why: 'managed' };
  }
  if (owner || member.user_id === guild.owner_id || roleIds.length === 0) return null;
  if (!hasAll(basePermissions(guild, member), PERM.MANAGE_ROLES)) return { role: roleIds[0], why: 'permission' };
  const top = Math.max(0, ...member.roles.map((id) => byId.get(id)?.position ?? 0));
  const above = roleIds.find((id) => (byId.get(id)?.position ?? 0) >= top);
  return above ? { role: above, why: 'above' } : null;
}

/** The names of the bits in `need` that `have` lacks, for a setup check's words. @param {bigint} have @param {bigint} need */
export function missing(have, need) {
  return Object.entries(PERM)
    .filter(([name, bit]) => name !== 'ALL' && (need & bit) !== 0n && (have & bit) === 0n)
    .map(([name]) => name);
}
