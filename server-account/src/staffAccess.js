// @ts-check
// The staff page's positions: Discord roles that open parts of the staff page (DISCORD_STAFF_ROLES,
// src/net/staffGrants.js STAFF_POSITIONS). A member who holds one signs in on the staff site's Discord door as an
// Admin does. Each request is let through only where one of their grants names its door (staffGrantOpens): every
// door the table does not name is refused, so a new door stays shut until it is named. Inside a door it lets
// through, the door's own checks see the member as a Moderator on the reports' doors unless they hold Reports, and
// as an Admin on the rest (actAsGranted). The game reads two of the roles itself (titles.js holdsDiscordPosition).
import { STAFF_GRANTS, grantsOfPositions } from '../../src/net/staffGrants.js';
import { isDeveloper, staffSuspended, discordGivesPowers, GRANTED_MODERATOR } from './titles.js';
import { staffRolesOf } from './discordLogin.js';
import { CASE_ROUTES } from './staffCases.js';

/**
 * The positions an account holds: where Discord signs players in, those whose roles Discord said it held at its last
 * sign-in or renewal (`players.discord_staff`, migration 0231), as the config names them now. None for an account
 * with no handle, or one cut off.
 * @param {any} player @param {any} env @returns {string[]}
 */
export function staffPositionsOf(player, env) {
  if (!discordGivesPowers(env) || typeof player?.handle !== 'string' || !player.handle || staffSuspended(player)) return [];
  const positionOfRole = staffRolesOf(env);
  const heldRoles = String(player.discord_staff ?? '').split(',');
  return [...new Set(heldRoles.map((role) => positionOfRole.get(role.trim())).filter((position) => typeof position === 'string'))];
}

/**
 * What the staff site's Discord door opens for an account: an Admin's every grant (`role` 'admin'), a position's
 * grants (`role` 'staff'), or null for none. `positions` names the positions held.
 * @param {any} player @param {any} env @returns {{ role: 'admin'|'staff', positions: string[], grants: string[] } | null}
 */
export function staffDoorAccess(player, env) {
  if (typeof player?.handle !== 'string' || !player.handle) return null;
  if (isDeveloper(player, env)) return { role: 'admin', positions: [], grants: [...STAFF_GRANTS] };
  const positions = staffPositionsOf(player, env);
  return positions.length ? { role: 'staff', positions, grants: grantsOfPositions(positions) } : null;
}

/** Each staff door a position may open, and the grant that opens it. A door with no row here is shut to every position. */
const DOOR_GRANTS = Object.freeze({
  '/v1/staff/events': 'events',
  '/v1/staff/event': 'events',
  '/v1/staff/character': 'characters',
  '/v1/staff/character/trends': 'trends',
  '/v1/staff/character/items': 'items',
  '/v1/staff/character/holds': 'trade-hold',
  '/v1/staff/item/hold': 'items',
  '/v1/staff/item/release': 'items',
  '/v1/staff/item/revoke': 'items',
  '/v1/staff/contested/trail': 'items',
  '/v1/staff/chat/world': 'world-chat',
  '/v1/staff/chat/red': 'red-line',
  '/v1/staff/watch': 'watchlist',
  '/v1/staff/watch/events': 'watchlist',
  '/v1/staff/watch/add': 'watchlist',
  '/v1/staff/watch/remove': 'watchlist',
  '/v1/staff/struck': 'struck',
  '/v1/staff/banned': 'banned',
  '/v1/staff/notes': 'staff-notes',
  '/v1/staff/notes/add': 'add-note',
  '/v1/staff/talk': 'direct-chat',
  '/v1/staff/chat': 'direct-chat',
  '/v1/staff/chat-send': 'direct-chat',
  '/v1/staff/chat-close': 'direct-chat',
  '/v1/staff/ban': 'ban',
  '/v1/staff/unban': 'unban',
  '/v1/staff/freeze': 'freeze',
  '/v1/staff/unfreeze': 'unfreeze',
  '/v1/staff/message': 'message',
  '/v1/staff/messages': 'message',
  '/v1/staff/player/signout': 'sign-out',
  '/v1/staff/trade-hold': 'trade-hold',
  '/v1/staff/trade-unhold': 'trade-hold',
  '/v1/staff/character/gold': 'remove-gold',
  '/v1/staff/marks/remove': 'remove-silver',
  '/v1/staff/character/transfer': 'transfer-character',
  '/v1/staff/aurum/give': 'give-aurum',
  '/v1/staff/player/rename': 'rename',
  '/v1/staff/cases': 'reports',
  '/v1/staff/case': 'reports',
  '/v1/staff/claim': 'reports',
  '/v1/staff/release': 'reports',
  '/v1/staff/dismiss': 'reports',
  '/v1/staff/settlement/find': 'settlements',
  '/v1/staff/settlement': 'settlements',
  '/v1/staff/board/moderate': 'settlements',
  '/v1/staff/market/pull': 'settlements',
  '/v1/staff/market/remove': 'settlements',
  '/v1/staff/item/catalogue': 'create-item',
  '/v1/staff/item/give': 'create-item',
  '/v1/staff/audit': 'audit',
  '/v1/staff/config': 'settings',
  '/v1/staff/config/set': 'settings',
  '/v1/staff/bestiary': 'bestiary',
  '/v1/staff/gather-tables': 'gather-tables',
  '/v1/staff/gather-tables/version': 'gather-tables',
  '/v1/staff/gather-tables/save': 'gather-tables',
});

/**
 * The grants that open a staff door, any one of them: none for a door no position opens. Two doors read the body: a
 * Mute of 0 minutes lifts one, and the characters' list also finds a character for Create Item.
 * @param {string} path @param {any} body @returns {string[]}
 */
export function grantsOpening(path, body) {
  if (path === '/v1/staff/mute') return [body?.minutes === 0 ? 'unmute' : 'mute'];
  if (path === '/v1/staff/characters') return ['characters', 'create-item'];
  return Object.hasOwn(DOOR_GRANTS, path) ? [DOOR_GRANTS[/** @type {keyof typeof DOOR_GRANTS} */ (path)]] : [];
}

/** Whether a position's grants open this door. @param {readonly string[]} grants @param {string} path @param {any} body */
export const staffGrantOpens = (grants, path, body) => grantsOpening(path, body).some((grant) => grants.includes(grant));

/**
 * A position's member made, for this one request, what the door's own checks ask for (titles.js canModerate,
 * isDeveloper, `who.role`): a Moderator on the reports' doors (staffCases.js) unless they hold Reports, else an
 * Admin. The account is a copy, never written back: GRANTED_MODERATOR makes it a moderator where Discord
 * signs players in, where `staff_mod` is none. Only a door staffGrantOpens let through reaches here.
 * @param {{ player: any, role: string, grants: readonly string[] }} who @param {string} path
 */
export function actAsGranted(who, path) {
  const asAdmin = !CASE_ROUTES.includes(path) || who.grants.includes('reports');
  who.role = asAdmin ? 'admin' : 'moderator';
  who.player = { ...who.player, staff_mod: 1, [GRANTED_MODERATOR]: true, discord_admin: asAdmin ? 1 : 0 };
}

/**
 * A door's answer cut to the facts this member may see. Without `full-record`, a character's record keeps its owner,
 * last online, playing, location, level and created, and the standing only an act the member holds asks about; the
 * list keeps each character's name, level, account, playing and created. Every other answer is as the door gave it.
 * @param {readonly string[]} grants @param {string} path @param {any} answer
 */
export function answerForGrants(grants, path, answer) {
  if (grants.includes('full-record') || !answer || 'error' in answer) return answer;
  if (path === '/v1/staff/characters') return { ...answer, characters: (answer.characters ?? []).map(listedCharacter) };
  if (path !== '/v1/staff/character') return answer;
  const { character, account, standing } = answer;
  const holds = (/** @type {string[]} */ acts) => acts.some((grant) => grants.includes(grant));
  return {
    character: listedCharacter(character),
    account: { id: account.id, name: account.name, online: account.online, lastOnline: account.lastOnline },
    location: answer.location,
    standing: {
      ...(holds(['ban', 'unban']) ? { bannedUntil: standing.bannedUntil, banForever: standing.banForever } : {}),
      ...(holds(['mute', 'unmute']) ? { mutedUntil: standing.mutedUntil } : {}),
      ...(holds(['freeze', 'unfreeze']) ? { frozenUntil: standing.frozenUntil } : {}),
    },
    limited: true,
  };
}

/** A character as the basic record shows it. @param {any} character */
function listedCharacter(character) {
  const kept = { id: character.id, name: character.name, level: character.level, playing: character.playing, createdAt: character.createdAt };
  if ('account' in character) Object.assign(kept, { account: character.account });
  if ('claimedLevel' in character) Object.assign(kept, { claimedLevel: character.claimedLevel, trustedLevel: character.trustedLevel });
  return kept;
}
