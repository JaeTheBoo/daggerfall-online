// @ts-check
// The staff page's way in on the beta: an Admin (on the beta, the Discord role Aedra) opens a staff session from its
// own game sign-in, so the page can read characters and act on them and on events. The panel's own sign-in asks a
// password and a key its extension holds, because a game session lives a year in a browser. This door trades that lock
// for the beta's Discord-only sign-in, so it is shut unless STAFF_GAME_DOOR is `on`, live never sets it, and it opens
// for Admins alone: staff.js staffSession refuses its session the moment the account is no Admin, on every request.
// It rides a key row of its own that holds no public key, so no signature ever opens it, and an owner who forgets that
// key shuts this door for the account as a forgotten extension key stays shut.
import { staffRole, openStaff, staffDiscordRefusal, GAME_DOOR_KEY_PREFIX } from './staff.js';
import { claudeHandle } from './claudeStaff.js';
import { mintId } from './accounts.js';

/** The door: a POST carrying the account's own game session in `Authorization: Bearer`. */
export const STAFF_GAME_DOOR_PATH = '/v1/staff/game-door';

/** The label its key row shows in the staff's own list of keys. */
export const GAME_DOOR_KEY_LABEL = 'game sign-in (staff page)';

/** Whether the door is open: STAFF_GAME_DOOR is `on`. Any other word, or none, keeps it shut. @param {any} env */
export const gameDoorOpen = (env) =>
  String(env?.STAFF_GAME_DOOR ?? '')
    .trim()
    .toLowerCase() === 'on';

/**
 * The key row's `pub` for an account under a handle. It is no base64url key (the colons), so the extension's
 * signature check reads it as no key at all, and a rename makes a new row as a new handle needs a new key.
 * @param {string} playerId @param {string} handleLowercase
 */
export const gameDoorKeyOf = (playerId, handleLowercase) => `${GAME_DOOR_KEY_PREFIX}${playerId}:${handleLowercase}`;

/**
 * POST /v1/staff/game-door -> /v1/staff/login's answer: `{ session, role, handle, owner, idleS, expiresAt, keyId }`.
 * `player` is the account the game session names, past the ladder's ban, freeze and Discord gates. Refusals:
 * `not-found` while the door is shut, `staff-admin` for a Moderator, and `staff-login` for an account no list makes
 * staff, for Claude's own account, and for one whose door key was forgotten.
 * @param {any} ctx @param {any} env @param {any} player
 */
export async function staffGameDoor(ctx, env, player) {
  if (!gameDoorOpen(env)) return { error: 'not-found' };
  const handleLowercase = String(player?.handle_lc ?? player?.handle ?? '').toLowerCase();
  if (!handleLowercase || typeof player?.handle !== 'string') return { error: 'staff-login' };
  // Claude's own account only writes, and is never signed in to the panel by any door
  if (handleLowercase === claudeHandle(env).toLowerCase()) return { error: 'staff-login' };
  // the game let the account in on Discord's word of the day; a staff session asks it within STAFF_DISCORD_FRESH_S
  const discordNo = await staffDiscordRefusal(ctx, env, player);
  if (discordNo) return discordNo;
  const role = staffRole(player, env);
  if (!role) return { error: 'staff-login' };
  if (role !== 'admin') return { error: 'staff-admin' };
  const { db, rand, nowS } = ctx;
  const pub = gameDoorKeyOf(player.id, handleLowercase);
  await db
    .prepare(
      `INSERT INTO staff_keys (id, player_id, handle_lc, pub, label, created_at, last_ts, last_used) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?6)
       ON CONFLICT(pub) DO UPDATE SET last_used = ?6 WHERE revoked_at IS NULL`,
    )
    .bind(mintId(rand), player.id, handleLowercase, pub, GAME_DOOR_KEY_LABEL, nowS)
    .run();
  // a forgotten row stays forgotten: the insert above made no new one, so this finds none
  const key = await db
    .prepare('SELECT id FROM staff_keys WHERE pub = ?1 AND player_id = ?2 AND handle_lc = ?3 AND revoked_at IS NULL')
    .bind(pub, player.id, handleLowercase)
    .first();
  if (!key) return { error: 'staff-login' };
  return openStaff(ctx, env, player, role, { keyId: String(key.id), act: 'login', detail: { door: 'game' } });
}
