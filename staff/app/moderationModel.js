// The Characters tab's moderation cards, their view models: what a struck or banned account's row says, what a
// watchlist event says, a staff note's and a direct chat line's words, and what a message's state means. Pure: nothing
// here touches the document, the network or the clock.
import { whenWords, countWords, refusalWords } from './actionsModel.js';

/** The longest staff note (server-account/src/staffDesk.js STAFF_NOTE_MAX). */
export const NOTE_MAX = 500;
/** The longest direct chat line (src/net/wire.js CHAT_MAX, the staff chat's sanitizeChat bound). */
export const DIRECT_CHAT_MAX = 240;
/** The longest character name (server-account/src/realm.js REALM_NAME_MAX); a handle is shorter. */
export const RENAME_MAX = 32;
/** How often a character's direct chat is read again while it is shown, ms. */
export const DIRECT_CHAT_POLL_MS = 5000;
/** How often the watchlist's events are read again while the list is shown, ms. */
export const WATCH_POLL_MS = 60_000;
/** How often a sent message's state is read again, ms, and how long the page waits for its OK before it stops asking. */
export const MESSAGE_POLL_MS = 10_000;
export const MESSAGE_WAIT_MS = 30 * 60_000;
/** What a rename names: the character, or the account's handle. */
export const RENAME_KINDS = Object.freeze([
  { key: 'character', words: 'Character name' },
  { key: 'account', words: 'Account name' },
]);

/** The refusals these cards meet, in plain words. Any other word is the Characters tab's own (refusalWords). */
const MODERATION_REFUSALS = Object.freeze({
  'discord-again': 'Discord did not confirm your role. Sign in again.',
  'discord-only': 'Your account has no Discord sign-in, so it cannot act here.',
  'note-text': `Write a note of 1 to ${NOTE_MAX} characters.`,
  'watch-full': 'Your watchlist is full. Take someone off it first.',
  'not-watched': 'That player is not on your watchlist.',
  'no-thread': 'The chat with this player is closed. Send a line to open it again.',
  'bad-text': 'Write something to send.',
  'freeze-thread': "A frozen player's chat closes when they are unfrozen.",
  'staff-self': 'You cannot do that to your own account.',
  'staff-message-long': 'A message is 200 characters at most.',
  'staff-message-rate': 'Wait a few seconds between messages.',
  'rename-bad': 'The game does not take that name.',
  'rename-same': 'That is the name it has now.',
  'rename-listed': 'A staff or title name cannot be renamed, or taken.',
  'rename-taken': 'Another account has that name.',
  'rename-moved': 'The name changed since you looked. Look again.',
  'no-handle': 'This account has no account name to change.',
  'no-character': "That character is not this account's.",
});

/** A refusal's words on these cards. @param {unknown} error */
export function moderationRefusalWords(error) {
  return typeof error === 'string' && Object.hasOwn(MODERATION_REFUSALS, error) ? MODERATION_REFUSALS[error] : refusalWords(error);
}

/**
 * A struck account's row: its name, then its strikes, its last sanction and what the next one is.
 * @param {{ name?: string, handle?: string|null, strikes?: number, lastAt?: number, lastKind?: string|null, mutedUntil?: number, bannedUntil?: number, banForever?: boolean, next?: string }} row
 */
export function struckLine(row, locale = undefined) {
  const standing = row?.banForever ? 'banned for good' : row?.bannedUntil ? `banned until ${whenWords(row.bannedUntil, locale)}` : row?.mutedUntil ? `muted until ${whenWords(row.mutedUntil, locale)}` : null;
  const last = row?.lastKind ? `last ${row.lastKind} ${whenWords(row.lastAt, locale)}` : null;
  return {
    title: row?.name || row?.handle || '?',
    facts: [countWords(Number(row?.strikes) || 0, 'strike'), last, standing, row?.next === 'ban' ? 'next is a ban' : 'next is a mute'].filter(Boolean).join(' · '),
  };
}

/**
 * A banned account's row: its name, until when, why, and who laid it.
 * @param {{ name?: string, handle?: string|null, bannedUntil?: number, banForever?: boolean, banReason?: string|null, bannedBy?: { name?: string|null }|null, banAdmin?: boolean }} row
 */
export function bannedLine(row, locale = undefined) {
  return {
    title: row?.name || row?.handle || '?',
    facts: [
      row?.banForever ? 'for good' : `until ${whenWords(row?.bannedUntil, locale)}`,
      row?.banReason ? `"${row.banReason}"` : null,
      row?.bannedBy?.name ? `by ${row.bannedBy.name}` : null,
      row?.banAdmin ? "an Admin's ban" : null,
    ].filter(Boolean).join(' · '),
  };
}

/** A watchlist event in words: who, what and when. @param {any} event */
export function watchEventWords(event, locale = undefined) {
  const when = whenWords(event?.at, locale);
  const who = event?.name || '?';
  const what = {
    report: () => `was reported${event.reason ? ` for ${event.reason}` : ''}`,
    case: () => 'had a case opened by the AI check',
    flag: () => `was found by the server: ${event.flag ?? 'a finding'}`,
    trade: () => `traded ${Number(event.gold).toLocaleString('en-US')} gold${event.items ? ` and ${countWords(event.items, 'piece')}` : ''} with ${event.withName || '?'}`,
    sale: () => `${event.side === 'buyer' ? 'bought' : 'sold'} ${event.what ?? 'goods'} for ${Number(event.total).toLocaleString('en-US')} ${event.currency === 'gold' ? 'gold' : 'silver'}`,
  }[event?.kind];
  return `${when} ${who} ${what ? what() : event?.kind ?? 'did something'}`.trim();
}

/**
 * The watchlist's rows: each watched player, whether they are playing now, and how many events they had.
 * @param {{ sub: string, name: string }[]} watched @param {{ sub: string }[]} online @param {{ sub: string }[]} events
 */
export function watchRows(watched, online, events) {
  const playing = new Set((online ?? []).map((row) => row.sub));
  const counts = new Map();
  for (const event of events ?? []) counts.set(event.sub, (counts.get(event.sub) ?? 0) + 1);
  return (watched ?? []).map((row) => ({ sub: row.sub, name: row.name || '?', playing: playing.has(row.sub), events: counts.get(row.sub) ?? 0 }));
}

/** A staff note's byline. @param {{ at?: number, byName?: string|null }} note */
export const noteByline = (note, locale = undefined) => `${note?.byName || '?'}, ${whenWords(note?.at, locale)}`;

/** A direct chat line as the box draws it: who said it, when, and whether staff said it. @param {{ at?: number, staff?: boolean, by?: string|null, text?: string }} line @param {string} playerName */
export function directLineView(line, playerName, locale = undefined) {
  return { who: line?.staff ? `${line.by || 'Staff'} (staff)` : playerName || 'Player', when: whenWords(line?.at, locale), text: String(line?.text ?? ''), staff: !!line?.staff };
}

/** The words a direct chat line may carry, or a fault. @param {string} text */
export function directChatFault(text) {
  const words = String(text ?? '').trim();
  if (!words) return 'Write something to send.';
  if (words.length > DIRECT_CHAT_MAX) return `A line is ${DIRECT_CHAT_MAX} characters at most.`;
  return null;
}

/**
 * What a sent message's state means for the page: `done` once the player pressed OK or their game cannot show it, the
 * toast's words then, and whether the toast warns.
 * @param {{ state?: string }} message @param {string} playerName
 */
export function messageOutcome(message, playerName) {
  if (message?.state === 'ok') return { done: true, words: `${playerName || 'The player'} pressed OK on your message.`, warn: false };
  if (message?.state === 'old-game') return { done: true, words: `${playerName || 'The player'}'s game is too old to show your message.`, warn: true };
  return { done: false, words: '', warn: false };
}

/**
 * A rename's body for /v1/staff/player/rename, or a fault: the account by its id, the new name, and the character's id
 * when the character is renamed. @param {{ kind: string, to: string, accountId: string, characterId: string }} asked
 */
export function renameBody({ kind, to, accountId, characterId }) {
  const name = String(to ?? '').trim();
  if (!name) return { fault: 'Write the new name.' };
  if (name.length > RENAME_MAX) return { fault: `A name is ${RENAME_MAX} characters at most.` };
  return { body: kind === 'character' ? { target: accountId, to: name, char: characterId } : { target: accountId, to: name } };
}
