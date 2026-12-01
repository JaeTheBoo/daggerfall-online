// The Reports tab's view models: what the open chat cases' list says, what one case's lines, verdict and strike record
// read, which mute lengths its Mute offers, and the words a refusal shows. Pure: nothing here touches the document, the
// network or the clock. The service decides every act again (server-account/src/staffCases.js).
import { refusalWords, whenWords, countWords, MUTE_MINUTES } from './actionsModel.js';

/** How often the list is read again while the tab is shown, ms. */
export const REPORTS_POLL_MS = 30_000;

/** A case's level, most urgent first, and its words. */
export const CASE_LEVELS = Object.freeze(['high', 'medium', 'low']);
const LEVEL_WORDS = Object.freeze({ high: 'High', medium: 'Medium', low: 'Low' });
/** A case's kind in words: a chat report, or the spawn grants' count. */
const KIND_WORDS = Object.freeze({ chat: 'Chat report', spawn: 'Spawn check' });
/** The reviewer's severity, 1 to 3, in words. */
const SEVERITY_WORDS = Object.freeze({ 1: 'low', 2: 'medium', 3: 'high' });

/** The cases routes' refusals the other tabs never meet, and the Discord check each act asks. */
const REPORT_REFUSALS = Object.freeze({
  'no-case': 'This player has no open case now.',
  'staff-claimed': 'Another staff member holds this case.',
  'staff-one-case': 'You already hold another case. Let it go first.',
  'case-closed': 'This case is closed already.',
  'case-acted': 'Someone acted on this case a moment ago. Look again.',
  'not-developer': 'Only an Admin can act on a spawn case.',
  'not-moderator': 'Only staff can do this.',
  'bad-minutes': 'Pick a mute length.',
  'bad-days': 'Pick a ban length.',
  'discord-again': 'Discord did not confirm your role. Sign in again.',
  'discord-only': 'Your account has no Discord sign-in. Sign in again.',
});

/** A refusal's words on this tab, or the staff tabs' own. @param {unknown} error */
export function reportsRefusalWords(error) {
  return typeof error === 'string' && Object.hasOwn(REPORT_REFUSALS, error)
    ? REPORT_REFUSALS[/** @type {keyof typeof REPORT_REFUSALS} */ (error)]
    : refusalWords(error);
}

/** The list's heading: `2 high of 9 open`, or that none is open. @param {{ total?: number, high?: number }} answer */
export function casesHeadWords(answer) {
  const total = Number(answer?.total) || 0;
  if (!total) return 'No report is open.';
  return `${Number(answer?.high) || 0} high of ${total} open`;
}

/** A case's level in words. @param {unknown} level */
export const levelWords = (level) => LEVEL_WORDS[/** @type {keyof typeof LEVEL_WORDS} */ (level)] ?? 'Low';

/** A case's kind in words. @param {unknown} kind */
export const kindWords = (kind) => KIND_WORDS[/** @type {keyof typeof KIND_WORDS} */ (kind)] ?? String(kind ?? 'Case');

/**
 * Who holds a case, in words: `yours`, `held by Name`, `held by Name, left idle`, or '' for nobody.
 * @param {{ mine?: boolean, name?: string|null, idle?: boolean } | null | undefined} claim
 */
export function claimWords(claim) {
  if (!claim) return '';
  const holder = claim.mine ? 'yours' : `held by ${claim.name ?? 'staff'}`;
  return claim.idle ? `${holder}, left idle` : holder;
}

/**
 * One case's row in the list: its title, level, the facts beside it, why it ranks where it does, and who holds it.
 * @param {any} item a /v1/staff/cases row @param {string} [locale]
 */
export function caseRowView(item, locale = undefined) {
  const reasons = Array.isArray(item?.reasons) && item.reasons.length ? item.reasons.join(', ') : null;
  const reporters = Number(item?.reports) || 0;
  const opened = whenWords(item?.openedAt, locale);
  return {
    title: item?.name || item?.target || '?',
    level: CASE_LEVELS.includes(item?.level) ? item.level : 'low',
    levelWords: levelWords(item?.level),
    facts: [kindWords(item?.kind), reasons, countWords(reporters, 'reporter'), opened ? `opened ${opened}` : null].filter(Boolean).join(' · '),
    why: Array.isArray(item?.why) ? item.why.filter(Boolean).join(' · ') : '',
    claim: claimWords(item?.claim),
  };
}

/** The cases another Admin took from this member, a line each. @param {any[]} lost */
export function lostLines(lost) {
  return (Array.isArray(lost) ? lost : []).map((taken) => `${taken?.by ?? 'Another Admin'} took the case on ${taken?.name ?? taken?.target ?? '?'}.`);
}

/** A chat line's time in words: the relay stamps lines in ms, older rows in seconds. @param {unknown} at */
export function lineTimeWords(at, locale = undefined) {
  if (!Number.isFinite(at)) return '';
  const seconds = /** @type {number} */ (at) > 1e12 ? Math.floor(/** @type {number} */ (at) / 1000) : /** @type {number} */ (at);
  return whenWords(seconds, locale);
}

/**
 * A case's chat lines as the page draws them, oldest first: each with its time, speaker, tab and words, whether the
 * reported player said it (`own`), and whether the AI check flagged it (`flagged`, by its time and speaker).
 * @param {any} caseView the /v1/staff/case answer's `case`
 */
export function caseLineViews(caseView, locale = undefined) {
  const flaggedLine = caseView?.ai?.line ?? null;
  return (Array.isArray(caseView?.lines) ? caseView.lines : []).map((line) => ({
    when: lineTimeWords(line?.at, locale),
    who: line?.name ?? '?',
    tab: line?.tab ?? '',
    text: line?.text ?? '',
    own: !!caseView?.target && line?.sub === caseView.target,
    flagged: !!flaggedLine && line?.at === flaggedLine.at && line?.sub === flaggedLine.sub,
  }));
}

/**
 * The AI check's verdict in words: its category, severity and how sure it was, and whether it only advised; or that it
 * has not read the case. @param {any} ai the case's `ai`
 */
export function aiWords(ai) {
  if (!ai?.category) return 'The AI check has not read this case.';
  const severity = SEVERITY_WORDS[/** @type {1|2|3} */ (Number(ai.severity))] ?? String(ai.severity ?? '?');
  const sure = Number.isFinite(ai.confidence) ? `, ${Math.round(ai.confidence * 100)}% sure` : '';
  const shadow = ai.mode === 'shadow' ? ' It only advises.' : '';
  return `AI check: ${ai.category}, ${severity}${sure}.${shadow}`;
}

/**
 * The strike record's summary line: strikes standing, what the next answer is, and a mute or ban that stands now.
 * @param {any} record the /v1/staff/case answer's `record` @param {number} nowSeconds
 */
export function recordWords(record, nowSeconds, locale = undefined) {
  const strikes = Number(record?.strikes) || 0;
  const next = record?.next === 'ban' ? 'next is a ban' : Number.isFinite(record?.next) ? `next mute ${muteLengthWords(record.next)}` : null;
  const standing = [];
  if (record?.bannedUntil > nowSeconds) standing.push(`banned until ${whenWords(record.bannedUntil, locale)}`);
  if (record?.mutedUntil > nowSeconds) standing.push(`muted until ${whenWords(record.mutedUntil, locale)}`);
  return [countWords(strikes, 'strike'), next, ...standing].filter(Boolean).join(' · ');
}

/** One act in the strike record's history, in words. @param {any} act a `record.history` row */
export function historyLine(act, locale = undefined) {
  const until = act?.until ? ` until ${whenWords(act.until, locale)}` : '';
  const reason = act?.reason ? `: ${act.reason}` : '';
  const by = act?.by ? ` by ${act.by}` : '';
  const voided = act?.voided ? ' (voided)' : '';
  return `${whenWords(act?.at, locale)} ${act?.kind ?? '?'}${until}${by}${reason}${voided}`;
}

/** A mute's length in words: `30 min`, `4 h`, `7 days`. @param {number} minutes */
export function muteLengthWords(minutes) {
  if (minutes < 60) return `${minutes} min`;
  if (minutes < 1440) return `${minutes / 60} h`;
  return countWords(minutes / 1440, 'day');
}

/**
 * The mute lengths Mute offers, shortest first, and the one picked: the ladder's next mute where the record names one
 * (added when the usual lengths lack it), else an hour. @param {any} record
 */
export function muteChoices(record) {
  const next = Number.isSafeInteger(record?.next) && record.next > 0 ? record.next : null;
  const minutes = [...new Set([...MUTE_MINUTES, ...(next ? [next] : [])])].sort((a, b) => a - b);
  return { minutes, picked: next ?? 60 };
}

/** The words said when a case act is done. @param {'claim'|'release'|'mute'|'ban'|'dismiss'} act @param {string} name */
export function caseActedWords(act, name) {
  const words = {
    claim: `You hold the case on ${name}.`,
    release: `You let go of the case on ${name}.`,
    mute: `Muted ${name}. The case is closed.`,
    ban: `Banned ${name}. The case is closed.`,
    dismiss: `Dismissed the case on ${name}.`,
  };
  return words[act] ?? 'Done.';
}
