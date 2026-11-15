// @ts-check
// The Staff Panel's entry: the session this tab holds, the bar, and the view its address names. A view is a
// function of the panel's context that answers a node, or `{ node, leave }` where it holds something to let go of.
import { make, fill, say } from './panelDom.js';
import { createStaffApi, refusalText, NOT_TOLD } from './panelApi.js';
import { browserKeyStore } from './panelKey.js';
import { readHash } from './panelRouter.js';
import { signInView } from './panelSignIn.js';
import { toolsView, toolView, toolLink } from './panelTools.js';
import { reportsView, caseView } from './panelReports.js';
import { playersView, playerView } from './panelPlayers.js';
import { appealsView } from './panelAppeals.js';
import { createPanelBridge } from './panelBridge.js';
import { STAFF_PANEL_TAB } from '../../src/net/staffBridge.js';
import { mapView } from './panelMap.js';
import { eyesView } from './panelEyes.js';

/** The bar's links, in order: the path, the words, and the least role that sees it. */
export const NAV = Object.freeze([
  ['/home', 'Home', 'moderator'],
  ['/reports', 'Reports', 'moderator'],
  ['/players', 'Players', 'admin'],
  ['/appeals', 'Appeals', 'moderator'],
  ['/map', 'Map', 'moderator'],
  ['/eyes', 'Eyes', 'moderator'],
  ['/tools', 'Tools', 'moderator'],
]);

/** How often the bar's counts are read, ms. A read of them is a poll: it does not keep the session alive. */
export const COUNTS_EVERY_MS = 60_000;

/** The link an event's target stands in, or null. @param {any} node */
const linkOf = (node) => {
  for (let at = node; at; at = at.parentNode) if (at.tagName === 'A') return at;
  return null;
};

/** Home: each watch the service keeps for this role, most urgent first. @param {any} ctx */
function homeView(ctx) {
  const root = make('div', null, make('h1', null, 'Home'));
  ctx.call('/v1/staff/home', {}).then((/** @type {any} */ answer) => {
    if (!answer.ok) return root.append(make('p', { class: 'said bad' }, refusalText(answer)));
    const cards = answer.data.watches.map((/** @type {any} */ watch) =>
      make('div', { class: 'card' },
        make('h2', null, watch.label, ' ', watch.high ? make('span', { class: 'chip high' }, `${watch.high} high`) : null, ' ', make('span', { class: 'chip' }, `${watch.total}`)),
        watch.failed ? make('p', { class: 'said bad' }, 'This watch could not be read.') : null,
        ...watch.items.map((/** @type {any} */ item) =>
          make('p', null, item.level ? make('span', { class: `chip ${item.level}` }, item.level) : null, ' ',
            item.sub ? make('a', { href: `#/player/${item.sub}` }, item.name ?? item.sub) : (item.name ?? ''), ' ', make('span', { class: 'note' }, item.why ?? ''))),
        watch.more ? make('p', { class: 'note' }, `${watch.more} more.`) : null));
    return root.append(make('div', { class: 'cols' }, ...cards), make('p', null, make('a', { href: toolLink('/v1/staff/status') }, 'Server status'), ' · ', make('a', { href: toolLink('/v1/staff/audit') }, 'Audit log')));
  });
  return root;
}

/**
 * The view for an address. `own` says a link of the panel itself led here: only then does a view act by itself on
 * what the address names (a read tool asked at once, a player followed, a name searched for).
 * @param {any} ctx @param {ReturnType<typeof readHash> & { own?: boolean }} at
 */
export function viewFor(ctx, at) {
  const [head, ...rest] = at.parts;
  if (head === 'home') return homeView(ctx);
  if (head === 'reports') return reportsView(ctx, at.query);
  if (head === 'case' && rest[0]) return caseView(ctx, rest[0]);
  if (head === 'players') return playersView(ctx, at.query, at.own === true);
  if (head === 'player' && rest[0]) return playerView(ctx, rest[0]);
  if (head === 'appeals') return appealsView(ctx, at.query);
  if (head === 'map') return mapView(ctx);
  if (head === 'eyes') return eyesView(ctx, at.query, at.own === true);
  if (head === 'tools') return toolsView(ctx);
  if (head === 'tool') return toolView(ctx, `/${rest.join('/')}`, at.query, at.own === true);
  return make('p', { class: 'note' }, 'There is no such page.');
}

/** Start the panel on a page. @param {Document} doc @param {Window} win */
export function startPanel(doc, win) {
  const view = /** @type {HTMLElement} */ (doc.getElementById('view'));
  // The panel frames the game and is framed by nothing: inside another page, a press could be steered by that page.
  if (win.top !== win.self) return fill(view, make('p', { class: 'said bad' }, 'The Staff Panel does not open inside another page. Open it in a tab of its own.'));
  // The tab is named as the panel's own. The game drops a staff session from a tab that a page opened, as a copy the
  // browser made; a tab so named is this one, taken to the game by its address, and keeps its session.
  win.name = STAFF_PANEL_TAB;
  const banner = /** @type {HTMLElement} */ (doc.getElementById('banner'));
  const top = /** @type {HTMLElement} */ (doc.getElementById('top'));
  const nav = /** @type {HTMLElement} */ (doc.getElementById('nav'));
  const hideButton = /** @type {HTMLButtonElement} */ (doc.getElementById('hide-me'));
  let leave = () => {};
  let bridge = /** @type {any} */ (null);
  let counts = 0;
  /** The bar's counts as last read, by path, so a bar drawn again for a new view still shows them. */
  let counted = /** @type {Record<string, string>} */ ({});
  // The address the panel itself is going to: set when a link of the panel is pressed or a view moves the panel,
  // and held in memory alone. An address that arrives any other way (typed, kept, or set by another page) is not it.
  // Only a press that moves this tab sets it: one with a modifier key or another button opens the link elsewhere,
  // and a link to the address the tab is at moves nothing. Either would leave a mark for a later address to match.
  let going = /** @type {string|null} */ (null);
  doc.addEventListener('click', (/** @type {any} */ event) => {
    const href = linkOf(event.target)?.getAttribute('href');
    const plain = event.button === 0 && !event.ctrlKey && !event.metaKey && !event.shiftKey && !event.altKey;
    if (plain && typeof href === 'string' && href.startsWith('#') && href !== win.location.hash) going = href;
  }, true);

  const api = createStaffApi({ storage: win.sessionStorage, onEnded: () => draw() });
  const io = { api, store: browserKeyStore(win.indexedDB), subtle: win.crypto.subtle };

  const hidden = async () => {
    const answer = await api.call('/v1/staff/hide', { poll: true });
    return answer.ok ? answer.data.hidden === true : null;
  };
  const hide = async (/** @type {boolean} */ on) => {
    const answer = await api.call('/v1/staff/hide', { on });
    if (!answer.ok) say(banner, refusalText(answer), 'bad');
    banner.hidden = answer.ok;
    drawHide();
    return answer.ok;
  };
  const drawHide = async () => {
    const on = await hidden();
    hideButton.hidden = on === null;
    hideButton.textContent = on ? 'Hidden: show myself' : 'Hide me';
    hideButton.onclick = async () => {
      if (await hide(!on)) bridge?.send({ dfoStaff: 'relink' });
    };
  };

  const ctx = {
    session: api.session,
    call: api.call,
    storage: win.localStorage,
    go: (/** @type {string} */ hash) => {
      going = hash;
      win.location.hash = hash;
    },
    hide,
    hidden,
    get bridge() {
      return bridge;
    },
  };

  const showCounts = () => {
    for (const [path, count] of Object.entries(counted)) {
      const link = nav.querySelector(`[data-path="${path}"]`);
      link?.querySelector('.count')?.remove();
      if (link && count) link.append(make('span', { class: 'count' }, count));
    }
  };
  const drawCounts = async () => {
    const session = api.session();
    if (!session) return;
    // the bar asks for the counts alone (`tally`): a list's rows are read, and audited, only where a member opens it
    const [cases, appeals] = await Promise.all([api.call('/v1/staff/cases', { poll: true, tally: true }), api.call('/v1/staff/appeals', { poll: true, tally: true })]);
    if (api.session()?.token !== session.token) return;
    const waiting = appeals.ok ? Number(appeals.data.total) || 0 : 0;
    counted = {
      '/reports': cases.ok && cases.data.high ? String(cases.data.high) : '',
      '/appeals': waiting ? String(waiting) : '',
    };
    showCounts();
  };

  const draw = () => {
    leave();
    leave = () => {};
    const session = api.session();
    top.hidden = !session;
    // only the address the panel was going to is its own: the mark is read once, and never outlives a draw
    const own = going !== null && going === win.location.hash;
    going = null;
    if (!session) {
      bridge?.close();
      bridge = null;
      counted = {};
      win.clearInterval(counts);
      return fill(view, signInView(io, () => {
        banner.hidden = true;
        draw();
      }));
    }
    if (!bridge) {
      bridge = createPanelBridge({ call: api.call, win });
      drawHide();
      drawCounts();
      counts = win.setInterval(drawCounts, COUNTS_EVERY_MS);
    }
    const at = { ...readHash(win.location.hash), own };
    /** @type {HTMLElement} */ (doc.getElementById('me-name')).textContent = session.handle;
    /** @type {HTMLElement} */ (doc.getElementById('me-role')).textContent = session.owner ? 'owner' : session.role;
    fill(nav, ...NAV.filter(([, , role]) => role === 'moderator' || session.role === 'admin').map(([path, words]) =>
      make('a', { href: `#${path}`, 'data-path': path, 'aria-current': at.path.startsWith(path) ? 'page' : null }, words)));
    showCounts();
    const made = viewFor(ctx, at);
    const node = made instanceof Node ? made : made.node;
    leave = made instanceof Node ? () => {} : made.leave;
    fill(view, node);
    view.focus({ preventScroll: true });
    return undefined;
  };

  doc.getElementById('sign-out')?.addEventListener('click', async () => {
    const answer = await api.close(false);
    draw();
    // The tab has let go of the session either way. Where the service did not hear of it, the session stands there
    // until it runs out, and the member is told so. A session the service no longer knew needed no telling.
    if (!answer.ok && answer.error !== 'staff-session') {
      banner.textContent = NOT_TOLD;
      banner.className = 'banner bad';
      banner.hidden = false;
    }
  });
  win.addEventListener('hashchange', draw);
  draw();
  return { draw };
}

if (typeof document !== 'undefined') startPanel(document, window);
