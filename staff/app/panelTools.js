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
 * `{ error }`.
 * @param {{ name: string, type: string, required?: boolean }} field @param {string|boolean} raw
 */
export function fieldValue(field, raw) {
  if (field.type === 'bool') return raw === true ? { value: true } : field.required ? { value: false } : { skip: true };
  const text = String(raw ?? '').trim();
  if (!text) return field.required ? { error: `${labelOf(field.name)} is needed.` } : { skip: true };
  if (field.type === 'int') {
    const number = Number(text);
    return Number.isFinite(number) ? { value: number } : { error: `${labelOf(field.name)} is a number.` };
  }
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

/** The control for a field. @param {any} field @param {string|undefined} preset */
function controlOf(field, preset) {
  const common = { class: 'input', name: field.name };
  if (field.type === 'bool') return make('input', { type: 'checkbox', name: field.name, checked: preset === 'true' || preset === '1' });
  if (field.type === 'enum') {
    const options = (field.enum ?? []).map((/** @type {string} */ each) => make('option', { value: each, selected: String(each) === preset }, String(each)));
    return make('select', common, field.required ? null : make('option', { value: '' }, ''), ...options);
  }
  if (field.type === 'text' || field.type === 'object' || field.type === 'array') return make('textarea', { ...common, rows: 3 }, preset ?? '');
  return make('input', { ...common, type: field.type === 'int' ? 'number' : 'text', value: preset ?? '', autocomplete: 'off', spellcheck: 'false' });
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
 * One tool: its form, and its answer under it. Fields named in the address are filled; a read whose needed fields
 * are all filled is asked at once.
 * @param {{ session: () => any, call: (path: string, body?: object) => Promise<any> }} ctx @param {string} path @param {Record<string, string>} query
 */
export function toolView(ctx, path, query) {
  const tool = toolOf(path);
  if (!tool || NOT_TOOLS.includes(path)) return make('p', { class: 'note' }, 'There is no such tool.');
  if (!mayUse(tool, ctx.session())) return make('p', { class: 'said bad' }, refusalText(tool.role === 'owner' ? 'staff-owner' : 'staff-admin'));
  const said = make('p', { class: 'said', role: 'alert' });
  const out = make('div');
  const controls = tool.body.filter((/** @type {any} */ field) => !ONE_TIME_FIELDS.includes(field.name)).map((/** @type {any} */ field) => ({ field, node: controlOf(field, query[field.name]) }));
  const oneTime = tool.body.filter((/** @type {any} */ field) => ONE_TIME_FIELDS.includes(field.name)).map((/** @type {any} */ field) => field.name);
  let busy = false;
  let once = clickId();

  const run = async (/** @type {Record<string, unknown>} */ extra = {}) => {
    if (busy) return undefined;
    /** @type {Record<string, unknown>} */
    const body = {};
    for (const { field, node } of controls) {
      const read = fieldValue(field, field.type === 'bool' ? node.checked : node.value);
      if ('error' in read) return say(said, String(read.error), 'bad');
      if ('value' in read) body[field.name] = read.value;
    }
    for (const name of oneTime) body[name] = once;
    busy = true;
    say(said, 'Asking.');
    const answer = await ctx.call(path, { ...body, ...extra });
    busy = false;
    if (!answer.ok) {
      fill(out);
      return say(said, refusalText(answer), 'bad');
    }
    // an answered act spends its one-time id: the next press, whatever its fields, is a new act
    once = clickId();
    if (answer.data?.repeat === true) say(said, NOTHING_DONE, 'bad');
    else say(said, tool.kind === 'act' ? 'Done.' : '', 'good');
    const more = answer.data?.next != null ? make('button', { class: 'btn', type: 'button', onclick: () => run(tool.paging === 'before/next' ? { before: answer.data.next } : { from: answer.data.next }) }, 'Next page') : null;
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
    field.type === 'bool'
      ? make('label', { class: 'check' }, node, labelOf(field.name), field.note ? make('small', { class: 'note' }, field.note) : null)
      : make('label', { class: 'field' }, make('span', null, `${labelOf(field.name)}${field.required ? '' : ' (optional)'}`), node, field.note ? make('small', null, field.note) : null)),
  make('div', { class: 'row' }, press), said);

  const ready = tool.body.every((/** @type {any} */ field) => !field.required || query[field.name]) && (!tool.oneOf?.length || tool.oneOf.some((/** @type {string} */ name) => query[name]));
  if (tool.kind === 'read' && ready) run();
  return make('div', null,
    make('p', null, make('a', { href: '#/tools' }, 'Tools'), ` / ${tool.title}`),
    make('h1', null, tool.title),
    make('p', { class: 'note' }, tool.what, tool.notes ? ` ${tool.notes}` : ''),
    make('div', { class: 'card' }, form),
    out);
}
