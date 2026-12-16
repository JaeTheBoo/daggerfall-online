// The staff site's entry: take the sign-in Discord sent this tab back with, or offer one; then ask the service who the
// member is, show its refusal as one plain line or the page behind it, and hold the tabs the member's grants name
// (src/net/staffGrants.js). The service decides who may read; the page only shows what it was told. A service that
// keeps no metrics still leaves the other tabs.
import { h, fill } from './dom.js';
import { createData, gateOf } from './data.js';
import { createMetricsTab } from './metricsTab.js';
import { createEventsTab } from './eventsTab.js';
import { createCharactersTab } from './charactersTab.js';
import { createReportsTab } from './reportsTab.js';
import { createSettlementsTab } from './settlementsTab.js';
import { createItemTab } from './itemTab.js';
import { createAuditTab } from './auditTab.js';
import { createBestiaryTab } from './bestiaryTab.js';
import { createGatherTablesTab } from './gatherTablesTab.js';
import { createSettingsTab } from './settingsTab.js';
import { createStaffDoor, discordReturnOf } from './staffDoor.js';
import { signInLine } from './signInGate.js';
import { actionsMockAnswer } from './actionsMock.js';
import { createToaster } from './toast.js';
import { arena2Button } from './arena2Pick.js';
import { createMetricsOffTab } from './metricsOff.js';
import { wireHints } from './hints.js';
import { wireFolds } from './folds.js';
import { createSignInAgain, handBack, SIGN_IN_AGAIN_WORDS } from './signInAgain.js';

/** The tabs, in order. A tab is a name, a maker and the grant that shows it, which is its own key; another staff tool
 *  is one more row here and one more grant in src/net/staffGrants.js. */
const TABS = [
  { key: 'metrics', words: 'Metrics', make: createMetricsTab },
  { key: 'events', words: 'Events', make: createEventsTab },
  { key: 'characters', words: 'Characters', make: createCharactersTab },
  { key: 'reports', words: 'Reports', make: createReportsTab },
  { key: 'settlements', words: 'Settlements', make: createSettlementsTab },
  { key: 'create-item', words: 'Create Item', make: createItemTab },
  { key: 'audit', words: 'Audit log', make: createAuditTab },
  { key: 'bestiary', words: 'Bestiary', make: createBestiaryTab },
  { key: 'gather-tables', words: 'Gathering', make: createGatherTablesTab },
  { key: 'settings', words: 'Settings', make: createSettingsTab },
];
/** The metrics' refusals that still leave the staff tabs to try. */
const STAFF_TABS_STILL_OPEN = new Set(['staff', 'none']);

/** The one line a refusal shows, and nothing else. */
function gateLine(gate, staff) {
  if (gate === 'signin') return signInLine(staff);
  const words = {
    staff: 'This page is for staff.',
    none: 'This service keeps no metrics yet.',
    offline: 'The account service did not answer. Try again in a moment.',
    'no-tabs': 'Your staff role opens no part of this page yet.',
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
  let tabStorage = null;
  try {
    tabStorage = globalThis.sessionStorage;
  } catch {
    tabStorage = null;
  }
  /** @type {ReturnType<typeof createStaffDoor> | null} */
  let door = null;
  const data = createData({ fetch: (...args) => globalThis.fetch(...args), storage, location: globalThis.location, staffSession: () => door?.session() ?? null });
  const staff = createStaffDoor({
    fetch: (...args) => globalThis.fetch(...args),
    base: data.base,
    tabStorage,
    mockAnswer: (path, body) => (data.mock() ? actionsMockAnswer(path, body) : null),
  });
  door = staff;
  // Discord sent this tab back with a pass: it is taken once, and the address forgets it before anything else runs
  const back = discordReturnOf(globalThis.location.hash);
  let refused = '';
  if (back) {
    globalThis.history.replaceState(null, '', `${globalThis.location.pathname}${globalThis.location.search}`);
    // a sign-in window another tab opened hands the pass to that tab, which holds its verifier, and closes. A window
    // that knows its opener asks first even where it holds a copy of the opener's sign-in, so the session lands there
    const openedBySomeone = (() => {
      try {
        return !!globalThis.opener;
      } catch {
        return false;
      }
    })();
    if ((openedBySomeone || !staff.pendingFor(back.state)) && (await handBack(back))) {
      fill(root, h('p', { class: 'gate-line', role: 'status', text: SIGN_IN_AGAIN_WORDS.closing }));
      globalThis.close();
      return;
    }
    const collected = await staff.collect(back);
    if (!collected.ok) refused = collected.error ?? 'error';
  }
  if (!data.mock() && !staff.signedIn()) {
    fill(root, signInLine(staff, refused));
    return;
  }
  // Discord's word on the role renewed while the page is open, so no request waits on Discord and no sign-in is asked
  if (!data.mock()) staff.keepRenewed();
  let live = null;
  let shownKey = '';
  /** Whether the page is drawn: from then on a lapsed session asks for a sign-in on the red bar, not in place of the page. */
  let drawn = false;
  const made = new Map();
  /** After a sign-in on the red bar: each tab that gave way to a sign-in line is made again, and the one shown reads again. */
  const resume = () => {
    for (const [key, tab] of made) {
      if (tab.el.querySelector('.gate-line')) {
        tab.stop?.();
        made.delete(key);
      }
    }
    const remade = !made.has(shownKey);
    select(shownKey);
    if (!remade) live?.refresh?.();
    toaster.show(SIGN_IN_AGAIN_WORDS.done);
  };
  const signInAgain = createSignInAgain({ staff, onSignedIn: () => resume() });
  const shut = (gate) => {
    if (drawn && gate === 'signin') {
      signInAgain.show();
      return;
    }
    live?.stop?.();
    live = null;
    fill(root, gateLine(gate, staff));
  };
  // who the member is now: the grants decide the tabs, and a request for a tab not shown is never made
  const member = await staff.refreshWho();
  if (!member.ok) {
    shut(gateOf(member));
    return;
  }
  let tabs = TABS.filter((tab) => staff.may(tab.key));
  let metricsOff = false;
  if (staff.may('metrics')) {
    const gate = gateOf(await data.get('/v1/metrics/now'));
    if (gate !== 'open' && !STAFF_TABS_STILL_OPEN.has(gate)) {
      shut(gate);
      return;
    }
    // a service that keeps no metrics keeps the tab, which says why it is empty and where it is turned on
    metricsOff = gate === 'none';
    if (metricsOff) tabs = tabs.map((tab) => (tab.key === 'metrics' ? { ...tab, make: createMetricsOffTab } : tab));
    else if (gate !== 'open') tabs = tabs.filter((tab) => tab.key !== 'metrics');
  }
  if (!tabs.length) {
    shut('no-tabs');
    return;
  }

  const status = h('span', { class: 'status', role: 'status' });
  const setStatus = (words, warn = false) => {
    status.textContent = words;
    status.classList.toggle('warn', warn);
  };
  const view = h('main');
  const toaster = createToaster();
  const buttons = new Map();
  function select(key) {
    const tab = tabs.find((t) => t.key === key) ?? tabs[0];
    shownKey = tab.key;
    live?.stop?.();
    if (!made.has(tab.key)) made.set(tab.key, tab.make({ data, staff, onGate: shut, setStatus, toast: toaster.show, openTab: select }));
    live = made.get(tab.key);
    for (const [k, b] of buttons) b.setAttribute('aria-selected', String(k === tab.key));
    fill(view, live.el);
    live.start?.();
  }
  for (const tab of tabs) buttons.set(tab.key, h('button', { class: 'tab', type: 'button', role: 'tab', onclick: () => select(tab.key) }, tab.words));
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
      // every tab reads the kept files when it opens, so the page loads again to read the new ones
      arena2Button({ words: 'Set ARENA2 folder', onKept: () => globalThis.location.reload(), say: (words) => setStatus(words, true) }),
      h('button', { class: 'btn', type: 'button', hint: 'Reads this tab again from the service.', onclick: () => live?.refresh?.() }, 'Refresh'),
    ),
    view,
    toaster.el,
    signInAgain.el,
  );
  drawn = true;
  staff.onLapse(() => signInAgain.show());
  wireHints(root);
  wireFolds(root, { storage });
  // with no metrics kept, the page opens on the next tab; the Metrics tab still says why
  select((metricsOff ? tabs.find((tab) => tab.key !== 'metrics') : null)?.key ?? tabs[0].key);
}

boot();
