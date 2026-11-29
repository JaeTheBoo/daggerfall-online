// The Actions tab's view models: what each list row says, which acts its buttons offer, and the words a refusal
// shows. Pure: nothing here touches the document, the network or the clock. The service decides every act again,
// so an act shown here that the service refuses is answered with its own word, never hidden.

/** The mute lengths offered, in minutes, and the ban lengths, in days (0 is for good). */
export const MUTE_MINUTES = Object.freeze([15, 60, 240, 1440, 10080]);
export const BAN_DAYS = Object.freeze([1, 3, 7, 30, 0]);

/** Why a piece is taken, as the service names them (server-account/src/staffRealm.js REMOVE_REASONS). */
export const TAKE_REASONS = Object.freeze([
  { key: 'duplicated', words: 'A copied piece' },
  { key: 'duped-gold', words: 'Bought with copied gold' },
  { key: 'bug-reward', words: 'A bug gave it' },
  { key: 'other', words: 'Another reason' },
]);

/** What a trail check found (server-account/src/staffCensus.js /v1/staff/contested/trail). */
export const TRAIL_FINDINGS = Object.freeze([
  { key: 'copier', words: 'They copied it' },
  { key: 'innocent', words: 'They did nothing wrong' },
  { key: 'unclear', words: 'Not clear' },
]);

/** The service's refusals, in plain words. A word not here is shown as the service said it. */
const REFUSALS = Object.freeze({
  auth: 'You are not signed in to the game on this browser.',
  'staff-login': 'Your account is on no staff list.',
  'staff-session': 'Your staff session ended. Open the tab again.',
  'not-found': 'This service has no staff door for this page.',
  'staff-admin': 'Only an Aedra can do this.',
  'not-moderator': 'Only staff can do this.',
  'no-player': 'No account has that name.',
  ambiguous: 'More than one guest has that name. Use the account id.',
  protected: 'This account is protected from that act.',
  'admin-sanction': 'An Admin laid this. Only an Admin can lift it.',
  'not-banned': 'This account is not banned.',
  'staff-claimed': 'Another staff member holds this case.',
  'case-acted': 'Someone already acted on this case.',
  'case-closed': 'This case is closed.',
  'staff-trail': "Check this piece's trail first.",
  'staff-reason': 'Pick a reason.',
  'staff-note': 'Write a note.',
  'staff-no-piece': 'That piece is no longer on the character.',
  seq: 'The character changed since you looked. Look again.',
  dead: 'That character is dead.',
  'no-data': 'The character has no save to read.',
  lease: 'The character is in play. Try again when they stop.',
  'no-piece': 'That piece is not on the list any more.',
  rate: 'Too many requests. Wait a minute.',
  offline: 'The account service did not answer.',
  body: 'The request was not complete.',
});

/** A refusal's words. @param {unknown} error */
export function refusalWords(error) {
  const word = typeof error === 'string' && error ? error : 'error';
  return REFUSALS[word] ?? `The service refused: ${word}.`;
}

/** What opening the staff door said: `open`, `signin`, `not-staff`, `not-aedra`, `no-door`, `offline` or `error`. */
export function doorGate(answer) {
  if (answer?.ok) return 'open';
  if (answer?.error === 'auth') return 'signin';
  if (answer?.error === 'staff-login') return 'not-staff';
  if (answer?.error === 'staff-admin') return 'not-aedra';
  if (answer?.status === 404) return 'no-door';
  return answer?.error === 'offline' ? 'offline' : 'error';
}

/** The one line each door refusal shows in place of a staff tab. The service opens the door for an Aedra alone. */
export const GATE_WORDS = Object.freeze({
  'not-staff': 'Your account is on no staff list, so this tab is shut.',
  'not-aedra': 'Only an Aedra can use this tab.',
  'no-door': 'This service opens no staff door for this page.',
  offline: 'The account service did not answer. Try again in a moment.',
  error: 'The account service refused the staff door. Try again in a moment.',
});

/** A time the service gave in seconds, in this device's own words, or '' when there is none. */
export function whenWords(seconds, locale = undefined) {
  if (!Number.isFinite(seconds) || seconds <= 0) return '';
  return new Date(seconds * 1000).toLocaleString(locale, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });
}

/** A count with its noun: `1 strike`, `3 strikes`. */
export const countWords = (count, noun) => `${count} ${noun}${count === 1 ? '' : 's'}`;

/**
 * Whether an account is muted or banned now, in words: `banned for good`, `banned until ...`, `muted until ...`, or ''.
 * @param {{ bannedUntil?: number, banForever?: boolean, mutedUntil?: number }} row @param {number} nowSeconds
 */
export function standingWords(row, nowSeconds, locale = undefined) {
  if (row?.banForever && row?.bannedUntil > nowSeconds) return 'banned for good';
  if (row?.bannedUntil > nowSeconds) return `banned until ${whenWords(row.bannedUntil, locale)}`;
  if (row?.mutedUntil > nowSeconds) return `muted until ${whenWords(row.mutedUntil, locale)}`;
  return '';
}

/**
 * The acts an account's row offers. Mute and Ban are every staff member's; Unban and Lift mute only while they
 * stand. The ladder's next rung is offered first. @param {any} row @param {number} nowSeconds
 */
export function accountActs(row, nowSeconds) {
  const banned = row?.bannedUntil > nowSeconds;
  const muted = row?.mutedUntil > nowSeconds;
  const acts = [];
  if (banned) acts.push('unban');
  else {
    const ladder = row?.next === 'ban' ? ['ban', 'mute'] : ['mute', 'ban'];
    acts.push(...ladder);
  }
  if (muted && !banned) acts.push('unmute');
  return acts;
}

/**
 * The acts a copied piece's row offers an Admin: check its trail, and take it from the character holding the copy
 * once a trail check is written down, as the service asks. @param {any} piece
 */
export function pieceActs(piece) {
  const acts = ['trail'];
  if (piece?.trail && piece?.copy?.char) acts.push('take');
  return acts;
}

/** A copied piece's row in words. @param {any} piece */
export function pieceView(piece, locale = undefined) {
  const itemName = piece?.item?.name ?? (piece?.item?.t != null ? `Item ${piece.item.t}` : 'An unknown piece');
  // the account's name only where it says more than the character's own
  const holder = (record) => {
    if (!record) return 'nobody';
    const characterName = record.name ?? record.char ?? '?';
    return record.handle && record.handle !== characterName ? `${characterName} (${record.handle})` : characterName;
  };
  return {
    title: itemName,
    level: piece?.level ?? 'medium',
    copyHolder: holder(piece?.copy),
    firstHolder: holder(piece?.first),
    found: whenWords(piece?.foundAt, locale),
    trail: piece?.trail ? `Checked: ${piece.trail.found}${piece.trail.byName ? ` by ${piece.trail.byName}` : ''}` : 'Not checked',
    why: Array.isArray(piece?.why) ? piece.why.join(', ') : '',
  };
}

/** Why a character is held from trading, in words (server-account/src/staffRealm.js trade-holds `held`). */
export function holdWords(held) {
  if (held === 'law') return 'held: the server found something no honest game makes';
  if (held === 'budget') return 'held: it gained more than its allowance';
  if (held === 'staff') return 'held by staff';
  return held ? `held: ${held}` : 'held';
}

/** A one-time id for a press of Mute or Ban, so a press sent twice acts once (8 to 64 of A-Z a-z 0-9 _ -). */
export function clickId(randomBytes) {
  const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
  return Array.from(randomBytes.slice(0, 16), (byte) => alphabet[byte % 64]).join('').padEnd(16, 'A');
}
