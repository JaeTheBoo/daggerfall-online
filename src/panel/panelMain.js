// @ts-check
// The bot's panel on the website: sign in with Discord, pick a server, see the bot's state, change a module's
// settings, read who changed what. The bot decides what each person may see and do; the page only draws the answer.

import { BOT_MODULES, moduleOf } from '../bot/botModules.js';
import { createPanelApi } from './panelApi.js';
import { bindForm, element } from './panelForm.js';
import { avatarUrl, serverIconUrl } from '../bot/messageLaw.js';
import { moduleParts } from './panelParts.js';
import { picturesSection } from './panelPictures.js';
import { atLeast } from '../bot/botAccessLaw.js';
import { pageHas, pageParam } from '../systems/pageQuery.js';

/** The words for a sign-in that came back with an error. */
const SIGN_IN_ERRORS = Object.freeze({
  'login-off': 'Sign-in is not set up yet.',
  denied: 'Discord sign-in was cancelled.',
  rate: 'Too many sign-ins from here. Wait a minute and try again.',
});
const LEVEL_WORDS = Object.freeze({ viewer: 'Viewer', moderator: 'Moderator', manager: 'Manager', owner: 'Owner' });
const STATE_WORDS = Object.freeze({
  ready: 'Connected',
  idle: 'Not started',
  connecting: 'Connecting',
  identifying: 'Signing in',
  resuming: 'Resuming',
  waiting: 'Reconnecting',
  fatal: 'Stopped',
});
/** This page's address, where Discord's round trip comes back to: the panel runs on more than one site. */
const pageAddress = () => `${location.origin}${location.pathname}`;

/** @type {import('./panelApi.js').PanelApi} */
let api;
/** @type {HTMLElement} */
let root;
/** @type {any} */
let me = null;
/** While a page holds changes not saved: whether the person agrees to leave it. @type {(() => boolean) | null} */
let mayLeave = null;
/** While a page holds changes not saved: whether it does now. @type {(() => boolean) | null} */
let unsaved = null;

/** @param {string} title @param {Array<Node | string>} children @param {Record<string, string>} [attrs] */
const windowOf = (title, children, attrs = {}) => element('section', attrs, [element('h2', {}, [title]), ...children]);
/** @param {string} text */
const para = (text) => element('p', {}, [text]);
/** @param {string} label @param {string} href @param {boolean} [primary] */
const linkPlaque = (label, href, primary = false) => {
  const link = element('a', { class: 'plaque', href }, [label]);
  return primary ? element('div', { class: 'doorplaques' }, [link]) : link;
};
/** @param {string} label @param {() => void} onClick */
const button = (label, onClick) => {
  const node = /** @type {HTMLButtonElement} */ (element('button', { type: 'button', class: 'plaque' }, [label]));
  node.addEventListener('click', onClick);
  return node;
};
/** @param {number} seconds */
const when = (seconds) => (seconds ? new Date(seconds * 1000).toLocaleString() : 'never');

/** Moves on every route: a page whose answers come back after the person moved on draws nothing, so a slow server's
 *  page never stands under another server's address, and its Save never reaches the wrong server. */
let routeNo = 0;

/** @param {Array<Node | string>} children */
function show(children) {
  root.replaceChildren(...children);
  root.focus({ preventScroll: true });
}

/** The bar over every signed-in page: who is signed in, the way back to the servers, and sign-out. */
function bar() {
  const name = me?.user?.globalName || me?.user?.username || '';
  return element('div', { class: 'topline' }, [
    element('a', { class: 'wordmark', href: '#' }, ['DFO Bot']),
    element('span', { class: 'who' }, [name ? `Signed in as ${name}` : '']),
    button('Sign out', async () => {
      // changes not saved are asked about before anything is undone; then the address change routes, once
      if (mayLeave && !mayLeave()) return;
      mayLeave = null;
      unsaved = null;
      await api.signOut();
      me = null;
      if (location.hash) location.hash = '';
      else route();
    }),
  ]);
}

/** Sign in with Discord: the press marks this tab as the one the ticket comes back to. */
function signInDoor() {
  const door = linkPlaque('Sign in with Discord', api.signInUrl(pageAddress()), true);
  door.addEventListener('click', () => api.beginSignIn());
  return door;
}

/** @param {string} [error] */
function signInPage(error = '') {
  const words = error
    ? (SIGN_IN_ERRORS[/** @type {keyof typeof SIGN_IN_ERRORS} */ (error)] ?? 'Sign-in did not finish. Try again.')
    : '';
  show([
    windowOf('DFO Bot', [
      para('Manage the DFO Online bot for your Discord server.'),
      ...(words ? [element('p', { class: 'warn', role: 'alert' }, [words])] : []),
      signInDoor(),
      element('p', { class: 'small' }, ['The bot asks Discord who you are, and nothing else.']),
    ]),
  ]);
}

/** @param {{ body: any, status: number }} answer */
function failPage(answer) {
  show([
    bar(),
    windowOf('Something went wrong', [
      para(answer.body?.message ?? `The bot answered ${answer.status}.`),
      linkPlaque('Back', '#'),
    ]),
  ]);
}

async function loadMe() {
  if (me) return true;
  const at = routeNo;
  const answer = await api.call('GET', '/v1/panel/me');
  if (at !== routeNo) return false;
  if (!answer.ok) {
    if (answer.status === 401) signInPage();
    else failPage(answer);
    return false;
  }
  me = answer.body;
  return true;
}

function serversPage() {
  const guilds = /** @type {any[]} */ (me.guilds ?? []);
  show([
    bar(),
    windowOf('Your servers', [
      guilds.length
        ? element(
            'div',
            { class: 'grid' },
            guilds.map((guild) =>
              element('div', {}, [
                element('h3', {}, [guild.name]),
                para(LEVEL_WORDS[/** @type {keyof typeof LEVEL_WORDS} */ (guild.level)] ?? guild.level),
                linkPlaque('Open', `#g=${guild.id}`),
              ]),
            ),
          )
        : para('You cannot manage any server the bot is in. Ask a server owner to give your role panel access.'),
    ]),
  ]);
}

/** @param {any} gateway @param {boolean} owner */
function gatewayPanel(gateway, owner) {
  const lines = gateway
    ? [
        para(`State: ${STATE_WORDS[/** @type {keyof typeof STATE_WORDS} */ (gateway.state)] ?? gateway.state}`),
        para(`Latency: ${gateway.latencyMs ? `${gateway.latencyMs} ms` : 'not measured yet'}`),
        para(`Last connected: ${when(Math.floor((gateway.readyAt || 0) / 1000))}`),
        ...(gateway.lastError ? [element('p', { class: 'warn' }, [gateway.lastError])] : []),
      ]
    : [para('The bot did not say how its connection is.')];
  const acts = owner
    ? [
        element('div', { class: 'acts' }, [
          button('Restart', () => gatewayAct('restart')),
          button('Stop', () => {
            if (window.confirm('Stop the bot until someone restarts it?')) gatewayAct('stop');
          }),
        ]),
      ]
    : [];
  return element('div', {}, [element('h3', {}, ['Connection']), ...lines, ...acts]);
}

/** @param {'restart' | 'stop'} action */
async function gatewayAct(action) {
  const answer = await api.call('POST', '/v1/panel/gateway', { action });
  if (!answer.ok) failPage(answer);
  else route();
}

/** @param {string} guildId */
async function overviewPage(guildId) {
  const at = routeNo;
  const answer = await api.call('GET', `/v1/panel/g/${guildId}`);
  if (at !== routeNo) return;
  if (!answer.ok) return failPage(answer);
  const view = answer.body;
  const groups = [...new Set(BOT_MODULES.map((mod) => mod.group))];
  show([
    bar(),
    windowOf(view.guild.name, [
      para(
        `${view.guild.memberCount} members. You are ${LEVEL_WORDS[/** @type {keyof typeof LEVEL_WORDS} */ (view.level)] ?? view.level}.`,
      ),
      element('div', { class: 'grid' }, [
        gatewayPanel(view.gateway, me?.owner === true),
        element('div', {}, [
          element('h3', {}, ['Audit log']),
          para('Every change made here or by the bot.'),
          linkPlaque('Open', `#g=${guildId}&audit`),
        ]),
        element('div', {}, [
          element('h3', {}, ['Pictures']),
          para("Pictures uploaded for this server's messages."),
          linkPlaque('Open', `#g=${guildId}&pictures`),
        ]),
      ]),
    ]),
    ...groups
      .map((group) => {
        const mods = /** @type {any[]} */ (view.modules).filter((mod) => mod.group === group);
        if (!mods.length) return null;
        return windowOf(group, [
          element(
            'div',
            { class: 'grid' },
            mods.map((mod) =>
              element('div', {}, [
                element('h3', {}, [mod.title]),
                para(mod.blurb),
                element('p', { class: mod.enabled ? 'on' : 'off' }, [mod.enabled ? 'On' : 'Off']),
                linkPlaque(mod.canEdit ? 'Change' : 'View', `#g=${guildId}&m=${mod.id}`),
              ]),
            ),
          ),
        ]);
      })
      .filter((node) => node !== null),
  ]);
}

/**
 * What a message composer may ask of the bot on this page: a test sent where the person says, and a picture kept.
 * @param {string} guildId @param {string} moduleId @returns {import('./panelForm.js').ComposerTools}
 */
const composerTools = (guildId, moduleId) => ({
  async sendTest(message, to) {
    const answer = await api.call('POST', `/v1/panel/g/${guildId}/test-message`, { module: moduleId, message, to });
    return { ok: answer.ok, message: answer.body?.message ?? `The bot answered ${answer.status}.` };
  },
  async upload(file) {
    const answer = await api.call('POST', `/v1/panel/g/${guildId}/media`, file);
    return {
      ok: answer.ok,
      url: answer.body?.url,
      message: answer.body?.message ?? `The bot answered ${answer.status}.`,
    };
  },
});

/** @param {string} guildId @param {string} moduleId */
async function modulePage(guildId, moduleId) {
  const mod = moduleOf(moduleId);
  if (!mod) return failPage({ status: 404, body: { message: 'There is no such module.' } });
  const at = routeNo;
  const [overview, answer] = await Promise.all([
    api.call('GET', `/v1/panel/g/${guildId}`),
    api.call('GET', `/v1/panel/g/${guildId}/m/${moduleId}`),
  ]);
  if (at !== routeNo) return;
  if (!overview.ok) return failPage(overview);
  if (!answer.ok) return failPage(answer);
  const saved = answer.body;
  const disabled = !saved.canEdit;
  const guild = overview.body.guild ?? {};
  /** @type {import('./panelForm.js').FormContext} */
  const formCtx = {
    channels: overview.body.channels,
    roles: overview.body.roles,
    emojis: overview.body.emojis ?? [],
    disabled,
    // what a message's preview fills its placeholders with: this server, the person signed in, and the bot's samples
    preview: {
      guildName: guild.name,
      guildIcon: serverIconUrl(guild.id, guild.icon),
      memberCount: guild.memberCount,
      me: {
        name: me?.user?.globalName || me?.user?.username || 'Member',
        avatar: avatarUrl(me?.user),
      },
      cardUrl: saved.preview?.cardUrl ?? '',
      game: saved.preview?.game ?? {},
    },
    tools: disabled ? {} : composerTools(guildId, moduleId),
  };
  const form = bindForm(mod.schema, saved.config, formCtx);
  const status = element('p', { class: 'status', role: 'status' });
  const enabled = /** @type {HTMLInputElement} */ (element('input', { id: 'module-on', type: 'checkbox' }));
  enabled.checked = saved.enabled;
  enabled.disabled = disabled;
  let rev = saved.rev;
  const stateNow = () => JSON.stringify({ config: form.read(), enabled: enabled.checked });
  let savedState = stateNow();
  unsaved = () => !disabled && stateNow() !== savedState;
  mayLeave = () => !unsaved?.() || window.confirm('This page has changes that are not saved. Leave it?');
  const save = button('Save', async () => {
    status.textContent = 'Saving...';
    const sent = stateNow();
    const result = await api.call('PUT', `/v1/panel/g/${guildId}/m/${moduleId}`, {
      config: form.read(),
      enabled: mod.alwaysOn ? true : enabled.checked,
      rev,
    });
    if (result.ok) {
      rev = result.body.rev;
      savedState = sent;
      form.mark([]);
      // a saved welcome card looks new: its address changes, and the previews draw it
      if (formCtx.preview && result.body.preview?.cardUrl !== undefined) {
        formCtx.preview.cardUrl = result.body.preview.cardUrl;
        form.refresh();
      }
      status.textContent = result.body.note ? `Saved. ${result.body.note}` : 'Saved.';
    } else if (result.body?.error === 'invalid') {
      const left = form.mark(result.body.errors ?? []);
      status.textContent = left.length
        ? left.map((error) => `${error.path}: ${error.message}`).join(' ')
        : 'Some settings need a fix.';
    } else {
      status.textContent = result.body?.message ?? `The bot answered ${result.status}.`;
    }
  });
  save.disabled = disabled;
  const lists = { channels: overview.body.channels, roles: overview.body.roles };
  const parts = moduleParts(api, guildId, mod, overview.body.level, lists);
  show([
    bar(),
    windowOf(mod.title, [
      para(mod.blurb),
      ...(mod.alwaysOn
        ? []
        : [element('div', { class: 'field' }, [element('label', { for: 'module-on' }, ['On']), enabled])]),
      form.el,
      element('div', { class: 'acts' }, [...(disabled ? [] : [save]), linkPlaque('Back', `#g=${guildId}`)]),
      status,
      element('p', { class: 'small' }, [
        saved.updatedAt ? `Last saved ${when(saved.updatedAt)}.` : 'Never saved: these are the defaults.',
      ]),
    ]),
    ...(parts.actions.length ? [windowOf('Act', [element('div', { class: 'grid' }, parts.actions)])] : []),
    ...(parts.views.length ? [windowOf('Records', parts.views)] : []),
  ]);
}

/** A server's uploaded pictures. @param {string} guildId */
async function picturesPage(guildId) {
  const at = routeNo;
  const answer = await api.call('GET', `/v1/panel/g/${guildId}`);
  if (at !== routeNo) return;
  if (!answer.ok) return failPage(answer);
  const canEdit = atLeast(answer.body.level, 'manager');
  show([bar(), windowOf('Pictures', [picturesSection(api, guildId, canEdit), linkPlaque('Back', `#g=${guildId}`)])]);
}

/** @param {string} guildId */
async function auditPage(guildId, before = 0) {
  const at = routeNo;
  const answer = await api.call('GET', `/v1/panel/g/${guildId}/audit${before ? `?before=${before}` : ''}`);
  if (at !== routeNo) return;
  if (!answer.ok) return failPage(answer);
  const entries = /** @type {any[]} */ (answer.body.entries);
  const rows = entries.map((entry) =>
    element('tr', {}, [
      element('td', {}, [when(entry.at)]),
      element('td', {}, [entry.actorName || entry.actorId]),
      element('td', {}, [entry.action]),
      element('td', {}, [entry.target]),
    ]),
  );
  const older = entries.length ? button('Older', () => auditPage(guildId, entries[entries.length - 1].id)) : null;
  show([
    bar(),
    windowOf('Audit log', [
      entries.length
        ? element('table', {}, [
            element('thead', {}, [
              element(
                'tr',
                {},
                ['When', 'Who', 'What', 'On'].map((word) => element('th', { scope: 'col' }, [word])),
              ),
            ]),
            element('tbody', {}, rows),
          ])
        : para('Nothing yet.'),
      element('div', { class: 'acts' }, [...(older ? [older] : []), linkPlaque('Back', `#g=${guildId}`)]),
    ]),
  ]);
}

/** A server's public leaderboard: no sign-in, names and levels only. @param {string} guildId */
async function leaderboardPage(guildId) {
  const body = element('tbody');
  const note = element('p', { class: 'small', role: 'status' });
  let offset = 0;
  const more = button('More', () => load());
  const title = element('h2', {}, ['Leaderboard']);
  const at = routeNo;
  async function load() {
    const answer = await api.call('GET', `/v1/public/levels/${guildId}?offset=${offset}`);
    if (at !== routeNo) return;
    if (!answer.ok) {
      note.textContent = answer.body?.message ?? 'This leaderboard is not public.';
      more.hidden = true;
      return;
    }
    title.textContent = `${answer.body.guild.name}: leaderboard`;
    for (const row of answer.body.rows) {
      body.append(
        element('tr', {}, [
          element('td', {}, [String(row.rank)]),
          element('td', {}, [row.name]),
          element('td', {}, [String(row.level)]),
          element('td', {}, [String(row.xp)]),
        ]),
      );
    }
    offset += answer.body.rows.length;
    more.hidden = answer.body.rows.length < 100;
    note.textContent = body.children.length ? '' : 'No one has earned experience yet.';
  }
  show([
    element('section', {}, [
      title,
      element('table', {}, [
        element('thead', {}, [
          element(
            'tr',
            {},
            ['Rank', 'Member', 'Level', 'Experience'].map((word) => element('th', { scope: 'col' }, [word])),
          ),
        ]),
        body,
      ]),
      note,
      element('div', { class: 'acts' }, [more]),
    ]),
  ]);
  await load();
}

async function route() {
  const mine = ++routeNo;
  // the sign-in comes back in the fragment, which never reaches a server: read as a query of its own
  const fragment = location.hash.slice(1);
  const ticket = pageParam('ticket', fragment);
  if (ticket) {
    window.history.replaceState(null, '', location.pathname);
    const done = await api.exchange(ticket);
    if (mine !== routeNo) return;
    if (!done.ok) return signInPage('ticket');
    return route();
  }
  const board = pageParam('lb', fragment) ?? '';
  if (/^\d{5,25}$/.test(board)) return leaderboardPage(board);
  const error = pageParam('error', fragment);
  if (error) {
    window.history.replaceState(null, '', location.pathname);
    return signInPage(error);
  }
  if (!api.signedIn()) return signInPage();
  const guildId = pageParam('g', fragment) ?? '';
  // the servers' list is read afresh each time it is shown: a role given or taken since changes it
  if (!/^\d{5,25}$/.test(guildId)) me = null;
  if (!(await loadMe()) || mine !== routeNo) return;
  if (!/^\d{5,25}$/.test(guildId)) return serversPage();
  const moduleId = pageParam('m', fragment);
  if (moduleId) return modulePage(guildId, moduleId);
  if (pageHas('audit', fragment)) return auditPage(guildId);
  if (pageHas('pictures', fragment)) return picturesPage(guildId);
  return overviewPage(guildId);
}

/**
 * Run the panel in this page, drawn into `at`: the bot's address, and the route the address names.
 * @param {HTMLElement | null} [at]
 */
export function startPanel(at = document.getElementById('app')) {
  if (!at) return;
  api = createPanelApi({ local: ['localhost', '127.0.0.1'].includes(location.hostname) });
  void api.finishSignOut();
  root = at;
  window.addEventListener('hashchange', (event) => {
    // leaving a page with changes not saved asks first; staying puts the address back without a reload
    if (mayLeave && !mayLeave()) {
      window.history.replaceState(null, '', event.oldURL);
      return;
    }
    mayLeave = null;
    unsaved = null;
    route();
  });
  window.addEventListener('beforeunload', (event) => {
    if (!unsaved?.()) return;
    event.preventDefault();
    event.returnValue = '';
  });
  route();
}
