// @ts-check
// The shape of a bot module's settings, read by both sides: the bot validates every write against it, and the panel
// draws its forms from it. One description per field means a setting cannot be valid in the panel and refused by the
// bot, or the other way round.

import { LIMITS, LINK_PARTS, MESSAGE_SCHEMA, emojiOf, messageSize } from './messageLaw.js';

/** Discord's channel types a picker may offer. */
export const CHANNEL_KIND = Object.freeze({ TEXT: 0, VOICE: 2, CATEGORY: 4, ANNOUNCEMENT: 5, STAGE: 13, FORUM: 15 });
/**
 * @typedef {{ label: string, help?: string }} FieldBase
 * @typedef {FieldBase & { type: 'bool', default: boolean }} BoolField
 * @typedef {FieldBase & { type: 'int', min: number, max: number, default: number }} IntField
 * @typedef {FieldBase & { type: 'channel', kinds?: number[], default: string }} ChannelField
 * @typedef {FieldBase & { type: 'role', default: string }} RoleField
 */
const SNOWFLAKE = /^\d{17,20}$/;
/** `pattern` is a regular expression the whole text must match; empty text always passes it.
 * @typedef {FieldBase & { type: 'text', max: number, default: string, multiline?: boolean, placeholder?: string,
 *   pattern?: string, patternHelp?: string }} TextField
 * @typedef {FieldBase & { type: 'enum', values: ReadonlyArray<{ value: string, label: string }>, default: string }} EnumField
 * @typedef {FieldBase & { type: 'list', of: Field, max: number, default: any[] }} ListField
 * @typedef {FieldBase & { type: 'group', fields: Record<string, Field> }} GroupField
 * @typedef {FieldBase & { type: 'message', vars: string[], default: { content: string, embeds: any[], buttons: any[] } }} MessageField
 */
export const TEXT_HARD_MAX = 4000;
/** @typedef {BoolField | IntField | TextField | ChannelField | RoleField | EnumField | ListField | GroupField | MessageField} Field */
/** @typedef {Record<string, Field>} Schema */
/** @typedef {{ path: string, message: string }} FieldError */
/** The most characters a text setting, and entries a list setting, may hold, whatever its own bound says. */
export const LIST_HARD_MAX = 250;

/** @param {Field} field @returns {any} */
export function fieldDefault(field) {
  if (field.type === 'group') return defaults(field.fields);
  if (field.type === 'list' || field.type === 'message') return structuredClone(field.default);
  return field.default;
}

/** Every field at its default. @param {Schema} schema @returns {Record<string, any>} */
export function defaults(schema) {
  /** @type {Record<string, any>} */
  const out = {};
  for (const [k, field] of Object.entries(schema)) out[k] = fieldDefault(field);
  return out;
}

/**
 * Check `value` against `schema`. Answers the value with every missing field at its default and every unknown key
 * dropped, or the errors. A missing field is not an error, so a module can grow a setting without breaking a saved
 * config; a present field of the wrong shape is.
 * @param {Schema} schema @param {unknown} value
 * @returns {{ ok: true, value: Record<string, any> } | { ok: false, errors: FieldError[] }}
 */
export function validate(schema, value) {
  /** @type {FieldError[]} */
  const errors = [];
  const out = checkGroup(schema, value, '', errors);
  return errors.length ? { ok: false, errors } : { ok: true, value: out };
}

/**
 * A saved config read under today's schema, keeping all it can: a list or a text past a lowered limit is cut to it, a
 * number past its range is brought inside, and only a field that cannot be read takes its default. Never refuses.
 * @param {Schema} schema @param {unknown} value @returns {Record<string, any>}
 */
export function salvage(schema, value) {
  return checkGroup(schema, value, '', [], true);
}

/** @param {Schema} schema @param {unknown} value @param {string} at @param {FieldError[]} errors @param {boolean} [lenient] */
function checkGroup(schema, value, at, errors, lenient = false) {
  /** @type {Record<string, any>} */
  const out = {};
  if (value !== undefined && (value === null || typeof value !== 'object' || Array.isArray(value))) {
    errors.push({ path: at || '.', message: 'Must be a group of settings.' });
    return defaults(schema);
  }
  const given = /** @type {Record<string, unknown>} */ (value ?? {});
  for (const [k, field] of Object.entries(schema)) {
    const path = at ? `${at}.${k}` : k;
    out[k] = Object.hasOwn(given, k) ? checkField(field, given[k], path, errors, lenient) : fieldDefault(field);
  }
  return out;
}

/**
 * @param {Field} field @param {unknown} value @param {string} path @param {FieldError[]} errors
 * @param {boolean} [lenient] reading a saved config (salvage): cut and bring inside rather than refuse
 * @returns {any}
 */
function checkField(field, value, path, errors, lenient = false) {
  const bad = (/** @type {string} */ message) => {
    errors.push({ path, message });
    return fieldDefault(field);
  };
  switch (field.type) {
    case 'bool':
      return typeof value === 'boolean' ? value : bad('Must be on or off.');
    case 'int':
      if (!Number.isSafeInteger(value)) return bad('Must be a whole number.');
      if (lenient) return Math.min(field.max, Math.max(field.min, /** @type {number} */ (value)));
      return /** @type {number} */ (value) < field.min || /** @type {number} */ (value) > field.max
        ? bad(`Must be from ${field.min} to ${field.max}.`)
        : value;
    case 'text': {
      if (typeof value !== 'string') return bad('Must be text.');
      const max = Math.min(field.max, TEXT_HARD_MAX);
      const text = lenient ? value.slice(0, max) : value;
      if (text.length > max) return bad(`At most ${max} characters.`);
      if (field.pattern && text !== '' && !new RegExp(`^(?:${field.pattern})$`).test(text))
        return bad(field.patternHelp ?? 'Not the right form.');
      return text;
    }
    case 'channel':
    case 'role':
      if (value === '') return '';
      return typeof value === 'string' && SNOWFLAKE.test(value) ? value : bad(`Must be a ${field.type} or none.`);
    case 'enum':
      return typeof value === 'string' && field.values.some((e) => e.value === value)
        ? value
        : bad('Not one of the choices.');
    case 'list': {
      if (!Array.isArray(value)) return bad('Must be a list.');
      const max = Math.min(field.max, LIST_HARD_MAX);
      const items = lenient ? value.slice(0, max) : value;
      if (items.length > max) return bad(`At most ${max} entries.`);
      return items.map((item, i) => checkField(field.of, item, `${path}[${i}]`, errors, lenient));
    }
    case 'group':
      return checkGroup(field.fields, value, path, errors, lenient);
    case 'message': {
      // words and up to ten embeds, each part to Discord's own bound, and the embeds together to its 6000; one that
      // cannot be read back at all takes the field's own default, as any other setting does
      const readable = value === undefined || (value !== null && typeof value === 'object' && !Array.isArray(value));
      if (lenient && !readable) return fieldDefault(field);
      const message = checkGroup(MESSAGE_SCHEMA, value, path, errors, lenient);
      if (lenient) return message;
      // a link this message cannot fill would vanish when sent, so it is refused where it was typed
      const fills = new Set(field.vars);
      /** @param {unknown} text @param {string} at */
      const linkFits = (text, at) => {
        const strange = [...String(text ?? '').matchAll(/\{([a-z_]+)\}/g)].find((found) => !fills.has(found[1]));
        if (strange) errors.push({ path: at, message: `This message cannot fill {${strange[1]}}.` });
      };
      message.embeds.forEach((/** @type {any} */ embed, /** @type {number} */ i) =>
        LINK_PARTS.forEach((part) => linkFits(embed[part], `${path}.embeds[${i}].${part}`)),
      );
      message.buttons.forEach((/** @type {any} */ button, /** @type {number} */ i) =>
        linkFits(button.url, `${path}.buttons[${i}].url`),
      );
      if (messageSize(message) > LIMITS.total)
        return bad(`The embeds hold at most ${LIMITS.total} characters together.`);
      return message;
    }
    default:
      return bad('Unknown setting.');
  }
}

/**
 * A config with every channel it names that is not one of `known` taken out: a field's id emptied, a list's entry
 * dropped. The bot reads every saved config through this with the server's own channels, so a setting can only ever
 * reach that server, whatever was saved.
 * @param {Schema} schema @param {Record<string, any>} value @param {ReadonlySet<string>} known
 * @returns {Record<string, any>}
 */
export function channelsWithin(schema, value, known) {
  /** @param {Field} field @param {any} held @returns {any} */
  const keep = (field, held) => {
    if (field.type === 'channel') return held && !known.has(held) ? '' : held;
    if (field.type === 'list' && Array.isArray(held)) {
      const items = field.of.type === 'channel' ? held.filter((id) => !id || known.has(id)) : held;
      return items.map((item) => keep(field.of, item));
    }
    if (field.type === 'group' && held && typeof held === 'object') return channelsWithin(field.fields, held, known);
    return held;
  };
  /** @type {Record<string, any>} */
  const out = { ...value };
  for (const [k, field] of Object.entries(schema)) if (Object.hasOwn(out, k)) out[k] = keep(field, out[k]);
  return out;
}

/** A message's buttons, each with the id of the server emoji it shows, if it shows one. @param {any} message */
const buttonEmojis = (message) =>
  (Array.isArray(message?.buttons) ? message.buttons : []).map((/** @type {any} */ button) => ({
    button,
    id: emojiOf(button?.emoji)?.id ?? null,
  }));

/**
 * Every channel, role and server emoji id a config names: the bot holds each to the server's own.
 * @param {Schema} schema @param {Record<string, any>} value
 * @returns {{ channels: string[], roles: string[], emojis: string[] }}
 */
export function referencedIds(schema, value) {
  /** @type {Set<string>} */
  const channels = new Set();
  /** @type {Set<string>} */
  const roles = new Set();
  /** @type {Set<string>} */
  const emojis = new Set();
  /** @param {Field} field @param {any} held */
  const walk = (field, held) => {
    if (field.type === 'channel' && held) channels.add(held);
    else if (field.type === 'role' && held) roles.add(held);
    else if (field.type === 'message') buttonEmojis(held).forEach(({ id }) => id && emojis.add(id));
    else if (field.type === 'list' && Array.isArray(held)) held.forEach((item) => walk(field.of, item));
    else if (field.type === 'group' && held) for (const [k, sub] of Object.entries(field.fields)) walk(sub, held[k]);
  };
  for (const [k, field] of Object.entries(schema)) walk(field, value?.[k]);
  return { channels: [...channels], roles: [...roles], emojis: [...emojis] };
}

/**
 * Where a config holds what `pick` finds: its setting's path, a list's place as `[]` or, for an entry with a name or a
 * level, by that. A thing moved to where it does more (a role from a setting that only names it to a reward, a reward
 * to a lower level) is then new where it now stands.
 * @param {Schema} schema @param {Record<string, any>} value @param {(field: Field, held: any) => string | null} pick
 */
function spotsOf(schema, value, pick) {
  /** @type {Set<string>} */
  const spots = new Set();
  /** @param {Field} field @param {any} held @param {string} at */
  const walk = (field, held, at) => {
    const found = pick(field, held);
    if (found) spots.add(`${at}=${found}`);
    else if (field.type === 'list' && Array.isArray(held))
      held.forEach((item) => {
        const group = field.of.type === 'group';
        const named =
          group && typeof item?.name === 'string' && item.name
            ? `name:${item.name}`
            : group && Number.isFinite(item?.level)
              ? `level:${item.level}`
              : '';
        walk(field.of, item, `${at}[${named}]`);
      });
    else if (field.type === 'group' && held)
      for (const [k, sub] of Object.entries(field.fields)) walk(sub, held[k], `${at}.${k}`);
  };
  for (const [k, field] of Object.entries(schema)) walk(field, value?.[k], k);
  return [...spots];
}

/** Every role a config names, with where it is named (`spotsOf`). @param {Schema} schema @param {Record<string, any>} value @returns {string[]} `path=roleId` */
export const roleSpots = (schema, value) =>
  spotsOf(schema, value, (field, held) => (field.type === 'role' && held ? String(held) : null));

/** Every setting that mentions everyone, with where it stands (`spotsOf`). @param {Schema} schema @param {Record<string, any>} value @returns {string[]} */
export const everyoneSpots = (schema, value) =>
  spotsOf(schema, value, (field, held) => (field.type === 'enum' && held === 'everyone' ? 'everyone' : null));

/**
 * A config with each button's server emoji kept only while the server has it: Discord refuses a whole message for a
 * button whose emoji it cannot show.
 * @param {Schema} schema @param {Record<string, any>} value @param {Set<string>} known the server's emoji ids
 */
export function emojisWithin(schema, value, known) {
  /** @param {Field} field @param {any} held @returns {any} */
  const keep = (field, held) => {
    if (field.type === 'message' && held && typeof held === 'object')
      return {
        ...held,
        buttons: buttonEmojis(held).map(({ button, id }) => (id && !known.has(id) ? { ...button, emoji: '' } : button)),
      };
    if (field.type === 'list' && Array.isArray(held)) return held.map((item) => keep(field.of, item));
    if (field.type === 'group' && held && typeof held === 'object') return emojisWithin(field.fields, held, known);
    return held;
  };
  /** @type {Record<string, any>} */
  const out = { ...value };
  for (const [k, field] of Object.entries(schema)) if (Object.hasOwn(out, k)) out[k] = keep(field, out[k]);
  return out;
}
