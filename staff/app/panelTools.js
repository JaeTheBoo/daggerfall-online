// @ts-check
// Every staff route as a tool: a form made from the route's own fields, and its answer shown as tables and facts.
// The catalogue (panelCatalogue.js) lists each route once, so a route the service has is a tool the panel has.
import { make, fill, say, sureButton, clickId, NOTHING_DONE } from './panelDom.js';
import { answerNode, labelOf, ID_RE } from './panelRender.js';
import { refusalText } from './panelApi.js';
import { hashFor } from './panelRouter.js';
import { STAFF_TOOLS, TOOL_GROUPS } from './panelCatalogue.js';

/** The fields that are a press's one-time id. The panel makes each itself, new for every act: nobody types one. */
export const ONE_TIME_FIELDS = Object.freeze(['click', 'rid']);

/** The routes the panel reaches by a view of its own, never as a tool: opening and closing a session. */
export const NOT_TOOLS = Object.freeze(['/v1/staff/login', '/v1/staff/enroll', '/v1/staff/logout', '/v1/staff/order']);

/** Whether a session of this role may use a tool. @param {{ role: string }} tool @param {{ role: string, owner: boolean }|null} session */
export function mayUse(tool, session) {
  if (!session) return false;
  if (tool.role === 'owner') return session.owner;
  if (tool.role === 'admin') return session.role === 'admin';
  return true;
}

/** The tool for a path. @param {string} path */
export const toolOf = (path) => STAFF_TOOLS.find((tool) => tool.path === path) ?? null;

/** A link to a tool with its fields filled. @param {string} path @param {Record<string, string|number|boolean|null|undefined>} [fields] */
export const toolLink = (path, fields = {}) => hashFor(`/tool${path}`, fields);

/**
 * One field's value as the route takes it. Answers `{ value }`, `{ skip: true }` for an empty optional field, or
 * `{ error }`. An optional switch has three states: left out, true and false. A choice is sent as the catalogue
 * lists it, so one of numbers goes as a number.
 * @param {{ name: string, type: string, required?: boolean, enum?: (string|number)[] }} field @param {string|boolean} raw
 */
export function fieldValue(field, raw) {
  if (field.type === 'bool') {
    if (raw === true || raw === 'true') return { value: true };
    if (raw === 'false' || field.required) return { value: false };
    return { skip: true };
  }
  const text = String(raw ?? '').trim();
  if (!text) return field.required ? { error: `${labelOf(field.name)} is needed.` } : { skip: true };
  if (field.type === 'int') {
    const number = Number(text);
    return Number.isFinite(number) ? { value: number } : { error: `${labelOf(field.name)} is a number.` };
  }
  if (field.type === 'enum') return { value: (field.enum ?? []).find((each) => String(each) === text) ?? text };
  if (field.type === 'id' && !ID_RE.test(text)) return { error: `${labelOf(field.name)} is an account id, 24 characters.` };
  if (field.type === 'object' || field.type === 'array') {
    try {
      return { value: JSON.parse(text) };
    } catch {
      return { error: `${labelOf(field.name)} is JSON.` };
    }
  }
  return { value: text };
}

/** Whether a switch is a box to tick: only one the route needs. An optional one is a choice of three. @param {any} field */
const ticked = (field) => field.type === 'bool' && field.required === true;

/** The control for a field. Only a `target` is ever filled before the member types. @param {any} field @param {string} [preset] */
function controlOf(field, preset = '') {
  const common = { class: 'input', name: field.name };
  if (ticked(field)) return make('input', { type: 'checkbox', name: field.name });
  if (field.type === 'bool') return make('select', common, make('option', { value: '' }, 'leave out'), make('option', { value: 'true' }, 'yes'), make('option', { value: 'false' }, 'no'));
  if (field.type === 'enum') {
    const options = (field.enum ?? []).map((/** @type {string|number} */ each) => make('option', { value: each }, String(each)));
    return make('select', common, field.required ? null : make('option', { value: '' }, ''), ...options);
  }
  if (field.type === 'text' || field.type === 'object' || field.type === 'array') return make('textarea', { ...common, rows: 3 });
  return make('input', { ...common, type: field.type === 'int' ? 'number' : 'text', value: preset, autocomplete: 'off', spellcheck: 'false' });
}

/**
 * What the next page of an answer is asked with, or null at its end. A route that names no next page is paged by
 * its last row's id, for as long as a page comes back full. A page is full at the route's own size, whatever larger
 * `limit` was asked: the route gives no more than that.
 * @param {any} tool @param {any} data @param {Record<string, unknown>} sent the body that was asked
 */
export function nextPage(tool, data, sent) {
  if (tool.paging === 'before/id') {
    const rows = /** @type {any[]} */ (Object.values(data ?? {}).find((value) => Array.isArray(value)) ?? []);
    const size = Math.min(Number(sent.limit) || tool.page, tool.page);
    const last = rows.at(-1)?.id;
    return rows.length >= size && last != null ? { before: last } : null;
  }
  if (data?.next == null) return null;
  return tool.paging === 'before/next' ? { before: data.next } : { from: data.next };
}

/** The list of tools a session may use, by group, with a box that narrows it. @param {{ session: () => any }} ctx */
export function toolsView(ctx) {
  const session = ctx.session();
  const list = make('div');
  const draw = (/** @type {string} */ asked) => {
    const want = asked.trim().toLowerCase();
    const groups = TOOL_GROUPS.map(([group, title]) => {
      const tools = STAFF_TOOLS.filter((tool) => tool.group === group && !NOT_TOOLS.includes(tool.path) && mayUse(tool, session))
        .filter((tool) => !want || `${tool.title} ${tool.what} ${tool.path}`.toLowerCase().includes(want));
      if (!tools.length) return null;
      return make('section', null, make('h2', null, title), make('div', { class: 'tools' }, ...tools.map((tool) =>
        make('a', { href: toolLink(tool.path), class: tool.danger ? 'danger' : '' }, tool.title, make('small', null, tool.what)))));
    });
    fill(list, ...groups);
    if (!list.children.length) fill(list, make('p', { class: 'note' }, 'No tool matches.'));
  };
  draw('');
  return make('div', null, make('h1', null, 'Tools'),
    make('p', { class: 'note' }, 'Every door of the service this role may open. A tool with a red edge changes something.'),
    make('input', { class: 'input', type: 'search', placeholder: 'Find a tool', 'aria-label': 'Find a tool', oninput: (/** @type {any} */ event) => draw(event.target.value) }),
    list);
}

/**
 * One tool: its form, and its answer under it. The address fills one field alone, `target`, and only with an account
 * id: no other field and no free text is ever taken from it. A read whose needed fields are filled is asked at once
 * only when `own` says a link of the panel itself led here. Any other way in shows the form and waits for a press.
 * @param {{ session: () => any, call: (path: string, body?: object) => Promise<any> }} ctx @param {string} path @param {Record<string, string>} query
 * @param {boolean} [own] whether the panel's own link led here
 */
export function toolView(ctx, path, query, own = false) {
  const tool = toolOf(path);
  if (!tool || NOT_TOOLS.includes(path)) return make('p', { class: 'note' }, 'There is no such tool.');
  if (!mayUse(tool, ctx.session())) return make('p', { class: 'said bad' }, refusalText(tool.role === 'owner' ? 'staff-owner' : 'staff-admin'));
  const said = make('p', { class: 'said', role: 'alert' });
  const out = make('div');
  const target = ID_RE.test(String(query.target ?? '')) ? String(query.target) : '';
  const filled = (/** @type {string} */ name) => name === 'target' && target !== '';
  const controls = tool.body.filter((/** @type {any} */ field) => !ONE_TIME_FIELDS.includes(field.name)).map((/** @type {any} */ field) => ({ field, node: controlOf(field, filled(field.name) ? target : '') }));
  const oneTime = tool.body.filter((/** @type {any} */ field) => ONE_TIME_FIELDS.includes(field.name)).map((/** @type {any} */ field) => field.name);
  let busy = false;
  let once = clickId();

  const run = async (/** @type {Record<string, unknown>} */ extra = {}) => {
    if (busy) return undefined;
    /** @type {Record<string, unknown>} */
    const body = {};
    for (const { field, node } of controls) {
      const read = fieldValue(field, ticked(field) ? node.checked : node.value);
      if ('error' in read) return say(said, String(read.error), 'bad');
      if ('value' in read) body[field.name] = read.value;
    }
    for (const name of oneTime) body[name] = once;
    busy = true;
    say(said, 'Asking.');
    const sent = { ...body, ...extra };
    const answer = await ctx.call(path, sent);
    busy = false;
    if (!answer.ok) {
      fill(out);
      return say(said, refusalText(answer), 'bad');
    }
    // an answered act spends its one-time id: the next press, whatever its fields, is a new act
    once = clickId();
    if (answer.data?.repeat === true) say(said, NOTHING_DONE, 'bad');
    else say(said, tool.kind === 'act' ? 'Done.' : '', 'good');
    const next = nextPage(tool, answer.data, sent);
    const more = next ? make('button', { class: 'btn', type: 'button', onclick: () => run(next) }, 'Next page') : null;
    return fill(out, answerNode(answer.data), more);
  };

  const press = tool.danger ? sureButton(tool.title, () => run()) : make('button', { class: 'btn primary', type: 'submit' }, tool.kind === 'act' ? tool.title : 'Read');
  const form = make('form', {
    class: 'form',
    onsubmit: (/** @type {Event} */ event) => {
      event.preventDefault();
      if (!tool.danger) run();
    },
  }, ...controls.map(({ field, node }) =>
    ticked(field)
      ? make('label', { class: 'check' }, node, labelOf(field.name), field.note ? make('small', { class: 'note' }, field.note) : null)
      : make('label', { class: 'field' }, make('span', null, `${labelOf(field.name)}${field.required ? '' : ' (optional)'}`), node, field.note ? make('small', null, field.note) : null)),
  make('div', { class: 'row' }, press), said);

  const ready = tool.body.every((/** @type {any} */ field) => !field.required || filled(field.name)) && (!tool.oneOf?.length || tool.oneOf.some(filled));
  if (tool.kind === 'read' && ready && own) run();
  else if (tool.kind === 'read' && ready) say(said, 'Press Read to ask.');
  return make('div', null,
    make('p', null, make('a', { href: '#/tools' }, 'Tools'), ` / ${tool.title}`),
    make('h1', null, tool.title),
    make('p', { class: 'note' }, tool.what, tool.notes ? ` ${tool.notes}` : ''),
    make('div', { class: 'card' }, form),
    out);
}
