// @ts-check
// A module's settings drawn as a form from its schema, and read back into a value the bot will check against the same
// schema. Every word that came from Discord (a channel's or a role's name) is set as text, never as markup.

import { element } from './panelDom.js';
import { bindMessage } from './panelMessage.js';
import { fieldDefault } from '../bot/botConfigLaw.js';

let fieldCount = 0;
/** @typedef {{ id: string, name: string, type: number, parentId: string | null, position: number }} Channel */
/** @typedef {{ id: string, name: string, color: number, position: number, managed: boolean }} Role */
/** @typedef {import('../bot/botConfigLaw.js').Field} Field */
/** @typedef {import('../bot/botConfigLaw.js').Schema} Schema */
/** @typedef {{ el: HTMLElement, read: () => any, mark: (path: string, message: string) => boolean, refresh?: () => void }} Bound */
const nextId = () => `f${++fieldCount}`;
/** What a message's preview shows of the server and the person: its name and icon, its members, and who is signed in.
 * @typedef {{ guildName?: string, guildIcon?: string, memberCount?: number, me?: { name: string, avatar: string },
 *   cardUrl?: string, game?: { rank?: string, character?: string } }} PreviewContext
 * @typedef {{ id: string, name: string, animated: boolean }} Emoji
 * @typedef {{ sendTest?: (message: any, to: string) => Promise<{ ok: boolean, message: string }>,
 *   upload?: (file: Blob) => Promise<{ ok: boolean, url?: string, message?: string }> }} ComposerTools
 * @typedef {{ channels: Channel[], roles: Role[], disabled: boolean, preview?: PreviewContext, emojis?: Emoji[],
 *   tools?: ComposerTools }} FormContext */
export { element };

/** Channels a picker offers: the kinds the field allows, under their category's name, in Discord's order. @param {Channel[]} channels @param {number[] | undefined} kinds */
function channelOptions(channels, kinds) {
  const byId = new Map(channels.map((channel) => [channel.id, channel]));
  return channels
    .filter((channel) => (kinds ? kinds.includes(channel.type) : channel.type !== 4))
    .sort((a, b) => a.position - b.position)
    .map((channel) => {
      const parent = channel.parentId ? byId.get(channel.parentId) : null;
      return { value: channel.id, label: parent ? `${parent.name} / #${channel.name}` : `#${channel.name}` };
    });
}

/** @param {string} id @param {Array<{ value: string, label: string }>} options @param {string} current @param {boolean} disabled */
function select(id, options, current, disabled) {
  const box = /** @type {HTMLSelectElement} */ (element('select', { id }));
  box.disabled = disabled;
  for (const option of options) {
    const node = /** @type {HTMLOptionElement} */ (element('option', { value: option.value }, [option.label]));
    box.append(node);
  }
  // A saved id that is gone from the server stays visible, so saving does not silently drop it.
  if (current && !options.some((option) => option.value === current)) {
    box.append(element('option', { value: current }, [`Missing (${current})`]));
  }
  box.value = current;
  return box;
}

/**
 * Draw one field.
 * @param {Field} field @param {any} value @param {FormContext} ctx @param {string} path
 * @returns {Bound}
 */
export function bindField(field, value, ctx, path) {
  const id = nextId();
  const note = element('p', { class: 'field-error', role: 'alert' });
  const label = element('label', { for: id }, [field.label]);
  const help = field.help ? element('p', { class: 'field-help' }, [field.help]) : null;
  /** @param {HTMLElement} input @param {() => any} readValue */
  const wrap = (input, readValue) => {
    const wrapper = element('div', { class: 'field' }, [label, ...(help ? [help] : []), input, note]);
    return {
      el: wrapper,
      read: readValue,
      mark: (/** @type {string} */ at, /** @type {string} */ message) => {
        if (at !== path) return false;
        note.textContent = message;
        return true;
      },
    };
  };
  switch (field.type) {
    case 'bool': {
      const box = /** @type {HTMLInputElement} */ (element('input', { id, type: 'checkbox' }));
      box.checked = value === true;
      box.disabled = ctx.disabled;
      return wrap(box, () => box.checked);
    }
    case 'int': {
      const box = /** @type {HTMLInputElement} */ (
        element('input', { id, type: 'number', min: String(field.min), max: String(field.max), step: '1' })
      );
      box.value = String(value);
      box.disabled = ctx.disabled;
      return wrap(box, () => (box.value === '' ? field.default : Number(box.value)));
    }
    case 'text': {
      const box = /** @type {HTMLInputElement} */ (
        element(field.multiline ? 'textarea' : 'input', {
          id,
          maxlength: String(field.max),
          ...(field.placeholder ? { placeholder: field.placeholder } : {}),
        })
      );
      box.value = String(value ?? '');
      box.disabled = ctx.disabled;
      return wrap(box, () => box.value);
    }
    case 'channel': {
      const box = select(
        id,
        [{ value: '', label: 'None' }, ...channelOptions(ctx.channels, field.kinds)],
        value,
        ctx.disabled,
      );
      return wrap(box, () => box.value);
    }
    case 'role': {
      const roles = [...ctx.roles]
        .sort((a, b) => b.position - a.position)
        .map((role) => ({ value: role.id, label: `@${role.name}` }));
      const box = select(id, [{ value: '', label: 'None' }, ...roles], value, ctx.disabled);
      return wrap(box, () => box.value);
    }
    case 'enum': {
      const box = select(id, [...field.values], value, ctx.disabled);
      return wrap(box, () => box.value);
    }
    case 'group': {
      const parts = Object.entries(field.fields).map(([key, sub]) => [
        key,
        bindField(sub, value?.[key], ctx, `${path}.${key}`),
      ]);
      const set = element('fieldset', { class: 'group' }, [
        element('legend', {}, [field.label]),
        ...parts.map(([, bound]) => /** @type {Bound} */ (bound).el),
      ]);
      return {
        el: set,
        read: () => Object.fromEntries(parts.map(([key, bound]) => [key, /** @type {Bound} */ (bound).read()])),
        mark: (at, message) => parts.some(([, bound]) => /** @type {Bound} */ (bound).mark(at, message)),
      };
    }
    case 'list':
      return bindList(field, Array.isArray(value) ? value : [], ctx, path, note);
    case 'message':
      return bindMessage(field, value, ctx, path);
    default:
      return wrap(element('p', {}, ['This setting cannot be shown.']), () => value);
  }
}

/**
 * @param {import('../bot/botConfigLaw.js').ListField} field @param {any[]} value @param {FormContext} ctx @param {string} path
 * @param {HTMLElement} note
 * @returns {Bound}
 */
function bindList(field, value, ctx, path, note) {
  /** @type {Bound[]} */
  let items = [];
  const rows = element('div', { class: 'list-rows' });
  const add = /** @type {HTMLButtonElement} */ (element('button', { type: 'button', class: 'plaque small' }, ['Add']));
  const draw = () => {
    rows.replaceChildren();
    items.forEach((bound, index) => {
      const remove = /** @type {HTMLButtonElement} */ (
        element('button', { type: 'button', class: 'plaque small' }, ['Remove'])
      );
      remove.disabled = ctx.disabled;
      remove.addEventListener('click', () => {
        // Rebuilt from their values, so each row's path names its place again for the bot's error marks.
        const kept = items.filter((_, at) => at !== index).map((row) => row.read());
        items = [];
        for (const itemValue of kept) items.push(make(itemValue));
        draw();
      });
      rows.append(element('div', { class: 'list-row' }, [bound.el, remove]));
    });
    add.disabled = ctx.disabled || items.length >= field.max;
  };
  const make = (/** @type {any} */ itemValue) => bindField(field.of, itemValue, ctx, `${path}[${items.length}]`);
  for (const itemValue of value) items.push(make(itemValue));
  add.addEventListener('click', () => {
    // a new row is every one of its settings at its default, as the bot would fill it
    items.push(make(fieldDefault(field.of)));
    draw();
  });
  draw();
  const listBox = element('div', { class: 'field list' }, [
    element('p', { class: 'field-label' }, [field.label]),
    ...(field.help ? [element('p', { class: 'field-help' }, [field.help])] : []),
    rows,
    add,
    note,
  ]);
  return {
    el: listBox,
    read: () => items.map((bound) => bound.read()),
    mark: (at, message) => {
      if (at === path) {
        note.textContent = message;
        return true;
      }
      return items.some((bound) => bound.mark(at, message));
    },
  };
}

/**
 * The whole form for a schema.
 * @param {Schema} schema @param {Record<string, any>} value @param {FormContext} ctx
 */
export function bindForm(schema, value, ctx) {
  const parts = Object.entries(schema).map(
    ([key, field]) => /** @type {[string, Bound]} */ ([key, bindField(field, value[key], ctx, key)]),
  );
  const formBox = element(
    'div',
    { class: 'form' },
    parts.map(([, bound]) => bound.el),
  );
  return {
    el: formBox,
    read: () => Object.fromEntries(parts.map(([key, bound]) => [key, bound.read()])),
    /** Draw the previews again, as after the bot handed new preview values (a welcome card saved). */
    refresh() {
      parts.forEach(([, bound]) => bound.refresh?.());
    },
    /** Show the bot's refusals beside their fields. Answers the ones no field took. @param {Array<{ path: string, message: string }>} errors */
    mark(errors) {
      formBox.querySelectorAll('.field-error').forEach((node) => {
        node.textContent = '';
      });
      return errors.filter((error) => !parts.some(([, bound]) => bound.mark(error.path, error.message)));
    },
  };
}
