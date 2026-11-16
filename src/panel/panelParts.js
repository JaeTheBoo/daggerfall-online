// @ts-check
// A module's tables and acts, drawn from what the module declares. A table loads when opened and pages with the
// bot's own cursor; an act's form is drawn from its inputs' shape and shows the bot's answer beside it.

import { atLeast } from '../bot/botAccessLaw.js';
import { bindForm, element } from './panelForm.js';

/** @typedef {import('./panelApi.js').PanelApi} PanelApi */
/** @typedef {import('../bot/botModules.js').ModuleView} ModuleView */
/** @typedef {import('../bot/botModules.js').ModuleAction} ModuleAction */
/** @typedef {import('../bot/botAccessLaw.js').Level} Level */

/** A cell's words: a time in seconds as a date, anything else as text. @param {string} key @param {unknown} value */
function cellText(key, value) {
  if (key === 'when' && typeof value === 'number' && value > 0) return new Date(value * 1000).toLocaleString();
  return value === null || value === undefined ? '' : String(value);
}

/**
 * One table, loaded when its button is pressed.
 * @param {PanelApi} api @param {string} base the module's API path @param {ModuleView} view
 */
export function viewPart(api, base, view) {
  const body = element('tbody');
  const note = element('p', { class: 'small', role: 'status' });
  const table = element('table', {}, [
    element('thead', {}, [
      element(
        'tr',
        {},
        view.columns.map((column) => element('th', { scope: 'col' }, [column.label])),
      ),
    ]),
    body,
  ]);
  table.hidden = true;
  let next = '';
  const more = /** @type {HTMLButtonElement} */ (element('button', { type: 'button', class: 'plaque' }, ['Show']));
  more.addEventListener('click', async () => {
    more.disabled = true;
    const answer = await api.call('GET', `${base}/v/${view.id}${next ? `?${next}` : ''}`);
    more.disabled = false;
    if (!answer.ok) {
      note.textContent = answer.body?.message ?? `The bot answered ${answer.status}.`;
      return;
    }
    table.hidden = false;
    for (const row of answer.body.rows ?? []) {
      body.append(
        element(
          'tr',
          {},
          view.columns.map((column) => element('td', {}, [cellText(column.key, row[column.key])])),
        ),
      );
    }
    next = String(answer.body.next ?? '');
    note.textContent = answer.body.note ?? (body.children.length ? '' : 'Nothing here yet.');
    more.textContent = 'More';
    more.hidden = !next;
  });
  return element('div', { class: 'part' }, [element('h3', {}, [view.title]), more, table, note]);
}

/**
 * One act: its form, its button, and the bot's answer.
 * @param {PanelApi} api @param {string} base @param {ModuleAction} action
 * @param {{ channels: any[], roles: any[] }} lists
 */
export function actionPart(api, base, action, lists) {
  const form = bindForm(
    action.inputs,
    Object.fromEntries(
      Object.entries(action.inputs).map(([key, field]) => [key, 'default' in field ? field.default : undefined]),
    ),
    {
      ...lists,
      disabled: false,
    },
  );
  const status = element('p', { class: 'status', role: 'status' });
  const run = /** @type {HTMLButtonElement} */ (element('button', { type: 'button', class: 'plaque' }, [action.label]));
  run.addEventListener('click', async () => {
    if (action.confirm && !window.confirm(action.confirm)) return;
    run.disabled = true;
    status.textContent = 'Working...';
    const answer = await api.call('POST', `${base}/a/${action.id}`, { input: form.read() });
    run.disabled = false;
    if (answer.body?.error === 'invalid') {
      form.mark(answer.body.errors ?? []);
      status.textContent = 'Some fields need a fix.';
      return;
    }
    form.mark([]);
    status.textContent = answer.body?.message ?? `The bot answered ${answer.status}.`;
  });
  return element('div', { class: 'part' }, [
    element('h3', {}, [action.label]),
    form.el,
    element('div', { class: 'acts' }, [run]),
    status,
  ]);
}

/**
 * The tables and acts a person at `level` may use, as windows' contents; empty when the module declares none.
 * @param {PanelApi} api @param {string} guildId @param {import('../bot/botModules.js').BotModule} mod @param {Level} level
 * @param {{ channels: any[], roles: any[] }} lists
 */
export function moduleParts(api, guildId, mod, level, lists) {
  const base = `/v1/panel/g/${guildId}/m/${mod.id}`;
  const views = (mod.views ?? []).filter((view) => atLeast(level, view.level)).map((view) => viewPart(api, base, view));
  const actions = (mod.actions ?? [])
    .filter((action) => atLeast(level, action.level))
    .map((action) => actionPart(api, base, action, lists));
  return { views, actions };
}
