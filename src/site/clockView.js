// @ts-check
// The shared clock drawn on a page: a list of rows, each counting to its moment, kept in step once a second.
import { t } from '../systems/textManager.js';
import { siteClockText } from './siteClock.js';

/** The glyph each kind of row wears. */
export const CLOCK_GLYPHS = Object.freeze({ gate: 'gate', serpent: 'wave', ketch: 'airship', seat: 'crown', reset: 'hourglass' });

/** How often a drawn clock is read again, ms. */
export const CLOCK_TICK_MS = 1000;

/**
 * One row as a list item. The words are set as text, never as markup.
 * @param {any} doc @param {import('./siteClock.js').ClockRow} row @param {number} now
 */
export function clockItem(doc, row, now) {
  const item = doc.createElement('li');
  item.className = 'panel';
  if (row.live) item.classList.add('on');
  item.setAttribute('data-row', row.id);
  const tile = doc.createElement('i');
  tile.className = 'tile';
  tile.setAttribute('aria-hidden', 'true');
  tile.setAttribute('data-glyph', CLOCK_GLYPHS[row.kind] ?? 'hourglass');
  const dot = doc.createElement('i');
  dot.className = 'dot';
  dot.setAttribute('aria-hidden', 'true');
  const body = doc.createElement('span');
  const name = doc.createElement('span');
  name.className = 'name';
  name.textContent = row.name;
  const note = doc.createElement('span');
  note.className = 'place';
  note.textContent = row.note;
  body.append(name, note);
  const when = doc.createElement('span');
  when.className = 'when';
  const label = doc.createElement('span');
  label.className = 'when-label';
  label.textContent = row.live ? t('site.clock.endsIn', 'Ends in') : t('site.clock.startsIn', 'Starts in');
  const time = doc.createElement('span');
  time.className = 'when-time';
  time.textContent = siteClockText(row.at - now);
  when.append(label, time);
  item.append(tile, dot, body, when);
  return item;
}

/**
 * Draw `rows` into a list, replacing what it held. Answers how many were drawn.
 * @param {any} doc @param {any} list @param {ReadonlyArray<import('./siteClock.js').ClockRow>} rows @param {number} now
 */
export function drawClock(doc, list, rows, now) {
  if (!list) return 0;
  list.replaceChildren(...rows.map((row) => clockItem(doc, row, now)));
  return rows.length;
}

/**
 * Keep a page's clocks in step. `lists` maps a list's element to the function that reads its rows at a moment.
 * Each second the rows are read again, so a row that ends gives way to the one after it. Answers a stop.
 * @param {any} doc @param {Array<[any, (now: number) => ReadonlyArray<import('./siteClock.js').ClockRow>]>} lists
 * @param {{ now?: () => number, every?: (fn: () => void, ms: number) => any, stop?: (id: any) => void, after?: (now: number) => void }} [io]
 */
export function runClock(doc, lists, { now = Date.now, every = setInterval, stop = clearInterval, after = () => {} } = {}) {
  const tick = () => {
    const at = now();
    for (const [list, read] of lists) drawClock(doc, list, read(at), at);
    after(at);
  };
  tick();
  const id = every(tick, CLOCK_TICK_MS);
  return () => stop(id);
}
