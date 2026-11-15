// @ts-check
// The servers' status in words: what each state is called, the one line that sums them, and each day's bar.
import { t } from '../systems/textManager.js';

/** A service's state as the page shows it: its word and its class. @param {string} state */
export function statusWord(state) {
  if (state === 'ok') return { text: t('site.status.up', 'Up'), cls: 'good' };
  if (state === 'slow') return { text: t('site.status.slow', 'Slow'), cls: 'warn' };
  if (state === 'down') return { text: t('site.status.down', 'Down'), cls: 'bad' };
  return { text: t('site.status.unknown', 'Not known'), cls: '' };
}

/**
 * The one line over the page. `status` is the service's answer, or null when it could not be asked: then the
 * account service itself is what is down, or the feed is switched off (`error` says which).
 * @param {any} status @param {string|null} [error]
 */
export function statusLine(status, error = null) {
  if (!status) {
    if (error === 'site-closed') return { text: t('site.status.closed', 'The status feed is switched off.'), cls: '' };
    if (error === 'rate') return { text: t('site.status.rate', 'Too many checks from your address. Wait a minute.'), cls: 'warn' };
    return { text: t('site.status.unreached', 'Your device could not reach the account service.'), cls: 'bad' };
  }
  if (status.accounts === 'down' || status.relay === 'down') return { text: t('site.status.someDown', 'Something is down. The team is told when this happens.'), cls: 'bad' };
  if (status.accounts === 'slow') return { text: t('site.status.someSlow', 'The servers are up, and slower than usual.'), cls: 'warn' };
  return { text: t('site.status.allUp', 'All servers are up.'), cls: 'good' };
}

/** The count of players as a line, or null when the service does not publish it. @param {any} status */
export function onlineLine(status) {
  const count = status?.online;
  if (!Number.isSafeInteger(count) || count < 0) return null;
  return t('site.status.online', '{n, plural, one {# player online now} other {# players online now}}', { n: count });
}

/** A day's share of good checks, and the class of its bar. @param {{ up: number, of: number }} day */
export function dayShare(day) {
  const share = day.of > 0 ? Math.min(1, Math.max(0, day.up / day.of)) : 0;
  return { share, cls: share >= 0.995 ? 'good' : share >= 0.95 ? 'warn' : 'bad' };
}

/** A day's bar as words, for its label. @param {{ day: string, up: number, of: number }} day */
export function dayLabel(day) {
  const percent = Math.floor(dayShare(day).share * 1000) / 10;
  return t('site.status.dayLabel', '{day}: up {percent}% of the time', { day: day.day, percent: String(percent) });
}

/**
 * Draw the history's bars into an element. Answers how many days were drawn.
 * @param {any} doc @param {any} into @param {Array<{ day: string, up: number, of: number }>} days
 */
export function drawDays(doc, into, days) {
  const good = (days ?? []).filter((day) => day && typeof day.day === 'string' && Number.isFinite(day.up) && Number.isFinite(day.of));
  into.replaceChildren(
    ...good.map((day) => {
      const { share, cls } = dayShare(day);
      const bar = doc.createElement('li');
      bar.className = `day ${cls}`;
      bar.style.setProperty('--share', String(Math.max(0.06, share)));
      bar.setAttribute('title', dayLabel(day));
      const said = doc.createElement('span');
      said.className = 'sr';
      said.textContent = dayLabel(day);
      bar.append(said);
      return bar;
    }),
  );
  return good.length;
}
