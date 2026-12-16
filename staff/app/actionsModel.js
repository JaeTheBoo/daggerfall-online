// The staff tabs' view models: what a character's row and record say, which acts its buttons offer, what a piece's
// hover card reads, and the words a refusal shows. Pure: nothing here touches the document, the network or the clock.
// The service decides every act again, so an act shown here that the service refuses is answered with its own word.

/** The mute lengths offered, in minutes, the freeze lengths, and the ban lengths, in days (0 is for good). */
export const MUTE_MINUTES = Object.freeze([15, 60, 240, 1440, 10080]);
export const FREEZE_MINUTES = Object.freeze([15, 60, 240, 1440, 10080]);
export const BAN_DAYS = Object.freeze([1, 3, 7, 30, 0]);
/** The trend windows offered, in days (the service keeps the hours 30). */
export const TREND_DAYS = Object.freeze([1, 7, 30]);
/** How often the character list is read again while it is shown, ms. A read is sent as a poll, so it never keeps an
 *  idle session alive; a character comes into play or leaves it within one read. */
export const CHARACTERS_POLL_MS = 15_000;
/** The most characters a Message may hold (server-account/src/staffMessage.js). */
export const MESSAGE_MAX = 200;
/** What a trail check found (server-account/src/staffCensus.js /v1/staff/contested/trail). */
export const TRAIL_FINDINGS = Object.freeze([
  { key: 'copier', words: 'They copied it' },
  { key: 'innocent', words: 'They did nothing wrong' },
  { key: 'unclear', words: 'Not clear' },
]);

/**
 * Whether revoking a piece first needs its trail written: the service refuses the revoke while this character holds
 * a copy mark of its own on the piece with no trail check (staffRealm.js trailRefused). `look` is the revoke preview.
 * @param {any} look @param {string} characterId
 */
export const trailNeeded = (look, characterId) =>
  !!look?.contested && typeof look?.key === 'string' && Array.isArray(look?.trail?.copies) && look.trail.copies.some((copy) => copy?.char_id === characterId && copy?.trail_at == null);

/** The service's refusals, in plain words. A word not here is shown as the service said it. */
const REFUSALS = Object.freeze({
  auth: 'Your staff sign-in ended. Reload this page to sign in again.',
  'staff-login': 'Your account is on no staff list.',
  'staff-session': 'Your staff session ended. Reload this page to sign in again.',
  'not-found': 'This service has no staff door for this page.',
  'staff-admin': 'Only an Admin can do this.',
  'staff-grant': 'Your staff role does not open this.',
  'not-moderator': 'Only staff can do this.',
  'no-player': 'No account has that name.',
  ambiguous: 'More than one guest has that name. Use the account id.',
  protected: 'This account is protected from that act.',
  'admin-sanction': 'An Admin laid this. Only an Admin can lift it.',
  'not-banned': 'This account is not banned.',
  'staff-trail': "Write what this piece's trail showed first.",
  'staff-reason': 'Pick a reason.',
  'staff-note': 'Write a note.',
  'staff-no-piece': 'That piece is no longer on the character.',
  'staff-evidence': 'That piece is not on hold.',
  'staff-evidence-gone': 'That piece is gone for good.',
  'no-realm-character': 'No character has that id.',
  'no-gold': 'The purse holds no gold.',
  'marks-none': 'The account holds no silver.',
  'marks-moved': "The account's silver changed since you looked. Look again.",
  'bad-amount': 'Give an amount of 1 or more.',
  'bad-click': 'Press the button again.',
  seq: 'The character changed since you looked. Look again.',
  dead: 'That character is dead.',
  'no-data': 'The character has no save to read.',
  lease: 'The character is in play. Try again when they stop.',
  rate: 'Too many requests. Wait a minute.',
  'config-key': 'No such setting.',
  'config-value': 'This setting does not take that value.',
  'config-relay': 'The relay did not answer. Try again in a moment.',
  'config-restart': 'This setting restarts the servers. Save it again and accept the warning.',
  'config-locked': 'This setting cannot change from this page.',
  'config-door': "The box's settings door did not answer. Look at the setting again before you try again.",
  'config-busy': 'The servers are restarting. Try again in a minute.',
  'config-order': 'Settings that restart the servers are saved from the staff page alone.',
  offline: 'The account service did not answer.',
  'discord-again': 'Discord did not confirm your role. Sign in again.',
  'discord-wait': 'Discord did not answer. Try again in a minute.',
  'discord-only': 'Your account has no Discord sign-in, so it cannot act here.',
  body: 'The request was not complete.',
  'no-storage': 'The service has no save storage, so it cannot do this.',
  'transfer-same': 'The character is already on that account.',
  'transfer-guest': 'That account is a guest account. Pick an account with a name.',
  'transfer-banned': 'That account is banned.',
  'too-many-characters': 'That account already holds as many characters as it may.',
  'transfer-lineage': 'The character belongs to a family line, so it stays with its account.',
  'transfer-origin': 'That account already holds a character brought online from the same offline save.',
  'transfer-union': 'The character is wed to a character of that account.',
  'trade-open': 'The character has a trade waiting. Try again when it ends.',
  'realm-market-open': 'The character has open market business: a listing, bid or order, or goods to collect.',
  'home-vendor-stocked': 'Goods stand for sale at a trader in its home. They come down first.',
  'home-offer-open': 'Its home is offered to another player. The offer must end first.',
  'cards-held': 'A card table still holds its stake.',
  'transfer-conflict': 'A record on that account clashes with one that would move. Ask a developer.',
  'aurum-guest': 'That is a guest account, and a guest holds no Aurum.',
  'aurum-most': 'That is more Aurum than one gift may give.',
});

/** The words said when an act is done: and, where the player was in play, that their game went to the title screen
 *  (the service's `live`), so they come back to the character as the act left it. */
export function actedWords(doneWords, data) {
  return data?.live === true ? `${doneWords} Their game went to the title screen.` : doneWords;
}

/** A refusal's words. @param {unknown} error */
export function refusalWords(error) {
  const word = typeof error === 'string' && error ? error : 'error';
  return REFUSALS[word] ?? `The service refused: ${word}.`;
}

/** What opening the staff door said: `open`, `signin`, `not-staff`, `not-admin`, `no-door`, `offline` or `error`. */
export function doorGate(answer) {
  if (answer?.ok) return 'open';
  if (answer?.error === 'auth') return 'signin';
  if (answer?.error === 'staff-login') return 'not-staff';
  if (answer?.error === 'staff-admin') return 'not-admin';
  if (answer?.status === 404) return 'no-door';
  return answer?.error === 'offline' ? 'offline' : 'error';
}

/** The one line each door refusal shows in place of a staff tab. The service opens a door for an Admin, or for a
 *  staff position whose grants name it. */
export const GATE_WORDS = Object.freeze({
  'not-staff': 'Your account is on no staff list, so this tab is shut.',
  'not-admin': 'Only an Admin can use this tab.',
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

/** A whole number with its thousands parted, or '-'. */
export const wholeWords = (value) => (Number.isFinite(value) ? Math.round(value).toLocaleString('en-US') : '-');

/**
 * Whether an account is muted, banned or frozen now, in words: `banned for good`, `banned until ...`, `muted until
 * ...`, `frozen until ...`, joined, or ''.
 * @param {{ bannedUntil?: number, banForever?: boolean, mutedUntil?: number, frozenUntil?: number }} standing @param {number} nowSeconds
 */
export function standingWords(standing, nowSeconds, locale = undefined) {
  const parts = [];
  if (standing?.banForever && standing?.bannedUntil > nowSeconds) parts.push('banned for good');
  else if (standing?.bannedUntil > nowSeconds) parts.push(`banned until ${whenWords(standing.bannedUntil, locale)}`);
  if (standing?.mutedUntil > nowSeconds) parts.push(`muted until ${whenWords(standing.mutedUntil, locale)}`);
  if (standing?.frozenUntil > nowSeconds) parts.push(`frozen until ${whenWords(standing.frozenUntil, locale)}`);
  return parts.join(', ');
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

/** A character's line in the list: its name, then what it is and when it was last seen. @param {any} row */
export function characterLine(row, locale = undefined) {
  const what = [Number.isFinite(row?.level) ? `level ${row.level}` : null, row?.race ?? null, row?.className ?? null].filter(Boolean).join(' ');
  // a list cut to the basic record carries no save time (staffAccess.js answerForGrants)
  const when = row?.playing ? 'playing now' : row?.savedAt ? `saved ${whenWords(row.savedAt, locale)}` : row && !('savedAt' in row) ? 'not playing' : 'never saved';
  const marks = [row?.dead ? 'dead' : null, row?.held ? holdWords(row.held) : null].filter(Boolean);
  return { title: row?.name ?? row?.id ?? '?', facts: [what, `account ${row?.account?.name ?? '?'}`, when, ...marks].filter(Boolean).join(' · ') };
}

/**
 * Where a character stands, in words: the place a pixel names (worldFrame.js placeWords), the pixel, and indoors or a
 * dungeon. @param {{ pixel: { x: number, y: number } | null, key: string | null, indoors: boolean, dungeon: boolean } | null} location
 * @param {(x: number, y: number) => string} placeWordsOf
 */
export function locationWords(location, placeWordsOf) {
  if (!location) return 'No save to read';
  const where = location.pixel ? `${placeWordsOf(location.pixel.x, location.pixel.y)}, map pixel ${location.pixel.x}, ${location.pixel.y}` : 'No map pixel';
  const inside = location.dungeon ? 'in a dungeon' : location.indoors ? 'indoors' : null;
  return [where, inside].filter(Boolean).join(', ');
}

/** The grant each act on a character asks for (src/net/staffGrants.js). Watch and Stop watching are the watchlist's. */
export const ACT_GRANTS = Object.freeze({
  ban: 'ban', unban: 'unban', mute: 'mute', unmute: 'unmute', freeze: 'freeze', unfreeze: 'unfreeze', message: 'message',
  signout: 'sign-out', tradehold: 'trade-hold', unhold: 'trade-hold', gold: 'remove-gold', silver: 'remove-silver',
  aurum: 'give-aurum', rename: 'rename', transfer: 'transfer-character', watch: 'watchlist', unwatch: 'watchlist',
});

/** What each act on a character does, as its button's hint says it. */
export const ACT_HINTS = Object.freeze({
  ban: 'Shuts the account out of the game for a time, or for good. It counts as a strike.',
  unban: 'Lets the account play again now.',
  mute: 'Stops the account speaking in chat for a time. It counts as a strike.',
  unmute: 'Lets the account speak in chat again now.',
  freeze: 'Holds the player still in the game and opens a staff chat with them.',
  unfreeze: 'Lets the player move again.',
  message: 'Shows the player a message on screen, which they close with OK.',
  signout: 'Ends every session the account has open, on every device.',
  tradehold: 'Stops this character trading with players and on the market until the hold is lifted.',
  unhold: 'Lets this character trade again.',
  gold: "Takes gold from this character's purse, never below nothing.",
  silver: "Takes silver from the account, never below nothing. Silver is the account's, shared by its characters.",
  aurum: "Gives Aurum to the account. Aurum is the account's, shared by its characters. You confirm the amount first.",
  rename: 'Changes the character name or the account name. For a name that breaks the rules.',
  transfer: 'Moves this character to another account. You see what would move first.',
  watch: 'Puts the account on your watchlist, above the character list.',
  unwatch: 'Takes the account off your watchlist.',
});

/**
 * The acts a character's record offers the member. Unban, Lift mute, Unfreeze and Lift hold only while they stand;
 * Ban, Mute and Freeze only while they do not; Stop watching only while the member watches the account; the rest
 * always. Only the acts the member's grants hold (`may`) are offered.
 * @param {any} record @param {number} nowSeconds @param {{ watched?: boolean, may?: (grant: string) => boolean }} [member]
 */
export function characterActs(record, nowSeconds, { watched = false, may = () => true } = {}) {
  const standing = record?.standing ?? {};
  const banned = standing.bannedUntil > nowSeconds;
  const acts = [banned ? 'unban' : 'ban'];
  acts.push(standing.mutedUntil > nowSeconds ? 'unmute' : 'mute');
  acts.push(standing.frozenUntil > nowSeconds ? 'unfreeze' : 'freeze');
  acts.push('message', 'signout');
  acts.push(record?.character?.held ? 'unhold' : 'tradehold');
  acts.push('gold', 'silver', 'aurum', 'rename', 'transfer', watched ? 'unwatch' : 'watch');
  return acts.filter((act) => may(ACT_GRANTS[/** @type {keyof typeof ACT_GRANTS} */ (act)]));
}

/** How many characters are in play, in words, or '' where the service did not say. @param {unknown} count */
export const inPlayWords = (count) => (Number.isSafeInteger(count) && /** @type {number} */ (count) >= 0 ? `${wholeWords(count)} in play now` : '');

/** Whether an amount of Aurum is one the page may ask about: a whole number, 1 or more. @param {unknown} amount */
export const aurumAmountOk = (amount) => Number.isSafeInteger(amount) && /** @type {number} */ (amount) >= 1;

/**
 * What Give Aurum asks before it gives: the amount, whose account, and the balance before and after, from the door's
 * preview. @param {any} preview the door's answer without `confirm`
 */
export function aurumAskWords(preview) {
  const amount = wholeWords(preview?.amount);
  const name = preview?.account?.name ?? 'this account';
  return {
    ask: `Give ${amount} Aurum to ${name}?`,
    balance: `${name} holds ${wholeWords(preview?.balance)} Aurum now, and ${wholeWords(preview?.after)} after.`,
    warning: 'Aurum buys from the shop at once. This page cannot take it back.',
  };
}

/**
 * What a Transfer's preview says: who moves where, the new account's room, and the rows that move with the
 * character, the most first. @param {any} preview the door's answer without `confirm`
 */
export function transferWords(preview) {
  const moves = Object.entries(preview?.moves ?? {}).sort((first, second) => second[1] - first[1] || (first[0] < second[0] ? -1 : 1));
  const to = preview?.to ?? {};
  return {
    summary: `${preview?.character?.name ?? 'The character'} moves from ${preview?.from?.name ?? preview?.from?.id ?? '?'} to ${to.name ?? '?'}.`,
    room: `${to.name ?? 'That account'} holds ${countWords(Number(to.characters) || 0, 'character')} of ${to.most ?? '?'}.`,
    rows: moves.length ? `${countWords(preview.total, 'row')} move with it: ${moves.map(([table, count]) => `${table} ${wholeWords(count)}`).join(', ')}.` : 'No other row moves with it.',
  };
}

/**
 * The lines a piece's hover card reads: what it is, where it lies, its condition, worth and enchantments, and what
 * the judge or the ledger says of it. Only what the piece has. @param {any} item
 */
export function itemCardLines(item) {
  const lines = [];
  const kind = [item?.materialName, item?.group].filter(Boolean).join(' ');
  if (kind) lines.push(kind);
  lines.push(`Lies in: ${item?.where ?? '?'}${item?.slot != null ? `, equipped (${item.slot})` : ''}`);
  if (item?.count > 1) lines.push(`Count: ${wholeWords(item.count)}`);
  if (Number.isFinite(item?.quality)) lines.push(`Quality: ${item.quality}`);
  if (Array.isArray(item?.cond)) lines.push(`Condition: ${wholeWords(item.cond[0])} of ${wholeWords(item.cond[1])}`);
  lines.push(`Worth: ${wholeWords(item?.worth)} gold`);
  if (item?.value) lines.push(`Gold written on it: ${wholeWords(item.value)}`);
  for (const enchantment of item?.enchantments ?? []) lines.push(`Enchanted: ${enchantment.name}${enchantment.setting ? `, ${enchantment.setting}` : ''}`);
  if (item?.quest) lines.push('A quest owns it');
  if (item?.key) lines.push(`Ledger id: ${item.key}`);
  if (item?.locked) lines.push('The ledger marks it a copy');
  if (Array.isArray(item?.flags) && item.flags.length) lines.push(`The judge found: ${item.flags.join(', ')}`);
  return lines;
}

/**
 * The trend graphs a character's page draws, from the service's answer: each with its title, whose it is, and its
 * lines as `[time ms, value]` points. Silver draws gained and spent apart. @param {any} trends
 */
export function trendGraphs(trends) {
  const of = (part) => (part?.of === 'account' ? "the account's" : "this character's");
  const points = (part, index = 1) => (part?.points ?? []).map((point) => [point[0] * 1000, point[index]]);
  return [
    { id: 'gold', title: 'Gold held', whose: of(trends?.gold), lines: [{ label: 'gold', points: points(trends?.gold) }] },
    { id: 'level', title: 'Level', whose: of(trends?.level), lines: [{ label: 'level', points: points(trends?.level) }] },
    { id: 'renown', title: 'Renown gained an hour', whose: of(trends?.renown), lines: [{ label: 'renown', points: points(trends?.renown) }] },
    {
      id: 'silver',
      title: 'Silver gained and spent a day',
      whose: of(trends?.silver),
      lines: [
        { label: 'gained', points: points(trends?.silver, 1) },
        { label: 'spent', points: points(trends?.silver, 2) },
      ],
    },
  ];
}

/** Each staff position in words, by its key (src/net/staffGrants.js STAFF_POSITIONS). */
export const POSITION_WORDS = Object.freeze({ manager: 'Manager', moderator: 'Moderator', events: 'Event Team', developer: 'Developer' });

/** A member's role in words, as the page and the audit log say it: Admin, or a position's words (a Moderator's
 *  included). Any other word is shown as it is. @param {unknown} role */
export function staffRoleWords(role) {
  if (role === 'admin') return 'Admin';
  return typeof role === 'string' && Object.hasOwn(POSITION_WORDS, role) ? POSITION_WORDS[/** @type {keyof typeof POSITION_WORDS} */ (role)] : String(role ?? '');
}

/** The member's role in words, as the Characters tab's notice says it: Admin, or their positions' words. @param {any} who */
export function memberWords(who) {
  if (who?.role === 'admin') return 'Admin';
  const positions = (who?.positions ?? []).filter((position) => Object.hasOwn(POSITION_WORDS, position));
  return positions.length ? positions.map(staffRoleWords).join(', ') : staffRoleWords(who?.role);
}
