// @ts-check
// The staff site's way in. An Admin (on the beta, the Discord role Project Lead or Lead Developer), or a member of a
// staff position (Manager, Moderator, Event Team, Developer: staffAccess.js), signs in through Discord on the staff
// site itself (discordLogin.js staffDiscordSignIn), and the one-time pass the browser came back to that site with
// opens a staff session. No game session opens it, so nothing a script reads on the game's own
// pages trades for one. The session rides a key row of its own that holds no public key, so no extension signature
// opens it, and an owner who forgets that key shuts this door for the account as a forgotten extension key stays shut.
import { staffRole, openStaff, refused, auditRoleOf, DISCORD_DOOR_KEY_PREFIX } from './staff.js';
import { isBanned } from './sanctions.js';
import { claudeHandle } from './claudeStaff.js';
import { mintId } from './accounts.js';
import { staffDoorAccess } from './staffAccess.js';
import { staffDiscordSignIn, STAFF_DISCORD_START_PATH, STAFF_DISCORD_FINISH_PATH } from './discordLogin.js';

/** The door's two routes, answered before any staff session (staff.js staffRoute). */
export const STAFF_DISCORD_ROUTES = Object.freeze([STAFF_DISCORD_START_PATH, STAFF_DISCORD_FINISH_PATH]);
/** The label its key row shows in the staff's own list of keys. */
export const DISCORD_DOOR_KEY_LABEL = 'Discord sign-in (staff site)';

/**
 * The key row's `pub` for an account under a handle. It is no base64url key (the colons), so the extension's
 * signature check reads it as no key at all, and a rename makes a new row as a new handle needs a new key.
 * @param {string} playerId @param {string} handleLowercase
 */
export const discordDoorKeyOf = (playerId, handleLowercase) => `${DISCORD_DOOR_KEY_PREFIX}${playerId}:${handleLowercase}`;

/**
 * POST /v1/staff/discord/start `{ challenge }` -> `{ state, url }`; POST /v1/staff/discord/finish
 * `{ state, verifier, pass }` -> `{ pending }` until Discord answered, then /v1/staff/login's answer:
 * `{ session, role, positions, grants, handle, owner, idleS, expiresAt, keyId }`, `role` 'admin' or 'staff' (a
 * position's). Refusals: Discord's own words, `staff-admin` as a backstop (a Moderator here holds a position), and
 * `staff-login` for no staff, a banned account, the suggestions account, no Discord sign-in, or its key forgotten.
 * @param {any} ctx @param {any} env @param {string} path @param {any} body @param {string} ip
 */
export async function staffDiscordDoor(ctx, env, path, body, ip) {
  const said = await staffDiscordSignIn(ctx, env, path, body, ip);
  if (path === STAFF_DISCORD_START_PATH || !('player' in said)) return said;
  const player = said.player;
  const handleLowercase = String(player?.handle_lc ?? player?.handle ?? '').toLowerCase();
  if (!handleLowercase || typeof player?.handle !== 'string') return { error: 'staff-login' };
  // the suggestions account (claudeStaff.js) only writes, and is never signed in to the staff tools by any door
  if (handleLowercase === claudeHandle(env).toLowerCase()) return { error: 'staff-login' };
  const access = staffDoorAccess(player, env);
  if (!access) {
    const role = staffRole(player, env);
    if (!role) return { error: 'staff-login' };
    await refused(ctx, player, role, 'discord-door-moderator');
    return { error: 'staff-admin' };
  }
  const auditRole = auditRoleOf(access.role, access.positions);
  const { db, rand, nowS } = ctx;
  if (isBanned(player, nowS)) return refused(ctx, player, auditRole, 'banned');
  const pub = discordDoorKeyOf(player.id, handleLowercase);
  await db
    .prepare(
      `INSERT INTO staff_keys (id, player_id, handle_lc, pub, label, created_at, last_ts, last_used) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?6)
       ON CONFLICT(pub) DO UPDATE SET last_used = ?6 WHERE revoked_at IS NULL`,
    )
    .bind(mintId(rand), player.id, handleLowercase, pub, DISCORD_DOOR_KEY_LABEL, nowS)
    .run();
  // a forgotten row stays forgotten: the insert above made no new one, so this finds none
  const key = await db
    .prepare('SELECT id FROM staff_keys WHERE pub = ?1 AND player_id = ?2 AND handle_lc = ?3 AND revoked_at IS NULL')
    .bind(pub, player.id, handleLowercase)
    .first();
  if (!key) return refused(ctx, player, auditRole, 'key');
  return openStaff(ctx, env, player, access.role, { keyId: String(key.id), act: 'login', detail: { door: 'discord' }, access });
}
