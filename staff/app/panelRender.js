// @ts-check
// One way to show whatever a staff route answers: an object as a list of facts, a list of objects as a table, a
// moment as a date, an account id as a link to that player. A view of its own is written only where staff do more
// than read.
import { make, when } from './panelDom.js';

/** An account id's shape (src/net/identityToken.js ID_RE). */
export const ID_RE = /^[A-Za-z0-9_-]{24}$/;
/** The keys under which an id names a player, so the value links to that player's card. */
export const PLAYER_KEYS = new Set(['target', 'player', 'playerId', 'player_id', 'sub', 'account', 'owner', 'seller', 'buyer', 'reporter', 'actor', 'staff', 'holder', 'from', 'to', 'who']);
/** The columns a table shows before it stops; the rest are in the row's own page or its JSON. */
export const COLUMNS_MAX = 10;
/** The rows a table shows; a route that pages says so. */
export const ROWS_MAX = 500;

/** Whether a key names a moment in seconds. @param {string} key @param {unknown} value */
export const isMoment = (key, value) =>
  typeof value === 'number' && value > 1_000_000_000 && value < 300_000_000_000 && /(^at$|At$|_at$|^until$|Until$|^ts$|^since$|^seen$|expires|^day$|^asOf$|^lastUsed$|^lastSeen$)/.test(key) && key !== 'day';

/** A label from a key: `lastSeen` and `last_seen` both read "last seen". @param {string} key */
export const labelOf = (key) =>
  String(key)
    .replace(/_/g, ' ')
    .replace(/([a-z0-9])([A-Z])/g, '$1 $2')
    .toLowerCase();

/** One value as a node. @param {string} key @param {unknown} value @returns {Node} */
export function valueNode(key, value) {
  if (value === null || value === undefined || value === '') return make('span', { class: 'note' }, '-');
  if (typeof value === 'boolean') return document.createTextNode(value ? 'yes' : 'no');
  if (isMoment(key, value)) return make('span', { title: String(value) }, when(/** @type {number} */ (value)));
  if (typeof value === 'number') return document.createTextNode(value.toLocaleString('en'));
  if (typeof value === 'string') {
    if (ID_RE.test(value) && PLAYER_KEYS.has(key)) return make('a', { class: 'mono', href: `#/player/${value}` }, value);
    return document.createTextNode(value);
  }
  if (Array.isArray(value)) {
    if (!value.length) return make('span', { class: 'note' }, 'none');
    if (value.every((each) => each && typeof each === 'object' && !Array.isArray(each))) return tableNode(/** @type {object[]} */ (value));
    return document.createTextNode(value.map((each) => (typeof each === 'object' ? JSON.stringify(each) : String(each))).join(', '));
  }
  return factsNode(/** @type {Record<string, unknown>} */ (value));
}

/** An object as a list of facts. @param {Record<string, unknown>} facts */
export function factsNode(facts) {
  const list = make('dl', { class: 'facts' });
  for (const [key, value] of Object.entries(facts)) list.append(make('dt', null, labelOf(key)), make('dd', null, valueNode(key, value)));
  return list;
}

/** The columns of a list of objects: every key, in the order first seen. @param {object[]} rows */
export function columnsOf(rows) {
  const keys = [];
  for (const row of rows.slice(0, 50)) for (const key of Object.keys(row)) if (!keys.includes(key)) keys.push(key);
  return keys;
}

/**
 * A list of objects as a table. `open` gives a row a link of its own in the first column.
 * @param {object[]} rows @param {{ columns?: string[], open?: (row: any) => string|null }} [how]
 */
export function tableNode(rows, { columns = columnsOf(rows).slice(0, COLUMNS_MAX), open = () => null } = {}) {
  const head = make('tr', null, ...columns.map((key) => make('th', null, labelOf(key))));
  const body = rows.slice(0, ROWS_MAX).map((row) => {
    const cells = columns.map((key, i) => {
      const node = valueNode(key, /** @type {any} */ (row)[key]);
      const link = i === 0 ? open(row) : null;
      return make('td', null, link ? make('a', { href: link }, node) : node);
    });
    return make('tr', null, ...cells);
  });
  const table = make('table', { class: 'table' }, make('thead', null, head), make('tbody', null, ...body));
  const more = rows.length > ROWS_MAX ? make('p', { class: 'note' }, `${rows.length - ROWS_MAX} more rows are not shown.`) : null;
  return make('div', { class: 'scroll' }, table, more);
}

/**
 * A route's whole answer: its lists as tables under their own names, and everything else as facts above them.
 * @param {any} data
 */
export function answerNode(data) {
  if (!data || typeof data !== 'object') return make('p', { class: 'note' }, 'Nothing was answered.');
  const facts = /** @type {Record<string, unknown>} */ ({});
  const parts = [];
  for (const [key, value] of Object.entries(data)) {
    if (Array.isArray(value) && value.length && value.every((each) => each && typeof each === 'object' && !Array.isArray(each))) {
      parts.push(make('h3', null, `${labelOf(key)} (${value.length})`), tableNode(value));
    } else facts[key] = value;
  }
  const top = Object.keys(facts).length ? factsNode(facts) : null;
  return make('div', null, top, ...parts);
}
