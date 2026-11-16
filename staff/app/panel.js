// The side panel: everything the service told about one event or one room, laid out as rows a person can read,
// with the two ways on from an event: more from its character, more at its place.
import { h, fill } from './dom.js';
import { detailRows, eventCount, fmtAge, fmtClock, fmtCount, fmtFull, hasPlace, roomParts, roomMean, roomLate, tickHeat, TICK_BUDGET_MS } from './model.js';
import { kindColour, kindWords } from './kinds.js';
import { placeWords } from './worldFrame.js';
import { eventLine } from './feed.js';
import { heatColour } from './mapView.js';

const GRAVITY = { 1: 'A note', 2: 'A warning', 3: 'A fault or a cheat' };
const SOURCES = { gs: 'The game server', home: "The characters' homes" };

const fact = (name, ...value) => [h('dt', { text: name }), h('dd', null, ...value)];
const facts = (...rows) => h('dl', { class: 'facts' }, ...rows.flat());
const idOf = (id) => h('small', { text: ` ${id}` });
const named = (name, id) => (name || id ? [name ?? 'No name told', id ? idOf(id) : null] : ['None']);

/**
 * @param {{ onClose: () => void, onPick: (pick: any) => void, onFilter: (filter: { c?: string, cn?: string, r?: string }) => void,
 *   onShow: (x: number, y: number) => void, now?: () => number }} deps
 */
export function createPanel({ onClose, onPick, onFilter, onShow, now = () => Date.now() }) {
  const title = h('h2');
  const body = h('div', { class: 'body' });
  const close = h('button', { class: 'btn', type: 'button', 'aria-label': 'Close the panel', onclick: onClose }, 'Close');
  const el = h('aside', { class: 'panel', hidden: true, 'aria-label': 'Details' }, h('header', null, title, close), body);
  el.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape') onClose();
  });

  function showEvent(e) {
    fill(title, h('i', { style: { background: kindColour(e.k) } }), `${kindWords(e.k)}: ${e.w}`);
    const detail = detailRows(e.d, e.k);
    const room = typeof e.d?.room === 'string' ? e.d.room : e.r;
    const acts = h(
      'div',
      { class: 'acts' },
      e.c ? h('button', { class: 'btn', type: 'button', onclick: () => onFilter({ c: e.c, cn: e.cn }) }, 'More from this character') : null,
      e.r ? h('button', { class: 'btn', type: 'button', onclick: () => onFilter({ r: e.r }) }, 'More at this place') : null,
      hasPlace(e) ? h('button', { class: 'btn', type: 'button', onclick: () => onShow(e.x, e.y) }, 'Show on the map') : null,
    );
    fill(
      body,
      facts(
        fact('Kind', kindWords(e.k)),
        fact('Why', h('span', { class: 'mono', text: e.w })),
        fact('Gravity', GRAVITY[e.sev] ?? String(e.sev ?? '-')),
        fact('When', fmtClock(e.at, true), idOf(`${fmtAge(now() - e.at)} ago`)),
        fact('Character', ...named(e.cn, e.c)),
        fact('Account', ...named(e.an, e.a)),
        fact('Room', room ? h('span', { class: 'mono', text: room }) : 'None'),
        fact('Place', hasPlace(e) ? placeWords(e.x, e.y) : 'No place on the map', hasPlace(e) ? idOf(`${e.x}, ${e.y}`) : null),
        fact('How many', fmtFull(eventCount(e)), eventCount(e) > 1 ? idOf('alike, told as one') : null),
        fact('Told by', SOURCES[e.src] ?? String(e.src ?? '-')),
        fact('Event', h('span', { class: 'mono', text: String(e.id ?? '-') })),
      ),
      detail.length ? h('div', null, h('h3', { text: 'What it said' }), facts(...detail.map(([k, v]) => fact(k, h('span', { class: 'mono', text: v }))))) : null,
      acts,
    );
  }

  function showRoom(room) {
    const parts = roomParts(room.r);
    const mean = roomMean(room);
    const heat = heatColour(tickHeat(mean));
    fill(title, h('i', { style: { background: heat } }), `Room ${room.r}`);
    fill(
      body,
      facts(
        fact('Room', h('span', { class: 'mono', text: room.r })),
        fact('Sort', parts.kind || '-'),
        fact('Place', hasPlace(room) ? placeWords(room.x, room.y) : 'No place on the map', hasPlace(room) ? idOf(`${room.x}, ${room.y}`) : null),
        fact('Players', h('span', { class: 'mono', text: fmtFull(room.seats) }), idOf('the most seen')),
        fact('Foes', h('span', { class: 'mono', text: fmtFull(room.foes) }), idOf('the most seen')),
        fact('Mean step', h('span', { class: 'mono', text: `${fmtFull(mean)} ms` }), idOf(`of ${TICK_BUDGET_MS} ms allowed`)),
        fact('Worst step', h('span', { class: 'mono', text: `${fmtFull(room.tickMost)} ms` })),
        fact('Steps', h('span', { class: 'mono', text: fmtFull(room.ticks) })),
        fact('Time in steps', h('span', { class: 'mono', text: `${fmtFull(room.tickMs)} ms` })),
        fact('Minutes told', h('span', { class: 'mono', text: fmtFull(room.minutes) })),
        fact('Fell behind', roomLate(room) ? 'Yes: a step ran past what is allowed' : 'No'),
      ),
      h('div', null, h('h3', { text: 'Load' }), h('div', { class: 'meter' }, h('b', { style: { width: `${Math.round(tickHeat(mean) * 100)}%`, background: heat } }))),
      h(
        'div',
        { class: 'acts' },
        h('button', { class: 'btn', type: 'button', onclick: () => onFilter({ r: room.r }) }, 'Events in this room'),
        hasPlace(room) ? h('button', { class: 'btn', type: 'button', onclick: () => onShow(room.x, room.y) }, 'Show on the map') : null,
      ),
    );
  }

  function showCluster(items) {
    const first = items[0];
    fill(title, `${fmtCount(items.length)} events at one place`);
    fill(
      body,
      facts(fact('Place', hasPlace(first) ? placeWords(first.x, first.y) : 'No place on the map', hasPlace(first) ? idOf(`${first.x}, ${first.y}`) : null)),
      h('div', null, ...[...items].sort((a, b) => b.at - a.at).map((e) => eventLine(e, { onPick, withDay: true }))),
    );
  }

  return {
    el,
    /** Show a pick, or hide the panel for none. */
    show(pick) {
      el.hidden = !pick;
      if (!pick) return;
      if (pick.type === 'event') showEvent(pick.e);
      else if (pick.type === 'room') showRoom(pick.room);
      else showCluster(pick.items);
      el.scrollTop = 0;
      close.focus({ preventScroll: true });
    },
  };
}
