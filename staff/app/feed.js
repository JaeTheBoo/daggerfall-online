// The live feed: the newest events, one line each, newest on top. A line opens the same panel a dot does.
import { h, fill } from './dom.js';
import { fmtClock, whoWords, eventCount, fmtCount, hasPlace } from './model.js';
import { kindColour, kindWords } from './kinds.js';
import { placeWords } from './worldFrame.js';

/** The most lines the feed holds: it is a glance at the newest, and the map and timeline hold the rest. */
export const FEED_MOST = 150;

/** Where an event happened, in a few words: its place, then its room. */
export const whereWords = (e) => [hasPlace(e) ? placeWords(e.x, e.y) : null, e.r ?? null].filter(Boolean).join(' · ') || 'No place';

/** One event as a line: its time, its kind's colour, why, who and where. */
export function eventLine(e, { onPick, withDay = false, current = false }) {
  const many = eventCount(e) > 1 ? ` ×${fmtCount(eventCount(e))}` : '';
  return h(
    'button',
    { class: withDay ? 'ev day' : 'ev', type: 'button', 'aria-current': current ? 'true' : null, title: `${kindWords(e.k)}: ${e.w}`, onclick: () => onPick({ type: 'event', e }) },
    h('time', { text: fmtClock(e.at, withDay) }),
    h('i', { style: { background: kindColour(e.k) } }),
    h('span', { class: 'what' }, h('b', { text: e.w }), `${many} · ${whoWords(e)}`),
    h('span', { class: 'where', text: whereWords(e) }),
  );
}

export function createFeed({ onPick }) {
  const list = h('div', { class: 'list' });
  const count = h('span', { class: 'dim num' });
  const el = h('section', { class: 'card feed', 'aria-label': 'Newest events' }, h('header', null, h('h2', { text: 'Live feed' }), count), list);
  return {
    el,
    /** @param {{ events: any[], picked?: any, withDay?: boolean }} state events newest first */
    render({ events, picked = null, withDay = false }) {
      count.textContent = events.length > FEED_MOST ? `newest ${FEED_MOST} of ${fmtCount(events.length)}` : fmtCount(events.length);
      if (!events.length) {
        fill(list, h('p', { class: 'quiet', text: 'No events match.' }));
        return;
      }
      // a reading-again must not throw the reader back to the top of a list they had scrolled
      const at = list.scrollTop;
      fill(list, ...events.slice(0, FEED_MOST).map((e) => eventLine(e, { onPick, withDay, current: picked?.type === 'event' && picked.e.id === e.id })));
      list.scrollTop = at;
    },
  };
}
