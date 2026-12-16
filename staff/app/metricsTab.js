// The Metrics tab: the head strip, the world map with its events and hotspots, the timeline, the graphs and the
// live feed, all over one span of time. It holds what was last read and what the reader chose (a span, the kinds
// shown, a slice of time, one character or room), and hands each view the part it draws.
import { h, fill } from './dom.js';
import { loadWindow, gateOf } from './data.js';
import { SPANS, DEFAULT_SPAN, spanOf, spanWindow, eventShown, hasPlace, freshness, fmtAge, fmtClock, fmtCount, roomMean, playersOnline, TICK_BUDGET_MS } from './model.js';
import { KIND_ORDER, kindColour, kindWords } from './kinds.js';
import { createMap } from './mapView.js';
import { createTimeline } from './timeline.js';
import { createGraphs, createHover } from './charts.js';
import { createFeed } from './feed.js';
import { createPanel } from './panel.js';

/** How often the tab reads again, and how often the ages in the head strip are counted on. */
export const REFRESH_MS = 30_000;
const AGES_MS = 5000;
const NO_PLACE_MOST = 10;
const LONG_SPAN_MS = 26 * 3_600_000;

/**
 * @param {{ data: any, onGate: (gate: string) => void, setStatus: (words: string, warn?: boolean) => void, now?: () => number }} deps
 */
export function createMetricsTab({ data, onGate, setStatus, now = () => Date.now() }) {
  const state = {
    spanKey: DEFAULT_SPAN,
    win: spanWindow(spanOf(DEFAULT_SPAN), now()),
    head: {},
    last: {},
    on: true,
    keys: {},
    rooms: [],
    sliceRooms: null,
    events: [],
    more: false,
    off: new Set(),
    slice: null,
    filter: { c: null, cn: null, r: null },
    layers: { events: true, rooms: true },
    picked: null,
    loaded: false,
  };
  let turn = 0;

  const hover = createHover();
  const pick = (p) => {
    state.picked = p;
    panel.show(p);
    map.setPicked(p);
    renderFeed();
  };
  const map = createMap({ onPick: pick });
  const timeline = createTimeline({
    hover,
    onSlice(slice) {
      state.slice = slice;
      state.sliceRooms = null;
      renderViews();
      loadSliceRooms();
    },
  });
  const graphs = createGraphs({ hover });
  const feed = createFeed({ onPick: pick });
  const panel = createPanel({
    onClose: () => pick(null),
    onPick: pick,
    onFilter(filter) {
      state.filter = { c: filter.c ?? null, cn: filter.cn ?? null, r: filter.r ?? null };
      refresh();
    },
    onShow(x, y) {
      map.el.scrollIntoView({ block: 'nearest' });
      map.focusOn(x, y);
    },
  });

  const notice = h('div', { class: 'notice', hidden: true });
  const tiles = h('div', { class: 'tiles' });
  // built once and marked as they change: a control that is made again loses the keyboard's place on it
  const spanButtons = new Map(
    SPANS.map((s) => [
      s.key,
      h(
        'button',
        {
          class: 'btn',
          type: 'button',
          onclick() {
            state.spanKey = s.key;
            state.slice = null;
            state.sliceRooms = null;
            renderHead();
            refresh();
          },
        },
        s.words,
      ),
    ]),
  );
  const head = h('div', { class: 'head' }, tiles, h('div', { class: 'spans', role: 'group', 'aria-label': 'Span of time' }, ...spanButtons.values()));
  const kindButtons = new Map(
    KIND_ORDER.map((k) => {
      const count = h('span', { class: 'num' });
      const button = h(
        'button',
        {
          class: 'kind',
          type: 'button',
          title: `Show or hide: ${kindWords(k)}`,
          onclick() {
            if (state.off.has(k)) state.off.delete(k);
            else state.off.add(k);
            renderViews();
          },
        },
        h('i', { style: { background: kindColour(k) } }),
        kindWords(k),
        count,
      );
      return [k, { button, count }];
    }),
  );
  const chips = h('div', { class: 'chips', hidden: true });
  const legend = h('div', { class: 'legend', role: 'group', 'aria-label': 'Kinds of event shown' }, ...[...kindButtons.values()].map((k) => k.button));
  const noPlace = h('div', { class: 'noplace', hidden: true });
  const whole = h('button', { class: 'btn', type: 'button', hidden: true, hint: 'Shows the whole span again.', onclick: () => setSlice(null) }, 'Whole span');
  const layerBox = (key, words) => {
    const box = h('input', { type: 'checkbox', checked: true });
    box.addEventListener('change', () => {
      state.layers[key] = box.checked;
      map.setLayers(state.layers);
    });
    return h('label', null, box, words);
  };
  const mapCard = h(
    'section',
    { class: 'card', 'aria-label': 'World map' },
    h('header', null, h('h2', { text: 'World map' }), legend, h('div', { class: 'toggles' }, layerBox('events', 'Events'), layerBox('rooms', 'Hotspots'), h('span', { class: 'heat', title: `A room's colour is its mean step, up to ${TICK_BUDGET_MS} ms. Its size is its players. A thick edge fell behind.` }, 'calm', h('i'), 'slow'))),
    map.el,
    noPlace,
  );
  const timeCard = h('section', { class: 'card', 'aria-label': 'Events over time' }, h('header', null, h('h2', { text: 'Events over time' }), whole), timeline.el);
  const el = h('div', { class: 'page' }, notice, head, chips, h('div', { class: 'cols' }, h('div', { class: 'stack' }, mapCard, timeCard), feed.el), graphs.el, panel.el);

  function setSlice(slice) {
    state.slice = slice;
    state.sliceRooms = null;
    renderViews();
    loadSliceRooms();
  }

  const shownKinds = () => new Set(KIND_ORDER.filter((k) => !state.off.has(k)));
  /** The events one character or room narrows to, before the kinds and the slice are applied. */
  const narrowed = () => state.events.filter((e) => eventShown(e, { c: state.filter.c, r: state.filter.r }));
  const visible = () => narrowed().filter((e) => eventShown(e, { kinds: shownKinds(), slice: state.slice }));
  const roomsNow = () => (state.slice ? (state.sliceRooms ?? state.rooms) : state.rooms);
  const withDay = () => state.win.to - state.win.from > LONG_SPAN_MS;

  function tile(name, value, unit = '', mood = '') {
    return h('div', { class: `tile ${mood}` }, h('div', { class: 'name', text: name }), h('div', { class: 'value' }, value, unit ? h('small', { text: ` ${unit}` }) : null));
  }
  function renderHead() {
    const t = now();
    const g = (k) => (Number.isFinite(state.head?.[k]) ? state.head[k] : null);
    const busy = g('main.busy');
    const p99 = g('tick.p99');
    const rooms = g('rooms');
    // a worker with no room steps nothing, so its tick time is no reading
    const idle = rooms === 0;
    const told = (name, at) => {
      const fresh = freshness(at, t);
      return tile(name, fresh === 'never' ? 'never' : fmtAge(t - at), fresh === 'never' ? '' : 'ago', fresh);
    };
    fill(
      tiles,
      tile('Players online', fmtCount(playersOnline(state.head, state.last?.home, t))),
      tile('In dungeons', fmtCount(g('seats'))),
      tile('Dungeon rooms', fmtCount(rooms)),
      tile('Main thread busy', fmtCount(busy), busy == null ? '' : '%', busy == null ? '' : busy >= 95 ? 'stale' : busy >= 85 ? 'late' : ''),
      idle
        ? tile('Tick p99', 'idle', 'no rooms')
        : tile('Tick p99', fmtCount(p99), p99 == null ? '' : 'ms', p99 == null ? '' : p99 >= TICK_BUDGET_MS ? 'stale' : p99 >= TICK_BUDGET_MS * 0.7 ? 'late' : ''),
      told('Game server told', state.last?.gs),
      told('Homes told', state.last?.home),
    );
    for (const [key, button] of spanButtons) button.setAttribute('aria-pressed', String(key === state.spanKey));
  }

  function renderChips() {
    const chip = (words, clear) => h('span', { class: 'chip' }, words, h('button', { type: 'button', 'aria-label': `Stop narrowing to ${words}`, onclick: clear }, '×'));
    const list = [];
    if (state.slice) list.push(chip(`Time: ${fmtClock(state.slice[0], withDay())} to ${fmtClock(state.slice[1], withDay())}`, () => setSlice(null)));
    const clearFilter = (part) => () => {
      state.filter = { ...state.filter, ...part };
      refresh();
    };
    if (state.filter.c) list.push(chip(`Character: ${state.filter.cn ? `${state.filter.cn} (${state.filter.c})` : state.filter.c}`, clearFilter({ c: null, cn: null })));
    if (state.filter.r) list.push(chip(`Room: ${state.filter.r}`, clearFilter({ r: null })));
    chips.hidden = !list.length;
    whole.hidden = !state.slice;
    fill(chips, ...list);
  }

  function renderLegend() {
    const inSlice = narrowed().filter((e) => eventShown(e, { slice: state.slice }));
    const counts = {};
    for (const e of inSlice) counts[e.k] = (counts[e.k] ?? 0) + 1;
    for (const [k, { button, count }] of kindButtons) {
      button.setAttribute('aria-pressed', String(!state.off.has(k)));
      count.textContent = fmtCount(counts[k] ?? 0);
    }
  }

  function renderNoPlace(events) {
    const lost = events.filter((e) => !hasPlace(e));
    const rooms = roomsNow().filter((r) => !hasPlace(r));
    noPlace.hidden = !(lost.length + rooms.length);
    if (noPlace.hidden) return;
    const pills = lost.slice(0, NO_PLACE_MOST).map((e) => h('button', { class: 'pill', type: 'button', title: kindWords(e.k), onclick: () => pick({ type: 'event', e }) }, h('i', { style: { background: kindColour(e.k) } }), `${e.w} · ${fmtClock(e.at)}`));
    if (lost.length > NO_PLACE_MOST) pills.push(h('button', { class: 'pill', type: 'button', onclick: () => pick({ type: 'cluster', items: lost }) }, `and ${fmtCount(lost.length - NO_PLACE_MOST)} more`));
    const roomPills = rooms.map((r) => h('button', { class: 'pill', type: 'button', onclick: () => pick({ type: 'room', room: r }) }, `${r.r} · ${fmtCount(r.seats)} players · ${fmtCount(roomMean(r))} ms`));
    fill(noPlace, h('span', { class: 'name', text: 'No place on the map' }), ...pills, ...roomPills);
  }

  function renderFeed() {
    feed.render({ events: visible(), picked: state.picked, withDay: withDay() });
  }

  /** Draw every view from what is held: no read is made. */
  function renderViews() {
    const events = visible();
    notice.hidden = state.on !== false;
    notice.textContent = 'Metrics are off on this service, so nothing new is being told.';
    renderHead();
    renderChips();
    renderLegend();
    map.setData({ events, rooms: roomsNow() });
    renderNoPlace(events);
    timeline.render({ events: narrowed(), win: state.win, slice: state.slice, kinds: shownKinds(), more: state.more });
    graphs.render({ keys: state.keys, win: state.win, slice: state.slice });
    feed.render({ events, picked: state.picked, withDay: withDay() });
  }

  /** The rooms of the slice alone, so a hotspot is the slice's own and not the whole span's. */
  async function loadSliceRooms() {
    const slice = state.slice;
    if (!slice) return;
    const res = await data.get('/v1/metrics/rooms', { from: slice[0], to: slice[1] });
    if (state.slice !== slice || !res.ok) return;
    state.sliceRooms = Array.isArray(res.data?.rooms) ? res.data.rooms : [];
    map.setData({ events: visible(), rooms: roomsNow() });
    renderNoPlace(visible());
  }

  async function refresh() {
    const mine = ++turn;
    const win = spanWindow(spanOf(state.spanKey), now());
    setStatus('Reading.');
    const res = await loadWindow(data, win, state.filter);
    if (mine !== turn) return;
    if (!res.ok) {
      const gate = res.gate ?? gateOf(res);
      if (gate === 'signin' || gate === 'staff' || (gate === 'none' && !state.loaded)) onGate(gate);
      else setStatus(state.loaded ? 'The service did not answer. This is the last answer.' : 'The service did not answer.', true);
      return;
    }
    Object.assign(state, { win, head: res.now?.head ?? {}, last: res.now?.last ?? {}, on: res.now?.on, keys: res.keys, rooms: res.rooms, events: res.events, more: res.more, loaded: true });
    if (state.slice && (state.slice[1] <= win.from || state.slice[0] >= win.to)) state.slice = null;
    state.sliceRooms = null;
    renderViews();
    loadSliceRooms();
    setStatus(`Read at ${fmtClock(now())}`);
  }

  let timer = 0;
  let ages = 0;
  let readAt = 0;
  const tick = () => {
    if (document.hidden) return;
    readAt = now();
    refresh();
  };
  const seen = () => {
    if (!document.hidden && now() - readAt >= REFRESH_MS) tick();
  };
  return {
    el,
    refresh: tick,
    start() {
      tick();
      timer = setInterval(tick, REFRESH_MS);
      ages = setInterval(() => state.loaded && renderHead(), AGES_MS);
      document.addEventListener('visibilitychange', seen);
    },
    stop() {
      clearInterval(timer);
      clearInterval(ages);
      document.removeEventListener('visibilitychange', seen);
    },
  };
}
