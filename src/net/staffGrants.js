// @ts-check
// What each staff position may see and do on the staff page (DISCORD_STAFF_ROLES names each one's Discord role). An
// Admin holds every grant. A part no grant of a position names is shut to it: the service refuses its doors
// (server-account/src/staffAccess.js) and the page leaves it out (staff/app/staffMain.js). The game never reads a
// grant: where a position is a power there, it reads the role (server-account/src/titles.js holdsDiscordPosition).

/** Every grant there is: the tabs, the Characters tab's cards, a character's page and the acts there, one each. */
export const STAFF_GRANTS = Object.freeze([
  // the tabs; `characters` is its list and the basic record: owner, last online, playing, location, level, created
  'metrics', 'events', 'characters', 'reports', 'settlements', 'create-item', 'audit', 'settings',
  // the Characters tab's cards; Watch and Stop watching come with `watchlist`, as they change only the member's list
  'world-chat', 'red-line', 'watchlist', 'struck', 'banned',
  // a character's page; `full-record` is every other fact, and `items` holds Hold, Release and Revoke
  'full-record', 'trends', 'items', 'staff-notes', 'add-note', 'direct-chat',
  // the acts on a character and its account
  'ban', 'unban', 'mute', 'unmute', 'freeze', 'unfreeze', 'message', 'sign-out', 'trade-hold', 'remove-gold', 'remove-silver', 'rename',
]);

/** Full access to the Characters tab: every card, every fact and every act there. */
const EVERY_CHARACTERS_GRANT = Object.freeze([
  'characters', 'world-chat', 'red-line', 'watchlist', 'struck', 'banned',
  'full-record', 'trends', 'items', 'staff-notes', 'add-note', 'direct-chat',
  'ban', 'unban', 'mute', 'unmute', 'freeze', 'unfreeze', 'message', 'sign-out', 'trade-hold', 'remove-gold', 'remove-silver', 'rename',
]);
/** The Characters tab's cards a Moderator and the Event Team read: World chat, the watchlist, Struck, Banned, the list,
 *  and a character's basic record with its staff notes. */
const CHARACTERS_READING = Object.freeze(['characters', 'world-chat', 'watchlist', 'struck', 'banned', 'staff-notes']);

/** The positions, by the key DISCORD_STAFF_ROLES names them with: their words and their grants. */
export const STAFF_POSITIONS = Object.freeze({
  manager: Object.freeze({ words: 'Manager', grants: Object.freeze(['metrics', 'events', 'reports', 'settlements', ...EVERY_CHARACTERS_GRANT]) }),
  developer: Object.freeze({ words: 'Developer', grants: Object.freeze(['metrics', 'events', 'reports', 'settlements', ...EVERY_CHARACTERS_GRANT]) }),
  moderator: Object.freeze({ words: 'Moderator', grants: Object.freeze(['metrics', ...CHARACTERS_READING, 'mute', 'ban', 'rename', 'freeze', 'sign-out']) }),
  events: Object.freeze({ words: 'Event Team', grants: Object.freeze(['metrics', 'events', ...CHARACTERS_READING, 'sign-out']) }),
});

/** Whether a word is a position's key. @param {unknown} key @returns {key is keyof typeof STAFF_POSITIONS} */
export const isStaffPosition = (key) => typeof key === 'string' && Object.hasOwn(STAFF_POSITIONS, key);

/**
 * The grants a member holding these positions has: every one any of them names, in STAFF_GRANTS's order. A word that
 * is no position adds nothing. @param {readonly unknown[]} positions @returns {string[]}
 */
export function grantsOfPositions(positions) {
  const held = new Set(positions.filter(isStaffPosition).flatMap((key) => STAFF_POSITIONS[key].grants));
  return STAFF_GRANTS.filter((grant) => held.has(grant));
}

/** A member's role in words, as the page and the audit log say it: Admin, or a position's words (a Moderator's
 *  included). Any other word is shown as it is. @param {unknown} role */
export function staffRoleWords(role) {
  if (role === 'admin') return 'Admin';
  return isStaffPosition(role) ? STAFF_POSITIONS[role].words : String(role ?? '');
}
