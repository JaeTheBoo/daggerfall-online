// The staff page's entry: ask the service once, show its refusal as one plain line or the page behind it, and
// hold the tabs. The service decides who may read; the page only shows what it was told.
import { h, fill } from './dom.js';
import { createData, gateOf } from './data.js';
import { createMetricsTab } from './metricsTab.js';

/** The tabs, in order. A tab is a name and a maker; another staff tool is one more row here. */
const TABS = [{ key: 'metrics', words: 'Metrics', make: createMetricsTab }];

/** The one line a refusal shows, and nothing else. */
function gateLine(gate) {
  if (gate === 'signin') return h('p', { class: 'gate-line', role: 'status' }, 'You are not signed in. ', h('a', { href: '../enter/' }, 'Sign in'));
  const words = {
    staff: 'This page is for staff.',
    none: 'This service keeps no metrics yet.',
    offline: 'The account service did not answer. Try again in a moment.',
  };
  return h('p', { class: 'gate-line', role: 'status', text: words[gate] ?? 'The account service refused this page. Try again in a moment.' });
}

async function boot() {
  const root = document.getElementById('staff');
  let storage = null;
  try {
    storage = globalThis.localStorage;
  } catch {
    storage = null;
  }
  const data = createData({ fetch: (...args) => globalThis.fetch(...args), storage, location: globalThis.location });
  let live = null;
  const shut = (gate) => {
    live?.stop?.();
    live = null;
    fill(root, gateLine(gate));
  };
  const gate = gateOf(await data.get('/v1/metrics/now'));
  if (gate !== 'open') {
    shut(gate);
    return;
  }

  const status = h('span', { class: 'status', role: 'status' });
  const setStatus = (words, warn = false) => {
    status.textContent = words;
    status.classList.toggle('warn', warn);
  };
  const view = h('main');
  const made = new Map();
  const buttons = new Map();
  function select(key) {
    const tab = TABS.find((t) => t.key === key) ?? TABS[0];
    live?.stop?.();
    if (!made.has(tab.key)) made.set(tab.key, tab.make({ data, onGate: shut, setStatus }));
    live = made.get(tab.key);
    for (const [k, b] of buttons) b.setAttribute('aria-selected', String(k === tab.key));
    fill(view, live.el);
    live.start?.();
  }
  for (const tab of TABS) buttons.set(tab.key, h('button', { class: 'tab', type: 'button', role: 'tab', onclick: () => select(tab.key) }, tab.words));
  fill(
    root,
    h(
      'header',
      { class: 'bar' },
      h('h1', { text: 'Daggerfall Online Staff' }),
      h('nav', { class: 'tabs', role: 'tablist', 'aria-label': 'Staff tools' }, ...buttons.values()),
      h('span', { class: 'grow' }),
      data.mock() ? h('span', { class: 'badge mock', title: 'These numbers are made up. No server was asked.' }, 'MOCK DATA') : null,
      status,
      h('button', { class: 'btn', type: 'button', onclick: () => live?.refresh?.() }, 'Refresh'),
    ),
    view,
  );
  select(TABS[0].key);
}

boot();
