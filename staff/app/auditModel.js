// The Audit log tab's view models: one audit row in words - when, who, what they did, to whom, how it ended and a short
// line of its details - and the filters a search sends. Pure: nothing here touches the document, the network or the
// clock. The rows are the service's own (server-account/src/staff.js /v1/staff/audit).
import { whenWords, refusalWords } from './actionsModel.js';

/** The longest detail line a row shows; the whole detail is its hover. */
export const DETAIL_WORDS_MAX = 120;
/** The longest filter the service reads (staff.js reads 64 characters of each). */
export const FILTER_MAX = 64;
/** Rows one page asks for. */
export const AUDIT_PAGE = 50;

/** The acts staff take most, in words. Any other act is shown as the service wrote it. */
const ACT_WORDS = Object.freeze({
  ban: 'Ban',
  mute: 'Mute',
  unban: 'Unban',
  dismiss: 'Dismissed a case',
  freeze: 'Freeze',
  unfreeze: 'Unfreeze',
  'freeze-push': 'Pushed a freeze again',
  message: 'Message on screen',
  'chat-line': 'Direct chat line',
  'chat-open': 'Opened a direct chat',
  'chat-close': 'Closed a direct chat',
  rename: 'Rename',
  'note-add': 'Added a staff note',
  'watch-add': 'Watched a player',
  'watch-remove': 'Stopped watching a player',
  'item-hold': 'Held a piece',
  'item-release': 'Released a piece',
  'item-revoke': 'Revoked a piece',
  'item-give': 'Gave an item',
  'give-check': 'Looked at an item to give',
  'gold-remove': 'Removed gold',
  'marks-remove': 'Removed silver',
  'trade-hold': 'Trade hold',
  'trade-unhold': 'Lifted a trade hold',
  'board-remove': 'Removed a board note',
  'board-restore': 'Restored a board note',
  'board-moderate': 'Board note act',
  'market-pull': 'Pulled a listing',
  'market-remove': 'Removed a listing',
  'config-set': 'Changed a setting',
  'config-set-unsaid': 'A setting change did not land',
  'limit-set': 'Changed a status limit',
  'chat-red': 'Red line to everyone',
  'chat-red-unsaid': 'A red line did not go out',
  'case-claim': 'Claimed a case',
  'case-release': 'Let a case go',
  'event-start': 'Started an event',
  'event-clear': 'Ended an event',
  'abyss-start': 'Raised an Abyss Dungeon',
  'contested-trail': 'Wrote a trail check',
  notice: 'Server notice',
  'signout-all': 'Signed a player out',
  logout: 'Signed out of staff',
  refused: 'Refused at a door',
});
/** A role in words. */
const ROLE_WORDS = Object.freeze({ admin: 'Admin', moderator: 'Moderator', player: 'Player' });
/** An outcome in words, and its class on the row. */
const OUTCOME_WORDS = Object.freeze({ ok: 'done', denied: 'denied', failed: 'failed' });
/** The details most worth a glance, in the order a row shows them. */
const DETAIL_FIRST = Object.freeze(['name', 'minutes', 'days', 'reason', 'error', 'need', 'path', 'to', 'from', 'note', 'amount', 'removed', 'len', 'case', 'char', 'key']);

/** The audit route's own refusals, and the Discord check a staff door asks. */
const AUDIT_REFUSALS = Object.freeze({
  'staff-owner': 'Only an owner can read the audit log on this service.',
  'discord-again': 'Discord did not confirm your role. Sign in again.',
});

/** A refusal's words on this tab, or the staff tabs' own. @param {unknown} error */
export function auditRefusalWords(error) {
  return typeof error === 'string' && Object.hasOwn(AUDIT_REFUSALS, error)
    ? AUDIT_REFUSALS[/** @type {keyof typeof AUDIT_REFUSALS} */ (error)]
    : refusalWords(error);
}

/** An act in words: the known ones plainly, a read as `Read ...`, else as written. @param {unknown} act */
export function actWords(act) {
  const word = typeof act === 'string' ? act : '';
  if (Object.hasOwn(ACT_WORDS, word)) return ACT_WORDS[/** @type {keyof typeof ACT_WORDS} */ (word)];
  if (word.endsWith('-read')) return `Read ${word.slice(0, -'-read'.length).replace(/-/g, ' ')}`;
  return word || '?';
}

/** A role in words. @param {unknown} role */
export const roleWords = (role) => ROLE_WORDS[/** @type {keyof typeof ROLE_WORDS} */ (role)] ?? String(role ?? '');

/** An outcome's word, also the row's class: `ok`, `denied` or `failed`. @param {unknown} outcome */
export const outcomeOf = (outcome) => (outcome === 'denied' || outcome === 'failed' ? outcome : 'ok');

/** A detail value as a row shows it: a word or number as it is, a list by its length, nothing for an object. */
function detailValueWords(value) {
  if (value == null) return null;
  if (typeof value === 'string') return value;
  if (typeof value === 'number' || typeof value === 'boolean') return String(value);
  if (Array.isArray(value)) return `${value.length} items`;
  return null;
}

/**
 * A row's detail as one short line, `key=value` pairs, the telling ones first, cut at DETAIL_WORDS_MAX; and the whole
 * detail as JSON for its hover. @param {unknown} detail
 */
export function detailWords(detail) {
  if (!detail || typeof detail !== 'object' || Array.isArray(detail)) return { line: '', whole: '' };
  const record = /** @type {Record<string, unknown>} */ (detail);
  const keys = [...DETAIL_FIRST.filter((key) => Object.hasOwn(record, key)), ...Object.keys(record).filter((key) => !DETAIL_FIRST.includes(key))];
  const pairs = [];
  for (const key of keys) {
    const value = detailValueWords(record[key]);
    if (value !== null && value !== '') pairs.push(`${key}=${value}`);
  }
  let line = pairs.join(' ');
  if (line.length > DETAIL_WORDS_MAX) line = `${line.slice(0, DETAIL_WORDS_MAX - 3)}...`;
  let whole = '';
  try {
    whole = JSON.stringify(detail, null, 1);
  } catch {
    whole = '';
  }
  return { line, whole };
}

/**
 * One audit row as the page draws it: when, who and their role, the act in words, to whom (the name its detail
 * carries, else the account id), how it ended, and its details. @param {any} row a /v1/staff/audit row
 */
export function auditRowView(row, locale = undefined) {
  const detail = detailWords(row?.detail);
  const name = typeof row?.detail?.name === 'string' && row.detail.name ? row.detail.name : null;
  return {
    id: row?.id ?? null,
    when: whenWords(row?.at, locale) || '-',
    who: row?.actorName || row?.actor || '?',
    role: roleWords(row?.role),
    act: actWords(row?.act),
    rawAct: typeof row?.act === 'string' ? row.act : '',
    target: name ?? row?.target ?? '',
    targetId: row?.target ?? null,
    outcome: outcomeOf(row?.outcome),
    outcomeWords: OUTCOME_WORDS[outcomeOf(row?.outcome)],
    detail: detail.line,
    detailWhole: detail.whole,
  };
}

/**
 * The body a search sends: each filter trimmed and kept only when given, a page's size, and the page to start before.
 * @param {{ act?: string, target?: string, actor?: string }} filters @param {number|null} [before]
 */
export function auditQuery(filters, before = null) {
  const clean = (value) => (typeof value === 'string' ? value.trim().slice(0, FILTER_MAX) : '');
  /** @type {Record<string, string|number>} */
  const body = { limit: AUDIT_PAGE };
  for (const key of /** @type {const} */ (['act', 'target', 'actor'])) {
    const value = clean(filters?.[key]);
    if (value) body[key] = value;
  }
  if (Number.isSafeInteger(before) && /** @type {number} */ (before) > 0) body.before = before;
  return body;
}

/** The page after this one: the last row's id, or null when the page was not full. @param {any[]} rows @param {number} pageSize */
export function nextBefore(rows, pageSize) {
  if (!Array.isArray(rows) || !rows.length || rows.length < pageSize) return null;
  const last = rows[rows.length - 1]?.id;
  return Number.isSafeInteger(last) ? last : null;
}
