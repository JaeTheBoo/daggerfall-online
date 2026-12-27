// The Trade holds card's view models: a held character's line, what its hold is and what ends it, what Strike and Ban
// do to its account, and the page's place in the list. Pure: nothing here touches the document, the network or the
// clock. The rows are /v1/staff/trade-holds's (server-account/src/staffRealm.js).
import { whenWords, wholeWords, countWords, standingWords } from './actionsModel.js';
import { muteLengthWords } from './reportsModel.js';

/** The holds one page lists: few, so the struck and the banned below stay near. */
export const HOLDS_PAGE = 10;
/** The most findings a hold's explanation names; the rest are counted. */
export const FOUND_SHOWN = 3;
/** The ban a strike past the mutes lays, in days (src/net/safety/safetyLaw.js BAN_DAYS_DEFAULT). */
export const STRIKE_BAN_DAYS = 30;

/** A hold's name in the list, by why it stands. */
const HOLD_NAMES = Object.freeze({ law: 'Law hold', budget: 'Allowance hold', staff: 'Staff hold' });

/** What a finding on the character itself is about, by its code (server-account/src/judge.js characterFindings). */
const CHARACTER_FINDINGS = Object.freeze({
  save: 'the whole save',
  level: 'its level',
  'level-claim': 'a level its summary does not agree with',
  gold: 'the gold in its purse',
  bank: 'a bank account',
  stat: 'an attribute',
  skill: 'a skill',
  'skill-start': 'its starting skills',
  'skill-sum': 'its skill sum',
  skills: 'its skill list',
});

const wordOf = (/** @type {Record<string, string>} */ words, /** @type {unknown} */ key) =>
  (typeof key === 'string' && Object.hasOwn(words, key) ? words[key] : String(key ?? '?'));

/**
 * What the server found, in one line: a piece by its name and the rule it broke, the character's own by what it is
 * about. @param {{ code: string, piece: string | null, count: number }[] | null | undefined} found
 */
export function foundWords(found) {
  const all = found ?? [];
  const shown = all.slice(0, FOUND_SHOWN).map(({ code, piece, count }) => {
    const what = piece ? `${piece} (${code})` : wordOf(CHARACTER_FINDINGS, code);
    return count > 1 ? `${what} x${wholeWords(count)}` : what;
  });
  if (all.length > FOUND_SHOWN) shown.push(`${all.length - FOUND_SHOWN} more`);
  return shown.join(', ');
}

/**
 * A hold explained: why it stands, then what ends it. @param {any} row @param {number} nowSeconds @param {string} [locale]
 */
export function holdExplained(row, nowSeconds, locale = undefined) {
  if (row?.held === 'staff') {
    const note = row.staffNote?.note ? `: "${row.staffNote.note}"` : '';
    return `Held by ${row.staffNote?.by ?? 'staff'}${note}. It ends when staff lift it.`;
  }
  if (row?.held === 'budget') {
    const past = row.allowance < 0 ? `, by ${wholeWords(-row.allowance)} gold` : '';
    return `It gained more than its allowance${past}. It ends when play refills the allowance, or when staff lift it.`;
  }
  const found = foundWords(row?.found);
  const until = row?.until > nowSeconds ? ` after ${whenWords(row.until, locale)}` : '';
  return `The server found something no honest game makes${found ? `: ${found}` : ''}. It ends at its first clean save${until}, or when staff lift it.`;
}

/**
 * A held character's row: its name, its hold's name and explanation, then its account, since when and until when it is
 * held, and how the account stands. @param {any} row @param {number} nowSeconds @param {string} [locale]
 */
export function heldLine(row, nowSeconds, locale = undefined) {
  return {
    title: row?.name || '?',
    hold: wordOf(HOLD_NAMES, row?.held),
    explained: holdExplained(row, nowSeconds, locale),
    facts: [
      `account ${row?.account?.name || '?'}`,
      row?.dead ? 'dead' : row?.playing ? 'playing now' : null,
      row?.since ? `since ${whenWords(row.since, locale)}` : null,
      row?.until > nowSeconds ? `until ${whenWords(row.until, locale)}` : null,
      row?.standing?.strikes ? countWords(row.standing.strikes, 'strike') : null,
      standingWords(row?.standing, nowSeconds, locale) || null,
    ].filter(Boolean).join(' · '),
  };
}

/**
 * What Strike does to a row's account: the next rung of the strike ladder, a mute or past the mutes a ban, as the act's
 * grant, door and body, and what the member is told first. A mute that stands longer is never cut short (`keepLonger`).
 * @param {any} row @returns {{ grant: 'mute'|'ban', path: string, body: Record<string, any>, words: string }}
 */
export function strikeStep(row) {
  const { strikes, next } = row.standing;
  const has = `${row.account.name} has ${strikes ? countWords(strikes, 'strike') : 'no strike'}.`;
  if (next === 'ban') {
    return { grant: 'ban', path: '/v1/staff/ban', body: { days: STRIKE_BAN_DAYS, keepLonger: true }, words: `${has} This one bans the account for ${countWords(STRIKE_BAN_DAYS, 'day')}.` };
  }
  return { grant: 'mute', path: '/v1/staff/mute', body: { minutes: next, keepLonger: true }, words: `${has} This one mutes the account for ${muteLengthWords(next)}.` };
}

/**
 * The acts a row offers the member: Lift always, Strike and Ban while the account is not banned and their grants hold.
 * @param {any} row @param {number} nowSeconds @param {(grant: string) => boolean} may @returns {('lift'|'strike'|'ban')[]}
 */
export function heldActs(row, nowSeconds, may) {
  if (row.standing.bannedUntil > nowSeconds) return ['lift'];
  return ['lift', ...(may(strikeStep(row).grant) ? /** @type {const} */ (['strike']) : []), ...(may('ban') ? /** @type {const} */ (['ban']) : [])];
}

/** The page's place in the list: `26 to 50 of 63`. @param {number} from its first row's offset @param {number} shown @param {number} total */
export const pageWords = (from, shown, total) => `${wholeWords(from + 1)} to ${wholeWords(from + shown)} of ${wholeWords(total)}`;

/** The offset of the list's last page. @param {number} total */
export const lastPageFrom = (total) => Math.max(0, Math.ceil(total / HOLDS_PAGE) - 1) * HOLDS_PAGE;
